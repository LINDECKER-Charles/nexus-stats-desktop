# Nexus Mods design reference

Visual reference for this unofficial companion app. It records the values Nexus Mods uses today and how to reuse them.
The app is not affiliated with Nexus Mods: do not ship its logo, wordmark, diamond illustrations or game artwork.

## How to read this document

| Mark | Source |
|---|---|
| none | Read from computed styles or stylesheets on nexusmods.com, December 2026 |
| (Vortex) | Published stylesheet value from the public `Nexus-Mods/Vortex` repository, which uses the same token system |
| (inferred) | Not measured: a recommendation or a reading from a screenshot |

Pages measured: home, mod list, empty mod search, mod page (description and stats tabs), public profile. Viewport 1650 px wide
(1426 px for the empty search and the ranked list). The header and home page are the signed-in versions.
Vortex is licensed GPL-3.0. Only design values were noted here; do not copy its CSS or components into this repository.

**Two generations coexist on the site.** Home, mod list and profile use the current token system. The mod page body still
uses an older stylesheet (orange `#d98f40`, square tabs, light grey tags). **Follow the current system.** The older one is
documented only where it is the sole reference: the stats strip and the statistics chart.

The base unit is `4px` (`--spacing: .25rem`). Borders are `1px`.

---

## 1. Colours

### 1.1 Surfaces

| App token | Value | Nexus token | Use |
|---|---|---|---|
| `--nsd-surface-base` | `#0f0f10` | `surface-base` | Page, header |
| `--nsd-surface-low` | `#1d1d21` | `surface-low` | Menus, modals, checkbox, table background |
| `--nsd-surface-mid` | `#29292e` | `surface-mid` | Cards, panels, dropdowns |
| `--nsd-surface-high` | `#3e3e47` | `surface-high` | Card footer, active count badge, toast |
| `--nsd-surface-inverted` | `#fafafa` | `surface-inverted` | Rare light surface |
| `--nsd-surface-translucent-low` | `rgb(255 255 255 / 5%)` | `surface-translucent-low` | Stat tile, image placeholder |
| `--nsd-surface-translucent-mid` | `rgb(255 255 255 / 10%)` | `surface-translucent-mid` | Select button, row hover, skeleton |
| `--nsd-surface-translucent-high` | `rgb(255 255 255 / 20%)` | `surface-translucent-high` (Vortex) | Strong translucent layer |
| `--nsd-field` | `rgb(0 0 0 / 40%)` | `translucent-dark-400` | Text field, search |
| `--nsd-scrim` | `rgb(0 0 0 / 60%)` | `translucent-dark-600` | Modal backdrop |
| `--nsd-hover-overlay` | `rgb(255 255 255 / 20%)` | `translucent-200` | Overlay on hovered buttons |

### 1.2 Strokes

| App token | Value | Nexus token | Use |
|---|---|---|---|
| `--nsd-stroke-weak` | `rgb(255 255 255 / 10%)` | `stroke-weak` | Header rule, dividers inside cards |
| `--nsd-stroke-subdued` | `rgb(255 255 255 / 20%)` | `stroke-subdued` | Fields, chips, tab baseline |
| `--nsd-stroke-moderate` | `rgb(255 255 255 / 30%)` | `stroke-moderate` | Secondary button, field hover |
| `--nsd-stroke-strong` | `rgb(255 255 255 / 60%)` | `stroke-strong` | Hovered secondary button, focused field |

### 1.3 Text

| App token | Value | Nexus token | Use | Contrast on base / mid |
|---|---|---|---|---|
| `--nsd-text-strong` | `#f4f4f5` | `neutral-strong` | Titles, values | 17.4 / 13.2 |
| `--nsd-text-moderate` | `#d4d4d8` | `neutral-moderate` | Body, card title, button label | 13.0 / 9.8 |
| `--nsd-text-subdued` | `#a1a1aa` | `neutral-subdued` | Metadata, placeholder, inactive tab | 7.5 / 5.6 |
| `--nsd-text-weak` | `#71717a` | `neutral-weak` | Disabled or decorative only | 4.0 / 3.0 |
| `--nsd-text-inverted` | `#0f0f10` | `neutral-inverted` | Text on orange or on light fills | 8.5 on orange |
| `--nsd-text-translucent-strong` | `rgb(255 255 255 / 95%)` | `translucent-strong` | Stat tile value | |
| `--nsd-text-translucent-moderate` | `rgb(255 255 255 / 70%)` | `translucent-moderate` | Breadcrumb link, search icon | |
| `--nsd-text-translucent-subdued` | `rgb(255 255 255 / 50%)` | `translucent-subdued` | Stat tile label, table header | |
| `--nsd-text-translucent-weak` | `rgb(255 255 255 / 40%)` | `translucent-weak` | Empty state text | |

