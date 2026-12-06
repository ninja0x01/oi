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
`backend/crates/api/src/identity.rs` contains public Rust helpers for normalized email/username input, Argon2id PHC hashes, random OTP generation, and keyed OTP digests. Registration and password-reset requests create challenge and encrypted delivery outbox rows transactionally. Reset codes are one-time, expire after ten minutes, and have five attempts; successful confirmation changes the password and revokes all sessions in the same transaction. The worker uses STARTTLS SMTP, bounded retries, and ciphertext erasure. Identity routes use fixed-window PostgreSQL limits keyed by HMAC of IPv4 /24 or IPv6 /56 peer prefixes; forwarded headers are ignored. `/api/v1/auth/login` issues opaque random access and refresh tokens, storing only SHA-256 digests. Refresh rotates the session and revokes the session family if a rotated token is replayed. Authenticated session routes list and revoke devices; logout revokes the refresh session. Access tokens expire in 15 minutes and refresh sessions in 30 days. Responses are marked `Cache-Control: no-store`. `GET/PUT /api/v1/me/profile` requires a live access token and only exposes the signed-in user's own profile; updates enforce display-name/biography lengths and `private`/`public` visibility. SMTP, OTP pepper, outbox key, and rate-limit key must be configured to enable identity endpoints; SMTP port defaults to 587. No real provider is configured in this workspace, and native mobile credential storage remains open. `database.rs` runs embedded migrations at startup; new profiles default to private. `GET /readyz` checks database availability. Detailed gates are in `PHASE_2_PLAN.md`.

Next.js rewrites only registration, verification, and resend to `OI_API_ORIGIN`. The web session routes forward login, refresh, and logout to Rust and set host-only HttpOnly, Secure, SameSite Strict cookies without placing credentials in the response body. The access cookie has the API’s short lifetime. The refresh cookie is scoped to `/api/web/session`. Session mutations require an exact origin match. The account page uses the access cookie on the server to request the owner's profile and passes the display fields to the page. Web Locks serialize browser session renewal and sign-out in supported browsers. Rust remains responsible for identity, authorization, expiry, rotation, and revocation.

Web profile editing accepts an authenticated same-origin JSON request. The bridge forwards only display name, biography, and visibility to the Rust owner endpoint. The account page renders these fields and the username from the authorized response.

Signed-in users can look up active, email-verified public profiles at `GET /api/v1/profiles/{username}`. The response includes username, display name, biography, and the viewer's own relationship to the profile. Missing, inactive, private, and blocked profiles return 404. Authenticated `PUT` and `DELETE /api/v1/me/blocks/{username}` create and remove only the caller’s directional block. Either direction hides both profiles from each other during lookup. Requests for valid usernames return a generic 204 even if the target is absent. Blocks are stored by account IDs and follow the account deletion lifecycle.

`GET /api/v1/me/blocks` lists the caller’s outgoing blocks for active, verified public profiles without a reciprocal block. It returns up to 50 usernames and an optional `next_after` cursor for the next request. This prevents the list from revealing whether a private, missing, or reciprocal-blocked account exists. Hidden blocks remain in effect and can be removed by exact username through the existing delete endpoint.

Web account settings render this list on the server using the access cookie. The form allows block and unblock by username, and visible rows provide a direct unblock action. Web mutations require the configured origin and pass the authenticated request to Rust. The UI acknowledges the request without confirming whether an undiscoverable username exists.

Web profile lookup at `/profiles?username=…` uses the server-side access cookie and the typed Rust API client. It renders the identity and relationship state after Rust authorizes the read. Missing, private, and blocked profiles receive the same unobtainable result. The page is dynamic and excludes itself from search indexing.

### Phase 3 relationship boundary

`profile_follows` stores directional edges and their acceptance timestamp. The bearer-authenticated Rust API supports outgoing follows and cancellations, a recipient-only incoming request list, recipient approval and rejection, and follower removal. Follow, approval, and block creation lock both profile rows in user-ID order. A block removes pending and accepted follows between the two accounts in the same transaction. The web follows bridge validates the request origin and forwards the access token from its HttpOnly cookie. It keeps generic mutation responses and refreshes the profile to read the actual viewer-specific state.

Text posts are stored in PostgreSQL and exposed through `/api/v1/posts`. A unique author and client-request pair makes concurrent create retries safe. Direct reads check the author's current visibility, approved follows, and bidirectional blocks in a single query. Archive is reversible and visible to the author. Deletion clears the body and retains the ID and request key to stop retries from recreating it. The author timeline index orders active posts by creation time and ID.

`post_reactions` has one row per post and reactor, with a fixed set of reaction kinds and foreign keys that cascade on physical deletion. The summary checks caller and reactor access in the same database statement. Reaction writes take a shared post lock. Deletion takes the conflicting update lock and clears reactions in a subsequent statement in a read-committed transaction so cleanup sees reactions that committed while deletion waited.

`post_comments` uses a same-post composite parent reference and a per-author, per-post request key. A thread index supports chronological cursor pages. List reads use a repeatable-read snapshot across post authorization, ancestor checks, and the page query. Comment creates and edits share-lock the post against archive and deletion. Comment redaction preserves its descendants. The author foreign key anonymizes and redacts rows through a trigger when an account is physically deleted. Post deletion clears the full thread under the post lock.

The following feed reads PostgreSQL directly for each page. Eligible authors are the viewer and accounts the viewer currently follows with approval. Direct post reads and the feed share the active author and block predicates. Feed cursors use the original creation timestamp and post ID, so authorizing a later page never depends on fetching the boundary post or trusting a cached graph.

`profile_mutes` stores caller-scoped account pairs and cascades when either account is deleted. The Following query filters accepted edges through the mute table before fetching posts. A separate settings query rechecks discoverability for each page. Direct post reads retain the existing visibility rules.

The web password reset accepts same-origin JSON requests and forwards them to the Rust reset endpoints. It returns an empty, noncacheable response for accepted requests and confirmations. The page uses conditional wording because Rust returns the same response for valid and invalid codes. Rust owns challenge delivery, verification, expiry, and session revocation.

PostgreSQL records the first email-verified transition from pending to active in the same transaction that consumes the code. The activation event stores the account ID and timestamp. Existing accounts retain their current state. Historical activation events are unavailable for accounts verified before this migration.

New email registrations require an affirmative 16+ declaration. Rust checks it before password hashing or account creation. The registration transaction records the declaration timestamp with the account and does not collect date of birth. Existing accounts retain an unknown declaration status. The timestamp represents self-declaration and is separate from age verification and jurisdiction-specific safeguards.

The Axum router generates the OpenAPI contract from its registered handlers and Rust DTOs and serves it at `GET /openapi.json`. It identifies where opaque bearer access tokens are required. The same router exports the contract for the `@oi/api-client` TypeScript generator. Web login uses the typed client on the server, validates the response at runtime, and keeps credential handling in the cookie bridge.
