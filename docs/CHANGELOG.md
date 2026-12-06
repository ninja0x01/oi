# Changelog

## Phase 3 comments and replies

- Added authenticated comment and reply creation, cursor pages, author-only edits, and thread-preserving redaction.
- Added post and ancestor visibility checks, retry-safe request IDs, and cleanup for post or account deletion.

## Phase 3 post reactions

- Added Rust endpoints to read reaction totals, set or replace the caller’s reaction, and remove it. Summaries use current post access and block state. Post deletion clears stored reactions.

## Phase 3 account mutes

- Added authenticated mute, unmute, and cursor-paginated settings endpoints in Rust. The Following feed applies the caller’s current mute preferences on every page.

## Phase 3 profile and Following layout

- Added a centered profile header, a compact Following timeline, and mobile bottom navigation for the web routes.
- Connected Follow and Unfollow on public profiles to the Rust relationship API and refreshed the profile from the authorized response.

## Phase 3 Following feed on web

- Added the signed-in Following page, cursor navigation, and a text composer backed by the Rust API.
- Added Following links to Collections and Account.

## Phase 3 following feed API

- Added a signed-in chronological feed of the viewer’s posts and accepted follows. Each page applies current relationship and post visibility rules and uses a stable timestamp and post-ID cursor.

## Phase 3 text post API

- Added signed-in text post creation and reads, owner edits, archival, restoration, and deletion. Direct reads respect approved followers and blocks.
- Added author-scoped request IDs so retries reuse the existing post. Deletion clears the text and prevents the same request from recreating it.

## Phase 3 follow and request APIs

- Added Rust endpoints for public follows, private follow requests, recipient approval and rejection, cancellation, unfollow, and follower removal.
- Added a paginated incoming request list. Blocking removes pending and accepted relationships between the two accounts in the same transaction.

## Phase 2 web profile lookup

- Added **Find a profile** to web account settings. Signed-in users can look up a public profile by exact username. The web page follows Rust’s visibility and block rules.

## Phase 2 signup age confirmation

- New email registrations require an affirmative 16+ declaration. Rust rejects unconfirmed requests and records the declaration timestamp without collecting a birth date.

## Phase 2 TypeScript identity client

- Added repeatable TypeScript generation from the Rust API contract and connected the typed client to the web login bridge.
- Recorded 16 as the product minimum age for OI’s intended global launch and documented free or trial provider options.

## Phase 2 identity API contract

- Added a generated OpenAPI contract for 16 authentication, device, profile, and block operations at `GET /openapi.json`.

## Phase 2 web block settings

- Added a **Blocked accounts** page to web account settings, with a paginated list, block and unblock by username, and a direct unblock action for visible rows.

## Phase 2 blocked profile listing

- Added an authenticated list of the caller’s public blocked profiles with cursor pagination. Hidden blocks retain their effect.

## Phase 2 profile privacy

- Added signed-in lookup for active public profiles. The API limits the response to display fields.
- Added account-scoped block and unblock endpoints. Profile lookup respects blocks in both directions.

## Phase 2 web password reset

- Added **Forgot password?** to sign-in and connected the email request and code entry screens to the Rust password reset endpoints.
- Kept the response generic and verified password replacement and session revocation through the web API with disposable credentials.

## Phase 2 logo motion and devices

- Animate the auth particles assembling into the OI logo. Honor reduced-motion settings.
- Add web account controls to view current and other signed-in devices and revoke other sessions through the Rust API.
- Draft the Phase 3 relationship and feed sequence and acceptance checks.

## OI palette refinement

- Matched the welcome, sign-in, signup, and verification backgrounds to the logo’s warm paper. Applied its exact cobalt to the auth artwork, headings, and buttons.
- Matched collection controls, account settings, and the native welcome to the same palette.

## Phase 2 authentication design

- Redesigned the web welcome, sign-in, signup, and email verification screens around the supplied OI mark, navy surfaces, and pill actions. The UI continues to use the existing email authentication endpoints.
- Applied the logo’s cobalt and warm paper colors to collections, account settings, and the native welcome. Added the logo to web headers and the browser icon, and configured it as the Expo app icon.

## Phase 2 account activation evidence

- Added a transactional audit record for the first email-verified account activation. Records contain the account ID and timestamp. Cargo now rebuilds embedded migrations when the migration directory changes.

## Phase 2 web profile settings

- Connected display name, biography, and visibility editing to the authenticated Rust profile endpoint. The browser keeps unsaved edits visible when a request fails.

