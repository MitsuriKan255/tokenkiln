---
name: Tokenkiln website
description: The bill for your AI coding agents, set as a utility statement with a tear-off download slip.
colors:
  kiln: "#c4502f"
  fire: "#e8572a"
  cream: "#f2e9da"
  kiln-ink: "#a8401f"
  kiln-ink-night: "#f0875f"
  kiln-deep: "#a8401f"
  ink: "#1e1916"
  ink-night: "#f2e9da"
  ink-2: "#3a332f"
  ink-2-night: "#d9d0c4"
  ink-hover: "#3a312c"
  ink-hover-night: "#ffffff"
  muted: "#645b55"
  muted-night: "#a89d92"
  paper: "#f7f7f5"
  paper-night: "#1e1916"
  paper-2: "#efeeea"
  paper-2-night: "#262019"
  desk: "#1e1916"
  desk-night: "#0d0b0a"
  rule: "#d9d6d0"
  rule-night: "#3b332d"
  rule-2: "#bdb7af"
  rule-2-night: "#5b5048"
  frame: "#0f0d0c"
  frame-night: "#4a4039"
  down: "#2f6b4a"
  down-night: "#6cc492"
  desk-text: "#b8afa6"
  desk-link: "#e9e2d9"
  series-claude: "#e07a5a"
  series-codex: "#5b8def"
  series-opencode: "#3fb67a"
typography:
  display:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "clamp(2.3rem, 4.3vw, 3.75rem)"
    fontWeight: 800
    lineHeight: 0.98
    letterSpacing: "-0.035em"
    fontVariation: "'wdth' 112"
  total:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(2rem, 3.6vw, 2.9rem)"
    fontWeight: 800
    lineHeight: 1
    letterSpacing: "-0.035em"
    fontFeature: "'tnum' 1"
    fontVariation: "'wdth' 112"
  headline:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(1.7rem, 2.8vw, 2.35rem)"
    fontWeight: 800
    lineHeight: 1.02
    letterSpacing: "-0.03em"
    fontVariation: "'wdth' 112"
  wordmark:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "24px"
    fontWeight: 800
    letterSpacing: "-0.02em"
    fontVariation: "'wdth' 125"
  title:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 750
    lineHeight: 1.25
  body:
    fontFamily: "Archivo, ui-sans-serif, system-ui, -apple-system, sans-serif"
    fontSize: "17px"
    fontWeight: 400
    lineHeight: 1.55
    fontFeature: "'tnum' 1"
  line:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 500
    fontVariation: "'wdth' 87"
  label:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
    fontVariation: "'wdth' 87"
  button:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "17px"
    fontWeight: 750
    lineHeight: 1.2
    fontVariation: "'wdth' 90"
  machine:
    fontFamily: "Archivo, ui-sans-serif, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    letterSpacing: "0.24em"
    fontVariation: "'wdth' 62"
  mono:
    fontFamily: "ui-monospace, SF Mono, Cascadia Mono, Consolas, monospace"
    fontSize: "0.86em"
    fontWeight: 500
    lineHeight: 1.4
rounded:
  hairline: "2px"
  tag: "3px"
  button: "4px"
  plate: "6px"
  round: "50%"
spacing:
  pad: "clamp(20px, 4.4vw, 56px)"
  gutter: "clamp(28px, 4vw, 56px)"
  section: "clamp(32px, 4.6vw, 56px)"
  cell: "10px 14px"
  row: "13px"
components:
  button-mac:
    backgroundColor: "{colors.kiln}"
    textColor: "#ffffff"
    typography: "{typography.button}"
    rounded: "{rounded.button}"
    padding: "10px 16px"
    height: "62px"
  button-mac-hover:
    backgroundColor: "{colors.kiln-ink}"
    textColor: "#ffffff"
  button-win:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    typography: "{typography.button}"
    rounded: "{rounded.button}"
    padding: "10px 16px"
    height: "62px"
  button-win-hover:
    backgroundColor: "{colors.ink-hover}"
    textColor: "{colors.paper}"
  button-line:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    typography: "{typography.button}"
    rounded: "{rounded.button}"
    padding: "10px 16px"
    height: "48px"
  button-line-hover:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
  button-copy:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.tag}"
    padding: "3px 8px"
  theme-switch:
    backgroundColor: "transparent"
    textColor: "{colors.ink}"
    rounded: "{rounded.round}"
    size: "30px"
  amount-due:
    backgroundColor: "{colors.paper-2}"
    textColor: "{colors.ink}"
    padding: "12px 16px"
  remittance-slip:
    backgroundColor: "{colors.paper-2}"
    textColor: "{colors.ink}"
    padding: "clamp(32px, 4.6vw, 52px) clamp(20px, 4.4vw, 56px) 0"
