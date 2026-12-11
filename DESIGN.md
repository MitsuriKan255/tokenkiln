---
name: Tokenkiln website
description: The bill for your AI coding agents, shown straight; a clean product page with the real app at its centre.
colors:
  accent: "#b3452a"
  accent-night: "#c4502f"
  accent-hover: "#9c3a22"
  accent-hover-night: "#b3452a"
  on-accent: "#ffffff"
  on-accent-night: "#ffffff"
  link: "#a8401f"
  link-night: "#f0875f"
  up: "#a8401f"
  up-night: "#f0875f"
  down: "#2f6b4a"
  down-night: "#6cc492"
  agent-claude: "#d9663f"
  agent-codex: "#4f7fd9"
  agent-open: "#3fa274"
  bg: "#ffffff"
  bg-night: "#16171a"
  bg-2: "#f6f6f7"
  bg-2-night: "#1e1f23"
  bg-3: "#eeeff1"
  bg-3-night: "#27292e"
  ink: "#0f1115"
  ink-night: "#f2f3f5"
  ink-2: "#3d424a"
  ink-2-night: "#c9ccd2"
  muted: "#5c626c"
  muted-night: "#a1a7b1"
  line: "#e6e7ea"
  line-night: "#2c2e34"
  line-2: "#d3d5da"
  line-2-night: "#3d4047"
  chart-bar: "#a3a8b1"
  chart-bar-night: "#565b65"
  logo-kiln: "#c4502f"
  logo-fire: "#e8572a"
  logo-cream: "#f2e9da"
  logo-ink: "#1e1916"
typography:
  display:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "clamp(42px, 6.2vw, 76px)"
    fontWeight: 780
    lineHeight: 1.02
    letterSpacing: "-0.035em"
  headline:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "clamp(32px, 3.6vw, 46px)"
    fontWeight: 760
    lineHeight: 1.08
    letterSpacing: "-0.03em"
  figure:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "clamp(30px, 3vw, 40px)"
    fontWeight: 760
    letterSpacing: "-0.03em"
    fontFeature: "tnum"
  title:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "17px"
    fontWeight: 660
    letterSpacing: "-0.005em"
  body:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1.6
    fontFeature: "tnum"
  lead:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "clamp(17px, 1.5vw, 19px)"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.6
  mono:
    fontFamily: "ui-monospace, SF Mono, Cascadia Mono, Consolas, monospace"
    fontSize: "0.88em"
    fontWeight: 500
    lineHeight: 1.4
rounded:
  copy: "7px"
  control: "8px"
  theme: "9px"
  sha: "10px"
  button: "12px"
  image: "14px"
  panel: "16px"
  tip: "20px"
  stage: "24px"
  dot: "50%"
spacing:
  wrap: "1180px"
  gut: "clamp(20px, 5vw, 48px)"
  sec: "clamp(80px, 11vw, 136px)"
  header: "68px"
  row: "14px"
  grid-gap: "16px"
components:
  button:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    padding: "8px 20px"
    height: "52px"
  button-hover:
    backgroundColor: "{colors.bg-2}"
  button-primary:
    backgroundColor: "{colors.accent}"
    textColor: "{colors.on-accent}"
    rounded: "{rounded.button}"
    padding: "8px 20px"
    height: "52px"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  nav-link:
    textColor: "{colors.ink-2}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
  nav-link-hover:
    backgroundColor: "{colors.bg-2}"
    textColor: "{colors.ink}"
  panel:
    backgroundColor: "{colors.bg-2}"
    rounded: "{rounded.panel}"
    padding: "clamp(22px, 2.4vw, 30px)"
  shot-stage:
    backgroundColor: "{colors.bg-2}"
    rounded: "{rounded.stage}"
    padding: "clamp(8px, 1.2vw, 14px)"
  sha-field:
    backgroundColor: "{colors.bg}"
    textColor: "{colors.muted}"
    rounded: "{rounded.sha}"
    padding: "8px 8px 8px 12px"
  copy-button:
    backgroundColor: "{colors.bg-2}"
    textColor: "{colors.ink}"
    rounded: "{rounded.copy}"
    padding: "5px 10px"
  copy-button-hover:
    backgroundColor: "{colors.bg-3}"
---

# Design System: Tokenkiln website

## Overview

**Creative North Star: "The Straight Answer"**

The site plays the category standard for a small developer app straight, at the craft bar of Raycast and Linear: a white (or charcoal) full-width page, a centred heavy headline, the visitor's own download button filled in terracotta, and the real app as the hero image on a soft rounded stage. Nothing is dressed up as a metaphor. The product is a bill, so the page shows the bill: real screenshots with an invented demo dataset, one table of figures, one bar chart, and plain facts about privacy and unsigned builds.

