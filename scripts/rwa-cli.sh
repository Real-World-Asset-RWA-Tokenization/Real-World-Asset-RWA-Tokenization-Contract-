#!/usr/bin/env bash
set -euo pipefail

if [ -z "${RWA_ROOT:-}" ]; then
  RWA_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
fi
RWA_CONFIG_DIR="${RWA_CONFIG_DIR:-$RWA_ROOT/.rwa}"

# Load .env if present (exported vars; the file itself is git-ignored).
if [ -f "$RWA_ROOT/.env" ]; then
  set -a
  # shellcheck disable=SC1091
  source "$RWA_ROOT/.env"
  set +a
fi

RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

usage() {
  cat <<EOF
RWA Tokenization CLI — Deploy & manage tokenized real-world assets on Stellar

Usage: rwa <command> [options]

Commands:
  deploy              Deploy the full RWA contract suite
  configure           Configure compliance settings
  investors           Manage investor whitelist
  dividends           Manage dividend distributions
  mint                Mint tokens to an investor
  pause               Pause all transfers
  unpause             Unpause transfers
  status              Show contract deployment status
  help                Show this help message

Run 'rwa <command> --help' for detailed options.

Environment variables:
  STELLAR_SECRET_KEY   Admin secret key (required for all operations)
  SOROBAN_RPC_URL      Soroban RPC URL (default: testnet)
  SOROBAN_NETWORK      Network: testnet | mainnet | local (default: testnet)

Requirements:
  - stellar-cli (v22+; formerly soroban-cli): https://github.com/stellar/stellar-cli
  - node (for key derivation) and jq
  - cargo + rustup target wasm32v1-none (only when building WASM locally)

Examples:
  rwa deploy --name "US Treasury Bond Token" --symbol "TBILL" --decimals 6
  rwa configure --transfer-limit 1000000 --holding-limit 50000000
  rwa investors --add GA... --accredited true --purchase-limit 100000
  rwa mint GA... 10000
  rwa dividends --distribute 5000 --token CA...
EOF
}

require_stellar() {
  if ! command -v stellar &>/dev/null; then
    echo -e "${RED}Error: 'stellar' CLI not found.${NC}"
    echo "Install the stellar-cli (v22+): https://github.com/stellar/stellar-cli"
    exit 1
  fi
}

require_node() {
  if ! command -v node &>/dev/null; then
    echo -e "${RED}Error: 'node' not found (needed for key derivation).${NC}"
    echo "Install Node.js 18+: https://nodejs.org"
    exit 1
  fi
}

require_secret() {
  if [ -z "${STELLAR_SECRET_KEY:-}" ]; then
    echo -e "${RED}Error: STELLAR_SECRET_KEY not set.${NC}"
    echo "Set it: export STELLAR_SECRET_KEY=your_secret_key"
    echo "Or prepend to command: STELLAR_SECRET_KEY=S... rwa ..."
    exit 1
  fi
}

# Derive the public key for the configured secret key in pure JS (RFC 8032 +
# StrKey). Never passes the secret through the process list.
admin_address() {
  require_node
  require_secret
  STELLAR_SECRET_KEY="$STELLAR_SECRET_KEY" \
    node "$RWA_ROOT/scripts/derive-address.mjs"
}

get_network_config() {
  NETWORK="${SOROBAN_NETWORK:-testnet}"
  case "$NETWORK" in
    testnet)
      RPC_URL="${SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}"
      PASSPHRASE="Test SDF Network ; September 2015"
      ;;
    mainnet)
      RPC_URL="${SOROBAN_RPC_URL:-https://soroban-rpc.stellar.org}"
      PASSPHRASE="Public Global Stellar Network ; September 2015"
      ;;
    local)
      # The quickstart sandbox serves JSON-RPC at /rpc on port 8000.
      RPC_URL="${SOROBAN_RPC_URL:-http://localhost:8000/rpc}"
      PASSPHRASE="Standalone Network ; February 2017"
      ;;
    *)
      echo -e "${RED}Unknown network: $NETWORK${NC}"
      exit 1
      ;;
  esac
}

invoke() {
  local contract_id="$1"
  local func="$2"
  shift 2

  stellar contract invoke \
    --id "$contract_id" \
    --source-account "$STELLAR_SECRET_KEY" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$PASSPHRASE" \
    -- "$func" "$@"
}

load_deployment() {
  local config_file="$RWA_CONFIG_DIR/deployment-${NETWORK}.json"
  if [ ! -f "$config_file" ]; then
    echo -e "${RED}No deployment found for network '$NETWORK'.${NC}"
    echo "Run 'rwa deploy' first."
    exit 1
  fi
  RWA_TOKEN_ID=$(jq -r '.contracts.rwa_token // empty' "$config_file")
  REGISTRY_ID=$(jq -r '.contracts.investor_registry // empty' "$config_file")
}

