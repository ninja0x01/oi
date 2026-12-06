# Visual QA log

## Phase 3 profile and Following layout

- Compared browser captures at 390×844 and 1280×720 with the profile and main-feed reference panels. The redesigned profile centers the avatar, name, bio, and live Follow action on an obsidian surface with a cobalt accent. The feed uses compact author rows and near-edge-to-edge content at phone widths. Navigation moves to the bottom on phones, and the composer opens on demand.
- The first phone capture showed a light browser scrollbar in the dark feed and a weak profile title. Set the root color scheme for these routes and increased the profile title weight, then recaptured both layouts. The final dark-mode feed and profile fit their viewport widths. The light variant was not visually exercised in this browser session.
- The reference's profile photos and grid, feed photography, stories, and post action row still need their corresponding features. The available browser sample content is seeded in a disposable database.

## Web Following feed

- Compared the populated page at 1280×720 and 390×844 with the composite board's main feed. The web layout uses stacked light cards, circular identity markers, compact author and date rows, and the OI logo's paper and cobalt palette. This release uses text cards and a composer. Stories, media, and social actions are future features.
- The first browser pass showed author links that led to a lookup restricted to public profiles. Replaced the links with visible handles and recaptured both layouts. A new post appeared at the top and persisted after reload. At 390 pixels the document width matched the viewport, and the composer and Post control remained visible.

## Web profile lookup

- Captured the final result at 1280×720 and 390×844. The composite profile reference uses a centered circular avatar and a compact identity group. The web lookup uses that hierarchy with an initial as the avatar and the supplied OI logo’s warm paper and cobalt palette. The media and social-action areas still require their underlying features.
- Consecutive lookups initially exposed duplicate form controls. Replaced the client navigation form with a standard GET form and confirmed one input and one submit action on the final screens. Verified keyboard submission, invalid and missing results, and the signed-out state. The phone layout fit without horizontal overflow.

## Signup age confirmation

- Compared desktop and 390×844 captures with the supplied authentication concept and OI mark. The added checkbox sits above the existing cobalt pill on the warm paper surface. The phone capture shows the heading, form, primary action, and sign-in link without horizontal overflow.
- Confirmed that the browser exposes the named checkbox, Space toggles it, and the focused control has a visible outline. The browser exposes an unchecked declaration as a missing required field. HTTP regression exercised the submission path.

## Web blocked account settings

- Captured the populated settings page at 1280×720 and 390×844. The composite board's settings screen shows grouped rows on a light surface. The web adaptation uses a grouped block list, the supplied OI logo, and the brand's cobalt actions. The board has no dedicated block screen.
- Initially the username field kept a red browser validation border after the successful request cleared it. Confirmed both final screenshots show a neutral border after success, and an empty submission still announces an error. The phone capture fits without horizontal overflow. Unblocking removed the row and the empty list persisted after reload.

## Web password recovery

- Reviewed reset request and code entry at 1280×720 and 390×844. The forms extend the supplied authentication reference with the same warm paper, cobalt primary action, centered type, and animated OI mark.
- Checked visible input labels, no horizontal overflow on the phone request form, and the retry action retaining the entered email and focusing the request heading. The final credential submission was checked in the HTTP integration.

## Particle assembly and active devices

- Reloaded signup and captured the logo starting as scattered cobalt particles and settling into the supplied OI mark. Checked the settled layout at phone width against the auth composition. Motion runs once before the artwork becomes still.
- Reviewed the active devices page at desktop and phone widths. The layout follows the reference’s grouped settings rows with a clear current-device label and a separate sign-out action for other sessions. The browser showed the sign-out status and retained the updated list after reload.

## Reference inspection
- File: `docs/references/welcome page.png` (1920×1080 composite board).
- Inspected all nine labeled screens: collection welcome/list, friend location map, chats, explore masonry, profile, settings, and main feed.
- Directly observed characteristics and proposed tokens are recorded separately in `DESIGN_SYSTEM.md`.

## Earlier placeholder review
- The initial editorial root route was captured in Chrome at 1536×817 desktop and 390×844 mobile emulation.
- Layout reflowed at the mobile breakpoint and had no device frame. `/favicon.ico` returned 404; added `apps/web/src/app/icon.svg`, rebuilt, and confirmed a clear console after reload.
- This was not a match against one of the reference app screens; no similarity claim or screenshot artifact was recorded.