Density is calm and generous. Sections are separated by large vertical rhythm rather than rules or bands; 1px neutral lines appear only where they divide items (table rows, feature and note lists, header, footer). Panels are tonal (one step off the ground) with a 1px line, rounded 14–24px; only screenshots carry a soft shadow. One accent, kiln terracotta, carries action and emphasis; everything else is neutral grey with a faint cool cast.

The site follows the system light or dark setting, with a header switch that overrides it. Both themes are first-class and are defined together through `light-dark()` pairs.

**Key Characteristics:**
- Neutral white / charcoal grounds, never cream or brown.
- One terracotta accent for filled actions, links, the highlighted chart bar and "up" changes.
- Archivo variable at normal width; heavy (760–780) display with tight negative tracking; tabular numbers everywhere.
- The real app screenshot is the hero image, on a rounded `bg-2` stage.
- Tonal panels with 1px lines; shadows only under screenshots.
- Static HTML and CSS under a strict CSP: no inline style or script, no third-party requests.

## Colors

A neutral, slightly cool grey system with a single terracotta voice drawn from the logo, defined as light/dark pairs (`*-night` keys are the dark half of each `light-dark()` pair on `:root`).

### Primary
- **Kiln Terracotta** (`accent` / `accent-night`): the filled download button for the visitor's platform, the Ko-fi tip button, the 404 return button, focus rings, text selection, and the one highlighted bar (the most expensive day) in the chart. Deepened in light mode so white text on it passes contrast; brighter fire orange in dark mode with charcoal text (`on-accent-night`).
- **Kiln Ember** (`accent-hover`): hover state of every filled button.
- **Kiln Link** (`link` / `link-night`): inline links inside prose, notes, the tip panel and privacy links, and the link hover colour site-wide.

### Secondary
- **Cost Up** (`up`): same hue as the link colour; marks an agent whose spend rose. A small CSS triangle precedes the figure, plus visually hidden "Up" text.
- **Cost Down** (`down`): muted green; marks falling spend, with a downward triangle and hidden "Down" text.

### Tertiary
- **Agent Claude / Codex / Open** (`agent-claude`, `agent-codex`, `agent-open`): the three agent identity colours, used only as 10px dots in the agents table and in the social preview, matching the app's own chart. Fixed across themes.

### Neutral
- **Paper / Night** (`bg`): the page ground, the header, and the inside of the sha field.
- **Step** (`bg-2`): every raised panel (shot stage, chart, flow steps, download files, tip panel) and the hover fill for nav links and secondary buttons.
- **Step Two** (`bg-3`): hover fill for the copy button only.
- **Ink** (`ink`): headings, figures, button text, the rule above the total row.
- **Ink Two** (`ink-2`): body copy in sections, the pitch, nav links at rest.
- **Muted** (`muted`): captions, table caption, meta line, fine print, chart axis labels, checksums.
- **Line** (`line`) and **Line Two** (`line-2`): dividers and panel borders; `line-2` is the stronger edge for buttons, screenshots and chart gridlines.
- **Chart Bar** (`chart-bar`): unhighlighted bars in the daily spend chart.

### Logo colours
`logo-kiln`, `logo-fire`, `logo-cream` and `logo-ink` live only inside the brand mark SVG. They are brand commitments and are never used as page surfaces or text.

### Named Rules
**The One Voice Rule.** Terracotta is the only chromatic colour on the page outside agent dots, the up/down markers and the platform colours of the download panels. It marks the action to take, a link, or the single bar worth noticing; it is never a background band, a heading colour or decoration.

**The Paired Token Rule.** Every surface and text colour is a `light-dark(day, night)` pair on `:root`. A new colour is added as a pair or not at all; components never branch on theme themselves.

## Typography

**Display Font:** Archivo (self-hosted variable woff2, weights 100–900, used at normal width) with `ui-sans-serif, system-ui, -apple-system, sans-serif`
**Body Font:** Archivo, same file
**Label/Mono Font:** the platform monospace stack (`ui-monospace, "SF Mono", "Cascadia Mono", Consolas, monospace`) for file names, checksums and commands

**Character:** one grotesque family doing every job through weight alone: heavy and tightly tracked for headlines and figures, plain 400 for reading. It uses intermediate variable weights (560, 620, 660, 680, 720) rather than stock steps.

