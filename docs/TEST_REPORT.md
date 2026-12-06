# Test and command evidence

## Phase 3 comments and replies

| Check | Result |
|---|---|
| `cargo test --workspace --locked --offline` | Exit 0, 14 tests passed. The served OpenAPI contract advertises bearer authentication on all four comment operations. |
| `cargo test -p oi-api --locked --offline --test relationships --test identity_schema -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0, seven tests passed. Covered retry deduplication, author-scoped keys, cursor ties, cross-post parent rejection, owner-only changes, nested visibility, the depth cap, comment and account redaction, archive, and post cleanup. |
| `cargo fmt --all -- --check` and `cargo clippy -p oi-api --all-targets --locked --offline -- -D warnings` | Exit 0. |
| `npm run generate --workspace @oi/api-client` and `npm run check:generated --workspace @oi/api-client` | Exit 0. The generated API contract covers comment creation, listing, editing, and removal. |

## Phase 3 backend reactions

| Check | Result |
|---|---|
| `cargo test --workspace --locked --offline` | Exit 0, 14 tests passed. The served OpenAPI contract includes bearer authentication on all three reaction operations. |
| `cargo test -p oi-api --locked --offline --test relationships --test identity_schema -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0, six tests passed. Covered concurrent duplicate reactions, replacement, private-post authorization and revoked follows, actor-specific block filtering, archive and restore, and cleanup when a reaction commits while post deletion is waiting. The deletion test used a connection whose default isolation was repeatable read. |
| `cargo fmt --all -- --check` and `cargo clippy -p oi-api --all-targets --locked --offline -- -D warnings` | Exit 0. |
| `npm run generate --workspace @oi/api-client` and `npm run check:generated --workspace @oi/api-client` | Exit 0. The shared API contract includes the reaction enum, summary schema, and all three operations. |

## Phase 3 backend mute checks

| Check | Result |
|---|---|
| `cargo test --workspace --locked --offline` | Exit 0, 14 tests passed. Updated the OpenAPI regression for the mute endpoints and the viewer-specific public profile fields. |
| `cargo test -p oi-api --locked --offline --test relationships --test identity_schema -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0, five tests passed. Checked authenticated owner-only mute settings, retry deduplication, discoverability changes, a 51-account list across two pages, and feed reads using cursors issued before muting. The final cursor assertion verifies that the next cursor disappears when no visible row remains. |
| `cargo fmt --all -- --check` and `cargo clippy -p oi-api --all-targets --locked --offline -- -D warnings` | Exit 0. |
| `npm run generate --workspace @oi/api-client` and `npm run check:generated --workspace @oi/api-client` | Exit 0. The shared API contract includes the three mute operations. |
| `docker compose -f infrastructure/docker/compose.yaml config --quiet` | Exit 0 with disposable environment values. The initial invocation correctly required the unset PostgreSQL and Redis settings. |
| `docker info --format '{{.ServerVersion}}'` | Exit 1. The Docker Desktop Linux engine pipe was unavailable. Compose service health remains unverified. |

## Phase 3 profile layout and public follow controls

| Check | Result |
|---|---|
| `cargo fmt --all -- --check`, `cargo build -p oi-api --locked --offline`, and `cargo clippy -p oi-api --all-targets --locked --offline -- -D warnings` | Exit 0. |
| `cargo test -p oi-api --locked --offline --test relationships --test identity_schema -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0, four tests passed. Profile reads covered self, accepted, pending, unrelated, private, and blocked states. |
| `npm run generate --workspace @oi/api-client` and `npm run check:generated --workspace @oi/api-client` | Exit 0. Generated fields match the Rust OpenAPI output. |
| `npm run build --workspace @oi/web`, `npm run typecheck --workspace @oi/web`, `npm run lint --workspace @oi/web`, and `git diff --check` | Exit 0. |
| `node apps/web/tests/feed-http.mjs` with a disposable public follow target and seeded post | Exit 0 against the production Next build, Rust API, and PostgreSQL. Covered session and origin enforcement, repeat follow, relationship display, feed inclusion and removal, idempotent publishing, and sign-out. |
| Chromium browser on the local stack | Keyboard profile search, Follow and Unfollow, feed updates, and publishing were verified. A new post remained after reload. Reviewed final dark captures at 390×844 and 1280×720. Light-mode visual verification and native verification remain open. |

## Phase 3 web Following feed

