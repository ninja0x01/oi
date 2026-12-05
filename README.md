# OI

OI is a TypeScript and Rust social platform project. `MASTER_PROMPT.md` is the primary product and engineering specification.

## Project layout

- `apps/web` — Next.js web client
- `apps/mobile` — Expo / React Native client
- `backend/crates/api` — Rust/Axum API and identity services
- `packages` — shared UI, tokens, API/client types, and configuration
- `infrastructure/docker` — local PostgreSQL, Redis, and NATS configuration
- `docs` — architecture, requirements, design system, security, phase plans, and verification evidence

## Current state

Phase 1 scaffolding and collection UI are documented in `docs/PROGRESS.md`. Phase 2 is in progress. The API has PostgreSQL-backed registration, verification, login, password reset, session rotation/revocation, device-session listing, rate-limited identity routes, and authenticated self-profile read/update with private-by-default visibility, with transactional encrypted email queueing and a retrying STARTTLS SMTP worker. The web signup/verification interface calls the API through a same-origin Next.js rewrite (`OI_API_ORIGIN`, default `http://127.0.0.1:8080`). Account recovery, MFA, public-profile read authorization, real SMTP validation, web sign-in/session handling, and mobile onboarding remain incomplete.

## Development commands

From the repository root:

```powershell
npm run typecheck
npm run lint
npm run build:web
npm --workspace @oi/mobile run typecheck
```

For the Rust API, run from `backend`:

```powershell
cargo fmt --all -- --check
cargo check --workspace --offline
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
```

The PostgreSQL integration test is ignored by default and must use a disposable test database:

```powershell
cargo test -p oi-api --test identity_schema --offline -- --ignored
```

Copy `.env.example` to an untracked `.env` and fill local values before starting Compose. Identity routes require `OI_SMTP_HOST`, `OI_SMTP_USERNAME`, `OI_SMTP_PASSWORD`, `OI_SMTP_FROM`, a randomly generated 32-byte-or-longer hex `OI_OTP_PEPPER`, and separate exactly 32-byte hex `OI_OUTBOX_KEY` and `OI_RATE_LIMIT_KEY` values; `OI_SMTP_PORT` is optional and defaults to 587. IP limits use socket peer addresses grouped to IPv4 /24 and IPv6 /56; forwarded headers are ignored. Never commit `.env` or use real credentials in tests.

## Branch map

- `main` — integrated project
- `phase-2/backend` — Rust identity persistence and API work
- `phase-2/security` — security controls, threat-model changes, and security verification
- `phase-1/ui` — design system and existing UI/reference alignment
- `phase-2/frontend` — web/mobile onboarding and client integration

Push verified work to its relevant branch. Merge into `main` after integration checks; do not force-push shared branches.
