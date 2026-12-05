# OI requirements baseline

The complete requirements source is [`../MASTER_PROMPT.md`](../MASTER_PROMPT.md). This file records the delivery baseline and Phase 1 scope; it does not replace the master prompt.

## Product
OI is a privacy-first social platform for iOS, Android, and responsive web. Tagline: “Connect. Create. Discover.” Its signature capability is collaborative collections. The visual foundation is the supplied composite reference image.

## Required system shape
- Strict TypeScript clients: Expo/React Native mobile; Next.js with Tailwind/Motion responsive web; separate protected admin surface. TanStack Query and Zustand are shared client-side infrastructure.
- Rust/Axum modular monolith backend, with independently scalable real-time and worker processes where warranted.
- PostgreSQL durable data; Redis ephemeral state/cache; NATS JetStream events; S3-compatible media; OpenSearch discovery; WebRTC infrastructure; Docker/Kubernetes/Terraform; OpenTelemetry/Prometheus/Grafana.
- Versioned `/api/v1` contracts, generated OpenAPI and TypeScript client.
- Light/dark/system appearance, accessibility, safety controls, resource-level authorization, privacy by default.

## Phase 1 scope
Repository and workspace shape, architecture and domain boundaries, design tokens and reference analysis, security threat model, local infrastructure foundation, persistent planning and evidence documents. No paid deployment or production claims.

## Measurable Phase 1 acceptance criteria
- Root guidance and required persistent project documents exist and point to the master specification.
- TypeScript and Rust workspace manifests establish the intended monorepo structure.
- Design/reference document records the visible screen composition and observed tokens, distinguishing proposals.
- Threat model covers trust boundaries, sensitive assets, threats, mitigations, residual risks, and verification work.
- Local infrastructure configuration is reproducible and contains no embedded credentials.
- Available formatting, type/build, and infrastructure configuration checks are executed; unavailable toolchains are documented as blockers.
- Every result is recorded as passed, failed, or blocked with command evidence; nothing untested is called complete.

**Status (2026-12-05): satisfied.** The required manifests and documents exist; TypeScript/Rust workspace checks and Compose syntax validation pass; the collection welcome/list screen was captured and compared at desktop/mobile sizes, with mobile layout corrections applied. Limits and deferred runtime checks are recorded in `TEST_REPORT.md`, `VISUAL_QA.md`, and `BLOCKERS.md`.

## Deferred scope
Authentication, social functionality, messaging and E2EE, calls, location, moderation, operations, scale and production readiness belong to later phases and require their own acceptance evidence.