| Check | Result |
|---|---|
| `npm run build --workspace @oi/web`, `npm run typecheck --workspace @oi/web`, and `npm run lint --workspace @oi/web` | Exit 0 each. |
| `node apps/web/tests/feed-http.mjs` against the production Next.js build, Rust API, and a disposable PostgreSQL 18 database | Exit 0. Verified signed-out reads and writes, cross-origin rejection, empty-post validation, publishing, retry deduplication, signed-out privacy, and logout. |
| Chromium browser with a disposable private profile and an accepted follow | Sign-in and Account navigation opened the seeded feed. A real post appeared at the top and persisted after reload. Checked the corrected author labels and captured 1280×720 and 390×844 layouts. Native device verification remains deferred. |

## Phase 3 chronological following feed

| Check | Result |
|---|---|
| `cargo test --workspace --offline`, Rust formatting, and strict Clippy | Exit 0. All 14 Rust unit tests passed. The final run avoided a Windows executable lock by finishing OpenAPI generation before starting the Rust suite. |
| PostgreSQL 18 integration with `cargo test -p oi-api --test relationships --offline -- --ignored --nocapture` and the identity schema suite | Exit 0. Three social tests and one identity test passed. The feed fixture verified equal timestamps, microsecond order, repeatable cursors, pagination after archiving the boundary post, and access changes after approval, follower removal, a block, and unfollow. |
| Live loopback smoke test | Exit 0. Confirmed the route appears in OpenAPI and rejects anonymous requests with 401 and `Cache-Control: no-store`. The disposable API and database were shut down. |
| TypeScript contract generation and drift check, API-client/web/mobile typechecks, and `git diff --check` | Exit 0. This release adds the API and generated types. Feed screens remain open. |


## Phase 3 text post API

| Check | Result |
|---|---|
| Rust workspace tests, formatting, strict Clippy, and `git diff --check` | Exit 0. Fourteen unit tests passed, including the expanded 28-operation OpenAPI contract. |
| `cargo test -p oi-api --test relationships --offline -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0 on UTF-8. Both relationship and text-post tests passed. Covered concurrent deduplication, author-scoped keys, the Unicode length boundary, private follower approval and revocation, blocks both ways, owner-only edits, archive and restore, redaction on delete, and rollback when the author had no profile. A first run used the Windows WIN1252 default and could not store the Unicode fixture. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` and live API smoke test | Exit 0. Existing identity behavior passed. The live API served the updated OpenAPI contract and denied a signed-out post read. The disposable services stopped cleanly. |
| TypeScript generation, drift check, and API-client, web, and mobile typechecks | Exit 0. The slice changes the API and types, with no screen change to compare. |


## Phase 3 follow and request APIs

| Check | Result |
|---|---|
| `cargo test --workspace --offline`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets --offline -- -D warnings` | Exit 0. Fourteen Rust unit tests passed, including the updated 22-operation contract test. |
| `cargo test -p oi-api --test relationships --offline -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0. Verified public follows, private approvals, private inbox ownership, duplicate concurrent requests, rejection, cancellation, follower removal, block races, and 51 requests paginated across two pages. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` and live loopback API smoke test | Exit 0 on the corrected run. Identity and existing block regressions passed. The app served OpenAPI and rejected unauthenticated request listing with 401. The initial smoke script expected the old 14-path contract and was updated to 18 paths. The disposable database shut down. |
| TypeScript contract generation, drift check, and API-client, web, and mobile typechecks. `git diff --check` | Exit 0. This slice adds server behavior and generated types, with no interface change to review visually. |


## Phase 2 web profile lookup

| Check | Result |
|---|---|
| Web production build, TypeScript, ESLint, and `git diff --check` | Exit 0 on the corrected form. The build generated the dynamic `/profiles` route. Earlier sandboxed builds had Windows EPERM errors in other routes’ generated prerender directories. A build with filesystem escalation passed. |
| `node apps/web/tests/session-http.mjs` with a second verified user on disposable Next.js, Rust, and PostgreSQL 18 | Exit 0. Checked signed-in public display fields, denied signed-out lookup, identical unavailable states for private and missing profiles, blocks in both directions, unblock restoring visibility, input validation, and no-store responses. Existing session, device, profile edit, and block regressions passed. |
| Browser screenshots and interaction | Reviewed 1280×720 and 390×844. Corrected duplicate form controls on client-side navigation by switching to a standard GET form. On the final build, consecutive case-normalized, missing, invalid, and successful searches each exposed one search form. Signed-out lookup showed the sign-in prompt. |

## Phase 2 mobile session draft

| Check | Result |
|---|---|
| `npm run typecheck --workspace @oi/mobile` and `git diff --check` | Exit 0. |
| `npm exec --workspace @oi/mobile -- expo export --platform android --output-dir ../../backend/target/oi-native-session-android --max-workers 2` | Exit 0. Metro bundled 1,633 modules and included the OI logo. |
| `node --experimental-transform-types apps/mobile/tests/session-http.mjs` on Node 24 and disposable Rust/PostgreSQL | Exit 0 with a test-only storage stub. Covered empty restoration, rejected credentials, successful login and profile access, replacement of the stored refresh credential on rotation, sign-out and actual backend revocation, and clearing a server-revoked credential on restore. |
| On-device Expo check | The emulator booted and ADB mapped the Rust API port. Metro started, but the app was not observed before stopping the run. Device storage, rendered screenshots, and native accessibility remain unverified. |


## Phase 2 signup age confirmation

| Check | Result |
|---|---|
| API client generation, drift check, and strict typecheck; web and mobile typecheck; web lint and production build; `git diff --check` | Exit 0. The generated register request and web signup both require the confirmation field. |
| `cargo test --workspace --offline`, `cargo fmt --all -- --check`, and strict Clippy | Exit 0. All 14 Rust tests passed after rerunning an initial Windows executable-lock failure sequentially. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` on disposable PostgreSQL 18 | Exit 0. Missing or false confirmation produces a validation error and no account. Eligible registration saves the declaration timestamp, private profile, and outbox entry. Duplicate registration still returns the generic acknowledgement. |
| Production-mode Next.js with Rust and PostgreSQL 18 | Exit 0. Signup through the web rewrite returned 422, 400, and 202 for missing, false, and true declarations respectively. The web session regression passed. The disposable stack shut down. |
| Browser interaction and screenshots | Verified the checkbox is unchecked and required by default, toggles with Space, and shows keyboard focus. Reviewed the full desktop form and the 390×844 mobile viewport. |


