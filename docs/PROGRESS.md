# OI persistent implementation tracker

Updated 2026-12-06 (Asia/Calcutta).

## Current phase
Current work is scoped to backend and systems at the project owner’s request.

**Phase 3 — in progress.** Follow requests, account mutes, the text-post lifecycle, and the chronological Following API have PostgreSQL coverage. Mutes filter every feed page, including pages read with an existing cursor. The next backend work includes reactions, comments, bookmarks, and relationship abuse controls. Ranking, client integration, and remaining post lifecycle controls are open.

**Phase 2 — in progress.** Phase 1 acceptance gates were satisfied on 2026-12-05. Phase 2 now includes identity and session services, web password reset, profile editing, signed-in web public-profile lookup, and web block settings. Recovery beyond password reset, MFA, profile media, mobile onboarding and privacy controls, age policy, and live provider verification remain open. Native-device verification is deferred at the project owner’s request.

One of eight Phase 2 exit gates is verified at the documented scope. See the acceptance status in `PHASE_2_PLAN.md` for the seven open gates and their dependencies.

The global product minimum is 16. New email registrations self-declare age eligibility. Age verification, minor safeguards, and jurisdiction-specific launch approval remain open.

## Status legend
- `DONE` = acceptance criteria verified with recorded evidence.
- `IN PROGRESS` = work exists but one or more checks/criteria remain.
- `BLOCKED` = required external capability or input is unavailable; independent work continues.
- `NOT STARTED` = no implementation yet.

## Phase 1 work items
| Item | State | Evidence / next action |
|---|---|---|
| Inspect source prompt/reference/repository | DONE | Master prompt read in full; inspected full 1920×1080 composite reference; repository initially only contained prompt and image; not a Git repository. |
| Requirements, architecture, design tokens/reference analysis | DONE | All nine reference screens inspected; observed and proposed rules documented; collection screens compared qualitatively. Accessibility validation is later work. |
| Threat model and persistent tracker | DONE | Threat model, security baseline, plan, blockers, test/performance/visual reports and tracker exist. No security audit is claimed. |
| TypeScript workspace and app structure | DONE | Next 16.5 / Expo 58 and npm lockfile; web/mobile typechecks, web lint and web production build pass. Expo compatibility check passed offline with its reliability caveat. Mobile native build is deferred. |
| Rust workspace and Axum structure | DONE | Rustup and Visual Studio C++ Build Tools installed; `Cargo.lock`, format check, workspace check, one health-handler unit test, and Clippy pass. |
| Local infrastructure | DONE | Postgres/Redis/NATS Compose configuration passes `docker compose config`; Docker daemon was unavailable, so service health remains unverified. |
| Automated checks and visual evidence | DONE | Available web/mobile typechecks, web lint/build, Rust fmt/check/test/Clippy, and Compose syntax pass. Collection welcome/list screens were compared; create/cancel/submit were browser-checked. Mobile corrections fit the viewport. Screenshots are not persisted and current browser console logs were not captured. |

## Phase 2 work items
| Item | State | Evidence / next action |
|---|---|---|
| Credential normalization and password policy | IN PROGRESS | Basic ASCII email/username normalization and password bounds pass tests. Product validation and broader international email handling remain open. |
| Password hashing and OTP primitives | IN PROGRESS | Argon2id salted PHC hashes, CSPRNG six-digit OTP generation, challenge-bound HMAC digest, and constant-time comparison pass tests. Persistence service enforces 10-minute expiry, five attempts, one-time use, challenge replacement, and activates verified accounts transactionally. Email delivery uses required SMTP STARTTLS config; provider credentials are not configured here. |
| PostgreSQL identity persistence and API contracts | IN PROGRESS | PostgreSQL integration covers migrations, uniqueness, private defaults, challenge lifecycle, account activation and its single audit event, readiness, encrypted queueing, disposable mail capture, and verification throttling. Resend has a 30-second account cooldown and three-per-hour cap. Generated OpenAPI and TypeScript types include identity, profile, and relationship operations. Web login uses the shared client. |
| Registration, login, recovery, sessions | IN PROGRESS | The Rust API implements registration, contact verification, password reset, sign-in, session rotation, and revocation. Web sign-in, renewal, sign-out, and device management use HttpOnly cookies. Web password reset passed disposable-stack checks for response parity, code replay, password replacement, and session revocation. The draft native sign-in uses SecureStore for the rotating refresh credential. Trusted-proxy rate limits, broader recovery, MFA, provider delivery, and device storage validation remain open. |
| Profile, privacy and onboarding flows | IN PROGRESS | Web settings read and update display name, biography, and visibility through the Rust owner endpoint. PostgreSQL tests verify signed-in profile lookup, bidirectional blocks, and an owner-only paginated list of public blocked profiles. The web client supports exact-username profile lookup, block listing, block, and unblock. Profile media, mobile block settings, age policy, and complete onboarding remain open. |

## GitHub workflow
| Item | State | Evidence / next action |
|---|---|---|
| Git history and remote branches | IN PROGRESS | The block-settings milestone `329cc5d` was verified on `main`, `phase-2/frontend`, and `phase-2/ui`. The backend block-list milestone `4d03545` was verified on `phase-2/backend` and `phase-2/security`. The separate `phase-1/ui` branch records the Phase 1 UI baseline. |

## Phase status
Phase 1 is complete at its documented acceptance gates. Phase 2 remains in progress. At the owner’s request, Phase 3 started with follow and request APIs while Phase 2 verification remains open. Phases 4–12 are NOT STARTED. Production authentication, security review, deployment, capacity validation, and release readiness remain open.
