# OI implementation plan

Dependency-aware sequence, aligned with `MASTER_PROMPT.md`:

Current implementation scope is backend and system work, per the project owner.

1. **Phase 1 — repository, architecture, design system, infrastructure.** Workspace skeleton, manifests, local services, docs, CI/check scripts, reference analysis. Exit only after manifests/config are validated and visual/design evidence is recorded for any implemented interface.
2. **Phase 2 — identity, onboarding, profiles, privacy.** See `PHASE_2_PLAN.md` for acceptance gates and slices. Finish and verify each phase before advancing by default. At the owner’s request, Phase 3 relationship work proceeds in parallel with the remaining Phase 2 checks.
3. **Phase 3 — relationships and feed.** See `PHASE_3_PLAN.md` for implementation order and acceptance checks. It covers follow requests, privacy rules, posts, interactions, cursor feeds, and client integration.
4. **Phase 4 — search, explore, collections.** Search ACLs, upload pipeline, collaboration permissions and signature experience.
5. **Phase 5 — messaging/E2EE.** Select audited protocol and independent review before claims; WebSocket durability, idempotency/offline behavior.
6. **Phase 6 — stories/video/media.** Consent, lifecycle, scanning, transcoding and delivery capacity.
7. **Phase 7 — location/communities/events.** Explicit temporary grants, approximate mode, immediate revoke, minor safeguards.
8. **Phase 8 — calls/live.** Authenticated signaling, SFU/STUN/TURN and media-specific performance/security checks.
9. **Phase 9 — creator/moderation/admin.** Separate least-privilege admin, audits, appeals and monetization integration boundaries.
10. **Phase 10 — security, accessibility, visual regression.** Independent review and remediation, WCAG 2.2 AA evidence, theme and viewport coverage.
11. **Phase 11 — performance and scale.** Representative progressive load and recovery tests; no capacity claims without measurements.
12. **Phase 12 — deployment/release.** Staging, rollback, backups/restore, operations, incident runbooks and release review. No paid production deployment without authorization.

## Phase 1 acceptance gates
See `REQUIREMENTS.md`. Tooling checks are recorded in `TEST_REPORT.md`; blockers remain in `BLOCKERS.md`. Compose syntax, JS install/lockfile, web/mobile typecheck, web lint/build, Rust fmt/check/test/Clippy pass. Collection welcome/list screens were captured and qualitatively compared at desktop/mobile sizes; create/cancel/submit was exercised. Docker service health remains blocked; Expo SDK validation was offline and mobile native build is unverified. Screenshot files, local photography assets, theme/accessibility checks, and broader feature behavior remain open.
