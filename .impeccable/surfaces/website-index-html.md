---
version: 1
slug: "website-index-html"
primary_target: "website/index.html"
related_targets: ["website/privacy.html","website/404.html"]
---

# Surface: website (Tokenkiln marketing site)

Scope: `website/` (index, privacy, 404). Mode: Persuade.
Audience and job: developers who run AI coding agents decide in a minute whether to download a free, unsigned, open-source app; secondary job: support the project on Ko-fi and GitHub.
Action: download for macOS, Windows or Linux (GitHub Releases), visible in the first viewport.
Proof: real app screenshots rendered with an invented dataset made only for the site (no real usage), the privacy facts, the open source licence, SHA-256 checksums. No testimonials, counts or benchmarks exist.
Constraints: static HTML/CSS, strict CSP (no inline script or style), self-hosted Archivo, logo and its four colours are brand commitments. `scripts/update-website.py` rewrites `data-ver`, `data-date`, `data-sha`, `data-size` and the release links, so those hooks stay.

## Direction contract

THESIS: the category standard for a small developer app, played straight at Raycast and Linear craft: full-bleed, centred hero, the real app as the hero image. It refuses the previous boxed utility-statement sheet, its brown desk, hairline ledger rules and statement metaphor.
OWN-WORLD: neutral white (#ffffff) and near-black (#0b0c0e) grounds, never brown or cream; ink #0f1115 / #f2f3f5; one accent, kiln terracotta, deepened to #b3452a for filled buttons and #a8401f / #f0875f for links; Archivo at normal width, heavy display weight, tight tracking; 1px neutral lines only where they separate; rounded 12–16px panels with soft offset shadows for the screenshot and download files.
STORY: the visitor reads what it is in one line, downloads for their own platform, sees the real app, scans what it does, trusts that nothing leaves the computer, reads the honest notes, then verifies the file and optionally tips.
FIRST VIEWPORT: at 1440×900 a sticky header (logo left, links and theme switch right); centred h1 "The bill for your AI coding agents." at about 72px, one-paragraph pitch, the three download buttons in a row with the visitor's platform first and filled, a meta line with version, Node.js 18+ and checksums link; the dark app screenshot starts below and bleeds past the fold.
FORM: canon, the standing exit of the rolled hand (not on the ordered list), chosen by the user in words: "Estandar"; seed:71c25618dc685804; craft bar set by the user: Raycast and Linear.
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Signature interaction: the demo total in the spend breakdown runs up once like a meter (reduced motion: static).

Themes: follows the system light or dark setting, with a switch in the header.