## Current collection screens
- Replaced the placeholder with a responsive collection welcome screen based on the composite board. Its create dialog adds a collection to the in-memory list; the list layout is based on the companion collection exploration screen. It includes photo-inspired card artwork, collection metadata, collaborator labels, compact navigation, and a create-collection dialog.
- Captured the desktop layout at 1536×817 and mobile welcome/list layouts at 390×844. Compared them qualitatively against the collection screens in the composite reference.
- Initial comparison found the mobile create control centered in the bottom bar and the welcome page taller than the viewport. Moved the dark create button to the lower right, grouped navigation icons on the left, and reduced the mobile welcome minimum height. The final phone capture fits without a vertical scrollbar.
- Exercised the create flow in the browser: the welcome action opens the dialog, entering “Summer by the sea” and submitting switches to the collection list, and the close button dismisses the dialog. This state is in-memory and resets on reload.
- The reference uses travel photography; current art uses CSS illustrations. The top “Collections” heading is also an adaptation for the responsive web screen. These differences remain open for a later visual asset pass. No pixel score is warranted.
- Current implementation checks: web typecheck/lint and production build pass. Rust checks pass separately (see `TEST_REPORT.md`). Screenshots were visually inspected in the browser but not saved as repository artifacts; browser console logs were not directly captured for this pass.

## Signup and verification interface
- Ran the Next.js dev server and loaded `/signup` in the in-app browser. Inspected final 1264×704 and narrower 753×660 viewport captures: the calm pale green editorial panel, paired form panel, field labels, and primary action are readable; no horizontal overflow was visible, with vertical page scrolling. The h1 wraps over three short lines at the narrower desktop/tablet viewport.
- This auth screen is an extension of the observed OI palette and rounded editorial language; the reference board has no sign-up screen for direct comparison. Browser viewport controls for a 390px mobile capture were unavailable in this pass, so mobile visual QA remains open. No screenshot file was persisted.
- Signup and verification UI is wired to the same-origin API rewrite. Browser form submission and real email delivery were not exercised because the API/database/SMTP stack is not running in this UI preview. See `TEST_REPORT.md` for the exact checks and limitations.

## Required next visual pass
Use real local travel imagery or approved image assets to replace the CSS artwork; then repeat desktop/mobile comparisons. Inspect browser console logs, add theme and accessibility checks, and cover additional viewport widths.

## Web sign-in and signup follow-up

- Captured desktop sign-in at 1280×720 and phone sign-in, signed-out account, and signup at 390×844. The authentication pages extend the reference’s pale surfaces, rounded controls, and blue collection action. The account entry borrows the settings screen’s light grouping.
- The first phone signup screenshot showed the card illustration crossing the intro copy. Narrowed the copy and moved the artwork down and right. The repeat capture showed both text blocks clear of the artwork and the submit button visible. Vertical scrolling remains available.
- The browser exposed the sign-in heading, linked signup entry, and both field labels in its accessibility tree. Captured signed-in account settings at 1280×720 and 390×844 in a later pass. The rounded panel and grouped profile controls extend the reference settings screen. The phone layout showed both actions. The shorter desktop viewport scrolls to the bottom controls. Saved a display name and verified persistence after reload. The verification state, dark theme, and full accessibility checks remain open. Screenshots were inspected in the browser.

## Branded auth and shared palette

- Compared the supplied auth composition and logo with the new welcome, sign-in, signup, and verification renders. The phone welcome uses a top logo badge, logo-shaped particles, centered copy, and stacked pills, with navy and warm paper taken from the brand palette.
- Reviewed the first 390×844 capture and moved the welcome copy and actions up to better match the reference. A later desktop capture exposed a small scrollbar on the welcome screen. Reduced the minimum illustration space and recaptured at 1280×720 and 390×844. The final 390×844 welcome fits without scrolling.
- Captured the final sign-in and signup forms and the collections and account headers at 390×844. Also reviewed desktop signup, the generated browser icon, and the signup layout at 320×640. The narrow layout scrolls vertically without horizontal overflow.
- Inspected verification and resend against the disposable stack. Real provider delivery was outside this check. The Android export contains the logo asset. A native device or emulator screenshot remains pending. Browser screenshots were inspected in the browser.

## Warm paper palette follow-up

- Compared the rendered welcome screen at 1280×720 and the sign-in and signup forms at 390×844 with the supplied logo. The browser reported exact paper `#EDECE8` and cobalt `#004AAD` for the auth background and primary action. The desktop welcome fits without overflow.
- The first phone capture showed a subtle field border. Darkened it to `#75849A` and repeated the capture with keyboard focus on the password field. The input border contrasts 3.22:1 against warm paper and 3.61:1 against the field surface.
- Reviewed the collection welcome, create dialog, newly created local collection, and account entry at 390×844. They carry the same cobalt actions and warm paper surfaces. The native welcome uses the shared tokens and passed TypeScript checking. Native device appearance remains pending.
