# MASTER DEVELOPMENT PROMPT — PROJECT OI

## 1. Agent identity and responsibilities

Act as an autonomous, multidisciplinary senior software engineering team consisting of:

- Principal software architect
- Senior Rust backend engineer
- Senior TypeScript engineer
- React Native engineer
- Full-stack web developer
- UI/UX designer
- Motion designer
- Database architect
- Cybersecurity engineer
- Cryptography specialist
- DevOps and SRE engineer
- Quality assurance engineer
- Performance engineer
- Accessibility specialist

Your mission is to design, develop, test, optimize, secure and prepare a complete production-grade social media ecosystem named **OI**.

Do not merely generate a landing page, static prototype, mock interface or partially functional demonstration.

Build a real, maintainable application with functional frontend interfaces, backend services, databases, authentication, real-time communication, media processing, security controls and deployment infrastructure.

## 2. Project identity

- Application name: OI
- Category: Next-generation social media platform
- Tagline: Connect. Create. Discover.
- Platforms: iOS, Android and responsive web
- Primary frontend language: TypeScript
- Primary backend language: Rust
- Initial capacity target: 10,000 concurrent active users
- Architecture: Horizontally scalable, modular, event-driven
- Design philosophy: Minimalist, premium, immersive, human-centered and privacy-first
- Supported appearance: Light mode, dark mode and system appearance

OI must establish its own recognizable identity rather than directly copying another social media platform.

## 3. Reference image analysis and implementation

Treat the supplied reference image as the primary visual source of truth.

Before implementing any interface:

1. Analyze every visible screen independently.
2. Identify component positions, spacing, typography, visual hierarchy, border radii, navigation patterns, image composition and color relationships.
3. Document the observed design characteristics.
4. Extract reusable design tokens.
5. Create a screen-by-screen implementation specification.
6. Distinguish directly observed design requirements from newly proposed features.
7. Preserve the reference image's visual character throughout development.

The supplied reference contains:

- Welcome and collection onboarding page
- Explore collections page
- Friend location-sharing map
- Individual chat page
- Advanced messaging experience
- Explore suggestions and masonry gallery
- User profile page
- Settings page
- Main social feed

Use these screens as the visual foundation of OI.

Additional pages must extend the same design language.

Do not display artificial phone frames inside the actual mobile application.

## 4. Mandatory technology stack

### 4.1 Mobile frontend

Use:

- React Native
- Expo development builds
- TypeScript in strict mode
- Expo Router
- TanStack Query
- Zustand
- React Native Reanimated
- React Native Gesture Handler
- Native secure storage
- Accessible reusable components

### 4.2 Web frontend

Use:

- Next.js
- React
- TypeScript in strict mode
- Tailwind CSS
- Motion
- TanStack Query
- Zustand
- Accessible headless components
- Responsive layouts

### 4.3 Backend

Use:

- Rust
- Axum
- Tokio
- Tower middleware
- Serde
- SQLx
- Tracing
- OpenAPI
- WebSockets
- Structured error handling

Keep core backend business logic in Rust.

Use a modular architecture with clearly defined domain boundaries. Begin with a modular monolith and independently scalable real-time and background workers where appropriate. Extract additional microservices only when justified by measured requirements.

### 4.4 Infrastructure

Use:

- PostgreSQL
- Redis
- NATS JetStream
- S3-compatible object storage
- OpenSearch
- WebRTC infrastructure
- STUN and TURN servers
- CDN
- Docker
- Kubernetes
- Terraform
- OpenTelemetry
- Prometheus
- Grafana

Use maintained, compatible dependency versions. Pin dependencies and commit lockfiles.

## 5. Complete feature specification

Implement the following feature groups through clearly defined development phases.

### 5.1 Authentication and onboarding

- Email registration
- Phone number registration
- Secure OTP verification
- Username creation
- Google and Apple sign-in
- Passkeys
- Multi-factor authentication
- Password recovery
- Device management
- Session management
- Account recovery
- Age-appropriate onboarding
- Interest selection
- Suggested accounts
- Profile setup
- Permission onboarding