Contrast ratios are calculated. `text-weak` fails WCAG AA for body text on every surface, and `translucent-weak` on base is 3.8:1.

### 1.4 Brand and roles

| App token | Value | Nexus token | Use |
|---|---|---|---|
| `--nsd-primary` | `#fb923c` | `primary-moderate` | Primary button, active tab underline, rank block, link |
| `--nsd-primary-strong` | `#fdba74` | `primary-strong` | Hovered orange link, header Upload border |
| `--nsd-primary-subdued` | `#f97316` | `primary-subdued` | Deeper accent |
| `--nsd-primary-weak` | `#c2410c` | `primary-weak` (Vortex) | Darkest accent |
| `--nsd-primary-hover` | `#fca863` | none | Flat equivalent of `primary` plus the 20% white overlay (calculated) |
| `--nsd-primary-pressed` | `#f97316` | none | (inferred) Nexus defines no separate pressed style |
| `--nsd-creator` | `#2dd4bf` | `creator-strong` | Mod Author badge text and icon |
| `--nsd-creator-bg` | `rgb(13 148 136 / 20%)` | `creator-moderate/20` | Mod Author badge fill |
| `--nsd-premium` | `#7c3aed` | `premium-moderate` | Premium pill fill |
| `--nsd-premium-strong` | `#c4b5fd` | `premium-strong` | Premium text |
| `--nsd-focus` | `#3b82f6` | `focus-subdued` | Focus ring, always blue |

Secondary is not a hue. It is a neutral outline: `text-moderate` on transparent with `stroke-moderate`.

### 1.5 States

| State | weak | subdued | moderate | strong | Pill background |
|---|---|---|---|---|---|
| Info `--nsd-info-*` | `#1d4ed8` | `#3b82f6` | `#60a5fa` | `#93c5fd` | `#1e3a8a` |
| Success `--nsd-success-*` | `#166534` | `#16a34a` | `#22c55e` | `#86efac` | `#14532d` |
| Warning `--nsd-warning-*` | `#ca8a04` | `#facc15` | `#fde047` | `#fef08a` | `#713f12` |
| Danger `--nsd-danger-*` | `#991b1b` | `#dc2626` | `#ef4444` | `#f87171` | `#7f1d1d` |

`subdued` for info, success and danger, and `weak` for warning, come from Vortex. Use `strong` for text and icons on dark
surfaces. The danger pill uses `#fecaca` text.

### 1.6 Neutral ramp

| 50 | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 950 |
|---|---|---|---|---|---|---|---|---|---|---|
| `#fafafa` | `#f4f4f5` | `#e4e4e7` | `#d4d4d8` | `#a1a1aa` | `#71717a` | `#52525b` | `#3e3e47` | `#29292e` | `#1d1d21` | `#0f0f10` |

700 to 950 are Nexus-specific; the lighter steps match the Tailwind zinc scale.

### 1.7 Chart

Series colours of the site's own "Mod Download History" chart (older stylesheet):

| App token | Value | Series | Mark |
|---|---|---|---|
| `--nsd-chart-downloads` | `#57a5cc` | Downloads | 2 px line, 75% area fill |
| `--nsd-chart-endorsements` | `#90ed7d` | Endorsements, on a second axis | 2 px line |
| `--nsd-chart-views` | `#daa520` | Page views | 2 px line |
| `--nsd-chart-grid` | `rgb(255 255 255 / 10%)` (inferred) | Grid | Site: `#666666`, 1 px |
| `--nsd-chart-axis-text` | `#a1a1aa` (inferred) | Axis labels | Site: `#cecece`, 10.8 px, Lucida Grande |

The chart itself is dated: Lucida labels, overlapping red flags, dual axis. Keep the three series colours, set text in Inter,
lower the area fill to about 20% (inferred), and prefer one small chart per metric to a dual axis (inferred).

