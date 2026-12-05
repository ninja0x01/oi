# OI persistent implementation tracker

Updated 2026-12-05 (Asia/Calcutta).

## Current phase
**Phase 2 — in progress.** Phase 1 acceptance gates were satisfied on 2026-12-05. Phase 2 now includes tested credential primitives, registration/email verification, IP-prefix rate limits, login/session API foundations, password reset, and authenticated self-profile read/update. Account recovery, public-profile read authorization, and client flows remain incomplete.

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
| PostgreSQL identity persistence and API contracts | IN PROGRESS | SQLx pool/startup migrations and identity tables exist. PostgreSQL integration covers migrations, uniqueness/private defaults, challenge lifecycle, account activation, readiness, encrypted queueing/fake-mail delivery, and verification rate-limit 429 behavior. Resend has a per-account 30-second cooldown and three-per-hour cap. |
| Registration, login, recovery, sessions | IN PROGRESS | Registration and verification/resend routes enqueue delivery transactionally. Login requires an active verified account; opaque access/refresh tokens are SHA-256 hashed, refresh replay revokes the session family, and authenticated routes list/revoke devices. Password reset uses a one-time email code, generic request/confirmation responses, and transactionally updates the password while revoking sessions. Web registration and verification forms now call the API through a same-origin rewrite and provide loading/error/neutral-success states; frontend checks/build pass. Live browser-to-API execution, trusted-proxy IP forwarding design, account recovery, MFA, real SMTP, and secure web sign-in/session storage remain. |
| Profile, privacy and onboarding flows | IN PROGRESS | Authenticated `/api/v1/me/profile` read/update is implemented and PostgreSQL integration-tested; new profiles remain private by default; display name/biography bounds and private/public enum are enforced. Signup visual preview was inspected at 753×660; mobile viewport screenshot and backend-linked form submission remain unverified. Public profile discovery/read ACLs, age-appropriate policy, follows/blocks, onboarding web/mobile flows remain. |

## GitHub workflow
| Item | State | Evidence / next action |
|---|---|---|
| Git history and remote branches | IN PROGRESS | Preserved the README-only remote `main`; all five configured branches exist on GitHub. Signup and resend UI commit `2c13f0c` is pushed to `phase-2/frontend`, `phase-2/backend`, and `main`. Security remains at verified backend/profile baseline `963c4b6`; Phase 1 UI remains at import snapshot `eb5d438`. |

## Phase status
Phase 1 is complete at its documented acceptance gates. Phase 2 is in progress; Phases 3–12 are NOT STARTED. No production authentication, security review, deployment, capacity claims, or production readiness are complete.
