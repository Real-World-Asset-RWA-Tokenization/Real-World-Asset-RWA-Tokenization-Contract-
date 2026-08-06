# Contributing

Thanks for contributing to the RWA Tokenization project! Please read this guide before
opening a PR so your change lands quickly.

## Development setup

```bash
# Rust toolchain (auto-installed via rust-toolchain.toml)
rustup target add wasm32v1-none

# CLI dependencies
cd cli && npm install && cd ..

# Verify the baseline is green
make check-all
```

## Branching & PR flow

1. Branch from `main`: `git checkout -b feat/your-change`.
2. Make focused changes; keep the diff as small as possible.
3. Add tests for any new behavior (contracts: `contracts/*/src/test.rs`; CLI:
   `cli/src/**/*.test.ts`).
4. Run `make check-all` locally — it mirrors CI exactly.
5. Open a PR against `main`. CI must be green before merge.

## Conventions

### Rust / Soroban contracts

- `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` must pass.
- No `unsafe`. Panics are acceptable *only* for invariant violations (they become
  `ContractError` host panics) — prefer `checked_*` arithmetic.
- Storage keys go in the crate's `DataKey` enum; all state-changing functions emit events.
- Tests use `soroban_sdk::testutils`; every new public function needs coverage.
  Keep deterministic test-snapshot files in `test_snapshots/` in sync
  (CI fails if they drift).

### TypeScript CLI

- ESM (`"type": "module"`, `NodeNext` resolution). Imports use `.js` extensions.
- `npm run typecheck && npm run lint && npm run format:check` must pass.
- Reuse the shared helpers in `src/lib/` (`networks`, `config`, `validation`, `errors`,
  `exec`, `stellar`, `address`). Do not copy-paste `stellar contract invoke` strings.
- Validate all user input before any RPC call.

### Bash scripts

- ShellCheck with `--severity=style` must pass (run via `make shellcheck`).
- Secrets only via environment or the git-ignored `.env` file.

## Commit messages

Use conventional commits: `feat:`, `fix:`, `chore:`, `docs:`, `refactor:`, `test:`,
`ci:` — e.g. `fix(cli): validate decimals before deploy`.

## PR checklist

Run the full local gate before opening a PR (mirrors CI exactly):

- [ ] `cargo fmt --all --check` — formatting clean
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` — zero warnings
- [ ] `cargo test --workspace` — 60 tests green; test snapshots must not drift
- [ ] `cargo build --workspace --release --target wasm32v1-none` — WASM builds
- [ ] `cargo llvm-cov --workspace --fail-under-lines 85` — coverage gate
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` — docs clean
- [ ] `cd cli && npm run typecheck && npm run lint && npm run format:check`
- [ ] `cd cli && npm test` (45 tests) and `npm run coverage` (thresholds in vitest.config.ts)
- [ ] `./scripts/test-rwa-cli.sh` — 17 bash CLI checks green
- [ ] `make shellcheck` — ShellCheck clean for all scripts
- [ ] `docker build -t rwa-cli:ci .` — image builds
- [ ] Or simply: `make check-all`
- [ ] New behavior has tests; docs updated if user-facing behavior changed
- [ ] No secrets or local paths committed

> CI runs all of the above on every push/PR. Branch protection on `main` blocks
> merges unless every job passes.