---

## 2. Typography

### 2.1 Fonts

| Role | Family | Weights | Licence and package |
|---|---|---|---|
| Everything | **Inter** | 400, 600 (700 is declared but rarely used) | SIL OFL 1.1, `@fontsource-variable/inter` 6.0.0 |
| Code | `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace` | 400 | System fonts |

Stack: `"Inter Variable", "Inter", ui-sans-serif, system-ui, sans-serif`. The OFL allows bundling with the app if the licence
text ships with it. Roboto, Bebas Neue and Montserrat are **not** part of the current system (Roboto and a Bebas Neue file
load only on the older mod page). Almendra, Cinzel, Nunito and Bagel Fat One serve event pages only.

### 2.2 Scale

| App token | Size / line | Weight | Tracking | Use |
|---|---|---|---|---|
| `--nsd-heading-xl` | 48 / 48 | 600 | -0.025em | Rare |
| `--nsd-heading-lg` | 36 / 40 | 600 | -0.025em | Page title, profile name |
| `--nsd-heading-md` | 30 / 36 | 600 | 0 | Page title on narrow screens, probably below 768 px (inferred) |
| `--nsd-heading-sm` | 24 / 32 | 600 | 0 | Section or panel title |
| `--nsd-heading-xs` | 18 / 28 | 600 | 0 | Small panel title |
| `--nsd-title-md` | 14 / 20 | 600 | 0.1em, uppercase | Large overline |
| `--nsd-title-sm` | 12 / 16 | 600 | 0.1em, uppercase | Filter heading, "33M DOWNLOADS" |
| `--nsd-title-xs` | 10 / 16 | 600 | 0.1em, uppercase | Stat tile label |
| `--nsd-body-xl` | 18 / 28 | 400 | 0 | Page tabs |
| `--nsd-body-lg` | 16 / 24 | 400 | 0 | Body, field text; 600 for a card title |
| `--nsd-body-md` | 14 / 20 | 400 | 0 | Navigation, lists, filters; 600 for a stat value |
| `--nsd-body-sm` | 12 / 16 | 400 | 0.025em | Card metadata, stats line, table |
| `--nsd-body-xs` | 10 / 16 | 400 | 0.05em | Small pill |

### 2.3 Rules

- Two working weights: 400 and 600. Hierarchy comes from colour and size first.
- Uppercase is reserved for the `title-*` styles, always with 0.1em tracking.
- Buttons are sentence case, weight 400, no tracking: 16/16 regular, 14/16 small.
- Nexus does not set tabular figures. Add `font-variant-numeric: tabular-nums` to numeric columns and live counters (inferred).

---

## 3. Spacing, shape and layout

### 3.1 Spacing

Observed steps: 2, 4, 6, 8, 10, 12, 16, 20, 24, 32, 40, 64 px.

| Context | Value |
|---|---|
| Icon to label | 4 (small), 6 (button), 8 (header search) |
| Between tiles | 8 |
| Card padding | 12 sides and top, 20 bottom |
| Panel padding | 16 |
| Between panel rows | 12 |
| Modal section padding | 24 |
| Between page sections | 64 |

### 3.2 Radii

| App token | Value | Use |
|---|---|---|
| `--nsd-radius-xs` | 2px | Small inline targets |
| `--nsd-radius-sm` | **4px** | Default: button, field, card, panel, dropdown |
| `--nsd-radius-md` | 6px | Occasional |
| `--nsd-radius-lg` | 8px | Stat tile, modal, sidebar item, toast |
| `--nsd-radius-xl` | 12px | Bottom sheet |
| `--nsd-radius-full` | 9999px | Pill, chip, avatar, icon button |

### 3.3 Shadows

| App token | Value | Use |
|---|---|---|
| `--nsd-shadow-sm` | `0 2px 4px #00000024, 0 3px 4px #0000001f, 0 1px 5px #0003` | Small lift |
| `--nsd-shadow-md` | `0 6px 10px #00000024, 0 1px 18px #0000001f, 0 3px 5px #0003` | Dropdown, tooltip, popover |
| `--nsd-shadow-lg` | `0 9px 12px 1px #00000024, 0 3px 16px 2px #0000001f, 0 5px 6px #0003` | Raised element |
| `--nsd-shadow-xl` | `0 24px 38px 3px #00000024, 0 9px 46px 8px #0000001f, 0 11px 15px #0003` | Modal |

