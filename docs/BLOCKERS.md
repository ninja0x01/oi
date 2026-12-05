# Blockers and external dependencies

Updated 2026-12-05 (Asia/Calcutta).

| Blocker | Impact | Next action |
|---|---|---|
| Docker engine unavailable | Compose syntax validates, but Postgres/Redis/NATS were not started and health checks could not run. | Start Docker Desktop daemon, then bring up local services and inspect health. |
| No persistent development services are running | Docker Compose syntax is verified, but the Docker engine is unavailable and the default PostgreSQL server is stopped. A temporary PostgreSQL 18 cluster successfully validated migrations and the DB integration test. | Start Docker Desktop or a dedicated local development stack for ongoing API work. |
| SMTP provider configuration is absent | Registration routes enqueue mail durably and a STARTTLS worker is implemented, but delivery requires SMTP host/user/password/from, an OTP pepper, and a distinct outbox key. No real email has been sent or provider verified. | Configure an approved SMTP relay and both secrets in untracked environment settings, then run a controlled delivery check before using registration interactively. |
| IP-level request rate limiting is not implemented | Per-account resend cooldown/cap and verification attempt limits exist, but registration, verification, and resend are not yet throttled by network source. | Add a privacy-preserving keyed source identifier and persistent bounded counters before exposing identity endpoints publicly. Trust forwarded headers only from explicitly configured proxies. |
| Expo compatibility lookup ran offline | Local SDK compatibility check passed, but Expo marks offline validation unreliable. | Re-run compatibility check online when available. |
| Screenshot artifacts are not persisted | Browser screenshots at desktop/mobile sizes were inspected, but no image files are saved in the repo. | Add a repeatable screenshot capture/visual regression workflow. |
| Composite board only, no individual screen sources | Precise source dimensions/assets for nine screens cannot be extracted from separate files. | Use qualitative observations; request separate originals only if a later comparison needs them. |

No user decision is currently required; independent scaffold and implementation work can continue.
