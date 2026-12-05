# Phase 3 — relationships and feed

Phase 3 implementation has started at the project owner’s direction. Phase 2 acceptance stays open and its dependencies remain tracked.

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

## Follow and request rules

- A single directed row represents each pair. A follow of an active public account is immediately accepted. A follow of an active private account stays pending until the recipient accepts it. Visibility changes preserve existing follows and pending requests. A repeated request does not silently approve an existing pending request.
- Mutation acknowledgements do not disclose whether a target exists, is private, is blocked, or has a request. Only the recipient can list or decide incoming requests. Sending a request allows the recipient to see the requester’s username in that inbox. Pages are limited to 50 usernames.
- The requester may cancel a pending request or unfollow. The recipient may reject a pending request or remove an accepted follower. A block deletes both directions of the relationship in the same transaction. Unblocking leaves the relationship absent.
- The existing exact-username public-profile lookup remains public-only. The follow API is a prerequisite for private post delivery. Post reading, feed visibility, follow clients, mutes, and relationship abuse controls remain open.
