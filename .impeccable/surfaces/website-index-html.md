---
version: 1
slug: "website-index-html"
primary_target: "website/index.html"
related_targets: ["website/privacy.html","website/404.html"]
---

# Surface: website (Tokenkiln marketing site)

Scope: `website/` (index, privacy, 404). Mode: Persuade.
Audience and job: developers who run AI coding agents decide in a minute whether to download a free, unsigned, open-source app; secondary job: support the project on Ko-fi and GitHub.
Action: download for macOS or Windows (GitHub Releases), visible in the first viewport.
Proof: real app screenshots rendered with an invented dataset made only for the site (no real usage), the privacy facts, the open source licence, SHA-256 checksums. No testimonials, counts or benchmarks exist.
Constraints: static HTML/CSS, strict CSP (no inline script or style), self-hosted Archivo, logo and its four colours are brand commitments.

## Direction contract

THESIS: Tokenkiln's site is the statement your agents ran up, set as a real utility bill; it refuses the dark hero-over-screenshot-plus-feature-grid page every developer tool ships.
OWN-WORLD: neutral statement paper (#f7f7f5, never cream) laid on an ink desk (#1e1916); kiln terracotta (#c4502f) as the utility's brand band and rules, fire (#e8572a) only for the single strongest mark per viewport; Archivo expanded for letterhead and totals, Archivo condensed for item lines, tabular figures everywhere; hairline ledger rules, a dashed perforation, a machine-readable line in condensed caps.
STORY: the visitor sees "the bill for your AI coding agents" with a demo total, understands the app in one line, sees that Tokenkiln itself costs $0.00, reads itemised features as zero-cost lines, reads the meter-reading section to trust that nothing leaves the machine, then detaches the slip: download, verify, optionally tip.
FIRST VIEWPORT: at 1440×900 one statement sheet fills the width up to 1200px over the ink desk. Letterhead row: logo and wordmark left, links right, terracotta band under it; the statement fields (statement for, statement date, period, platforms, licence, version) sit in their own ruled row under the band, because the letterhead row already carries the navigation. Left 5 columns: h1 "The bill for your AI coding agents.", one-paragraph pitch, demo statement table by agent with total. Right 7 columns: "Amount due" box reading $0.00 with Download for Mac and Download for Windows buttons and version line, then the real dark screenshot cropped as the itemised page.
FORM: candidate 4 of 7 (utility statement); seed:0b4034c55397d15d. Raises: change marks by shape not colour; one ruled grid at real scale; strongest terracotta once per viewport; dense itemised lines, no cards; regions keep their places at every width.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Signature interaction: the demo total runs up like a meter on load (reduced motion: static), and the closing remittance slip has a real perforation the download section sits behind.

Themes: the site follows the system light or dark setting, with a switch in the letterhead. Night keeps the same world: cream ink on ink-coloured paper over a darker desk; terracotta and fire stay as they are.
