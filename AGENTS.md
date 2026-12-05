# OI agent instructions

## Source of truth
- `MASTER_PROMPT.md` is the primary product and engineering specification.
- Read it before starting a new phase. Keep the persistent documents in `docs/` in sync with verified work.
- Treat `docs/references/welcome page.png` as a composite reference board. Record observed details separately from proposed behavior in `docs/DESIGN_SYSTEM.md` and `docs/VISUAL_QA.md`.

## Engineering rules
- Never describe code as complete without running the relevant checks and recording their actual result.
- Use TypeScript strict mode; avoid `any`. Keep core business logic in Rust.
- Never use real credentials in local config or commit secrets. `.env.example` contains names only.
- Location sharing is disabled by default. Do not add precise location collection without explicit, expiring grants.
- Do not claim end-to-end encryption, production security, or the 10,000-user targets until independently relevant implementation and evidence exist.
- Preserve user data and existing files. Do not deploy or connect paid services without explicit authorization.
- For user-facing interface work, run the app, capture screenshots at comparable viewports, inspect them against the reference, fix material differences, and record the evidence in `docs/VISUAL_QA.md`.

## Workflow
1. Review the master prompt, architecture, implementation plan, tracker, and blockers.
2. Work on the earliest unblocked item and its stated acceptance criteria.
3. Run only relevant commands; record commands, exit codes, and limitations in `docs/TEST_REPORT.md` and `docs/PROGRESS.md`.
4. Update `docs/BLOCKERS.md` when a required tool, credential, or decision is unavailable.
5. Never mark incomplete or untested work complete.