---

# Design System: Tokenkiln website

Scope: the marketing site in `website/` (index, privacy, 404). The desktop app UI in `ui/index.html` is a separate surface with its own look; it shares only the logo and the four brand colours and is not documented here.

## Overview

**Creative North Star: "The Statement"**

The page is the bill your AI coding agents ran up, set as a real European utility statement: a single sheet of statement paper laid on a dark desk, a letterhead with the utility's terracotta band, a ruled row of statement fields, a ledger with a total, itemised lines priced at $0.00, a meter-reading table, numbered notes in small print, and at the end a dashed perforation with the tear-off remittance slip where the downloads live. Every region is a part a real bill has; nothing is a marketing card.

Density is a document's density: hairline rules instead of boxes, tabular figures everywhere, condensed Archivo for line items and fields, expanded Archivo for the letterhead and the totals. Colour is mostly ink on paper; terracotta is the utility's brand ink and appears as the band, the primary download, the consumption bars and the Ko-fi tip. Depth exists in exactly one place, the sheet lifting off the desk.

The world holds in both themes. By day, ink on neutral statement paper over an ink-coloured desk. By night, cream ink on ink-coloured paper over a darker desk; terracotta and fire do not change. The site follows the system setting; the round letterhead switch stores an explicit choice only when it differs from the system.

**Key Characteristics:**
- One statement sheet, max 1200px, on a desk colour that frames it at every width.
- Hairline ledger rules (1px) and heavy heading rules (2px ink); no cards.
- Archivo variable: expanded (wdth 112 to 125) for letterhead, headings and totals; condensed (wdth 87) for lines, fields and labels; extra-condensed tracked caps (wdth 62) for the machine-readable line.
- Tabular figures on the whole page.
- A 4px terracotta band under the letterhead; a dashed perforation before the slip.
- Change marks carry shape (triangles) as well as colour.
- Light and dark from one set of `light-dark()` custom properties.

## Colors

A near-monochrome ink-and-paper palette with one terracotta voice and a single fire accent.

### Primary
- **Kiln Terracotta** (kiln): the utility's brand ink. Letterhead band (4px), primary download and tip buttons, the usage-history bars, text selection. Same value in both themes. Brand commitment.
- **Kiln Ink** (kiln-ink by day, kiln-ink-night by night): the legible text form of terracotta. Link hover, the meter-reading arrows, upward change marks, primary button hover by day.

### Secondary
- **Fire Orange** (fire): the strongest single mark. Used only for the highest bar in the usage history (and inside the logo). Never a second accent colour for text or fills. Brand commitment.

### Neutral
- **Statement Paper** (paper / paper-night): the sheet. Neutral off-white by day, ink-coloured by night.
- **Counterfoil Paper** (paper-2 / paper-2-night): the tinted ground of the remittance slip, the amount-due header and the row hover.
- **Desk** (desk / desk-night): what the sheet lies on; also the browser theme colour. Dark in both themes.
- **Ink** (ink / ink-night): headings, figures, heavy rules, frames, the Windows button. Night ink is the brand cream.
- **Second Ink** (ink-2 / ink-2-night): running text and descriptions.
- **Muted Grey-Brown** (muted / muted-night): field labels, captions, column heads, fine print, chart axes.
- **Hairline** (rule / rule-night): 1px ledger rules and field dividers.
- **Strong Hairline** (rule-2 / rule-2-night): the perforation, enclosure frames, the copy-button and theme-switch outlines.
- **Plate Frame** (frame / frame-night): the 1px frame around the large app screenshot.
- **Ledger Green** (down / down-night): downward change marks only.
- **Desk Text** (desk-text, desk-link): the footer that sits on the desk, outside the sheet.
- **Cream** (cream): brand colour; night ink and the footer focus ring.

