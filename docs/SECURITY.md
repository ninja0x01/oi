# OI security baseline

Security requirements are specified in [`THREAT_MODEL.md`](THREAT_MODEL.md) and `MASTER_PROMPT.md`. This baseline is policy and architecture intent, not evidence of implementation or certification.

- Treat every client, identifier, request body, uploaded file, WebSocket event, queue message, cache entry, and third-party callback as untrusted.
- Enforce authentication and resource-level authorization on the server for every protected action. Deny by default and use allowlisted input models.
- Keep credentials, signing keys, encryption keys, and production data out of source, logs, client bundles, and development defaults. Use managed secrets and KMS/HSM in deployment.
- Prefer maintained, reviewed cryptographic protocols and libraries. Never invent primitives. No end-to-end encryption claim until the full protocol and client key lifecycle receive independent review.
- Require explicit, time-limited, revocable location grants; sharing defaults to off.
- Bound input sizes, request time, queues, retries, storage, fan-out, and per-user rates. Add abuse monitoring without collecting unnecessary content.
- Redact sensitive values from telemetry; audit privileged access and protect audit data from tampering.
- Security release gates: dependency/secret/container scans, static and dynamic testing, authorization regression coverage, OWASP ASVS/MASVS/API review, backup/restore and key-rotation drills, independent review, and remediation of release-blocking findings.

Current status: Rust identity tests cover password hashing/verification, input normalization, OTP generation/digest binding, constant-time digest comparison, keyed rate-limit address aggregation, and high-entropy token generation. PostgreSQL integration covers generic login errors, hashed opaque token storage, no-store token responses, refresh rotation and replay family revocation, authenticated device listing/revocation, logout, and password reset. Reset requests have generic known/unknown responses; one-time reset confirmation changes the password and revokes sessions. A warmed dummy Argon2 hash is checked for unknown login accounts. Verification/reset codes are encrypted in an outbox with retry limits and ciphertext erasure; the worker uses STARTTLS SMTP. No provider credentials or real send test are present. Rate limiting uses direct socket peers and ignores forwarded headers; trusted proxy support must be explicitly designed before proxy deployment. Account recovery, MFA, client credential storage, and profile authorization remain incomplete. No dedicated security scan, penetration test, or independent review has been run; see `TEST_REPORT.md` and `BLOCKERS.md`.