# ===== COMMANDS =====

cmd_deploy() {
  require_stellar
  require_secret
  get_network_config

  local token_name="Real World Asset Token"
  local token_symbol="RWA"
  local decimals="18"

  while [ $# -gt 0 ]; do
    case "$1" in
      --name)
        shift
        if [ $# -eq 0 ]; then
          echo -e "${RED}Error: --name requires a value${NC}"
          exit 1
        fi
        token_name="$1"
        ;;
      --symbol)
        shift
        if [ $# -eq 0 ]; then
          echo -e "${RED}Error: --symbol requires a value${NC}"
          exit 1
        fi
        token_symbol="$1"
        ;;
      --decimals)
        shift
        if [ $# -eq 0 ]; then
          echo -e "${RED}Error: --decimals requires a value${NC}"
          exit 1
        fi
        decimals="$1"
        ;;
      *)
        echo -e "${RED}Unknown option: $1${NC}"
        exit 1
        ;;
    esac
    # Guard: an arm may have consumed all remaining args (e.g. `investors --add
    # G... --accredited true`); shifting at $#==0 would abort under `set -e`.
    if [ $# -gt 0 ]; then
      shift
    fi
  done

  if command -v cargo >/dev/null 2>&1; then
    echo -e "${BLUE}Building contracts (wasm32v1-none)...${NC}"
    cargo build --target wasm32v1-none --release --manifest-path "$RWA_ROOT/Cargo.toml" 2>&1 | tail -5
  else
    echo -e "${YELLOW}cargo not found; using prebuilt WASM from the image.${NC}"
  fi

  # Overridable so prebuilt artifacts can be pointed at (e.g. in the Docker
  # image) and so tests can run hermetically without a local build.
  WASM_DIR="${RWA_WASM_DIR:-$RWA_ROOT/target/wasm32v1-none/release}"

  CONTRACTS=("rwa_token" "kyc_hook" "investor_registry" "dividend_distributor")
  declare -A DEPLOYED

  for contract in "${CONTRACTS[@]}"; do
    WASM="$WASM_DIR/${contract}.wasm"
    if [ ! -f "$WASM" ]; then
      echo -e "${YELLOW}Warning: $WASM not found, skipping $contract${NC}"
      continue
    fi
    echo -e "${BLUE}Deploying $contract...${NC}"
    CONTRACT_ID=$(stellar contract deploy \
      --wasm "$WASM" \
      --source-account "$STELLAR_SECRET_KEY" \
      --rpc-url "$RPC_URL" \
      --network-passphrase "$PASSPHRASE")
    DEPLOYED[$contract]="$CONTRACT_ID"
    echo -e "${GREEN}  $contract: $CONTRACT_ID${NC}"
  done

  if [ -z "${DEPLOYED['rwa_token']:-}" ]; then
    echo -e "${RED}RWA token contract deployment failed${NC}"
    exit 1
  fi

  echo -e "${BLUE}Initializing RWA token...${NC}"
  invoke "${DEPLOYED['rwa_token']}" initialize \
    --admin "$(admin_address)" \
    --name "$token_name" \
    --symbol "$token_symbol" \
    --decimals "$decimals"

  if [ -n "${DEPLOYED['kyc_hook']:-}" ]; then
    echo -e "${BLUE}Initializing KYC hook...${NC}"
    invoke "${DEPLOYED['kyc_hook']}" initialize \
      --admin "$(admin_address)"
  fi

  if [ -n "${DEPLOYED['investor_registry']:-}" ]; then
    echo -e "${BLUE}Initializing investor registry...${NC}"
    invoke "${DEPLOYED['investor_registry']}" initialize \
      --admin "$(admin_address)"
  fi

  if [ -n "${DEPLOYED['dividend_distributor']:-}" ]; then
    echo -e "${BLUE}Initializing dividend distributor...${NC}"
    invoke "${DEPLOYED['dividend_distributor']}" initialize \
      --admin "$(admin_address)" \
      --rwa-token "${DEPLOYED['rwa_token']}"
  fi

  mkdir -p "$RWA_CONFIG_DIR"
  cat > "$RWA_CONFIG_DIR/deployment-${NETWORK}.json" <<JSONEOF
{
  "network": "$NETWORK",
  "rpcUrl": "$RPC_URL",
  "tokenName": "$token_name",
  "tokenSymbol": "$token_symbol",
  "contracts": {
    "rwa_token": "${DEPLOYED['rwa_token']}",
    "kyc_hook": "${DEPLOYED['kyc_hook']:-}",
    "investor_registry": "${DEPLOYED['investor_registry']:-}",
    "dividend_distributor": "${DEPLOYED['dividend_distributor']:-}"
  }
}
JSONEOF

  echo -e "\n${GREEN}=== Deployment Complete ===${NC}"
  echo "Network: $NETWORK"
  echo "Token: $token_name ($token_symbol)"
  for key in "${!DEPLOYED[@]}"; do
    echo "  $key: ${DEPLOYED[$key]}"
  done
  echo "Config saved to: $RWA_CONFIG_DIR/deployment-${NETWORK}.json"
}

cmd_configure() {
  require_secret
  get_network_config
  load_deployment

  while [ $# -gt 0 ]; do
    case "$1" in
      --set-kyc-hook)
        shift
        echo "Setting KYC hook to $1..."
        invoke "$RWA_TOKEN_ID" set_kyc_hook --hook "$1"
        echo -e "${GREEN}KYC hook set.${NC}"
        ;;
      --remove-kyc-hook)
        invoke "$RWA_TOKEN_ID" remove_kyc_hook
        echo -e "${GREEN}KYC hook removed.${NC}"
        ;;
      --set-investor-registry)
        shift
        echo "Setting investor registry to $1..."
        invoke "$RWA_TOKEN_ID" set_investor_registry --registry "$1"
        echo -e "${GREEN}Investor registry set.${NC}"
        ;;
      --remove-investor-registry)
        invoke "$RWA_TOKEN_ID" remove_investor_registry
        echo -e "${GREEN}Investor registry removed.${NC}"
        ;;
      --transfer-limit)
        shift
        echo "Setting transfer limit to $1..."
        invoke "$RWA_TOKEN_ID" set_transfer_limit --limit "$1"
        echo -e "${GREEN}Transfer limit set.${NC}"
        ;;
      --remove-transfer-limit)
        invoke "$RWA_TOKEN_ID" remove_transfer_limit
        echo -e "${GREEN}Transfer limit removed.${NC}"
        ;;
      --holding-limit)
        shift
        echo "Setting holding limit to $1..."
        invoke "$RWA_TOKEN_ID" set_holding_limit --limit "$1"
        echo -e "${GREEN}Holding limit set.${NC}"
        ;;
      --remove-holding-limit)
        invoke "$RWA_TOKEN_ID" remove_holding_limit
        echo -e "${GREEN}Holding limit removed.${NC}"
        ;;
      *)
        echo "Unknown option: $1"
        exit 1
        ;;
    esac
    # Guard: an arm may have consumed all remaining args (e.g. `investors --add
    # G... --accredited true`); shifting at $#==0 would abort under `set -e`.
    if [ $# -gt 0 ]; then
      shift
    fi
  done
  echo -e "${GREEN}Configuration complete.${NC}"
}

