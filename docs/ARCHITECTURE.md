# OI architecture

## Status
Initial Phase 1 target architecture from `MASTER_PROMPT.md`; not yet deployed or load-validated. Begin with a modular monolith. Split services only after measured isolation or scaling needs justify it.

## Repository map
`apps/mobile` Expo Router client; `apps/web` Next.js responsive client; `apps/admin` separately protected operations UI; `packages/ui`, `design-tokens`, `api-client`, `types`, and `config` shared packages. `backend/crates/` contains API, auth, users, feed, social, messaging, media, security, notifications, moderation, database, and workers. `infrastructure/` holds local Docker and later Kubernetes/Terraform. `tests/` separates E2E, load, security, and visual checks.

## Runtime boundaries
- Web/mobile/admin clients call versioned Rust API `/api/v1`; clients do not own authorization decisions.
- Axum/Tokio API handles bounded HTTP requests and authenticated WebSocket signaling/events. Tower layers provide request IDs, timeouts, body limits, security headers, origin checks, and rate limiting.
- Domain crates own business rules; SQLx persistence adapters use PostgreSQL transactions and migrations. Redis is disposable cache/presence/rate-limit state, never the sole durable record.
- Transactional outbox publishes committed events to NATS JetStream. Workers perform bounded retries and idempotent jobs.
- Media bytes use short-lived signed object-storage URLs; scanning/transforms run asynchronously; CDN serves approved variants.
- OpenSearch is derived and rebuildable. WebRTC media uses dedicated SFU/STUN/TURN and never traverses the primary API.
- OpenTelemetry instrumentation feeds metrics/logs/traces; deployable observability is future work.

## Domain boundaries
Identity/session; profiles/relationships/privacy; publishing/feed; discovery; collections/media; messaging/keys; calls/location grants; notifications; communities/events; moderation/admin/audit; creator analytics. Shared contracts are versioned and generated; avoid duplicate business rules in TypeScript.

## Data and API
PostgreSQL is authoritative with migration versioning, foreign keys, ownership and lifecycle constraints, cursor pagination, indexes, encrypted backups and restore drills. `/api/v1` exposes consistent error envelopes, validation, request IDs, authorization checks and idempotency for retried writes. OpenAPI is the contract source and generates the TypeScript client.

## Security boundaries
Untrusted clients and uploads terminate at constrained API/signing boundaries. Private message plaintext and encryption keys must remain client-side under an audited protocol. Public content is accessible only under policy and encrypted at rest/in transit. Admin is isolated, least-privilege, MFA-protected and audited. Location grants are explicit, recipient-bound, revocable, temporary, and off by default.

## Capacity assumptions and validation
10,000 active users / WebSockets, 2,000 sustained API RPS, latency and 99.9% availability are targets, not claims. Validate with a representative deployment, data shape, region, and progressive load scenarios before asserting capacity. No measurements exist at Phase 1 start.

## Phase 1 decisions
Use npm workspaces as the initial TypeScript monorepo manager and a Cargo workspace for Rust. `package-lock.json` and `Cargo.lock` are generated. Web uses Next.js 16, Tailwind CSS, Motion, TanStack Query, and Zustand. Mobile uses Expo SDK 58 with React Native 0.88, Expo Router, TanStack Query, Zustand, Reanimated/Worklets, Gesture Handler, and SecureStore. Web typecheck/lint/build and mobile TypeScript typecheck pass. Expo dependency validation passed against its local SDK map while offline and must be repeated online. Rust formatting, workspace check, one health-handler unit test, and Clippy pass after installing MSVC Build Tools.

### Phase 2 identity boundary
`backend/crates/api/src/identity.rs` contains public Rust helpers for normalized email/username input, password policy and Argon2id PHC hashes, random OTP generation, and keyed HMAC OTP digests with constant-time verification. `registration.rs` creates the user, private profile, and challenge in one transaction, hashing off the async executor and mapping unique conflicts. `verification.rs` persists challenge digests, enforces ten-minute expiry, five attempts, one-time consumption, and per-account resend throttles. The Axum API exposes `/api/v1/auth/register`, `/api/v1/auth/verify-email`, and `/api/v1/auth/verification/resend` with generic responses. `email_delivery.rs` provides an SMTP adapter that requires STARTTLS. SMTP host, credentials, sender, and OTP pepper must be configured to enable these routes; port defaults to 587. No real provider is configured in this workspace. A transactional email outbox, IP-level rate limits, login/session/recovery logic, and profile authorization remain unimplemented. `database.rs` runs embedded migrations at startup; new profiles default to private. `GET /readyz` checks database availability. Detailed gates are in `PHASE_2_PLAN.md`.
