# Phase 3 — relationships and feed

Planning is underway. The implementation gate remains the verified Phase 2 exit criteria.

## Implementation order

1. **Relationship and privacy rules.** Model follows, private follow requests, blocks, and mutes. Define which changes remove visibility immediately. Enforce account and content visibility in the Rust API.
2. **Posts and interactions.** Add post create, edit, archive, and delete. Add reactions, comments, and bookmarks with owner checks and safe retry behavior. Reuse the media and sharing boundaries from the master specification.
3. **Feed reads.** Start with a reverse chronological following feed and a stable cursor that includes a unique tie breaker. Apply privacy checks during every read. Separate ranking and cached timelines so those additions retain the same access rules.
4. **Web and mobile.** Connect real API responses to feed and relationship screens. Cover loading, empty, error, and reconnect states. Compare the layouts to the feed and profile reference screens.

## Acceptance checks

- A private account requires an accepted request before followers can see its restricted content. Revocation and blocking remove access from later requests, including cached feed pages.
- Repeated writes and cursor requests do not create duplicate reactions or duplicate cards. Equal timestamps retain their order, and list queries honor bounds.
- Unauthorized accounts cannot edit or delete another account’s post or comment. Tests cover muted accounts, blocked accounts, removed posts, and stale references.
- Run database and API integration checks, then browser and native interaction, accessibility, and responsive checks. Measure feed query cost before introducing fan-out and caches. Keep session and profile checks in the phase regression suite.