## Phase 2 TypeScript identity client

| Check | Result |
|---|---|
| `npm run generate --workspace @oi/api-client`, `npm run check:generated --workspace @oi/api-client`, and strict typecheck for the API client, web, and mobile workspaces | Exit 0. Generated types match the offline Rust export. |
| Web lint, production build, and `git diff --check` | Exit 0. The login route was built with the shared client. This server-side change uses the existing login UI. |
| `cargo build -p oi-api --locked --offline`, `cargo test --workspace --offline`, `cargo fmt --all -- --check`, and strict Clippy | Exit 0. Fourteen Rust unit tests passed, including equivalence of the served and exported contract. |
| Web session HTTP suite on production-mode Next.js, Rust, and disposable PostgreSQL 18 | Exit 0. Verified rejected cross-origin and incorrect-credential login, successful typed login without tokens in the browser response body, secure cookie attributes, session rotation and revocation, profile and block controls, and sign-out. |
| `npm audit --json` | Exit 1. Three moderate entries in the existing Expo fingerprint/minimatch dependency chain. The report listed no findings on the new client dependencies. |


## Phase 2 generated API contract

| Check | Result |
|---|---|
| `cargo test --workspace --offline` | Exit 0. All 14 unit tests passed. The new contract test checks 14 paths and 16 operations, bearer requirements, request schemas, and public-profile fields. An initial build rejected a constant in a derive attribute. The final test checks the schema literal against the Rust page size. |
| `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` | Exit 0. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` | Exit 0 on disposable PostgreSQL 18. The identity, session, recovery and profile authorization regression passed after the router change. |
| `cargo build -p oi-api --offline` and live loopback API smoke test | Exit 0. The app became ready, served JSON with `Cache-Control: no-store` from `/openapi.json`, and returned 401 for an anonymous block-list request. The disposable API and database were stopped. This slice added an API endpoint and needed no visual check. |

## Phase 2 web blocked account settings

| Check | Result |
|---|---|
| `npm run build --workspace @oi/web`, `npm run typecheck --workspace @oi/web`, `npm run lint --workspace @oi/web`, `cargo build -p oi-api --offline`, and `git diff --check` | Exit 0. The web build generated the block settings page and its mutation route. |
| `node apps/web/tests/session-http.mjs` with `OI_TEST_OTHER_USERNAME` set against production-mode Next.js, Rust, and disposable PostgreSQL 18 | Exit 0. Covered anonymous and cross-origin mutation rejection, successful block and unblock, owner-only list visibility, and `Cache-Control: no-store`. Repeated after the form correction. The disposable stack shut down cleanly. |
| Browser interaction and screenshots | Confirmed invalid input feedback, block and unblock, the empty list after reload, and sign-out. Reviewed the final layout at 1280×720 and 390×844 after fixing the false error border. |

## Phase 2 blocked profile listing

Rust workspace tests (13 unit tests), Clippy, formatting, and whitespace checks exited 0. The disposable PostgreSQL identity integration exited 0. It verified anonymous denial, owner-only block listing, private and reciprocal-block filtering, `Cache-Control: no-store`, and a 51-entry fixture split across two pages without duplication.

## Phase 2 profile visibility and blocks

| Check | Result |
|---|---|
| `cargo test --workspace --offline`, `cargo clippy --workspace --all-targets --offline -- -D warnings`, `cargo fmt --all -- --check`, and `git diff --check` | Exit 0. Thirteen workspace unit tests passed. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` against disposable PostgreSQL 18 | Exit 0. The full identity integration covered private defaults, authenticated public lookup, limited display fields, no-cache responses, anonymous denial, private/missing/suspended accounts returning 404, bidirectional block visibility, idempotent blocking, and caller-only unblock. The temporary database was stopped and removed. |

