# Phase 2 — authentication, onboarding, profiles, and privacy

## Goal
Establish durable account identity and privacy controls before building social features. This plan follows the authentication, profile, settings/privacy, and security requirements in `MASTER_PROMPT.md` sections 5.1, 5.10, 5.15, and 8.

## Phase 2 acceptance gates

Finish Phase 2 implementation, run the full acceptance checks, and record the results before beginning Phase 3. Checks on individual slices support development while the phase remains open.

- Registration has normalized unique identifiers, password verification, verified contact ownership, generic externally visible failures, rate limits, and an auditable state transition.
- OTP challenges use a cryptographically secure generator, a secret keyed digest at rest, expiry, attempt limits, one-time consumption, and abuse controls. Delivery is wired to an explicit provider; codes are never returned or logged in production.
- Sessions use high-entropy opaque refresh credentials, hashed storage, rotation/reuse detection, expiry, revocation, and appropriate web/mobile storage.
- Password recovery and account recovery use one-time, expiring, hashed tokens and avoid account enumeration.
- Profiles support owner-only updates and explicit public/private visibility; all reads and writes enforce resource-level authorization.
- Onboarding includes age-appropriate defaults, username/profile setup, interests, and just-in-time permissions. Location permission/sharing stays off until the user grants it.
- Web and mobile clients use real backend contracts and show loading, error, success, and recovery states. No mock response is presented as production behavior.
- Unit, database integration, authorization, abuse, session-reuse, frontend interaction, accessibility, and responsive tests pass. Known legal/provider dependencies and unverified deployment parameters are recorded.

## Ordered implementation slices
1. **Credential primitives (implemented foundation):** email/username normalization, password bounds and Argon2id PHC hashes, CSPRNG OTP generation, HMAC OTP digest, and constant-time digest comparison. The identity services use these helpers.
2. **Persistence foundation (partial):** SQLx pool, migrations for users, verification challenges, profiles, and sessions, with tested uniqueness and private-default constraints. The Rust API publishes a generated contract at `/openapi.json` and exports that same contract for TypeScript generation. The web login bridge uses the generated client. Broader recovery, contact identity lifecycle, and native client integration remain.
3. **Contact verification and registration (partial):** creates the pending user, profile, challenge, and encrypted outbox entry in a transaction. Provides registration, verification, and resend with rate limits and generic responses. Activation records the account ID and timestamp when verification succeeds. Local mail sink and real provider delivery validation remain.
4. **Login and sessions (partial):** generic credential errors, credential-stuffing limits, opaque access/refresh issuance, hashed token storage, rotation/reuse revocation, logout, and authenticated session/device list/revoke. The web app uses HttpOnly cookies and lets people sign out other sessions from their account settings. Mobile credential storage and end-to-end onboarding integration remain.
5. **Recovery and MFA groundwork (partial):** password reset uses a one-time, expiring, attempt-limited HMAC-digested email code, a generic response path, and session revocation. Account recovery tokens, broader audit events, MFA, and passkeys through maintained protocol libraries remain.
6. **Profile/privacy APIs (partial):** owner-only profile edits, private defaults, signed-in lookup for public profiles, and authenticated block and unblock routes. The web provides exact-username profile lookup, visible block listings, and block and unblock controls. Public lookup respects blocks in either direction. Profile media, mobile block controls, follow requests, mute and restrict settings, and login history remain.
7. **Onboarding clients (partial):** web registration, email verification, resend, sign-in, session renewal, sign-out, profile settings, active devices, and email password reset use the Rust API. Recovery beyond password reset, mobile identity flows, age-appropriate defaults, interests, and permission onboarding remain open.

## Acceptance status

Reviewed 2026-12-06. One of the eight gates is verified at its stated scope. The other seven remain open. The gates differ in size and this count does not measure engineering effort.

