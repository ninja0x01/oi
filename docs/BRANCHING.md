# Branching and push workflow

The repository uses `main` as its integration branch. Focused work is pushed to one of these workstream branches:

| Branch | Scope |
|---|---|
| `phase-2/backend` | Rust API, PostgreSQL persistence, identity services, and API tests |
| `phase-2/security` | Security controls, threat-model changes, and security verification |
| `phase-1/ui` | Design system, shared UI, and reference-screen visual alignment |
| `phase-2/frontend` | Web/mobile onboarding and API-client integration |

The branches are initialized from the same project-import commit because the workspace had no prior Git history. New changes should go to the branch matching the changed files, be committed after their relevant checks pass, and be pushed to GitHub. Keep `main` integrated and use fast-forward or merge commits; do not rewrite remote history or force-push.

Before every push, check `git status`, review the staged diff, ensure local `.env` and build artifacts are ignored, and run the checks listed by `AGENTS.md` for the affected area. Record actual results in `docs/TEST_REPORT.md` and `docs/PROGRESS.md`.
