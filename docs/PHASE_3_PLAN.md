# Phase 3 — relationships and feed

Phase 3 implementation has started at the project owner’s direction. Phase 2 acceptance stays open and its dependencies remain tracked.

The owner has directed current work toward backend and system implementation. Client work remains outside the current scope.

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
- The exact-username lookup remains public-only. When a profile is visible, the response identifies the viewer's own profile and outgoing follow state. The web profile offers Follow, Unfollow, or Cancel request according to that state. Direct post reads and the following feed use accepted follows for private accounts. Private-profile request entry, incoming-request screens, and relationship abuse controls remain open.

## Mute rules

- Mutes are private and directional. The owner can mute a public account or a private account they follow with approval, provided the target is active, verified, and unblocked in either direction.
- Every Following page filters the caller’s muted accounts. Mutes preserve follows and direct-post permissions.
- The owner can list up to 50 currently discoverable muted usernames per page. A block or loss of follower approval hides the account from this list while retaining the preference. Unmute by exact username remains available. Mutations acknowledge valid usernames uniformly.

## Text post rules

- Posts require a signed-in account. The first slice supports up to 2,000 trimmed Unicode characters. A client request UUID is scoped to the author. Replaying it returns the current post without replacing the body.
- Signed-in readers can see active posts from public authors or private authors they follow with approval. A block in either direction denies access. Owner-only edits apply to active posts. Archived posts remain readable by their author and can be restored.
- Deleting a post clears its body and leaves a record that prevents duplicate creation on retry. Posts and their request IDs follow the author's account deletion lifecycle. Editing and lifecycle controls in clients, media, and bookmarks remain open.

## Post reaction rules

- `GET /api/v1/posts/{post_id}/reactions` returns per-kind totals and the caller’s reaction for an active, visible post. Totals include only active verified reactors who can still see the post and are unblocked in both directions with the caller. No reactor identities are returned.
- `PUT` replaces the caller’s reaction with one of `like`, `love`, `laugh`, or `celebrate`. A caller has one reaction per post, including after concurrent retries. `DELETE` removes the caller’s reaction and returns a generic acknowledgement, including after access is revoked.
- Archive hides reactions until restore. Post deletion clears all reaction rows in the same transaction as redacting the body. A mute applies to feed delivery and preserves direct-post permissions.

## Comment and reply rules

- Comments use `/api/v1/posts/{post_id}/comments`. List top-level comments or direct replies using `parent_id`. Read order is ascending creation time with comment ID as the tie-breaker. Pages default to 20 and are capped at 50.
- A reply belongs to its parent’s post. The API supports seven reply levels beneath a root and checks the visibility of every ancestor before listing or writing in a branch.
- Creates use a request UUID scoped to the author and post. A retry returns the existing comment ID. Only the author can edit or remove a comment. Editing requires active post and thread access. The author can remove the comment after losing access.
- A deleted comment keeps its position in the thread with its body and author hidden. Existing replies can still be read when authorized. New replies require an active parent. Hard account deletion anonymizes its comments on other posts. Post deletion clears all its comments.

## Chronological following feed

- `GET /api/v1/feed/following` returns the viewer’s own active posts and active posts from approved follows, newest first. Pending requests and unfollowed public authors are outside this feed.
- Each page rechecks active verified authors, existing accepted follows, and blocks in both directions. Archived and deleted posts are excluded. Pages are noncacheable.
- The cursor records the creation time at microsecond precision and the post ID used to break ties. Continue with the returned cursor even if the boundary post has since been archived or removed. The default page size is 20 and the maximum is 50.
- The responsive web Following page reads the authenticated feed and offers a text composer on the latest page. The composer keeps its request UUID when retrying the same draft. Collections and Account link to the page.
- Native feed and relationship screens, ranking, caching, and representative load measurement remain open.