### Hierarchy
- **Display** (780, clamp 42–76px, 1.02, -0.035em, max 16ch, balanced): the hero h1 only. The privacy h1 (clamp 36–54px) and 404 h1 (clamp 40–68px) use the same weight and tracking at smaller sizes.
- **Headline** (760, clamp 32–46px, 1.08, -0.03em, balanced): section h2s. The tip h2 is a smaller step (clamp 26–34px, -0.025em); prose h2 is 24px at 720.
- **Figure** (760, clamp 30–40px, -0.03em, tabular): the total in the agents table. Summary figures in the chart panel are 20px at 680.
- **Title** (660, 17–18px): feature and note h3s; the file panel h3 is 20px at 700; button labels are 16px at 620.
- **Body** (400, 17px, 1.6; 16px under 560px): section intros at 18px in `ink-2`, list copy at 15–15.5px. Measure is capped at about 36–44em.
- **Lead** (400, clamp 17–19px): the hero pitch, max 40em.
- **Label** (400–560, 13–14px, `muted`): captions, meta line, fine print, table caption, chart summary labels, button sub-lines (13px at 450).

### Named Rules
**The Tabular Rule.** `font-variant-numeric: tabular-nums` is set on the body. Money and percentages always align.

**The Weight Ladder Rule.** Hierarchy comes from weight and size in one family, never from a second display face, italics, uppercase labels or wide letterspacing.

## Layout

A single centred column: content width `wrap` (1180px) plus a fluid gutter `gut` (20–48px each side). The hero is centred text; everything after it is left-aligned within the column. Sections are separated only by `sec` (80–136px) of top padding; the support section also takes `sec` at the bottom before the footer.

The header is sticky, 68px, on the page ground with a 1px bottom line; `scroll-padding-top` is 88px so anchors clear it. Grids use `minmax(0, 1fr)` tracks throughout:
- Spend breakdown: 5fr / 7fr (table / chart), gap 32–72px.
- Features: 3 columns; notes and the screenshot pair: 2 columns; privacy flow: 4 steps; download files: 2 columns, gap 16px.
- Privacy policy: a 220px sticky contents aside plus a 42em prose column.

Breakpoints step down at **980px** (spend stacks, features and flow to 2 columns, tip panel stacks), **760px** (the header keeps only GitHub and the theme switch; files, pair and notes to 1 column; the privacy aside unsticks above the prose) and **560px** (body 16px; features and flow to 1 column with flow arrows hidden; download buttons stack full width).

## Elevation & Depth

Flat and tonal. Depth comes from a one-step background change (`bg` to `bg-2`) plus a 1px line, never from shadow on interface panels. The only shadows sit under real app screenshots, so the product reads as an object resting on the page. The shadow colour is itself a light-dark pair (`rgba(15,17,21,.14)` by day, `rgba(0,0,0,.55)` by night).

### Shadow Vocabulary
- **Hero shot** (`box-shadow: 0 30px 70px -20px var(--shadow), 0 8px 20px -8px var(--shadow)`): the hero screenshot inside its stage.
- **Secondary shot** (`box-shadow: 0 20px 44px -18px var(--shadow)`): the light-mode and settings screenshots in the pair.

### Named Rules
**The Shadow Belongs to the Product Rule.** Shadows are for screenshots only. Panels, buttons, the chart and download files stay flat.

## Shapes

Soft, nested radii that grow with the container: 7–10px on small controls (copy button, nav hover, theme switch, sha field), 12px on buttons and secondary screenshots, 14px on flow steps, the hero image and the privacy summary strip, 16px on chart and download panels, 20px on the tip panel, 24px on the hero stage. The inner radius of a nested pair is always smaller than the outer (stage 24px around image 14px; file 16px around sha 10px around copy 7px). Borders are always 1px. Agent dots are full circles; up/down markers are small CSS triangles; flow arrows are rotated border chevrons. No icon set is used.

## Components

### Buttons
- **Shape:** gently rounded (12px), 48px tall in the hero and at least 52px elsewhere, 1px border.
- **Default:** page ground, `line-2` border, ink label at 16px/620, one line only. In the hero it is "Other platforms", which jumps to the download section.
- **Primary:** terracotta fill and border, white `on-accent` label in both themes.
- **Hero download:** one primary button for the visitor's platform plus "Other platforms". Requirements never go inside a button: they sit below in muted 14px lines (version, OS, architecture; then "Free and open source · Needs Node.js 18 or later"). `site.js` adds `os-win` or `os-linux` to `<html>`, and CSS shows only that platform's button and line. Mac is the default when neither class is set, which is also the no-JavaScript state.
- **Hover / Active:** default turns `bg-2` with a `muted` border; primary turns `accent-hover`. Active nudges down 1px. Transitions are 150ms ease-out on background, border and transform.