| Acceptance gate | Status | Remaining work |
|---|---|---|
| Registration | Open | Validate real contact ownership end to end. Finish phone registration and validate identifier and password policy. |
| OTP | Open | Verify live email and SMS delivery. The expiry, attempt limit, one-time use, and outbox have disposable-stack coverage. |
| Sessions | Open | The draft Expo flow uses Rust login, refresh, and revoke. Device verification of SecureStore and session restoration is deferred at the project owner’s request. Verify rate limits with the intended proxy topology. |
| Recovery | Open | Implement and test account recovery beyond password reset. Complete MFA, passkeys and their recovery behavior in the identity workstream. |
| Profile authorization | Verified for current routes | PostgreSQL checks cover private defaults, owner-only updates, visibility, bidirectional blocks, and restricted block listings. Public-profile screens and remaining privacy settings are tracked under client integration. |
| Onboarding | Open | Global launch and a product minimum of 16 are confirmed. Email signup asks for a 16+ self-declaration. Complete native onboarding, confirm launch policy by jurisdiction, and finish safeguards for 16- and 17-year-olds, interests, suggested accounts, profile setup and just-in-time permissions. |
| Real client integration | Open | The web supports exact-username public profile lookup and blocking. Finish mobile identity and privacy, profile media, and mute/restrict and login history controls. Google and Apple sign-in need provider setup and end-to-end verification. |
| Phase-wide verification | Open | Run complete browser and native-device journeys, accessibility and responsive checks, and final authorization and abuse regression checks. |

## Phase exit evidence still required

- Verify real contact delivery, account recovery, MFA, and mobile credential storage. Provider-specific sign-in and phone verification need provider setup.
- Complete profile access rules, privacy controls, and onboarding. Validate the global launch policy and age-appropriate defaults against the project’s legal review gate.
- Run the full automated and browser/device acceptance checks, including responsive and accessibility checks. The owner asked to advance to Phase 3, and Phase 2 acceptance remains open.

## Current status and limitations
Credential primitives and a SQLx identity persistence layer are in place. Registration and password-reset requests atomically persist encrypted outbox entries; a STARTTLS worker retries and erases ciphertext at terminal states. Identity endpoints use PostgreSQL fixed-window limits keyed by HMAC of socket peer prefixes. Forwarded headers are ignored; deployments behind a proxy need trusted-proxy configuration or clients share its budget. OTP pepper, outbox key, and rate-limit key are separate secrets. Opaque 256-bit access/refresh tokens are returned only on login/refresh and stored as SHA-256 digests; token responses include `Cache-Control: no-store`. Refresh rotation revokes the prior session; reuse triggers session-family revocation. Authenticated routes list/revoke devices, and logout revokes refresh sessions. Password reset uses a one-time, ten-minute, five-attempt email code; valid confirmation changes the password and revokes all sessions transactionally. Self-profile read/update requires a live authenticated session; profiles default private and updates enforce display-name/biography bounds and visibility enum. PostgreSQL integration covers these flows, reset response parity, profile defaults/update/rejection, outbox delivery, and rate limits; thirteen unit tests, workspace check, strict Clippy, and DB integration pass. Email validation is a basic ASCII shape, usernames are ASCII letters/digits/dot/underscore, and the 12–128 character password bound is an initial product decision. Live SMTP delivery, client privacy controls, recovery beyond password reset, MFA, and mobile credential storage and onboarding remain open. Argon2 parameters require deployment hardware tuning. The authentication and profile feature groups are incomplete.

## Dependencies and blockers
- Docker Desktop remains unavailable. The PostgreSQL schema has been validated with an isolated temporary local PostgreSQL 18 cluster; the default local server and Compose services are not running persistently.
- Free or trial provider options are documented in `BLOCKERS.md`. Test credentials and jurisdictional launch approval are pending. The global product minimum is 16. Continue using a disposable mail capture in tests.
- OAuth providers, passkeys, MFA, and legal review are later Phase 2 slices; do not substitute insecure placeholder flows.