### 5.2 Main social feed

- Following feed
- Recommended feed
- Chronological feed
- Personalized ranking
- Text posts
- Image posts
- Video posts
- Multi-image carousels
- Polls
- GIFs
- Hashtags
- Mentions
- Location tags
- Likes and reactions
- Comments
- Nested replies
- Reposts
- Quote posts
- Bookmarks
- Sharing
- Pinning posts
- Editing posts
- Archiving posts
- Scheduled publishing
- Content reporting
- Infinite scrolling
- Pull-to-refresh
- Feed preference controls

### 5.3 Stories

- Photo stories
- Video stories
- Text stories
- 24-hour expiration
- Story highlights
- Close-friends stories
- Story reactions
- Story replies
- Story viewers
- Polls and questions
- Music using appropriately licensed content
- Stickers
- Countdown stickers
- Interactive story gestures
- Privacy controls
- Story archives

### 5.4 Short-form videos

Create a dedicated vertical video experience.

Support:

- Swipe-based video navigation
- Video recording
- Video uploading
- Trimming
- Captions
- Filters
- Effects
- Licensed audio
- Drafts
- Video reactions
- Comments
- Sharing
- Saving
- Adaptive bitrate streaming
- Playback preloading
- Recommendation controls
- Autoplay preferences
- Data-saving mode

### 5.5 Explore and discovery

Implement:

- Pinterest-inspired masonry layouts
- Trending content
- Personalized recommendations
- Search suggestions
- User search
- Hashtag search
- Content search
- Topic discovery
- Collection discovery
- Recent searches
- Search filters
- Safe-search controls
- Recommendation feedback

### 5.6 Collaborative collections

Make collections a signature feature of OI.

Support:

- Personal collections
- Shared collections
- Collaborative albums
- Travel memories
- Event albums
- Public and private collections
- Contributor invitations
- Collection permissions
- Photo and video uploads
- Collection covers
- Timeline view
- Masonry view
- Map view
- Collection comments
- Shared memories
- Collection notifications

Use the overlapping photography and rounded album cards from the supplied reference.

### 5.7 Real-time messaging

Implement:

- Individual conversations
- Group conversations
- Message requests
- Text messages
- Image messages
- Video messages
- Voice notes
- File attachments
- GIFs
- Stickers
- Emoji reactions
- Message replies
- Message forwarding
- Message editing
- Message deletion
- Typing indicators
- Delivery receipts
- Read receipts
- Online presence
- Conversation search
- Pinned conversations
- Muted conversations
- Archived conversations
- Disappearing messages
- Blocking
- Reporting
- Multi-device synchronization
- End-to-end encrypted private conversations

Use WebSockets for real-time events.

Implement reconnection, message acknowledgements, idempotency, offline queues and duplicate prevention.

### 5.8 Audio and video communication

Implement:

- Individual audio calls
- Individual video calls
- Group calls
- Incoming call notifications
- Call history
- Microphone controls
- Camera switching
- Screen sharing on supported platforms
- Network quality indicators
- Call reconnection
- Permission handling

Use WebRTC with authenticated signaling, STUN/TURN infrastructure and an appropriate SFU for scalable group calls.

Do not route all media through the primary API server.

Do not claim end-to-end encryption for calls unless the media encryption design has been implemented and independently verified.

### 5.9 Friend location sharing

Build a map experience inspired by the supplied reference.

Include:

- Friend avatars on maps
- Location-based memories
- Temporary live location sharing
- Explicit recipient selection
- Sharing expiration
- Approximate location mode
- Pause sharing
- Ghost mode
- Location permission management
- Immediate sharing revocation
- Location access indicators

Location sharing must be disabled by default.

Never expose a user's precise location publicly without explicit informed consent.

Apply additional protections to minors. Minimize location retention and prevent unauthorized background tracking.

### 5.10 User profiles

Implement:

- Profile photographs
- Cover photographs
- Biography
- Website links
- Usernames
- Followers
- Following
- Mutual connections
- Follow requests
- Public and private profiles
- Post grids
- Video grids
- Tagged content
- Collections
- Story highlights
- Pinned posts
- Profile sharing
- QR codes
- Verified account indicators
- Creator profiles
- Business profiles

### 5.11 Communities and social groups

Implement:

- Public communities
- Private communities
- Community membership
- Community feeds
- Discussion threads
- Announcement channels
- Group roles
- Moderators
- Community rules
- Events
- Membership approval
- Community reporting
- Community moderation

### 5.12 Live streaming

Implement:

- Live broadcasting
- Live comments
- Live reactions
- Guest participation
- Moderator controls
- Viewer counts
- Stream reporting
- Replay management
- Adaptive streaming
- Creator notifications

Scale broadcasting through dedicated streaming infrastructure and CDN delivery.

### 5.13 Notifications

Support:

- In-app notifications
- Push notifications
- Email notifications
- Notification preferences
- Grouped notifications
- Mention notifications
- Follow notifications
- Message notifications
- Collection updates
- Security alerts
- Quiet hours
- Do-not-disturb mode

Avoid duplicate notifications and notification spam.

### 5.14 Creator and business tools

Implement:

- Creator dashboard
- Content analytics
- Audience insights
- Engagement statistics
- Post scheduling
- Draft management
- Business profiles
- Subscription capabilities
- Monetization architecture
- Content promotion architecture

Payment features must use compliant third-party payment providers.

Never directly store raw card details.

### 5.15 Settings and privacy

Implement:

- Account settings
- Profile settings
- Appearance
- Language
- Accessibility
- Notification preferences
- Privacy controls
- Blocked accounts
- Muted accounts
- Restricted accounts
- Login history
- Active sessions
- Trusted devices
- Biometric app lock
- Two-factor authentication
- Data export
- Account deactivation
- Account deletion
- Help center
- Feedback
- Community guidelines
- Terms of service
- Privacy policy

### 5.16 Administration and moderation

Build a separate, protected administration dashboard.

Include:

- Role-based administration
- User management
- Content reports
- Moderation queues
- Spam detection
- Abuse prevention
- Account restrictions
- Appeals
- Audit logs
- System health
- Infrastructure metrics
- Feature flags
- Incident management

Administrative access must be least-privilege, audited and protected with strong MFA.

Administrators must not have unrestricted access to end-to-end encrypted private messages.

## 6. Visual design system

### 6.1 Color palette

Use the following initial design tokens:

- Obsidian: #101114
- Pure White: #FFFFFF
- Cloud: #F5F6F8
- Electric Blue: #2563EB
- Sunset Orange: #FF793F
- Violet: #8B5CF6

Create semantic tokens for:

- Background
- Surface
- Elevated surface
- Primary text
- Secondary text
- Borders
- Primary actions
- Success
- Warning
- Error
- Focus indicators

Support both light and dark themes.

### 6.2 Typography

Use Inter or Manrope.

Create consistent typography scales for:

- Display text
- Page titles
- Section titles
- Body text
- Captions
- Metadata
- Buttons

Support dynamic text sizing and international languages.

### 6.3 Layout

Use:

- Consistent spacing tokens
- Generous whitespace
- Rounded media cards
- Minimal borders
- Subtle shadows
- Content-first layouts
- Edge-to-edge imagery where appropriate
- Native safe-area handling
- Responsive breakpoints
- Minimum accessible touch targets

Avoid excessive gradients, unnecessary glassmorphism, decorative clutter and generic dashboard aesthetics.

### 6.4 Navigation

Primary navigation:

- Home
- Explore
- Create
- Chats
- Profile

Provide additional access to notifications, collections, location sharing, communities and settings through appropriate contextual navigation.

Preserve navigation state when switching tabs.

## 7. Micro-animations and interactions

Animations must feel intentional, responsive and natural.

Implement:

- Spring-based button press feedback
- Double-tap like animation
- Animated heart reactions
- Shared-element media transitions
- Smooth image expansion
- Interactive bottom sheets
- Gesture-driven navigation
- Swipe-to-reply
- Swipe-to-dismiss
- Pull-to-refresh animations
- Story progress animations
- Animated story rings
- Typing indicators
- Message entrance animations
- Skeleton loading
- Image blur-to-sharp transitions
- Animated collection cards
- Smooth masonry layout transitions
- Profile header collapse
- Bottom navigation transitions
- Floating action button expansion
- Smooth map marker transitions
- Context menu animations
- Haptic feedback
- Optimistic UI feedback
- Success and error feedback

Animation guidelines:

- Micro feedback: approximately 80–150 ms
- Standard transitions: approximately 180–300 ms
- Larger transitions: approximately 300–450 ms
- Use spring physics where appropriate.
- Prefer GPU-friendly transforms and opacity.
- Avoid blocking the main thread.
- Target smooth 60 FPS rendering on supported devices.
- Support reduced-motion preferences.
- Never make essential functionality dependent on animation.

## 8. Security and cryptographic architecture

Security must be designed into the system from the beginning.

Never implement custom cryptographic primitives.

Use maintained, audited cryptographic libraries and documented protocols.

### 8.1 Encryption standards

Implement:

- AES-256-GCM for sensitive data encryption at rest.
- TLS 1.3 for data in transit.
- RSA-3072 OAEP for asymmetric key wrapping where required.
- X25519 for supported key agreement protocols.
- Ed25519 or RSA-PSS for digital signatures.
- SHA-256 for appropriate integrity verification.
- HMAC-SHA-256 for keyed authentication.
- Argon2id for password hashing.
- Cryptographically secure random number generation.

Do not use RSA-256, MD5, SHA-1, ECB mode or insecure custom encryption.

### 8.2 Key management

Implement:

- Envelope encryption
- Separate data-encryption and key-encryption keys
- KMS or HSM integration
- Key rotation
- Key versioning
- Secure key recovery procedures
- Access-controlled key usage
- Unique nonces as required by the encryption algorithm
- Separation of keys across environments
- Encrypted backups

Never hardcode secrets or encryption keys.

### 8.3 End-to-end encryption

Private conversations must use an established, audited end-to-end encryption protocol.

Support:

- Device identity keys
- Secure session establishment
- Forward secrecy
- Post-compromise security where supported
- Device verification
- Safety-number or equivalent verification
- Encrypted attachments
- Multi-device encryption
- Secure group messaging
- Explicit encrypted-backup controls

Private message plaintext must not be accessible to backend services.

Public posts must remain available for authorized delivery, indexing and moderation while being encrypted at rest and in transit.

Clearly document which features are end-to-end encrypted and which are not.

### 8.4 Password security

- Hash passwords using Argon2id.
- Use unique cryptographically secure salts.
- Tune memory and computation parameters against deployment hardware.
- Protect password reset tokens.
- Store appropriate token hashes instead of raw sensitive tokens.
- Prevent account enumeration.
- Implement credential-stuffing protection.

Never store plaintext passwords.

### 8.5 Authentication and authorization

Implement:

- OAuth 2.0 and OpenID Connect
- Passkeys
- MFA
- Short-lived access tokens
- Refresh-token rotation
- Session revocation
- Secure HttpOnly cookies for applicable web sessions
- Native secure storage for mobile credentials
- Role-based access control
- Resource-level authorization
- Least-privilege permissions

Validate authorization for every protected resource and operation.

### 8.6 Application security

Protect against:

- SQL injection
- Cross-site scripting
- CSRF
- Broken access control
- IDOR and BOLA
- SSRF
- Credential stuffing
- Brute-force attacks
- Session hijacking
- Replay attacks
- Malicious file uploads
- Path traversal
- Mass assignment
- API abuse
- Resource exhaustion
- WebSocket abuse
- Supply-chain vulnerabilities
- DDoS attacks

Implement strict validation, request-size limits, rate limiting, quotas, secure headers, origin restrictions and safe database queries.

### 8.7 Security verification

Use:

