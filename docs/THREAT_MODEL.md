# OI security threat model

## Scope and status
Initial design-level threat model based on `MASTER_PROMPT.md`; no code audit or penetration test has been performed. Review at each phase and before release. Threat categories follow STRIDE as a prompting aid, not a certification.

## Assets
Account credentials, sessions/device keys, user profile and social graph, private message ciphertext and client-held plaintext, public/private media, collection ACLs, location grants and coordinates, moderation/admin controls, audit records, backups, signing/encryption keys, service availability and integrity.

## Trust boundaries
Client ↔ public API; API ↔ PostgreSQL/Redis/NATS; client ↔ signed object storage; workers ↔ media parsers/scanners; OpenSearch derived index; WebSocket event gateway; admin ↔ privileged services; KMS/HSM ↔ key consumers; service ↔ observability and backup systems.

## Threats and controls
| Threat | Main control | Evidence still required |
|---|---|---|
| Credential stuffing, takeover, enumeration | Argon2id, MFA/passkeys, generic auth errors, rate limits, secure reset tokens, session rotation/revocation | Auth abuse and recovery tests |
| BOLA/IDOR, mass assignment | deny-by-default resource authorization, ownership checks, allowlisted DTOs, audit events | Per-domain authorization matrix and negative tests |
| SQL injection | SQLx parameterized queries, input bounds, least-privilege DB role | Static review and integration tests |
| XSS/CSRF/session theft | output encoding, CSP/security headers, HttpOnly/Secure/SameSite sessions, CSRF defense, origin validation | Browser security tests |
| WebSocket abuse/replay/resource exhaustion | authentication, per-message authorization, schemas, quotas, bounded queues, idempotency, heartbeat/limits | Fuzz, concurrency and load tests |
| Malicious uploads / parser exploits | signed scoped uploads, size/type verification, quarantine, scanning/transcoding isolation, safe variants | Malformed-file corpus and sandbox review |
| Private message exposure | audited E2EE protocol, device identity/verification, client-side keys, encrypted attachment design, no plaintext server logs | Independent cryptographic review; no E2EE claim before this |
| Location stalking or retention abuse | off by default; explicit recipient + expiry; approximate mode; pause/revoke; minimize retention; minor safeguards; no background tracking absent grant | Permission/revocation and retention tests |
| Admin abuse or account compromise | separate surface, least privilege, strong MFA, audited actions, alerting; no E2EE plaintext access | Admin authorization and audit review |
| Key compromise / backup exposure | KMS/HSM, envelope encryption, rotation/versioning, environment separation, encrypted backups | Recovery/rotation drills and access review |
| SSRF, dependency/supply-chain compromise | egress controls, allowlists, pinned dependencies/lockfiles, scanning, SBOM, signed build provenance | CI scans and infrastructure review |
| DDoS, spam, scraping | quotas, rate limits, backpressure, resource caps, abuse detection, CDN/WAF as appropriate | Progressive abuse/load tests |
| Privacy leakage through logs/search/cache | data minimization, redaction, access control, retention limits, derived-index ACL enforcement | Data-flow inspection and deletion tests |

## Secure design requirements
TLS 1.3 in transit; approved maintained cryptographic protocols and libraries; unique nonces and rotation; no secrets in source/config; secure token hashing; explicit authorization at every protected operation; bounded body sizes, timeouts and queues; consistent errors; audit admin access without logging sensitive payloads.

## Residual risk and release gates
Age-appropriate protections, jurisdictional obligations, abuse response, E2EE multi-device recovery, availability, and dependency threats need specialist/legal review. Require OWASP ASVS/MASVS/API review, secret/dependency/container scans, dynamic tests, threat-model refresh, independent security assessment, and remediation of release blockers. No security assurance is implied by this document.

## Phase 2 implementation status

The Rust public-profile route requires a valid signed-in session. A private profile, unavailable account, or block in either direction prevents disclosure through this route. Block writes are scoped to the caller and use a common response for existing and unknown valid usernames to avoid confirming a private account. Future feed, search, and messaging routes still need to apply the relevant block rules.

The activation audit records when a pending account first becomes active through email verification. The transaction stores an internal user ID and timestamp. It stores no email address, verification code, token, or address digest. The event follows the account’s deletion lifecycle. Audit coverage for other identity and admin actions remains open.

## Phase 3 relationship authorization

Follow mutations return a generic acknowledgement for valid usernames and scope writes to the authenticated actor. An incoming request makes the requester’s username visible to the recipient. Only the recipient can list, accept, reject, or revoke an incoming edge. The block transaction prevents an approved or pending follow from surviving a concurrent approval or follow write. The chronological Following feed rechecks access on every request. Abuse quotas and revocation of future cached content remain open.

Mute writes are scoped to the authenticated caller and acknowledge valid usernames uniformly. List reads reveal only currently discoverable accounts muted by the caller. Other accounts cannot read or clear the caller’s mute preferences. Blocks and accepted follows continue to determine direct access.

Text post mutations are owner-scoped. Direct reads require a session and check current account visibility, accepted follows, block state, and post lifecycle. Missing and inaccessible posts return the same status. Delete removes the body from the active database record and reserves the request key. Cached and derived content deletion will need coverage when those systems are introduced.

Reaction summaries are scoped to the caller and contain counts and their own reaction. Visibility, active account status, approved follows, bidirectional blocks, and post lifecycle are evaluated on reads. Clearing a reaction uses the caller ID and gives no indication of whether the post or reaction exists. Post deletion clears reactions under the post lock.

Comments recheck post authorization and the visibility of all ancestors. A direct parent ID cannot bypass a hidden branch or establish a reference to another post. The database and API bound depth and enforce unique request keys. Ownership checks prevent callers from changing or redacting other users' comments.
The API crate contains tested identity primitives: Argon2id password hashing, basic ASCII email/username normalization, CSPRNG OTP creation, HMAC-SHA-256 OTP digests compared in constant time, keyed source-prefix digests, and random opaque session tokens. SQLx migrations enforce email/username uniqueness, private profile defaults, atomic fixed-window rate counters, and hashed access/refresh token storage. Login requires a verified active account and uses generic invalid-credential responses. Refresh rotation invalidates the prior session; replay of a rotated token revokes the user's active session family. Authenticated endpoints list/revoke sessions and logout. Password reset sends a one-time, expiring, attempt-limited code through the encrypted outbox; successful reset changes the Argon2id hash and revokes all sessions in one transaction. Authenticated self-profile read/update is restricted to the token's user and validated for length and visibility; public profile reads apply the visibility and block rules above. Registration/reset enqueue codes transactionally; SMTP requires STARTTLS, but no real provider credentials or transmission test are present. Rate limits observe the direct socket peer and ignore forwarded headers; deployments behind proxies need explicit trust configuration. Account recovery, MFA, client credential storage, and broader profile authorization remain incomplete. OTP pepper, outbox key, and rate-limit key must come from separate secret configuration, and codes must never be logged or returned in production. See `PHASE_2_PLAN.md` for gates and sequence.