Cards and panels have **no** shadow. Depth comes from the surface steps.

### 3.4 Control sizes

| Control | Height | Horizontal padding | Icon |
|---|---|---|---|
| Button, field | 36 | 12 | 20 |
| Small button, select, chip | 28 | 10 | 16 |
| Header icon button | 40 x 40, round | | 24 |
| Checkbox | 20 x 20 | | 16 |
| Switch (Vortex) | 32 x 16 | | |
| Header | 56 | | |
| Table row (Vortex) | 40 | | |
| Sidebar item (Vortex) | 40 | 12 | 20 (inferred) |

### 3.5 Layout and breakpoints

| Item | Value |
|---|---|
| Breakpoints | 450, 768, 991, 1024, 1281, 1461, 1920, 2559 px |
| Fixed container | 990 px from 1024, 1240 px from 1281, 1332 px from 1461 (with 32 px side padding: 1268 px of content) |
| Fluid container | max 1920 px; side padding 16, then 24 from 450, 32 from 1281 |
| Card grid | `repeat(auto-fill, minmax(16rem, 1fr))` from 1024 px |
| Card grid gaps | column 32 (24 below 1281), row 40 |
| Card grid, narrower | min column 14rem from 768, 11.5rem from 450, 9.5rem below |
| Compact grid | min column 16rem from 1024, column gap 24, row gap 20 |
| Filter column | 256 px |

### 3.6 Motion and layers

| Item | Value |
|---|---|
| Default transition | 150 ms, `cubic-bezier(.4, 0, .2, 1)`, on colour, border and opacity |
| Skeleton | 2 s opacity pulse, blocks in `surface-translucent-mid` |
| Order | panel < modal < dropdown < tooltip < toast |

Respect `prefers-reduced-motion`.

---

## 4. Components

**Shared hover rule.** Buttons do not change fill on hover. A `rgb(255 255 255 / 20%)` layer (`::before`, `inset: 0`,
inherited radius) fades from opacity 0 to 1. The same layer shows on `:focus-visible` and `[aria-expanded="true"]`.

**Shared focus rule.** `outline: 2px solid var(--nsd-focus); outline-offset: 2px`. Use an offset of -2 px inside the header.

**Shared disabled rule.** `opacity: .4; cursor: not-allowed`, no hover layer.

### 4.1 Header and navigation

- Sticky, 56 px, `surface-base`, 1 px `stroke-weak` below.
- Menu buttons: full height, 12 px padding, 14/20 `text-strong`, 16 px chevron, 4 px gap. Hover: `surface-low`.
- Search trigger: 448 x 36, `field` fill, `stroke-moderate`, radius 4, 24 px icon at 70% white, 16 px placeholder in
  `text-subdued`, keyboard hint `/` in a small bordered box.
- Icon buttons: 40 px circle, 24 px icon in `text-moderate`, hover layer.
- Upload is a secondary button with a `primary-strong` border. It is the only orange control in the header.
- Breadcrumb: 12/16, links at 70% white, current page at 95%, 20 px chevron separators.

Desktop sidebar (Vortex): 222 px wide, 64 px collapsed. Items are 40 px high, radius 8, 12 px padding and gap, medium weight,
truncated. Default `text-subdued`; hover `surface-mid` with `text-moderate`; active `surface-low` with `text-moderate`.

### 4.2 Buttons

| Variant | Text | Fill | Border | Hover |
|---|---|---|---|---|
| Primary | `text-inverted` | `primary` | none | White layer |
| Secondary | `text-moderate` | none | `stroke-moderate` | White layer, `text-strong`, `stroke-strong` |
| Secondary filled | `text-moderate` | `surface-mid` | `stroke-moderate` | Same as secondary |
| Tertiary | `text-moderate` | none | none | White layer, `text-strong` |
| Inverted | `text-inverted` | `text-strong` | optional `stroke-moderate` | 20% black layer |
| Success | `text-inverted` | `success-moderate` | none | White layer |
| Premium | `text-strong` | `premium` | none | White layer |