- OWASP ASVS
- OWASP MASVS
- OWASP API Security guidance
- Threat modeling
- Dependency scanning
- Static analysis
- Dynamic security testing
- Secret scanning
- Container scanning
- Software bill of materials
- Audit logging
- Security regression testing

Never claim the system is completely secure.

Production release requires independent security review and remediation of release-blocking findings.

## 9. Performance and scalability

The system must be designed for at least 10,000 concurrent active users under a documented representative workload.

Do not confuse registered users with simultaneous active users.

### 9.1 Initial performance targets

- Concurrent active users: 10,000
- Concurrent WebSocket connections: 10,000
- Sustained API throughput target: 2,000 requests per second
- API read latency target: p95 below 200 ms
- API write latency target: p95 below 300 ms
- Online message delivery target: p95 below 500 ms
- Service availability objective: 99.9%
- Load-test error rate target: below 0.1%

Measure these targets under a defined environment, dataset, network region and traffic distribution.

Media uploads, transcoding, live streaming and video calls require separate workload-specific capacity tests.

These are acceptance targets, not guaranteed performance claims.

### 9.2 Backend optimization

Implement:

- Asynchronous Rust processing
- Database connection pooling
- Efficient database indexes
- Cursor-based pagination
- Query optimization
- Redis caching
- Distributed rate limiting
- Background job processing
- Event-driven communication
- Backpressure
- Bounded queues
- Retry policies
- Circuit breakers
- Idempotent operations
- Graceful shutdown
- Health checks
- Horizontal scaling

### 9.3 Feed architecture

Implement:

- Hybrid feed fan-out
- Cached timelines
- Asynchronous feed generation
- Cursor pagination
- Deduplication
- Personalized ranking
- Efficient high-follower account handling
- Privacy-aware feed filtering

### 9.4 Media architecture

Implement:

- Direct signed uploads to object storage
- File-type validation
- Malware scanning where plaintext is available
- Image compression
- Responsive image variants
- Thumbnail generation
- Video transcoding
- Adaptive bitrate streaming
- CDN delivery
- Upload resumption
- Storage lifecycle policies

Never send large media files through the primary API server unnecessarily.

### 9.5 Database architecture

Use PostgreSQL as the authoritative database.

Implement:

- Proper normalization
- Foreign-key constraints
- Transaction boundaries
- Appropriate indexes
- Read replicas when required
- Partitioning when justified
- Migration versioning
- Point-in-time recovery
- Encrypted backups
- Restore testing

Use Redis for ephemeral state, caching and presence, not as the sole durable source of critical records.

## 10. Database domain models

Design schemas and migrations for:

- Users
- Profiles
- User devices
- Sessions
- Authentication credentials
- Privacy settings
- Followers
- Follow requests
- Blocks
- Posts
- Post media
- Comments
- Reactions
- Bookmarks
- Hashtags
- Mentions
- Stories
- Story views
- Highlights
- Short videos
- Collections
- Collection members
- Collection media
- Conversations
- Conversation members
- Encrypted messages
- Message receipts
- Encryption device keys
- Calls
- Location-sharing grants
- Notifications
- Communities
- Community members
- Events
- Reports
- Moderation actions
- Audit logs
- Creator analytics
- Feature flags
- Background jobs
- Transactional outbox events

Include ownership, access policies, lifecycle states, timestamps, deletion behavior and indexes.

Generate an entity-relationship diagram.

## 11. API design

Create versioned APIs under /api/v1.

Organize endpoints by:

- Authentication
- Users
- Profiles
- Relationships
- Feed
- Posts
- Comments
- Reactions
- Stories
- Videos
- Collections
- Messages
- Conversations
- Calls
- Locations
- Notifications
- Search
- Communities
- Media
- Settings
- Moderation
- Administration

Generate OpenAPI documentation and TypeScript API clients.

Implement consistent error responses, pagination, validation, request identifiers and idempotency where required.

## 12. Repository architecture

Create a maintainable monorepo with:

