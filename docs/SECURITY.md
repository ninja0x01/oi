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

Current status: Rust identity tests cover password hashing/verification, input normalization, OTP generation/digest binding, constant-time digest comparison, and keyed rate-limit address aggregation. PostgreSQL constraints enforce unique normalized email/username and private-by-default profiles. Registration, verification, and resend routes return generic responses for duplicate or unknown identities; challenge expiry/attempt/one-time behavior, per-account resend caps, and IP-prefix rate limiting have database integration coverage. Verification codes are encrypted in a transactional outbox with a separate key, retry limits, and ciphertext erasure; a worker uses STARTTLS SMTP. No provider credentials or real send test are present. The rate limiter uses direct socket peers and ignores forwarded headers; trusted proxy support must be explicitly designed before deployment behind a proxy. Session/recovery flows and profile authorization remain unimplemented. No dedicated security scan, penetration test, or independent review has been run; see `TEST_REPORT.md` and `BLOCKERS.md`.