## Phase 2 web password recovery

| Check | Result |
|---|---|
| `npm run build --workspace @oi/web`, `npm run typecheck --workspace @oi/web`, `npm run lint --workspace @oi/web`, and `git diff --check` | Exit 0. The build generated the recovery page and same-origin route. |
| `node apps/web/tests/password-reset-http.mjs` against production-mode Next.js, Rust, and disposable PostgreSQL 18 | Exit 0. A disposable account had a freshly seeded challenge, and a separate account exercised the reset request. Checked identical accepted responses for known and unknown requests, bad and valid codes, and replay. Checked cross-origin denial, password validation, old session revocation, old password rejection, and new password sign-in. Live SMTP delivery was outside this run. |
| Browser interaction and screenshots | Opened recovery from sign-in. Inspected request and code entry at 1280×720 and 390×844. Submitting a disposable address reached code entry, and requesting a new code returned to the email form with the address retained. Password replacement was verified through HTTP. |

## Phase 2 particle animation and device management

| Check | Result |
|---|---|
| `npm run build --workspace @oi/web`, `npm run typecheck --workspace @oi/web`, `npm run lint --workspace @oi/web`, `git diff --check` | Exit 0. The build generated the active devices page and its API routes. |
| `node apps/web/tests/session-http.mjs` against Next.js, Rust, and disposable PostgreSQL 18 with two verified accounts | Exit 0 after running the HTTP tests before browser sign-in. Covered private device lists, cross-account and cross-origin rejection, revoking another session, and loss of the revoked device’s access and refresh credentials. Earlier attempts hit an extra session from overlapping browser QA and a transient sign-in service response. |
| Browser screenshots and interaction | Captured scattered, intermediate, and settled particles. Checked the settled signup layout at 390×844. On the device settings page, reviewed two sessions at 1280×720 and 390×844, signed out the second browser, and confirmed only the current session remained after reload. Reduced motion is handled in code. The in-app browser’s media emulation was unavailable for a separate reduced-motion capture. |

Updated 2026-12-05 (Asia/Calcutta). Results below are actual environment inspection, not inferred outcomes.

## Phase 2 web session milestone

| Check | Result |
|---|---|
| Web `npm run typecheck --workspace @oi/web`, `npm run lint --workspace @oi/web`, and `npm run build --workspace @oi/web` | Exit 0 for each. The build generated sign-in, signup, and the dynamic account/session routes. |
| Rust formatting, build, workspace tests, and Clippy | Exit 0 for `cargo fmt --all -- --check`, `cargo build -p oi-api --offline`, `cargo test --workspace --offline`, and `cargo clippy --workspace --all-targets --offline -- -D warnings`. All 13 unit tests passed. The existing ignored database suite was outside this command. |
| `node apps/web/tests/session-http.mjs` | Exit 0 against production-mode Next.js at port 3003, Rust bound to loopback port 18084, and disposable PostgreSQL 18 at port 55464. Tested rejection of cross-origin mutations and invalid credentials, cookie flags and scope, no-store account responses, owner profile read, token rotation, and sign-out revocation. The initial launch collided with port 8080. The first HTTP run reached the profile assertion and failed because React inserted a comment between text nodes. Retried on an isolated port and normalized that markup in the assertion. |
| Browser screenshots and layout correction | Reviewed sign-in at 1280×720 and 390×844. Reviewed signed-out account and signup at 390×844. Moved signup artwork clear of the text and inspected the repeat capture. |

These are milestone checks. The complete Phase 2 acceptance run remains pending. The HTTP test seeded a verified user and did not exercise real email delivery or a browser login form.