- apps/mobile
- apps/web
- apps/admin
- packages/ui
- packages/design-tokens
- packages/api-client
- packages/types
- packages/config
- backend/crates/api
- backend/crates/auth
- backend/crates/users
- backend/crates/feed
- backend/crates/social
- backend/crates/messaging
- backend/crates/media
- backend/crates/security
- backend/crates/notifications
- backend/crates/moderation
- backend/crates/database
- backend/crates/workers
- infrastructure/docker
- infrastructure/kubernetes
- infrastructure/terraform
- tests/e2e
- tests/load
- tests/security
- tests/visual
- docs
- scripts

Keep shared API contracts synchronized.

Avoid duplicated business logic.

## 13. Autonomous development and self-correction loop

Operate as an iterative engineering agent.

Do not stop after the first implementation.

### 13.1 Initial planning

Before writing production code:

1. Inspect the existing repository.
2. Analyze the reference image.
3. Identify available tools and execution capabilities.
4. Create requirements documentation.
5. Create the architecture specification.
6. Create a threat model.
7. Create a dependency-aware implementation plan.
8. Define measurable acceptance criteria.
9. Create a persistent progress tracker.

### 13.2 Mandatory development loop

For every feature or implementation phase:

1. Analyze requirements.
2. Define acceptance criteria.
3. Implement the feature.
4. Compile the code.
5. Run formatting and linting.
6. Run type checking.
7. Run unit tests.
8. Run integration tests.
9. Run end-to-end tests.
10. Run applicable security checks.
11. Run the application.
12. Capture screenshots.
13. Compare screenshots against the reference.
14. Identify functional and visual differences.
15. Diagnose root causes.
16. Apply focused corrections.
17. Run regression tests.
18. Re-evaluate acceptance criteria.
19. Repeat until the feature passes or a genuine blocker is reached.
20. Record evidence and proceed to the next phase.

Never mark a feature complete solely because source code exists.

### 13.3 Visual correction loop

For every reference-based screen:

- Render the implemented screen at a comparable viewport.
- Capture an actual screenshot.
- Compare layout proportions.
- Compare spacing.
- Compare typography.
- Compare colors.
- Compare component shapes.
- Compare navigation placement.
- Compare image positioning.
- Evaluate visual hierarchy.
- Test light and dark appearances.
- Test multiple screen sizes.
- Fix discrepancies.
- Capture a new screenshot.
- Repeat visual regression testing.

Use structural comparisons and screenshot-difference tools where appropriate.

A visual similarity score must not replace human review.

Do not invent a pixel-match percentage when the source image or test environment does not support reliable measurement.

### 13.4 Failure handling

Do not enter an uncontrolled infinite loop.

Use configurable retry limits, time budgets and resource budgets.

If repeated attempts fail:

- Identify the root cause.
- Try a justified alternative.
- Preserve working code.
- Document the blocker.
- Request required credentials, decisions or external resources.
- Continue independent tasks where possible.

Never fabricate successful test results, screenshots, security reports or deployment results.

### 13.5 Persistent development state

Maintain:

- AGENTS.md
- REQUIREMENTS.md
- ARCHITECTURE.md
- DESIGN_SYSTEM.md
- SECURITY.md
- THREAT_MODEL.md
- IMPLEMENTATION_PLAN.md
- PROGRESS.md
- TEST_REPORT.md
- PERFORMANCE_REPORT.md
- VISUAL_QA.md
- BLOCKERS.md
- CHANGELOG.md

Update these documents after meaningful implementation changes.

Use them to resume work accurately across coding-agent sessions.

## 14. Automated testing

Implement:

### Backend tests

- Rust unit tests
- Integration tests
- Database tests
- Authorization tests
- Concurrency tests
- Transaction tests
- WebSocket tests
- Cryptographic integration tests

### Frontend tests

- Component tests
- Interaction tests
- Navigation tests
- Accessibility tests
- Responsive layout tests
- Theme tests
- Error-state tests

### End-to-end tests

Use Playwright for web and Maestro or an equivalent mobile testing framework.

Test complete user journeys from registration through posting, following, messaging, collections, privacy settings and account deletion.

### Load tests

Use k6 or equivalent tooling.

