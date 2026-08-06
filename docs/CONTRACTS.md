# Contract Reference

## RWA Token (`rwa-token`)

| Function | Description |
|---|---|
| `initialize(admin, name, symbol, decimals)` | Initialize the token (once) |
| `name(), symbol(), decimals()` | SEP-41 metadata |
| `balance(id), total_supply()` | SEP-41 queries |
| `transfer(from, to, amount)` | SEP-41 transfer with compliance checks |
| `transfer_from(spender, from, to, amount)` | SEP-41 delegated transfer |
| `approve(from, to, amount, expiration_ledger)` | SEP-41 approval with expiration |
| `allowance(owner, spender)` | SEP-41 allowance query |
| `burn(from, amount)` | Burn tokens |
| `burn_from(spender, from, amount)` | Burn from allowance |
| `mint(to, amount)` | Mint tokens (admin only) |
| `set_admin(new_admin)` | Transfer admin role |
| `set_paused(bool), get_paused()` | Pause/unpause all transfers |
| `set_kyc_hook(hook), get_kyc_hook(), remove_kyc_hook()` | KYC integration |
| `set_investor_registry(registry), get_investor_registry(), remove_investor_registry()` | Registry integration |
| `set_transfer_limit(limit), get_transfer_limit(), remove_transfer_limit()` | Per-transfer limits |
| `set_holding_limit(limit), get_holding_limit(), remove_holding_limit()` | Per-address holding limits |
| `mint_to_investor(to, amount)` | Mint with full compliance checks |
| `distribute_dividend(token, amount)` | Start a dividend round |
| `claim_dividend(investor)` | Claim pro-rata dividend share |
| `get_active_dividend(), has_claimed_dividend(investor)` | Dividend queries |
| `upgrade(new_wasm_hash)` | Upgrade contract WASM (admin only) |

## KYC Hook (`kyc-hook`)

| Function | Description |
|---|---|
| `initialize(admin)` | Initialize contract |
| `set_admin(new_admin)` | Transfer admin role |
| `approve(investor, level, expiry_ledger)` | Approve KYC with level and expiry (`0` = never expires) |
| `revoke(investor)` | Revoke KYC approval |
| `check_kyc(investor)` → bool | Valid (approved & not expired) KYC status |
| `get_kyc_level(investor)` | KYC level (0 if not approved) |
| `get_kyc_record(investor)` | Full KYC record |
| `batch_approve(investors, level, expiry_ledger)` | Batch approve multiple investors |
| `upgrade(new_wasm_hash)` | Upgrade contract WASM (admin only) |

## Investor Registry (`investor-registry`)

| Function | Description |
|---|---|
| `initialize(admin)` | Initialize contract |
| `set_admin(new_admin)` | Transfer admin role |
| `add_investor(investor, accredited, purchase_limit)` | Add to whitelist |
| `remove_investor(investor)` | Remove from whitelist |
| `is_investor(investor)` → bool | Whitelist status |
| `is_accredited(investor)` → bool | Accredited status |
| `set_accredited(investor, bool)` | Update accredited status |
| `get_investor_info(investor)` | Full investor record |
| `set_purchase_limit(investor, limit)` | Per-investor purchase limit |
| `record_purchase(investor, amount)` | Record a purchase (enforces limit) |
| `get_investor_count()` | Total whitelisted count |
| `batch_add_investors(investors, accredited[], limits[])` | Batch whitelist (missing fields default to `false`/`0`) |
| `upgrade(new_wasm_hash)` | Upgrade contract WASM (admin only) |

## Dividend Distributor (`dividend-distributor`)

| Function | Description |
|---|---|
| `initialize(admin, rwa_token)` | Initialize with link to RWA token |
| `set_admin(new_admin)` | Transfer admin role |
| `create_distribution(dividend_token, total_amount)` → round_id | Create a distribution round (funds must already be in the contract) |
| `claim_dividend(round_id, claimant)` → amount | Claim pro-rata share |
| `get_round(round_id)` | Round details |
| `get_claim(round_id, claimant)` | Claim details |
| `has_claimed(round_id, claimant)` → bool | Claimed status |
| `close_round(round_id)` | Force-close a round (admin) |
| `withdraw_unclaimed(round_id, to)` → amount | Withdraw unclaimed funds (closed rounds, admin) |
| `upgrade(new_wasm_hash)` | Upgrade contract WASM (admin only) |

## Events

Every state-changing function emits events. Key topics: `initialize`, `transfer`,
`approve`, `mint`, `burn`, `set_admin`, `set_paused`, `set_kyc_hook`,
`set_investor_registry`, `kyc_approved`, `kyc_revoked`, `kyc_batch_approved`,
`investor_added`, `investor_removed`, `accredited_status_changed`,
`purchase_limit_changed`, `purchase_recorded`, `investors_batch_added`,
`distribution_created`, `dividend_claimed`, `dividend_distributed`, `round_closed`,
`unclaimed_withdrawn`.