## Phase 2 web profile settings milestone

| Check | Result |
|---|---|
| Web and mobile typecheck, web ESLint and production build, staged whitespace check | Exit 0. The build generated the authenticated profile update route. |
| `node apps/web/tests/session-http.mjs` against Next.js, Rust, and disposable PostgreSQL 18 | Exit 0. Verified owner updates and readback. Missing credentials and a revoked session returned 401, cross-origin changes returned 403, and a 61-character name returned 400. Existing session assertions passed. |
| Browser against the same disposable stack | Signed in, changed the display name, saw the save confirmation, reloaded to verify persistence, and signed out. Captured and inspected the profile editor at 1280×720 and 390×844. The disposable stack was stopped and its data removed. |

## Phase 2 account activation audit milestone

| Check | Result |
|---|---|
| `cargo test --workspace --offline`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets --offline -- -D warnings` | Exit 0. All 13 unit tests passed. |
| `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` with disposable PostgreSQL 18 | Final run exit 0. Covered no event after rejection, one event after verified activation and replay, and the activation timestamp matching email verification. The initial run exited 1 at the existing rate-limit assertion after its time window could roll over. Pinned the window in the test fixture and reran the full integration suite. The disposable database was stopped and removed. |

## Branded web auth and mobile artwork

| Check | Result |
|---|---|
| Web production build, TypeScript, ESLint, whitespace check | Exit 0. The build generated the auth pages and PNG `/icon` route. |
| Mobile TypeScript and `npm exec --workspace @oi/mobile -- expo export --platform android --output-dir ../../backend/target/oi-brand-android` | Exit 0. Metro listed the supplied `OI.png` in the Android bundle. Native installation and the launcher icon on a device remain unverified. |
| `node apps/web/tests/session-http.mjs` against branded Next.js, Rust, and disposable PostgreSQL | Exit 0. Session, profile reads and updates, rotation, and revocation checks passed. The generated icon responded with HTTP 200 and `image/png`. |
| Browser with disposable local data | Reviewed resized layouts, signup leading to verification, resend feedback, invalid sign-in feedback, successful sign-in, and sign-out. No live provider email delivery was tested. |

## Warm paper palette follow-up

| Check | Result |
|---|---|
| Web production build, web and mobile TypeScript, web ESLint, whitespace check | Exit 0. The production build and both TypeScript checks were repeated after the border adjustment. |
| Desktop and phone browser preview | Verified the welcome and form colors against the logo, keyboard focus in sign-in, signup navigation, collection creation in local page state, and the account entry. Authentication submission and native device checks were outside this styling pass. |
| Contrast from token values | Cobalt on paper 6.88:1, white on cobalt 8.13:1, muted text on paper 5.67:1, and final input border on paper 3.22:1. |

## Phase 2 self-profile API verification (2026-12-05)

| Command / exercise | Result |
|---|---|
| `cargo fmt --all` (from `backend/`) | PASS, exit 0. |
| `cargo check --workspace --offline` (from `backend/`) | PASS, exit 0. |
| `cargo test --workspace --offline` (from `backend/`) | PASS, exit 0; 13 unit tests passed; the dedicated PostgreSQL integration test is ignored by default. |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` (from `backend/`) | PASS, exit 0. |
| `cargo fmt --all -- --check` (from `backend/`) | PASS, exit 0. |
| Disposable PostgreSQL 18: `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` with `DATABASE_URL=postgres://oi@127.0.0.1:55462/postgres?sslmode=disable` | PASS, exit 0; one integration test passed. It covered private default, authenticated self-read, public visibility update, invalid visibility rejection, and revoked-token rejection, alongside existing identity/reset flows. Temporary server stopped and removed. |
| Self-profile commit and remote refs | PASS, exit 0; commit `6f7cda5eecf4d0c773a2cbb2e72bfad8f4c2a9e4` is verified on `main`, `phase-2/backend`, and `phase-2/security`. `phase-1/ui` and `phase-2/frontend` remain at `eb5d438af4b051e17495f01af734ca8bc185dfd6`. |

## Phase 2 web registration UI (2026-12-05)