cmd_investors() {
  require_secret
  get_network_config
  load_deployment

  if [ -z "$REGISTRY_ID" ]; then
    echo -e "${RED}Investor registry not deployed.${NC}"
    exit 1
  fi

  while [ $# -gt 0 ]; do
    case "$1" in
      --add)
        shift
        if [ $# -eq 0 ]; then
          echo -e "${RED}Error: --add requires an address${NC}"
          exit 1
        fi
        local addr="$1"
        shift
        local accredited="false"
        local limit="0"
        while [ $# -gt 0 ]; do
          case "$1" in
            --accredited)
              shift
              if [ $# -gt 0 ]; then
                accredited="$1"
              else
                echo -e "${RED}Error: --accredited requires a value${NC}"
                exit 1
              fi
              ;;
            --purchase-limit)
              shift
              if [ $# -gt 0 ]; then
                limit="$1"
              else
                echo -e "${RED}Error: --purchase-limit requires a value${NC}"
                exit 1
              fi
              ;;
            *)
              break
              ;;
          esac
          if [ $# -gt 0 ]; then
            shift
          fi
        done
        echo "Adding investor $addr (accredited=$accredited, purchase-limit=$limit)..."
        invoke "$REGISTRY_ID" add_investor \
          --investor "$addr" \
          --accredited "$accredited" \
          --purchase-limit "$limit"
        echo -e "${GREEN}Investor added.${NC}"
        ;;
      --remove)
        shift
        echo "Removing investor $1..."
        invoke "$REGISTRY_ID" remove_investor --investor "$1"
        echo -e "${GREEN}Investor removed.${NC}"
        ;;
      --check)
        shift
        echo "Checking investor $1..."
        invoke "$REGISTRY_ID" is_investor --investor "$1"
        ;;
      --batch)
        shift
        local file="$1"
        echo "Batch adding investors from $file..."
        while IFS=, read -r addr accredited limit; do
          invoke "$REGISTRY_ID" add_investor \
            --investor "$addr" \
            --accredited "$accredited" \
            --purchase-limit "$limit"
          echo "  Added: $addr"
        done < <(tail -n +2 "$file")
        echo -e "${GREEN}Batch import complete.${NC}"
        ;;
      *)
        echo "Unknown option: $1"
        exit 1
        ;;
    esac
    # Guard: an arm may have consumed all remaining args (e.g. `investors --add
    # G... --accredited true`); shifting at $#==0 would abort under `set -e`.
    if [ $# -gt 0 ]; then
      shift
    fi
  done
}