### Data series
- **Claude** (series-claude), **Codex** (series-codex), **OpenCode** (series-opencode): the agent colours the app itself uses, shown only as 9px dots beside agent names in the demo statement. Never used as decoration.

### Named Rules
**The Statement Paper Rule.** The daytime sheet is neutral off-white (paper), never cream. Cream is the brand colour and the night ink, not the paper.

**The One Fire Rule.** Fire marks the single strongest datum in view and nothing else. Terracotta does the brand work; fire is the exception.

**The Same Brand By Night Rule.** Kiln and fire keep their values in both themes. Only paper, ink, rules and the text form of terracotta (kiln-ink) swap.

## Typography

**Display Font:** Archivo variable, self-hosted (weight 100 to 900, width 62% to 125%), fallback ui-sans-serif, system-ui
**Body Font:** Archivo, same file
**Label/Mono Font:** ui-monospace stack for file names and checksums only

**Character:** One grotesque stretched across its width axis does the work a bill's typesetting does: wide and heavy for the utility's name and the amounts, narrow and even for the lines. Figures are tabular everywhere so columns of money align.

### Hierarchy
- **Display** (800, wdth 112, clamp 2.3 to 3.75rem, line-height 0.98, -0.035em, balanced): the statement title, one per page.
- **Total** (800, wdth 112, clamp 2 to 2.9rem, line-height 1, -0.035em): the ledger total; the amount-due figure uses the same voice at 40px and -0.04em.
- **Headline** (800, wdth 112, clamp 1.7 to 2.35rem, line-height 1.02, -0.03em): section heads. On document pages they shrink to clamp 1.3 to 1.6rem and sit under a 2px ink rule.
- **Wordmark** (800, wdth 125, 24px, -0.02em): the letterhead name beside the logo.
- **Title** (750, 18px, line-height 1.25): item names, note titles, file headings; 20px in the tip box.
- **Body** (400, 17px, line-height 1.55; 16px under 680px): running text, held to 34 to 40em.
- **Line** (500 to 700, wdth 87, 14 to 15px): table rows, statement fields, navigation (600, 15px), key-value lists.
- **Label** (600, wdth 87, 12.5 to 13px, muted): field labels, column heads, captions, fine print, button sublines.
- **Machine** (600, wdth 62, 15px, 0.24em, uppercase, muted): the machine-readable line at the foot of the slip. The only uppercase on the site.
- **Mono** (500, 0.86em): file names and SHA-256 checksums.

### Named Rules
**The Width Axis Rule.** Hierarchy comes from width as much as size: expanded for names and money, condensed for lines and labels. Do not add a second family.

**The Tabular Rule.** All figures are tabular. Amounts right-align in their column.

## Layout

One centred sheet, max-width 1200px, on the desk. The body pads the sheet off the desk by clamp(0px, 2.2vw, 32px) at top and sides, so on phones the sheet runs edge to edge. Inside the sheet every region uses one horizontal inset, `pad` (clamp 20 to 56px).

The sheet is a 12-part grid expressed as 5fr and 7fr columns with a `gutter` of clamp 28 to 56px: summary (title and ledger left, amount due and screenshot right), section heads (headline left, intro right) and the usage history all share it. The remittance slip flips it to 7fr and 5fr (files left, tip box right). Document pages use 1fr and 2.2fr (sticky contents aside, prose).

Order of the statement: letterhead, ruled field row (6 cells), summary, sections separated by 1px hairlines with `section` padding (clamp 32 to 56px), the perforation, the slip, then the footer on the desk outside the sheet.

Breakpoints: at 980px every two-column grid stacks, the field row becomes 3 by 2, notes go to one column and the summary reorders to title, amount due, ledger, screenshot so the download stays near the top. At 680px the letterhead stacks, button pairs stack, the itemised table drops its code column and reflows each line into name and amount over description, and the meter table becomes labelled blocks. Regions keep their order at every width.

## Elevation & Depth

Flat paper. The only lift is the sheet itself above the desk; everything inside the sheet is separated by rules and paper tint, never by shadow. The large screenshot carries a soft drop to read as a page laid on the statement.