| Command / exercise | Result |
|---|---|
| `npm run typecheck --workspace @oi/web` | PASS, exit 0. |
| `npm run lint --workspace @oi/web` | PASS, exit 0. |
| `npm run build --workspace @oi/web` | PASS, exit 0; `/signup` is generated as a static route. Final build was rerun outside the sandbox after a generated-route directory write was denied. |
| Initial concurrent `npm run build --workspace @oi/web` while `next dev` was running | FAIL, exit 1; Windows denied a write under `.next/server/app/signup.segments`. Stopped the dev server and reran serially; an additional sandboxed build hit the same generated-directory denial, then the escalated production build passed. |
| Local Next.js preview at `http://localhost:3002/signup` | PASS; actual page loaded in the in-app browser. Final 1264×704 screenshot and earlier 753×660 desktop/tablet-sized viewport were visually inspected. The signup form labels, field order, panel proportions, and absence of horizontal overflow were reviewed; the page had vertical scrolling. This screen has no direct reference-board counterpart. |
| Verification/resend state screenshot and live frontend-to-API submission | NOT RUN; browser viewport API cannot force the verification state or a 390px mobile capture without submitting the form, and the API with SMTP/database configuration was not running for this UI pass. Do not treat verification/resend UI or signup-to-email delivery as end-to-end verified. |
| Signup UI commit and remote refs | PASS, exit 0; signup commit `27296de85b2201761ccbbc22fd71f1330ac28c99` and its tracker follow-up are verified on `main`, `phase-2/backend`, and `phase-2/frontend`. `phase-2/security` remains at `963c4b6305c4d08fd91e19153a117aacba4b93b5`; `phase-1/ui` remains at `eb5d438af4b051e17495f01af734ca8bc185dfd6`. |
| Resend UI commit and current refs | PASS, exit 0; commit `2c13f0c5f1c0ef771aaf2c3c70505d419c22b7e3` is verified on `main`, `phase-2/backend`, and `phase-2/frontend`. `phase-2/security` remains at `963c4b6305c4d08fd91e19153a117aacba4b93b5`; `phase-1/ui` remains at `eb5d438af4b051e17495f01af734ca8bc185dfd6`. |

## Environment discovery

| Command | Result |
|---|---|
| `node --version` | `v24.11.1` |
| `npm --version` | `11.6.0` |
| `docker --version` | `Docker version 29.8.0, build 88096ef` |
| `cargo --version` | `cargo 1.100.1 (3acc79c0c 2026-11-05)` (Rustup installed; Cargo bin must be added to PATH). |
| `rustc --version` | `rustc 1.100.1 (20ddd0171 2026-11-25)`. |
| Visual Studio Build Tools | `17.14.45`; VC tools `14.44.35207`; `link.exe` found and developer shell available. |
| `git status --short --branch` | Failed: directory is not a Git repository. |

## Implementation checks