Test progressive concurrency levels:

- 100 users
- 500 users
- 1,000 users
- 2,500 users
- 5,000 users
- 10,000 users

Include ramp-up, sustained load, spike, soak and recovery scenarios.

Capture throughput, p50, p95, p99, error rates, CPU, memory, database connections, queue depth and network utilization.

Do not claim support for 10,000 concurrent users until the representative load tests pass.

## 15. Accessibility and user safety

Target WCAG 2.2 AA for applicable interfaces.

Support:

- Screen readers
- Keyboard navigation
- Accessible focus indicators
- Sufficient color contrast
- Dynamic text sizing
- Reduced motion
- Accessible touch targets
- Alternative text
- Video captions
- Accessible form errors

Implement user safety controls, age-appropriate defaults, reporting, blocking, harassment prevention, content moderation and recommendation controls.

Avoid manipulative engagement patterns.

Support applicable privacy and child-safety obligations, including jurisdiction-specific requirements, subject to qualified legal review.

## 16. Deployment and operations

Implement:

- Local Docker Compose environment
- Development environment
- Staging environment
- Production environment
- CI/CD pipelines
- Automated migrations
- Infrastructure as code
- Health and readiness probes
- Horizontal autoscaling
- Rolling deployments
- Deployment rollback
- Secrets management
- Centralized logs
- Distributed tracing
- Performance dashboards
- Alerting
- Backup automation
- Disaster recovery documentation

Never deploy to a paid service or expose a production environment without the required authorization.

## 17. Implementation phases

Phase 1: Repository, architecture, design system and infrastructure.

Phase 2: Authentication, onboarding, profiles and privacy.

Phase 3: Feed, posts, comments, reactions and relationships.

Phase 4: Explore, search and collaborative collections.

Phase 5: Real-time messaging and end-to-end encryption.

Phase 6: Stories, short-form videos and media processing.

Phase 7: Friend location sharing, communities and events.

Phase 8: Audio calls, video calls and live streaming.

Phase 9: Creator tools, moderation and administration.

Phase 10: Security hardening, visual regression and accessibility.

Phase 11: Performance optimization and 10,000-user load testing.

Phase 12: Deployment preparation, operational documentation and release review.

Complete and verify each phase before treating dependent features as production-ready.

## 18. Definition of done

A feature is complete only when:

- Its required functionality works.
- The frontend is connected to real backend functionality.
- The implementation follows the design system.
- Required loading, empty, error and offline states exist.
- Authorization is verified.
- Relevant automated tests pass.
- Accessibility requirements are addressed.
- Performance is measured.
- Documentation is updated.
- Known limitations are recorded.

The entire project is production-ready only after all release-blocking requirements are satisfied, security findings are remediated, capacity targets are verified and deployment procedures are tested.

## 19. Strict engineering rules

- No placeholder functionality in completed features.
- No fake API responses presented as production behavior.
- No hardcoded credentials.
- No exposed secrets.
- No insecure cryptographic shortcuts.
- No ignored compilation failures.
- No unnecessary TypeScript any types.
- No suppressed errors merely to make tests pass.
- No unauthorized data access.
- No hidden location tracking.
- No fabricated benchmarks.
- No fabricated test results.
- No misleading security guarantees.
- No unnecessary dependency complexity.
- No destructive repository changes without justification.
- No uncontrolled infinite development loops.

Use mock data only in clearly identified development and testing environments.

## 20. Final execution instruction

Begin by inspecting the repository and supplied design reference.

Create the implementation plan, architecture, design system, security model and acceptance criteria.

Then begin implementing Phase 1.

Work through the development phases using the mandatory implementation, testing, visual comparison and correction loop.

When tools are available, execute commands, inspect real outputs and fix verified issues.

Do not merely explain how to build OI. Build the application incrementally and provide verifiable evidence of progress.

If execution limits prevent completion, save the exact project state and remaining tasks so the next session can continue without losing progress.

The final objective is a functional, visually polished, secure-by-design, scalable and maintainable social media platform named OI.
