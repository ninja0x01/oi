# OI design system and reference analysis

## Source and confidence
Inspected the entire `docs/references/welcome page.png` (1920×1080 composite board). It contains nine labeled screens; component measurements below are qualitative because the board embeds phone mockups at different sizes. The reference guides visual character, while the project prompt supplies the authoritative semantic palette and accessibility requirements.

## Directly observed
- Collections welcome and collection list: pale cool backgrounds, centered editorial content, overlapping rounded travel photos, bold concise headings, bright blue pill action, compact bottom navigation and a floating dark create control.
- Friend map: light map canvas, photo/map cards, circular avatars, restrained map controls and bottom navigation.
- Individual chat: white background, centered contact identity, quiet timestamp, soft neutral incoming bubbles and saturated orange outgoing bubbles.
- Advanced chat: dark full-screen conversation with compact media, message reactions, gallery and call controls.
- Explore: dense asymmetric photo masonry, large rounded imagery, dark presentation in the tall reference screen.
- Profile: dark surface, centered identity and counts, high-contrast follow/message actions, image grid.
- Settings: light background, grouped rows, subtle separators, simple icons, clear toggles.
- Feed: light, edge-to-edge content card, compact author metadata and action row, story/avatar strip, persistent bottom navigation.
- Across screens: generous whitespace, rounded media, photography-led hierarchy, restrained borders, native-feeling controls. Device frames in the board are reference presentation and must not be rendered inside the app.

### Authentication reference

The separate, locally supplied `log_in_sign_up.jpeg` shows a near-black screen with a small round mark at the top, a sparse white particle illustration through the middle, and a lower content group. That group uses a large centered heading and two full-width pills, with a white primary action and a charcoal secondary action.

The supplied `OI.png` shows a cobalt mark on a warm paper background. Its most common solid colors are cobalt `#004AAD` and paper `#EDECE8`.

## Required base tokens from specification
Obsidian `#101114`; white `#FFFFFF`; cloud `#F5F6F8`; electric blue `#2563EB`; sunset orange `#FF793F`; violet `#8B5CF6`. Semantic light/dark tokens must cover background, surface/elevated surface, primary/secondary text, border, action, success, warning, error, and focus. Exact semantic mapping is a proposed implementation decision, not directly measured from every reference screen.

## Proposed foundations
- Warm paper `#EDECE8` is the page background across auth, collections, account settings, and the native welcome. The logo’s cobalt `#004AAD` is used for auth headings, primary actions, focus indicators, and links. Cobalt particles trace the supplied logo’s silhouette. The auth screens preserve the reference’s centered composition and pill buttons. The web headers, browser icon, native welcome, and Expo icon configuration use the supplied artwork.
- Auth fields use light surfaces with a defined border. Secondary actions use an outline or a pale tint. The collections placeholder illustrations use coordinated blue and sand tones.
- The welcome screen opens email sign-in or registration. Email entry and verification reuse the same layout with a shorter illustration so inputs fit at phone widths. Phone and Apple sign-in remain Phase 2 provider work.
- Typeface: Inter (fallback system sans); verify licensed/distributed font assets before shipping.
- Spacing: 4px base rhythm; 8/12/16/24/32/48px common steps.
- Radius: 12px controls, 18px cards, full pill actions; validate against screenshot renders.
- Motion: respect reduced motion; 80–150ms feedback and 180–300ms standard transitions as prompt targets.
- Responsive layouts: content-first; preserve comfortable touch targets and safe areas; no artificial device frame.
- Theme: semantic tokens for light/dark/system, with contrast verification pending actual UI components.

## Screen implementation order
1. Collections welcome/list (signature feature and most distinctive reference) — implemented for web with an in-memory create flow and qualitatively compared at desktop/mobile sizes; local travel imagery and persistent data remain open.
2. Main feed; explore masonry.
3. Profile and settings.
4. Chat variants.
5. Location map only after privacy grants and permissions are implemented; mock map composition is not location functionality.

### Phase 3 web profile and Following layout

- Use a compact branded header and a bottom navigation bar at phone widths. The web links lead to Following, Collections, Profiles, and Account.
- Put the real posts first in the Following hierarchy. Keep the composer behind a Write a post disclosure and use compact author rows above the text.
- Place the profile identity on an obsidian surface with a centered avatar, display name, handle, biography, and a cobalt relationship action. Search remains the entry point when a username has not been selected.

## Visual QA protocol
Capture reference-like viewport sizes, inspect screenshots against layout, spacing, typography, color, shape, imagery, hierarchy and navigation, and test themes and responsive widths. Save observations and corrections in `VISUAL_QA.md`. The current collection screens were qualitatively compared; screenshots are not persisted and no similarity score is reported.

The auth logo particles gather once into the supplied mark over 1.85 seconds. The finished mark remains still. Reduced-motion settings display the finished mark immediately.