cmd_mint() {
  require_secret
  get_network_config
  load_deployment

  local to="$1"
  local amount="$2"
  if [ -z "$to" ] || [ -z "$amount" ]; then
    echo "Usage: rwa mint <address> <amount>"
    exit 1
  fi

  echo "Minting $amount tokens to $to..."
  invoke "$RWA_TOKEN_ID" mint_to_investor --to "$to" --amount "$amount"
  echo -e "${GREEN}Minted $amount tokens to $to${NC}"
}

cmd_dividends() {
  require_secret
  get_network_config
  load_deployment

  while [ $# -gt 0 ]; do
    case "$1" in
      --distribute)
        shift
        local amount="${1:-}"
        if [ -z "$amount" ]; then
          echo -e "${RED}Error: --distribute requires an amount. Usage: --distribute <amount> --token <address>${NC}"
          exit 1
        fi
        shift
        local token_addr=""
        if [ "${1:-}" = "--token" ]; then
          shift
        fi
        token_addr="${1:-}"
        if [ -z "$token_addr" ]; then
          echo -e "${RED}Error: dividend token address required. Usage: --distribute <amount> --token <address>${NC}"
          exit 1
        fi
        echo "Distributing $amount dividends..."
        echo -e "${YELLOW}Ensure dividend tokens are already in the RWA token contract.${NC}"
        invoke "$RWA_TOKEN_ID" distribute_dividend --token "$token_addr" --amount "$amount"
        echo -e "${GREEN}Dividend distribution created.${NC}"
        ;;
      --claim)
        shift
        echo "Claiming dividends for $1..."
        invoke "$RWA_TOKEN_ID" claim_dividend --investor "$1"
        echo -e "${GREEN}Claim processed.${NC}"
        ;;
      --check)
        shift
        echo "Checking claim status for $1..."
        invoke "$RWA_TOKEN_ID" has_claimed_dividend --investor "$1"
        ;;
      *)
        echo "Unknown option: $1"
        exit 1
        ;;
    esac
    # Guard: an arm may have consumed all remaining args (e.g. `investors --add
    # G... --accredited true`); shifting at $#==0 would abort under `set -e`.
    if [ $# -gt 0 ]; then
      shift
    fi
  done
}

cmd_pause() {
  require_secret
  get_network_config
  load_deployment

  echo "Pausing contract..."
  invoke "$RWA_TOKEN_ID" set_paused --paused true
  echo -e "${GREEN}Contract paused.${NC}"
}

cmd_unpause() {
  require_secret
  get_network_config
  load_deployment

  echo "Unpausing contract..."
  invoke "$RWA_TOKEN_ID" set_paused --paused false
  echo -e "${GREEN}Contract unpaused.${NC}"
}

cmd_status() {
  get_network_config
  local config_file="$RWA_CONFIG_DIR/deployment-${NETWORK}.json"

  echo -e "${BLUE}RWA Tokenization — Deployment Status${NC}"
  echo "Network: $NETWORK"
  echo "RPC URL: $RPC_URL"
  echo ""

  if [ -f "$config_file" ]; then
    echo -e "${GREEN}Deployment config found:${NC}"
    jq '.' "$config_file"
  else
    echo -e "${YELLOW}No deployment found for network '$NETWORK'.${NC}"
    echo "Run 'rwa deploy' to deploy contracts."
  fi
}

# ===== MAIN =====

main() {
  if [ $# -eq 0 ]; then
    usage
    exit 0
  fi

  case "$1" in
    deploy)
      shift
      cmd_deploy "$@"
      ;;
    configure)
      shift
      cmd_configure "$@"
      ;;
    investors)
      shift
      cmd_investors "$@"
      ;;
    mint)
      shift
      cmd_mint "$@"
      ;;
    dividends)
      shift
      cmd_dividends "$@"
      ;;
    pause)
      cmd_pause
      ;;
    unpause)
      cmd_unpause
      ;;
    status)
      cmd_status
      ;;
    help|--help|-h)
      usage
      ;;
    *)
      echo -e "${RED}Unknown command: $1${NC}"
      usage
      exit 1
      ;;
  esac
}

main "$@"
