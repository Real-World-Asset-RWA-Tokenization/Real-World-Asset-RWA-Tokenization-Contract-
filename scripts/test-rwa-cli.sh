#!/usr/bin/env bash
# Unit tests for the bash CLI (scripts/rwa-cli.sh).
#
# Runs the CLI's command parsing + invocation logic against stubbed
# stellar/cargo/node binaries, so it works anywhere with just bash:
#   - no network, no stellar-cli, no Rust toolchain, no jq required
#
# Usage: ./scripts/test-rwa-cli.sh
# Exit code: 0 = all checks passed, 1 = at least one check failed.
set -euo pipefail

RWA_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RWA_ROOT"

TEST_CONFIG_DIR="$(mktemp -d)"
trap 'rm -rf "$TEST_CONFIG_DIR"' EXIT

export RWA_ROOT
export STELLAR_SECRET_KEY=test-secret-key
export RWA_CONFIG_DIR="$TEST_CONFIG_DIR"

# Source the CLI without executing its main() entry point.
grep -v '^main "$@"$' scripts/rwa-cli.sh > "$TEST_CONFIG_DIR/lib.sh"
# shellcheck disable=SC1090,SC1091
source "$TEST_CONFIG_DIR/lib.sh"

# --- Stubs ----------------------------------------------------------------
require_stellar() { :; }
require_secret() { :; }
stellar() { echo "STELLAR: $*"; }
admin_address() { echo "GADMIN"; }
cargo() { echo "CARGO(stub)"; }
load_deployment() {
  # Read by the CLI's cmd_* functions (defined in the sourced lib.sh).
  # shellcheck disable=SC2034
  RWA_TOKEN_ID="CRWATOKEN"
  # shellcheck disable=SC2034
  REGISTRY_ID="CREGISTRY"
}

# Materialize dummy WASM artifacts so cmd_deploy's deploy loop finds all four
# contracts in a fresh checkout (CI has no prebuilt WASM).
export RWA_WASM_DIR="$TEST_CONFIG_DIR/wasm"
mkdir -p "$RWA_WASM_DIR"
for c in rwa_token kyc_hook investor_registry dividend_distributor; do
  : > "$RWA_WASM_DIR/$c.wasm"
done

PASS=0
FAIL=0

check() {
  local desc="$1" expected="$2" actual="$3"
  if printf '%s' "$actual" | grep -qF "$expected"; then
    PASS=$((PASS + 1))
    echo "  ok: $desc"
  else
    FAIL=$((FAIL + 1))
    echo "  FAIL: $desc"
    printf '    expected substring: %s\n' "$expected"
    printf '%s\n' "$actual" | head -3 | sed 's/^/    actual: /'
  fi
}

expect_fail() {
  local desc="$1"
  shift
  local rc
  set +e
  # Subshell so the CLI's `exit 1` on invalid input only kills the subshell.
  ( "$@" ) >/dev/null 2>&1
  rc=$?
  set -e
  if [ "$rc" -ne 0 ]; then
    PASS=$((PASS + 1))
    echo "  ok: $desc (exit $rc)"
  else
    FAIL=$((FAIL + 1))
    echo "  FAIL: $desc (expected non-zero exit)"
  fi
}

summary() {
  echo
  echo "======================================"
  echo "  ${PASS} passed, ${FAIL} failed"
  echo "======================================"
  [ "$FAIL" -eq 0 ]
}

# --- deploy ---------------------------------------------------------------
echo "== deploy (flag form) =="
OUT=$(cmd_deploy --name "T-Bill Token" --symbol TBILL --decimals 6 2>&1)
check "parses --name/--symbol/--decimals into initialize" \
  "initialize --admin GADMIN --name T-Bill Token --symbol TBILL --decimals 6" "$OUT"
check "deploys all four contracts" \
  "dividend_distributor: STELLAR: contract deploy" "$OUT"
if [ -f "$TEST_CONFIG_DIR/deployment-testnet.json" ]; then
  PASS=$((PASS + 1))
  echo "  ok: deployment config written to RWA_CONFIG_DIR"
else
  FAIL=$((FAIL + 1))
  echo "  FAIL: deployment config not written"
fi

echo "== deploy (defaults) =="
OUT=$(cmd_deploy 2>&1)
check "uses default name/symbol/decimals" \
  "initialize --admin GADMIN --name Real World Asset Token --symbol RWA --decimals 18" "$OUT"

expect_fail "deploy rejects a flag without a value" cmd_deploy --name
expect_fail "deploy rejects unknown flags" cmd_deploy --bogus x

# --- configure ------------------------------------------------------------
echo "== configure =="
OUT=$(cmd_configure --transfer-limit 1000000 --holding-limit 50000000 2>&1)
check "sets transfer limit" "set_transfer_limit --limit 1000000" "$OUT"
check "sets holding limit" "set_holding_limit --limit 50000000" "$OUT"

# --- investors ------------------------------------------------------------
echo "== investors =="
OUT=$(cmd_investors --add GABCDEFG --accredited true --purchase-limit 100000 2>&1)
check "add_investor parses --accredited/--purchase-limit" \
  "add_investor --investor GABCDEFG --accredited true --purchase-limit 100000" "$OUT"

expect_fail "investors --add rejects a missing --accredited value" \
  cmd_investors --add GABCDEFG --accredited

OUT=$(cmd_investors --remove GABCDEFG 2>&1)
check "remove_investor" "remove_investor --investor GABCDEFG" "$OUT"

# --- dividends ------------------------------------------------------------
echo "== dividends =="
OUT=$(cmd_dividends --distribute 5000 --token CDIVTOKEN 2>&1)
check "distribute_dividend with --token flag" \
  "distribute_dividend --token CDIVTOKEN --amount 5000" "$OUT"

OUT=$(cmd_dividends --distribute 5000 CDIVTOKEN2 2>&1)
check "distribute_dividend legacy positional token" \
  "distribute_dividend --token CDIVTOKEN2 --amount 5000" "$OUT"

expect_fail "dividends rejects --distribute without a token" \
  cmd_dividends --distribute 5000

# --- mint / pause / unpause -----------------------------------------------
echo "== mint / pause / unpause =="
OUT=$(cmd_mint GABCDEFG 10000 2>&1)
check "mint_to_investor" "mint_to_investor --to GABCDEFG --amount 10000" "$OUT"

OUT=$(cmd_pause 2>&1)
check "pause" "set_paused --paused true" "$OUT"

OUT=$(cmd_unpause 2>&1)
check "unpause" "set_paused --paused false" "$OUT"

summary