Radius 4. The regular size has a 96 px minimum width. Square icon buttons are 36 or 28 px. Text on orange is always dark:
white on `#fb923c` reaches only 2.3:1. No danger button was found; use a secondary button with `danger-strong` text and border (inferred).

### 4.3 Mod card

`surface-mid`, radius 4, no border, no shadow, minimum height 432 px. From top to bottom:

1. **Image**, 16:9, top corners rounded, `surface-translucent-low` behind images of another ratio.
2. **Menu button**, 32 px circle, 50% black, top right at 6 px. Appears on card hover or keyboard focus.
3. **Title**, 16/24 weight 600 `text-moderate`, two lines maximum, 6 px below.
4. **Author**, 16 px round avatar and 12/16 name, 6 px gap.
5. Divider, then **category** (12/16 `text-moderate`; "Game • Category" outside a game page).
6. Divider, then **dates**: `update` icon with relative time, `upload` icon with absolute date. 12/16 `text-subdued`, 16 px icons.
7. Divider, then **summary**, 12/16 `text-subdued`, four lines maximum.
8. **Footer**, 32 px, `surface-high`, bottom corners rounded, 12 px side padding, 16 px between items: endorsements, downloads,
   file size. 16 px icon, 4 px gap, 12/16 `text-moderate`.

Dividers are 1 px `stroke-weak` with 8 px above and below. States: hovering the card only fades in the menu button; its
surface does not change. Hovering the image scales it to 105%. Hovering the title, author or category underlines that link and
turns it `text-strong`. A status tag such as
"Update available" sits top left in a light box with 12 px dark text.

### 4.4 Tabs

- **Page tabs:** 18/28, 24 px gap, 8 px below the label. Full-width 1 px `stroke-subdued` baseline. Default `text-subdued`,
  hover `text-moderate`, selected `text-strong` with a 1 px `primary` underline.
- **Count badge:** 12/16, padding 2 x 8, full radius, `surface-mid`; `surface-high` with `text-moderate` when selected or hovered.
- **Desktop size** (Vortex): same tabs at 14/20. Recommended here.
- **Secondary tabs** (Vortex): 28 px, radius 4, 8 px padding, 12/16. Selected `surface-translucent-low`; hover `surface-translucent-mid`.

### 4.5 Fields and selects

| State | Border | Fill |
|---|---|---|
| Default | `stroke-subdued` | `field` |
| Hover | `stroke-moderate` | `surface-translucent-low` |
| Focus | `stroke-strong`, plus focus ring | `surface-translucent-mid` |
| Error | `danger-strong` | `surface-translucent-mid` |

- Field: 36 px, radius 4, 12 px padding, 16/24 `text-strong`, placeholder `text-subdued`.
- Sort or filter select: 28 px, `surface-translucent-mid`, no border, 14/20 `text-moderate`, 16 px up-down icon, 4 px gap.
- Form select: field style with a 24 px (inferred) down triangle.
- Checkbox: 20 px, radius 4, 36% white border, `surface-low`. Checked: `text-strong` fill with a dark 16 px check, **not orange**.
- Radio: checked in `primary` with a `text-strong` dot.

### 4.6 Pills, chips and badges

| Element | Style |
|---|---|
| Status pill | Min height 18, 8 px padding, full radius, 12/16 (small: 10/16), 12 px icon. Colours in 1.5 |
| Default pill | `text-strong` on `#52525b` |
| Brand pill | `text-inverted` on `primary-strong` |
| Mod Author badge | 24 px, padding 4 x 8, `creator` text at weight 600 on `creator-bg`, 16 px icon |
| Filter chip | 28 px, full radius, 10 px padding, 6 px gap, 16 px icon, 14/20, `stroke-subdued` |
| Filter chip, selected | `text-strong` fill, dark text. **White, not orange** |
| Filter chip, hover | `stroke-strong` border, `text-strong` |
| Applied filter | Small grey rounded rectangle with a close icon, followed by an orange "Clear all" link (inferred, from a screenshot) |

### 4.7 Tables

Values from Vortex; no current-generation table was found on the pages measured.