## Phase 2 web sessions

- Added web sign-in, a private account summary, session renewal, and sign-out against the existing Rust identity endpoints.
- Scoped the signup rewrite to registration, verification, and resend. Web session routes validate the request origin and set HttpOnly, Secure cookies.
- Added a configurable Rust listener address for isolated local tests. Reviewed signup at phone width and moved the decorative artwork clear of text.

## 2026-12-05 — Phase 2 web signup and verification UI
- Added a responsive web registration/email verification route connected to the Rust API through a configurable same-origin rewrite.
- Added loading, validation, network-error, generic outcome messaging, and a rate-limited code resend action without storing browser credentials. Sign-in/session storage and mobile onboarding remain incomplete.

## 2026-12-05 — Phase 2 self-profile API
- Added owner-authenticated profile read/update routes; profiles remain private by default and accept only explicit `private` or `public` visibility.
- Enforced display name and biography bounds and covered defaults, update, invalid visibility, and revoked-token rejection in PostgreSQL integration.
- Public profile reads, relationship ACLs, and onboarding clients remain incomplete.

## 2026-12-05 — Phase 2 password reset
- Added generic reset-request and confirmation routes. Reset codes share the expiring, five-attempt HMAC challenge store and encrypted email outbox, with per-account cooldown/hourly cap and a network rate limit.
- Successful confirmation updates the Argon2id password hash and revokes all account sessions atomically. Database integration covers known/unknown response parity, code delivery, one-time use, password replacement, and session revocation. Account recovery and MFA remain unimplemented.

## 2026-12-05 — Phase 2 login and session lifecycle
- Added verified-account login with generic invalid-credential responses and network-prefix abuse limits.
- Added 256-bit opaque access/refresh tokens with SHA-256 hashed storage, 15-minute access and 30-day refresh expiry, rotation, replay-triggered session-family revocation, logout, authenticated device-session listing, and owner-scoped device revocation. Token-bearing API responses set `Cache-Control: no-store`; a valid dummy Argon2 hash is warmed at startup for unknown-user login checks.
- PostgreSQL integration covers login, rotation/replay, list/revoke, and logout. Twelve unit tests, workspace check, strict Clippy, and disposable PostgreSQL integration pass. Client credential storage and recovery remain open.

## 2026-12-05 — Phase 2 identity IP rate limits
- Added PostgreSQL fixed-window counters for registration (5/10 min), verification (20/min), and resend (5/min), with HMAC-keyed IPv4 /24 and IPv6 /56 source prefixes and periodic stale-row cleanup.
- Wired Axum socket peer information into identity routes; forwarded headers are ignored. Over-budget requests receive HTTP 429. Ten unit tests, strict Clippy, and disposable PostgreSQL integration including 429 behavior pass. Proxy-aware source resolution remains a deployment decision.

## 2026-12-05 — Phase 2 transactional verification outbox
- Added a separate 32-byte XChaCha20-Poly1305 key and encrypted verification-code outbox written atomically with account/challenge creation and resend.
- Added a worker with row claiming, lease recovery, bounded exponential retries, generic failure codes, and ciphertext erasure on delivery, terminal failure, or challenge replacement.
- Updated route integration coverage to exercise fake-mailer delivery from the database queue. Workspace check, nine unit tests, strict Clippy, and disposable PostgreSQL integration pass. Real SMTP was not configured or exercised; IP-level rate limits remain open.

## 2026-12-05 — Phase 2 persistence foundation
- Added SQLx PostgreSQL pooling and embedded startup migrations for initial users, verification challenges, profiles, and auth sessions; profiles default to private.
- Exposed a testable Axum application with `/healthz` and database-backed `/readyz`.
- Added email verification persistence for ten-minute, five-attempt, single-use challenges with HMAC digests and transactional activation of pending accounts; old active challenges are invalidated when replaced.
- Added an explicitly run PostgreSQL integration test for startup migrations, unique email/username, private defaults, wrong/expired/exhausted/replayed challenge rejection, valid verification, and readiness. Verified against a disposable PostgreSQL 18 cluster, then stopped and removed it.
- Formatting, offline workspace check, six unit tests at that checkpoint, Clippy, and the database integration test pass. Registration/login routes, email delivery, request/resend throttles, sessions, recovery, and profile authorization were not complete at that checkpoint.