### Navigation
- **Header:** sticky bar; logo mark (30px) and wordmark (19px/720) on the left; nav links at 15px/500 in `ink-2` with 8px-radius hover fills; a 36px square theme switch with a half-filled circle icon, hidden until `theme.js` runs. Under 760px only the links marked to keep (GitHub) and the switch remain.
- **Footer:** 1px top line, muted 14px copyright and an `ink-2` link row that underlines on hover.
- **Privacy contents:** a sticky aside of 14px links with `bg-2` hover pills.

### Cards / Containers
- **Shot stage:** `bg-2`, 1px line, 24px radius, 8–14px padding around the screenshot. It is the frame that makes the real app the hero.
- **Chart panel:** `bg-2`, 1px line, 16px radius; a three-figure summary row (13px muted labels over 20px figures) above an inline SVG bar chart with `line-2` gridlines, muted 11px axis labels, `chart-bar` bars, one terracotta highlighted bar, an ink dashed average line and native `<title>` tooltips; a bar turns ink on hover.
- **Flow steps:** four `bg-2` panels (14px radius) joined by chevrons; the last step, what leaves the computer, inverts to the page ground with a `line-2` border.
- **Download file:** `bg-2`, 16px radius, with a soft top wash of its platform colour (`--os` at 9%, fading out by 150px). Order: h3 with a 40px platform tile (macOS: Apple mark on ink; Windows: four squares on #0078d4; Linux: authored penguin on #f5c242), then the download buttons filled in the platform colour with a download arrow, then a hairline, the mono file name and size, a sha field (page ground, 10px radius, 12px muted mono checksum) with a Copy button that appears only when the clipboard API is available and reads "Copied" for 1.6s, and the numbered steps last.
- **Tip panel:** `bg-2`, 20px radius, copy left and buttons right; stacks under 980px.

### Lists and tables
- **Agents table:** rows divided by 1px `line`, label left, figures right at 17px/600; the total row sits under a 1px ink rule. Each agent has a 10px colour dot; each change has an up or down triangle with hidden text for screen readers.
- **Feature and note lists:** borderless grids where each item has only a 1px top line; an h3 plus one paragraph.
- **Prose (privacy policy):** 42em measure, h2s with 48px top margin, a definition table of 32%-wide bold row headers and `ink-2` cells divided by 1px lines.

### Count-up total (signature)
The total in the agents table is printed in the HTML. If it starts off screen, `site.js` resets it to $0.00 and, once fully in view (IntersectionObserver, threshold 1), runs it up once to the real figure over 1.1s with an exponential ease-out, formatted with `Intl.NumberFormat` as USD; a timeout guarantees the real figure if frames are paused. If it is already visible, the user prefers reduced motion, or IntersectionObserver is missing, the figure stays static.

### 404
A centred heavy h1, one paragraph, one primary button home, inside the same header and footer.

## Do's and Don'ts

### Do:
- **Do** define every new colour as a `light-dark()` pair on `:root`, and let `:root[data-theme="light|dark"]` override `color-scheme` (set by `theme.js`, remembered as `tk-theme` in localStorage only when it differs from the system).
- **Do** show the real app with the site's invented demo dataset, on the `bg-2` stage (24px radius) with the hero shot shadow.
- **Do** fill only one button per group in terracotta: the visitor's platform in the hero row, the tip in the support panel.
- **Do** keep all CSS in `styles.css` and all script in `theme.js` and `site.js`: the CSP allows `'self'` only, with no inline style or script and no external fonts, images or connections.
- **Do** keep the release hooks intact in the HTML: `data-ver`, `data-sha="KEY"`, `data-size="KEY"`, `data-copy="KEY"` and the `/releases/download/vX/Tokenkiln_X_…` links, which `scripts/update-website.py` rewrites on each release.
- **Do** keep the page working without JavaScript: the total, the theme and the download order all have correct static fallbacks.
- **Do** honour `prefers-reduced-motion`: smooth scroll, transitions, animations and the count-up all switch off.
- **Do** use tabular numbers and Archivo weights for hierarchy; mono only for file names, checksums and commands.

### Don't:
- **Don't** use cream, brown or warm-tinted grounds; the page is neutral white or charcoal.
- **Don't** use terracotta as a section background, heading colour or decorative band.
- **Don't** put shadows on panels, buttons or the chart; shadows belong to screenshots.
- **Don't** add a second typeface, or uppercase eyebrow labels or kickers above headings.
- **Don't** add an icon set or emoji; the only drawn marks are the logo, the theme switch icon, the three platform marks, the download arrow, CSS triangles and chevrons.
- **Don't** use the platform colours (Windows blue, Linux yellow) outside their download panels.
- **Don't** mock a better app or show real usage; every figure comes from the demo dataset.
- **Don't** invent testimonials, download counts or benchmarks.
