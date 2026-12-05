# Phase 2 — authentication, onboarding, profiles, and privacy

## Goal
Establish durable account identity and privacy controls before building social features. This plan follows the authentication, profile, settings/privacy, and security requirements in `MASTER_PROMPT.md` sections 5.1, 5.10, 5.15, and 8.

## Phase 2 acceptance gates
- Registration has normalized unique identifiers, password verification, verified contact ownership, generic externally visible failures, rate limits, and an auditable state transition.
- OTP challenges use a cryptographically secure generator, a secret keyed digest at rest, expiry, attempt limits, one-time consumption, and abuse controls. Delivery is wired to an explicit provider; codes are never returned or logged in production.
- Sessions use high-entropy opaque refresh credentials, hashed storage, rotation/reuse detection, expiry, revocation, and appropriate web/mobile storage.
- Password recovery and account recovery use one-time, expiring, hashed tokens and avoid account enumeration.
- Profiles support owner-only updates and explicit public/private visibility; all reads and writes enforce resource-level authorization.
- Onboarding includes age-appropriate defaults, username/profile setup, interests, and just-in-time permissions. Location permission/sharing stays off until the user grants it.
- Web and mobile clients use real backend contracts and show loading, error, success, and recovery states. No mock response is presented as production behavior.
- Unit, database integration, authorization, abuse, session-reuse, frontend interaction, accessibility, and responsive tests pass. Known legal/provider dependencies and unverified deployment parameters are recorded.

## Ordered implementation slices
1. **Credential primitives (implemented foundation):** email/username normalization, password bounds and Argon2id PHC hashes, CSPRNG OTP generation, HMAC OTP digest, constant-time digest comparison. These helpers are not used by routes.
2. **Persistence foundation (started):** SQLx pool, migrations for users, verification challenges, profiles, and sessions, with tested uniqueness and private-default constraints. Recovery tokens, contact identity lifecycle, service transactions, and OpenAPI DTOs remain to be added.
3. **Contact verification and registration (partial):** transactionally create pending identity/profile/challenge and encrypted outbox entry; expose registration, verification, and resend routes; deliver through TLS-required configured SMTP worker with bounded retries and code erasure; enforce challenge expiry/attempt limits, per-account resend throttles, keyed network-prefix rate limits, and generic responses. Local mail sink and real provider delivery validation remain.
4. **Login and sessions:** generic credential errors, credential-stuffing limits, opaque token issuance, hashed refresh storage, rotation, reuse revocation, logout and session/device list/revoke.
5. **Recovery and MFA groundwork:** one-time reset/recovery tokens, generic response paths, audit events, then add MFA/passkeys through maintained protocol libraries.
6. **Profile/privacy APIs:** profile setup/edit, visibility, follow-request policy groundwork, block/mute/restrict controls, login history and authorization tests.
7. **Onboarding clients:** web and mobile flows backed by the API, age-appropriate defaults, interest selection, suggested accounts, and just-in-time optional permission prompts.

## Current status and limitations
Credential primitives and a SQLx identity persistence layer are in place. Registration and resend atomically persist XChaCha20-Poly1305-encrypted outbox entries; a worker uses STARTTLS SMTP, a five-minute claim lease, bounded exponential retries, and erases ciphertext after delivery, terminal failure, or challenge replacement. Registration, verification, and resend use PostgreSQL fixed-window limits (5/10 minutes, 20/minute, and 5/minute) keyed by HMAC of the socket peer's IPv4 /24 or IPv6 /56 prefix. Forwarded headers are ignored; deployments behind a proxy need a documented trusted-proxy integration or clients share the proxy's budget. OTP pepper, outbox key, and rate-limit key are separate environment secrets. Fake-mailer PostgreSQL integration covers queueing/delivery and verification 429 behavior; workspace check, ten unit tests, strict Clippy, and PostgreSQL integration pass. Email validation is a basic ASCII shape, usernames are ASCII letters/digits/dot/underscore, and the 12–128 character password bound is an initial product decision. Actual SMTP delivery, login/recovery/session flows, and clients remain incomplete. Argon2 parameters require deployment hardware tuning. No authentication feature is complete.

## Dependencies and blockers
- Docker Desktop remains unavailable. The PostgreSQL schema has been validated with an isolated temporary local PostgreSQL 18 cluster; the default local server and Compose services are not running persistently.
- Email/SMS provider credentials and jurisdictional age policy are not configured. Continue with a local mail sink for development; do not log or expose OTPs.
- OAuth providers, passkeys, MFA, and legal review are later Phase 2 slices; do not substitute insecure placeholder flows.