## 2026-12-05 — Phase 2 registration API
- Added transactional pending-account creation with Argon2 password hashing off the async executor, normalized email/username, private profile, and initial verification challenge.
- Added `/api/v1/auth/register`, `/api/v1/auth/verify-email`, and `/api/v1/auth/verification/resend`. Responses avoid account enumeration and never include OTPs; resend is limited per account.
- Added a TLS-required STARTTLS SMTP delivery adapter configured through environment variables and a 16 KiB JSON request-body limit. Secrets remain untracked and `.env.example` lists names only.
- Database integration tests exercise registration/verification/resend routes using a fake mailer. They do not validate real SMTP delivery; no SMTP credentials are configured. Seven unit tests, workspace check, formatting, and Clippy pass. IP-level throttling and transactional mail outbox remain open.

## 2026-12-05 — GitHub branch workflow
- Preserved the existing README-only remote `main` history, then pushed the full project import commit `eb5d438` to `main` and four workstream branches: `phase-2/backend`, `phase-2/security`, `phase-1/ui`, and `phase-2/frontend`.
- Added a branch map and push checklist. Continued backend work is on `phase-2/backend`; merge to `main` after integration checks.

## 2026-12-05 — Phase 2 credential foundations
- Started Phase 2 and added a dedicated phase plan with measurable acceptance gates and an ordered implementation sequence.
- Added Rust identity helpers for basic email/username normalization, a 12–128 character password bound, Argon2id PHC hashing/verification, six-digit CSPRNG OTPs, keyed HMAC-SHA-256 challenge digests, and constant-time digest comparison.
- Added five identity unit tests; `cargo fmt`, offline workspace check, six total Rust tests, and Clippy pass. New crates were fetched after a sandboxed registry lookup failed.
- At this helper-only checkpoint, there were no authentication routes, OTP delivery, sessions, account recovery, profile authorization, or client onboarding; the verification persistence service was added in the later entry above.

## 2026-12-04 — Initial Phase 1 baseline
- Read `MASTER_PROMPT.md` and inspected the composite reference image.
- Recorded requirements, architecture, design-system observations, security threat model, implementation plan, progress, test, performance, visual QA, and blockers.
- Added strict TypeScript Next.js and Expo workspace manifests, responsive web visual foundation, Rust/Axum health endpoint skeleton, semantic token module, and local Postgres/Redis/NATS Compose config.
- `docker compose config --quiet` passed. At baseline, npm, Docker daemon, Rust/Cargo, and Git repository availability remained unverified.
- No production functionality, security review, capacity test, deployment, or screenshot comparison is marked complete.

## 2026-12-04 — Browser review and correction
- Inspected desktop (1536×817) and mobile (390×844) web renders. A missing favicon returned 404; added `apps/web/src/app/icon.svg`, rebuilt, and confirmed the browser console was clear.
- Web and mobile TypeScript checks, web lint and build pass. Compose syntax validates; Rust and Docker runtime checks remain blocked.
- The editorial root route is not one of the reference app screens; direct screen-to-reference comparison remains open.

## 2026-12-05 — Rust toolchain and collection screen
- Installed Visual Studio C++ Build Tools after the first incomplete installer run; verified `link.exe` through the Visual Studio developer shell.
- Rust workspace check, formatting, one health-handler unit test, and Clippy pass.
- Replaced the editorial placeholder with responsive collection welcome/list screens and an in-memory create-collection flow. Aligned core CSS colors with the required OI palette.
- Fixed the Windows Turbopack PostCSS worker connection failure by using Next's worker-thread plugin runtime strategy; production build now passes.
- Browser screenshot and interaction review for this revision was initially interrupted and then resumed. See the visual review entry below.

## 2026-12-05 — Collection visual review
- Captured and compared welcome and created-collection list screens at 1536×817 desktop and 390×844 mobile viewport sizes.
- Corrected the mobile bottom bar to group navigation on the left and place the dark create control at the lower right; reduced welcome height after the first capture exposed vertical overflow.
- Browser-tested dialog open, close, and create; the created collection appears in the list as in-memory state.
- Recorded remaining visual differences: CSS artwork instead of travel photography, no saved screenshot artifacts, and no direct browser console capture.

## 2026-12-04 — Phase 1 verification continuation
- Registry install generated `package-lock.json`; fixed the Reanimated/Worklets peer mismatch and aligned Expo versions with its bundled SDK map.
- Web typecheck, lint, production build, Expo offline dependency check, manifest parsing, TOML parsing, and Compose syntax validation passed; detailed command evidence is in `TEST_REPORT.md`.
- Earlier screenshot review was stopped by the user's physical Escape input. Rust toolchain is now installed and verified; Docker daemon remains unavailable.