- Background `surface-low`, no vertical rules, no zebra. Cells 12/16 with 8 px gaps; outer gutter 12 px left, 24 px right.
- Header row 24 px plus 8 px above and below, sticky, `text-translucent-subdued`.
- Body row 40 px, `text-subdued`; the sorted column is `text-moderate`.
- Hover: white at 3%. Selected: white at 10%, kept while hovered.
- Group row: 48 px, sticky, `stroke-weak` above, white at 5%, weight 600.

### 4.8 Ranked list

Home "Trending mods" panel. The best model for a "top mods" block.

- Panel: `surface-mid`, radius 4, 16 px padding, 24/32 title.
- Row: 72 px, 12 px between rows, 16 px gap.
- Rank block: 20 px wide, full height, `primary`, dark 14 px number at weight 600. Attached to a 128 x 72 image, radius 4.
- Text: game (12/16 `info-strong`), title (14/20 `text-strong`, one line), then author, a 1 px divider, and icon with count (12/16 `text-subdued`).

### 4.9 Switch

Values from Vortex. The switch is neutral, not orange.

| State | Track 32 x 16 | Thumb |
|---|---|---|
| Off | `field`, 2 px border at 50% white | 8 px, 50% white |
| On | `text-strong`, transparent border | 12 px, `surface-mid`, moved 14 px |
| Hover | unchanged | 24 px halo, white at 5% |
| Pressed or focused | focus ring when focused | Halo at 10% |
| Disabled, off | border at 5% white | 20% white |
| Disabled, on | 10% white | `surface-low` |

### 4.10 Dropdown, tooltip and modal

- **Dropdown:** `surface-mid`, 1 px `stroke-weak`, radius 4, `shadow-md`, 6 px vertical padding, 208 to 288 px wide, 512 px maximum
  height. Items: padding 8 x 12, 14 px `text-moderate`, 20 px icon, 12 px gap. Hover or active: `text-strong` on
  `surface-translucent-mid`. Selected: 20 px check. Section header: `title-sm` in `text-subdued`.
- **Tooltip** (Vortex): `surface-mid`, 1 px `surface-high`, radius 4, `shadow-md`, padding 6 x 8, 12/16, 320 px maximum.
- **Modal:** `surface-low`, radius 8, `shadow-xl`, 576 px (448 small, 672 large), 24 px sections, footer in `surface-mid`, 60% black backdrop.

### 4.11 Messages

- **Toast** (Vortex): `surface-high`, radius 8, padding 8 x 12, `text-strong`, no border, `shadow-lg` with a stronger last layer.
  Bottom centre. The state colour goes on the icon only.
- **Inline alert** (Vortex): `surface-low`, `stroke-weak` below, padding 10 x 24, 12/16 `text-moderate`, state-coloured icon.
- **Site banner:** solid fill, 12 px padding, 16/24. Info `info-weak`, error `danger-weak`, warning `warning-subdued` with dark text.
- **Notification panel:** 480 px, `surface-low`, `stroke-weak`, `shadow-md`, small arrow under the bell. Items use either
  `surface-low` or `surface-mid`; the lighter one is probably unread (inferred).

### 4.12 Pagination

32 px text buttons at 16/24, 8 px gap, no box. Current page `text-strong`, others `text-subdued`, 24 px triangle arrows. A "Page"
field (80 x 36) and a filled secondary "Go" button follow.

### 4.13 Empty state and loading

- Centred column, 112 px vertical padding, 16 px gap. An 80 px circle in `surface-translucent-mid` holds a 48 px icon at 40%
  opacity, then 16/24 text at 40% white.
- Use `text-subdued` for that text instead, to pass AA (inferred).
- Skeletons keep the real layout: `surface-translucent-mid` blocks with a pulse.

### 4.14 Profile header and stat tiles

- Backdrop: the avatar scaled up, blurred 64 px, saturation 2, brightness 0.75, under a vertical gradient from
  `surface-base` at 50% to solid `surface-base`. 366 px high in total.
- Country (`title-xs`, 50% white), name (`heading-lg`), then the author badge and "33M DOWNLOADS" (`title-sm`).
- Actions: one primary button, the others secondary, with 20 px icons.
- **Stat tile:** `surface-translucent-low`, radius 8, padding 8 x 16, minimum width 212, equal widths, 8 px between tiles, 54 px high.
  Label `title-xs` at 50% white; 2 px below, a 20 px icon and the value in 14/20 weight 600 at 95% white, 4 px apart.