| Command | Result |
|---|---|
| `docker compose -f infrastructure/docker/compose.yaml config --quiet` (with local-only environment values supplied inline) | PASS, exit 0. Compose syntax/interpolation validates; services were not started. |
| PowerShell `ConvertFrom-Json` over package/TS/app manifests | PASS, exit 0; all 7 JSON files parsed. |
| Python `tomllib` over `backend/**/Cargo.toml` | PASS, exit 0; both Rust TOML manifests parsed. |
| `node --check apps/web/eslint.config.mjs` | PASS, exit 0. |
| `npm install --no-audit --no-fund` | PASS, exit 0; generated `package-lock.json`. Reanimated/Worklets peer mismatch was fixed by aligning Worklets with the Expo SDK map. |
| `npm run typecheck` | PASS, exit 0 (`tsc --noEmit`, web). |
| `npm run lint` | PASS, exit 0 after correcting the PostCSS config export warning. |
| `npm --workspace @oi/mobile run typecheck` | PASS, exit 0 (`tsc --noEmit`). |
| `npx expo install --check` (mobile) | PASS, exit 0 using Expo's bundled compatibility map. Network lookup was unavailable, so Expo marks this offline validation unreliable. |
| `npm run build:web` before worker strategy setting | FAIL in sandbox and elevated run: Turbopack PostCSS child process could not connect to loopback (`EACCES 127.0.0.1`). |
| `npm run build:web` after setting `experimental.turbopackPluginRuntimeStrategy: "workerThreads"` | PASS, exit 0; Next.js 16.5 compiled and prerendered `/`, `/_not-found`, and `/icon.svg`. |
| `cargo fmt --all -- --check` (from `backend`, Rustup bin on PATH) | PASS, exit 0. |
| `cargo check --workspace` (from `backend`, Visual Studio Developer PowerShell) | PASS, exit 0. |
| `cargo test --workspace` | PASS, exit 0; 1 Rust health-handler unit test passed. No integration or end-to-end tests exist yet. |
| `cargo clippy --workspace --all-targets -- -D warnings` | PASS, exit 0. |
| Phase 2 `cargo fmt --all -- --check` | PASS, exit 0 after formatting the testable Axum library and readiness assertion. |
| Phase 2 `cargo check --workspace --offline` | PASS, exit 0 with SQLx 0.9.1 PostgreSQL pool and embedded migration support. |
| Phase 2 `cargo test --workspace --offline` | PASS, exit 0; six identity/SMTP-config helper tests and one `/healthz` route test pass; the PostgreSQL integration test is intentionally ignored by default because it requires a disposable DB. |
| Phase 2 `cargo clippy --workspace --all-targets --offline -- -D warnings` | PASS, exit 0. |
| Phase 2 `cargo test -p oi-api --test identity_schema --offline -- --ignored` | PASS, exit 0 against a temporary PostgreSQL 18 cluster; API startup migrations applied and reapplied, unique email/username and private profile default verified, wrong/expired/exhausted/replayed OTPs rejected, valid OTP activated the account, resend cooldown enforced, registration/verification routes exercised with a fake mailer, duplicate registration response matched the generic success response, and `/readyz` returned 200. No external email was sent. Temporary cluster stopped and removed. |
| Phase 2 SMTP adapter | PASS, compiled through workspace check and Clippy with Lettre 0.11.25. STARTTLS is required by the configured transport. No SMTP server credentials are available, so delivery itself has not been exercised. |
| Phase 2 outbox `cargo fmt --all -- --check` | PASS, exit 0. |
| Phase 2 outbox `cargo check --workspace --offline` | PASS, exit 0 after adding the locked `chacha20poly1305` dependency. |
| Phase 2 outbox `cargo test --workspace --offline` | PASS, exit 0; nine unit tests pass. The DB integration is ignored by default. |
| Phase 2 outbox `cargo clippy --workspace --all-targets --offline -- -D warnings` | PASS, exit 0. An initial Clippy run found a constant-size chunking lint; implementation was corrected and rerun. |
| Phase 2 outbox `cargo test -p oi-api --test identity_schema --offline -- --ignored` | PASS, exit 0 against a fresh disposable PostgreSQL 18 cluster. Validated encrypted outbox persistence, challenge replacement cleanup, fake-mailer worker delivery, routes, and existing identity invariants. An initial run exposed test-fixture queue ordering; fixture cleanup was corrected and the rerun passed. Cluster stopped and removed. No external SMTP delivery was attempted. |
| Phase 2 IP limiter `cargo fmt --all -- --check` | PASS, exit 0. |
| Phase 2 IP limiter `cargo check --workspace --offline` | PASS, exit 0. |
| Phase 2 IP limiter `cargo test --workspace --offline` | PASS, exit 0; ten unit tests pass, including keyed/prefix address-digest tests. |
| Phase 2 IP limiter `cargo clippy --workspace --all-targets --offline -- -D warnings` | PASS, exit 0 after correcting one lint. |
| Phase 2 IP limiter `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` | PASS, exit 0 against a fresh disposable PostgreSQL 18 cluster; migration applied and the 21st verification request from the same peer prefix received HTTP 429. Existing identity and outbox integration assertions pass. Cluster stopped and removed. |
| Phase 2 sessions `cargo fmt --all -- --check` | PASS, exit 0. |
| Phase 2 sessions `cargo check --workspace --offline` | PASS, exit 0. |
| Phase 2 sessions `cargo test --workspace --offline` | PASS, exit 0; twelve unit tests pass, including dummy Argon2 PHC validation and high-entropy token hashing. |
| Phase 2 sessions `cargo clippy --workspace --all-targets --offline -- -D warnings` | PASS, exit 0. |
| Phase 2 sessions `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` | PASS, exit 0 against disposable PostgreSQL 18; verified session migration, generic unknown login rejection using the warmed dummy Argon2 hash, valid login with `Cache-Control: no-store`, hashed opaque credentials, authenticated session listing, refresh rotation, replay-triggered session-family revocation, owner-scoped device revocation, logout, existing rate limits and transactional fake-mail delivery. Cluster stopped and removed. |
| Phase 2 recovery `cargo fmt --all -- --check` | PASS, exit 0. |
| Phase 2 recovery `cargo check --workspace --offline` | PASS, exit 0. |
| Phase 2 recovery `cargo test --workspace --offline` | PASS, exit 0; twelve unit tests pass. |
| Phase 2 recovery `cargo clippy --workspace --all-targets --offline -- -D warnings` | PASS, exit 0. |
| Phase 2 recovery `cargo test -p oi-api --test identity_schema --offline -- --ignored --nocapture` | PASS, exit 0 against disposable PostgreSQL 18; validated migration 0005, same response for unknown/known reset requests, queued and fake-delivered reset code, one-time reset confirmation/replay rejection, password replacement, session revocation, and existing login/outbox/rate-limit flows. A prior run found the SQL boolean projection returned an allowed response at counter 21; the limiter now returns the updated counter and compares it in Rust. Cluster stopped and removed. |
| Phase 2 session push and remote verification | PASS, exit 0; commit `060d539` pushed to `phase-2/backend` and `phase-2/security`, then fast-forwarded and pushed to `main`. `git ls-remote --heads origin main phase-2/backend phase-2/security phase-1/ui phase-2/frontend` confirmed main/backend/security at `060d539`, UI/frontend at `eb5d438`. |
| Phase 2 password-reset push and remote verification | PASS, exit 0; commit `f41c62f` pushed to `phase-2/backend` and `phase-2/security`, then fast-forwarded and pushed to `main`. `git ls-remote --heads origin main phase-2/backend phase-2/security phase-1/ui phase-2/frontend` confirmed main/backend/security at `f41c62f`, UI/frontend at `eb5d438`. |
| `rustup component add rustfmt clippy` | PASS, exit 0. |
| `docker info --format '{{.ServerVersion}}'` | BLOCKED, exit 1: Docker CLI cannot connect to Docker Desktop Linux engine named pipe (daemon unavailable). |
| `git diff --cached --check` | PASS, exit 0; staged whitespace checks clear. |
| Staged secret-pattern scan and environment-file audit | PASS; common private-key/API-token patterns had no matches; only `.env.example` exists and it contains variable names with empty values. `.env`, `node_modules`, Rust `target`, and TypeScript build-info are ignored. |
| `git ls-remote --heads https://github.com/ninja0x01/oi.git` and `git fetch origin main` | PASS, exit 0; found and preserved the pre-existing README-only `main` commit `4c856b0`. |
| `git commit -m 'chore: import OI project with Phase 2 identity foundation'` | PASS, exit 0; created commit `eb5d438` with 65 project files (20,416 insertions). |
| `git push --set-upstream origin main phase-2/backend phase-2/security phase-1/ui phase-2/frontend` | PASS, exit 0; pushed `main` and all four workstream branches. Each branch points at `eb5d438`; local tracking is configured. |
| `git switch phase-2/backend` | PASS, exit 0; active development branch now tracks `origin/phase-2/backend`. |
| Phase 2 outbox push and remote verification | PASS, exit 0; commit `067cf23` pushed to `phase-2/backend`, fast-forwarded to and pushed on `main`. `git ls-remote --heads origin main phase-2/backend phase-2/security phase-1/ui phase-2/frontend` confirmed the two updated refs at `067cf23` and the other three at `eb5d438`. |
| Phase 2 IP rate-limit push and remote verification | PASS, exit 0; commit `50c25f8` pushed to `phase-2/backend`, fast-forwarded to `main`, and pushed to the security workstream. `git ls-remote --heads origin main phase-2/backend phase-2/security phase-1/ui phase-2/frontend` confirmed main/backend/security at `50c25f8`, UI/frontend at `eb5d438`. |

