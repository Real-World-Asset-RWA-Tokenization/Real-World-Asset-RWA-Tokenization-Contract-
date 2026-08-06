#!/usr/bin/env bash
# One-command local deployment:
#   1. Builds the RWA CLI Docker image
#   2. Starts a local Soroban sandbox (standalone network, RPC on :8000/rpc)
#   3. Waits for the RPC to come up
#   4. Generates a deployer key if STELLAR_SECRET_KEY is not set
#   5. Deploys + initializes the full RWA contract suite to it
#
# Requires: docker, curl. A key is auto-generated if STELLAR_SECRET_KEY is unset.
set -euo pipefail

RWA_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NETWORK="local"
RPC_URL="http://localhost:8000/rpc"
IMAGE="rwa-cli:latest"

# Load .env if present (same behavior as rwa-cli.sh)
if [ -f "$RWA_ROOT/.env" ]; then
  set -a
  # shellcheck disable=SC1091
  source "$RWA_ROOT/.env"
  set +a
fi

TOKEN_NAME="${TOKEN_NAME:-Real World Asset Token}"
TOKEN_SYMBOL="${TOKEN_SYMBOL:-RWA}"
TOKEN_DECIMALS="${TOKEN_DECIMALS:-6}"

echo -e "\033[0;34m=== Building RWA CLI image ===\033[0m"
docker build -q -t "$IMAGE" "$RWA_ROOT"

echo -e "\033[0;34m=== Starting local Soroban sandbox ===\033[0m"
docker compose -f "$RWA_ROOT/docker-compose.yml" up -d soroban-local

echo -e "\033[0;34m=== Waiting for Soroban RPC on $RPC_URL ===\033[0m"
attempts=0
until curl -sf "http://localhost:8000/health" >/dev/null 2>&1; do
  attempts=$((attempts + 1))
  if [ "$attempts" -ge 60 ]; then
    echo -e "\033[0;31mError: Soroban RPC did not come up within 120s.\033[0m"
    echo "Check: docker compose -f $RWA_ROOT/docker-compose.yml logs soroban-local"
    exit 1
  fi
  sleep 2
done
echo -e "\033[0;32m  RPC is up. \033[0m"

# --- Deployer key: use the provided one, or generate + persist a fresh one ---
if [ -z "${STELLAR_SECRET_KEY:-}" ]; then
  echo -e "\033[0;34m=== Generating a deployer key ===\033[0m"
  STELLAR_SECRET_KEY=$(docker run --rm --entrypoint node "$IMAGE" /app/scripts/generate-key.mjs)
  # Persist it for future runs (file is git-ignored; NEVER commit it).
  touch "$RWA_ROOT/.env"
  if grep -q '^STELLAR_SECRET_KEY=' "$RWA_ROOT/.env" 2>/dev/null; then
    sed -i.bak "s|^STELLAR_SECRET_KEY=.*|STELLAR_SECRET_KEY=$STELLAR_SECRET_KEY|" "$RWA_ROOT/.env"
    rm -f "$RWA_ROOT/.env.bak"
  else
    printf '\nSTELLAR_SECRET_KEY=%s\n' "$STELLAR_SECRET_KEY" >> "$RWA_ROOT/.env"
  fi
  echo -e "\033[0;33m  Generated a fresh deployer key and saved it to $RWA_ROOT/.env\033[0m"
  echo -e "\033[0;33m  (Keep this secret safe — it controls the deployed contracts.)\033[0m"
fi

echo -e "\033[0;34m=== Funding the deployer account ===\033[0m"
# Derive the public key in pure JS inside the image (never leaks the secret).
PUBKEY=$(docker run --rm --entrypoint node \
  -e "STELLAR_SECRET_KEY=$STELLAR_SECRET_KEY" \
  "$IMAGE" /app/scripts/derive-address.mjs)
echo "  Deployer public key: $PUBKEY"
# friendbot can lag the RPC health check right after sandbox start; retry.
funded=0
for _ in $(seq 1 20); do
  if curl -sf "http://localhost:8000/friendbot?addr=$PUBKEY" >/dev/null 2>&1; then
    funded=1
    break
  fi
  sleep 3
done
if [ "$funded" -eq 1 ]; then
  echo -e "\033[0;32m  Account funded. \033[0m"
else
  echo -e "\033[0;31mError: could not fund $PUBKEY via friendbot within 60s.\033[0m"
  echo "Check: docker compose -f $RWA_ROOT/docker-compose.yml logs soroban-local"
  exit 1
fi

echo -e "\033[0;34m=== Deploying the RWA contract suite ===\033[0m"
docker run --rm \
  -e STELLAR_SECRET_KEY="$STELLAR_SECRET_KEY" \
  -e SOROBAN_NETWORK="$NETWORK" \
  -e SOROBAN_RPC_URL="http://host.docker.internal:8000/rpc" \
  -v "$RWA_ROOT/.rwa:/app/.rwa" \
  --add-host host.docker.internal:host-gateway \
  "$IMAGE" deploy \
    --name "$TOKEN_NAME" \
    --symbol "$TOKEN_SYMBOL" \
    --decimals "$TOKEN_DECIMALS"

echo
echo -e "\033[0;32m=== Local deployment complete ===\033[0m"
echo "Network:   $NETWORK"
echo "RPC URL:   $RPC_URL"
echo "Config:    $RWA_ROOT/.rwa/deployment-local.json"
echo
echo "Next steps:"
echo "  ./scripts/rwa-cli.sh status"
echo "  ./scripts/rwa-cli.sh configure --transfer-limit 1000000 --holding-limit 50000000"
echo "  ./scripts/rwa-cli.sh investors --add G... --accredited true --purchase-limit 100000"