---

## 5. Iconography

The family is **Material Design Icons** (Pictogrammers), confirmed by matching SVG paths: 24 px grid, filled, one colour.
Packages `@mdi/js` and `@mdi/svg` 7.4.47, Apache-2.0. Import single paths from `@mdi/js`. Do not mix in Ionicons;
Ionic components that draw their own icons need an override.

| Meaning | MDI name | Status |
|---|---|---|
| Endorsements | `thumb-up` (action not yet done: `thumb-up-outline`) | Matched; outline (inferred) |
| Downloads | `download` | Matched |
| Unique downloads | `tray-arrow-down` | (inferred) older sprite icon, similar shape |
| Total downloads beside unique | `chart-box` | (inferred) older sprite icon, similar shape |
| Views | `eye` | Matched |
| Comments | `comment` | (inferred) from a screenshot |
| Notifications | `bell` | Matched |
| Settings | `cog` | (inferred) |
| User | `account` | Matched |
| Kudos | `heart` | Matched |
| Last update / published | `update` / `upload` | Matched |
| Date | `calendar-blank` | Matched among near-identical variants |
| Search / filter / sort | `magnify` / `filter-variant` / `unfold-more-horizontal` | Matched |
| Open menu / form select | `chevron-down` / `menu-down` | Matched |
| More / close / check | `dots-horizontal` / `close` / `check` | Matched |
| Report, warning | `alert-octagon` | Matched |
| Hide | `eye-off` | Matched |
| Message | `email` | Matched |
| Trend | `trending-up` | (inferred) |

Sizes: 16 in metadata and small controls, 20 in buttons and stat tiles, 24 in the header, 12 in pills. Icons take the text
colour. File size, Mod Author and Track use custom Nexus glyphs: replace them with `harddisk`, `check-decagram` and `paw` (inferred).

---

## 6. Composition rules

**Density.** Dark, flat and compact. Most information is 12 to 14 px. Large type appears once per page, in the title.

**Orange is scarce.** One primary button per view, the active tab underline, rank blocks, and a few links. Selected chips,
checkboxes and switches are white. Focus and game links are blue. Never tint a whole surface orange.

**Depth.** `base` → `mid` for cards → `high` for the card footer. On a gradient or image, use translucent surfaces.

**Gradients.** Only behind page headers, fading into `surface-base`. None on cards or buttons.

**Alignment.** Text and tile values align left. The site has no numeric table to copy: right-align numeric columns, header
included, with tabular figures (inferred).

**Numbers**

| Context | Format | Example |
|---|---|---|
| Mod card footer | Compact, lowercase suffix, one decimal at most, no trailing `.0` | `138`, `5.2k`, `425.2k`, `4.8m`, `2m` |
| Profile summary | Compact, capital M | `33M` |
| Stat tile, result count, filter count | Full, grouped with spaces in the French-language browser used; the separator probably follows the locale (inferred) | `1 772 230` |
| Older mod page | Full, comma-grouped | `28,976,176` |
| Chart axis | Compact | `720k` |
| File size | One decimal, no space | `45.0KB`, `7.9MB` |

Forms such as `29.0M` or `484k` (capital M with a trailing `.0`, or a rounded thousand) were not seen on the measured pages for counts.

In this app: compact on cards, full value in tiles, tables and tooltips. Show daily change with a sign (`+124`), positive in
`success-strong`, zero in `text-subdued`, negative in `danger-strong` (inferred).

**Dates**

| Context | Format | Example |
|---|---|---|
| Last update | Relative | `3 weeks ago` |
| Published, joined | `DD MMM YYYY` | `14 May 2025` |
| News | Same, uppercase and tracked (inferred, from a screenshot) | `21 DEC 2026` |
| Older mod page | Long with time | `04 December 2026, 5:21AM` |

Put the exact timestamp in a tooltip on relative dates (inferred).

---

## Composition recipes

These assemble the measured parts for this app. The arrangements are proposals; the values come from the sections above.

### App shell

