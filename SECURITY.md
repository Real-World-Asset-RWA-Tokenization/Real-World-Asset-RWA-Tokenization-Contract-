# Security Policy

## Reporting a vulnerability

If you discover a security vulnerability in the contracts, the CLIs, or the deployment
tooling, **please do not open a public issue**. Email the maintainers at
`security@example.com` (replace with the maintainer address before release) with:

- A description of the vulnerability and its impact.
- Steps to reproduce (including the network/environment).
- Any proof-of-concept code.

You should receive an acknowledgment within 48 hours and a detailed response within 7
days. We follow responsible disclosure: please allow us time to fix and release a
mitigation before publishing details.

## Security posture

- **Smart contracts**: admin-only functions require caller authorization; all arithmetic
  is overflow-checked; compliance checks (pause, KYC, whitelist, limits) run before any
  state change.
- **Secrets**: secret keys are only read from `STELLAR_SECRET_KEY` (env) or the
  git-ignored `.env` file. Never commit a secret. The `.dockerignore` excludes `.env`.
- **Dependencies**: updated automatically via Dependabot; CI fails on any
  `cargo audit`/`npm audit` high-severity advisory introduced in a PR's lockfile changes.

## Supported versions

| Version | Supported |
|---|---|
| 1.x (current) | ✅ |
| < 1.0 | ❌ |