## Visual and interaction evidence

The previous editorial placeholder was captured in Chrome at desktop 1536×817 and mobile emulation 390×844; its missing `/favicon.ico` (404) was fixed with `apps/web/src/app/icon.svg`, rebuilt, and its console was clear after reload. That older review was layout-only and is not evidence for the current collection screen.

The current root route renders the collection welcome state. Browser checks at desktop 1536×817 and mobile 390×844 captured and visually reviewed the welcome and list screens against the collection portion of the 1920×1080 composite board. The first mobile review found the create button centered and excess vertical height; CSS was corrected to place create at the bottom right and fit the welcome screen without a scrollbar. The create action opened the dialog, submission of “Summer by the sea” created a list entry and closed the dialog, and the close control dismissed the dialog. Collection state is in-memory only. Screenshots were visually inspected but not persisted as files; browser console logs were not directly captured. Comparison is qualitative and no similarity score is claimed.

## Pending

Phase 2: SMTP delivery check, account recovery/MFA, profile/privacy authorization, onboarding web/mobile clients and secure client credential storage, plus broader authorization/interaction tests. Infrastructure and project-wide follow-ups: Docker daemon/service health, online Expo dependency validation, security/static checks, direct comparison with individual reference screens, theme/accessibility checks, mobile native build, real local photography assets, and saved screenshot evidence.
