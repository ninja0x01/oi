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

Phase 1 scaffolding and collection UI are documented in `docs/PROGRESS.md`. Phase 2 is in progress. The Rust API handles registration, verification, sign-in, password reset, session lifecycle, and owner profile reads and updates. New profiles default to private. The web app connects signup, verification, sign-in, session renewal, sign-out, and an account summary to the API. Signed-in users can look up public profiles, and the Rust API enforces blocks in both directions on lookup. Recovery beyond password reset, MFA, client privacy controls, live SMTP validation, and mobile onboarding remain open.

## Development commands

Run the web app and Rust API separately. Set `OI_WEB_ORIGIN` to the exact public web origin in production. Local development accepts its loopback origin. `OI_API_ORIGIN` defaults to `http://127.0.0.1:8080` and must agree at web build time and runtime for registration and sessions to use the same API. Set `OI_API_BIND` on the Rust process to use another listener, such as `127.0.0.1:18084` for local testing. The browser session routes use Secure cookies. Use HTTPS for non-loopback web origins.

The Rust API serves its generated identity and profile contract at `GET /openapi.json` on the API origin.

Phase 3 starts with bearer-authenticated follow and follow-request APIs. Public follows are accepted immediately. Private requests appear in the recipient’s pending list and require approval. The relationship routes are included in `/openapi.json`.

`GET /api/v1/feed/following` serves the chronological following feed. Clients pass the previous page’s `next_cursor` as `cursor` to continue.

Text posts use `POST /api/v1/posts` with an author-scoped client request UUID. Use a UTF-8 PostgreSQL database so post bodies can contain the full supported Unicode range. For a disposable cluster on Windows, pass `--locale=C --encoding=UTF8` to `initdb`.

Run `node apps/web/tests/session-http.mjs` against an isolated local stack. Supply `OI_TEST_WEB_ORIGIN` and `OI_TEST_EMAIL`, `OI_TEST_PASSWORD`, and `OI_TEST_USERNAME` for a disposable verified test profile. Supply `OI_TEST_OTHER_EMAIL` and `OI_TEST_OTHER_PASSWORD` for a second verified account to exercise cross-account device authorization. The check creates, rotates, and revokes real test sessions.

Add `OI_TEST_OTHER_USERNAME` to exercise signed-in **Find a profile** and the blocked accounts settings. That test changes visibility on disposable profiles and verifies lookup rules in both block directions.

Run `node apps/web/tests/password-reset-http.mjs` against a disposable local stack to verify web recovery. Supply the same web origin, a disposable verified account and its password, a fresh code for that account in `OI_TEST_RESET_CODE`, a replacement in `OI_TEST_NEW_PASSWORD`, and a second verified account in `OI_TEST_OTHER_EMAIL` for the reset request checks. Use only test accounts. The check replaces the first account’s password and revokes its sessions.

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
cargo test -p oi-api --test relationships --offline -- --ignored
```

Copy `.env.example` to an untracked `.env` and fill local values before starting Compose. Identity routes require `OI_SMTP_HOST`, `OI_SMTP_USERNAME`, `OI_SMTP_PASSWORD`, `OI_SMTP_FROM`, a randomly generated 32-byte-or-longer hex `OI_OTP_PEPPER`, and separate exactly 32-byte hex `OI_OUTBOX_KEY` and `OI_RATE_LIMIT_KEY` values; `OI_SMTP_PORT` is optional and defaults to 587. IP limits use socket peer addresses grouped to IPv4 /24 and IPv6 /56; forwarded headers are ignored. Never commit `.env` or use real credentials in tests.

## Branch map

- `main` — integrated project
- `phase-2/backend` — Rust identity persistence and API work
- `phase-2/security` — security controls, threat-model changes, and security verification
- `phase-1/ui` — design system and existing UI/reference alignment
- `phase-2/ui` — authentication design and shared OI branding
- `phase-2/frontend` — web/mobile onboarding and client integration
- `phase-3/planning` — feed and relationship design ahead of the Phase 2 acceptance gate

Push verified work to its relevant branch. Merge into `main` after integration checks; do not force-push shared branches.