1. Window in `surface-base`. Left sidebar 222 px, or 64 px collapsed below 1024 px, with 12 px padding.
2. Sidebar items as in 4.1: Dashboard, Mods, Activity, Alerts; Settings at the bottom. Unread alerts use a count badge.
3. Top bar 56 px with `stroke-weak` below: page title or search on the left; last sync time, refresh, bell and account on the right.
4. Content padding 32 px (24 below 1281), maximum width 1268 px, 64 px between major sections, or 32 px on the dashboard.
5. On mobile, replace the sidebar with a bottom tab bar in `surface-base` with `stroke-weak` above; active item in `text-strong`.

### Stat tile

1. Start from the profile tile (4.14). Row: `display: flex; flex-wrap: wrap; gap: 8px`, tiles `flex: 1; min-width: 212px`.
2. Label, then icon and full value.
3. Add the daily change at the end of the value line, 12/16.
4. For a headline dashboard tile, set the value to 24/32 weight 600 and use 16 px padding. Keep the 8 px radius.
5. Order: total downloads, unique downloads, endorsements, views.
6. Loading: same tile, two pulsing blocks. Never show `0` for a value not yet loaded.

### Mod card

1. Use 4.3 as is, in the card grid from 3.5.
2. Replace the author line with the game name if every mod belongs to the user.
3. Replace the summary with today's changes, one line per metric with an icon: `+12 endorsements`, `+1.2k downloads`.
4. Keep the footer for totals: endorsements, unique downloads, total downloads.
5. A mod with new activity gets a small `primary` dot beside the title, with a text equivalent for screen readers.

### Table row

1. Panel in `surface-low`, radius 4. Sticky header, rows from 4.7.
2. Columns: thumbnail (48 x 27, radius 2) with title, game, endorsements, unique downloads, total downloads, views, updated.
3. Title in 14/20 `text-strong`; every other cell 12/16. Numbers right-aligned and tabular.
4. Put the change under or beside its total. The sorted column is `text-moderate` with a 16 px arrow and `aria-sort`.
5. Use 56 px rows if the total and change are stacked.

### Activity list

1. Panel from 4.8: `surface-mid`, 16 px padding, title with a "View all" link (14/20 weight 600) on the right.
2. Group by day with a `title-sm` heading in `text-subdued`.
3. Row: 32 px circle in `surface-translucent-low` with a 16 px icon, then the sentence at 14/20 with the mod title in
   `text-strong`, then the relative time at 12/16 `text-subdued`, aligned right.
4. Separate rows with `stroke-weak` and 12 px of vertical padding. Hover: `surface-translucent-mid`.
5. Mark unread rows with a 2 px `primary` left edge. Group similar events: `12 new endorsements`, not twelve rows.
6. Empty: the state from 4.13, with a sentence saying when the next check runs.

### Settings panel

1. One column, 672 px maximum. Sections separated by 32 px, each a `surface-mid` panel, radius 4, 16 px padding.
2. Section title `heading-xs`, description 14/20 `text-subdued`.
3. Row: label (14/20 `text-strong`) and hint (12/16 `text-subdued`) on the left, control on the right, `stroke-weak` between rows.
4. Alerts: a switch per alert type, with its threshold field shown when it is on.
5. Save on change for switches. Use one primary "Save" button only where fields are grouped.
6. Put disconnect or delete last, in its own panel, with the danger outline button.

### Ionic mapping

| Ionic variable | Value |
|---|---|
| `--ion-background-color` | `--nsd-surface-base` |
| `--ion-text-color` | `--nsd-text-moderate` |
| `--ion-font-family` | Inter stack from 2.1 |
| `--ion-color-primary` / `-contrast` | `#fb923c` / `#0f0f10` |
| `--ion-color-primary-shade` / `-tint` | `#f97316` / `#fca863` |
| `--ion-color-success`, `-warning`, `-danger` | `#22c55e`, `#facc15`, `#ef4444` |
| `--ion-item-background`, `--ion-card-background` | `--nsd-surface-mid` |
| `--ion-toolbar-background` | `--nsd-surface-base` |
| `--ion-border-color` | `--nsd-stroke-weak` |

Use one Ionic mode on every platform and turn off the ripple: Nexus has no equivalent (inferred).

---

## Not measured

- Pressed styles: Nexus declares none.
- Signed-in author pages, including the site's own mod management table.
- Live toasts, switches, tooltips and tables on the website. The values given are from Vortex.
- Notification items: only class names were read, no real notification was opened.
- Exact shapes of the unique downloads, total downloads and comment icons.