### Shadow Vocabulary
- **Sheet on desk** (`box-shadow: 0 1px 0 rgba(255,255,255,0.04), 0 30px 80px -20px rgba(0,0,0,0.55)`): the statement sheet only.
- **Page two** (`box-shadow: 0 12px 30px -14px rgba(30,25,22,0.45)`): the large app screenshot in the summary only.

### Named Rules
**The Paper Has No Cards Rule.** Inside the sheet, depth is rules (1px hairline, 2px ink) and the counterfoil tint. No shadowed or rounded content cards.

## Shapes

Square paper. Frames are straight-cornered rules: the amount-due box and the tip box are 2px ink frames with no radius. Buttons take a slight 4px corner, enclosure images a 6px plate corner, the copy button 3px, the focus ring 2px. Circles appear only where a printed form has them: the theme switch, the numbered note markers (28px, 1.5px ink ring), the agent dots. The perforation is a 2px dashed rule with its label set into the paper. The logo is the brand's rounded-square mark and is not a shape to repeat.

## Components

### Buttons
Heavy, compact and stacked: a bold verb line with a condensed subline naming the platform.
- **Shape:** slightly rounded (4px), minimum height 62px for downloads, 48px for the line variant, 52px on the 404.
- **Primary (Mac / tip):** kiln fill, white text. Hover deepens to kiln-deep (#a8401f) in both themes; kiln-ink is for text and marks, never a fill. Any hover fill must keep white text at 4.5:1 or better in both themes.
- **Ink (Windows):** ink fill, paper text. Hover shifts to ink-hover.
- **Line (GitHub star):** 1.5px ink border on paper; hover fills with ink.
- **Press:** 1px downward nudge (transform 0.12s ease-out); colour changes 0.15s.
- **Order:** on Windows visitors the Windows button moves first in the download pair.

### Copy chip
Small condensed label (600, 12px, wdth 87) on paper with a strong-hairline border, 3px corner; border turns ink on hover. Shown only when the clipboard is available; reads "Copied" for 1.6s.

### Letterhead and navigation
Logo (40px) and wordmark left, condensed 600 15px links right, all ink. Hover underlines without changing colour. A round 30px outlined theme switch closes the row. A 4px terracotta band runs under it. Below, the ruled statement-field row: muted labels over 600 values, 1px dividers.

### Ledger tables
Statement, itemised and meter tables share one form: a 2px ink rule under the caption or column heads, 1px hairline under each line, condensed type, amounts right-aligned, bold footer total without a rule. Itemised rows tint to counterfoil paper on hover. Change marks are a CSS triangle (up or down) plus colour, with screen-reader text for direction.

### Amount due box
2px ink frame. Header strip on counterfoil paper with the label, a note and the 40px total; below, the download pair and a muted version line.

### Remittance slip
A dashed 2px perforation labelled in muted condensed type, then the slip on counterfoil paper: file blocks each opened by a 2px ink rule with name, file and size, checksum with copy chip, numbered steps and its button; a 2px-framed tip box on paper; and the machine-readable line closing the sheet.

### Notes
Two-column numbered list, each item opened by a hairline, with a 28px outlined number circle, a title and second-ink text.

### Meter run-up
The demo total counts up once on load over 1100ms with an exponential ease-out; the real figure is in the HTML first. Reduced motion disables it along with every transition.

## Do's and Don'ts

### Do:
- **Do** keep every colour in the `light-dark()` custom properties on `:root` and test both themes.
- **Do** put the whole page on one sheet (max 1200px) over the desk, with `pad` as the single inset.
- **Do** separate regions with 1px hairlines and open headed blocks with a 2px ink rule.
- **Do** use condensed Archivo (wdth 87) for lines, fields and labels and expanded Archivo (wdth 112 to 125) for names and amounts.
- **Do** keep figures tabular and amounts right-aligned.
- **Do** pair every colour-coded change with a shape and hidden text.
- **Do** keep the 5fr / 7fr grid when adding a section.
- **Do** label every demo figure as demo data.

### Don't:
- **Don't** make the daytime paper cream; paper is neutral (paper).
- **Don't** use fire for more than the single strongest mark in view.
- **Don't** add shadowed or rounded cards inside the sheet; frames are square ink rules.
- **Don't** add a second type family or a system display face.
- **Don't** use uppercase tracked text except the machine-readable line.
- **Don't** use the agent series colours outside data marks.
- **Don't** change kiln or fire between themes.
