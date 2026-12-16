# Atmosphere pool — provenance

Shared pool for `title-slide`, `section-slide`, and `thanks` backgrounds (see SKILL.md — these three slide types draw from the same "atmospheric" image family in François's real decks, unlike `.photo` beats which are topic-specific).

Each image is tagged with which slide type(s) it's eligible for — **check the tag before picking**, don't just pick from the whole folder at random (see SKILL.md for the exact selection rule).

| File | Eligible for | Source | Original resolution | Notes |
|---|---|---|---|---|
| `marble-blue.jpg` | title, section, end | Extracted directly from the "Le design de l'erreur" (Devoxx FR 2021) Google Slides deck, title slide (page 1). | 1920×1280 | Full-res, safe to use for a real projected/exported deck. |
| `dock-sunset.jpg` | **end only** | Extracted directly from the same deck, closing "Thanks" slide (page 130). | 1350×900 | Full-res. Reserved for `thanks` — its warm, resolved mood reads wrong as a talk *opener* or mid-talk section break, only as a close. |
| `marble-teal-magenta.jpg` | title, section, end | The real title-slide background of "Algebraic data types in Java 17" (Devoxx FR 2022, slides.com). Originally only found via that deck's OpenGraph thumbnail, which turned out to be a *composited screenshot* — background **and** the title text/branding baked into one flat image, unusable as a reusable background. Found the clean original instead: slides.com server-renders the deck's real HTML for SEO on its public page, which still had the actual `data-background-image` URL — a genuine Unsplash photo (`images.unsplash.com/photo-1557264322-b44d383a2906`), separate from the title text (reveal.js renders text as its own layer on top; the composited thumbnail had just flattened both together). | 1920×1280 | Full-res, clean, no baked-in text — safe to use. Photographer not identified (Unsplash's CDN URL alone doesn't carry that metadata, and no API lookup was done) — the Unsplash License doesn't require attribution, but note this if that matters later. |

**Original stock-photo source/license unknown for all three** — these were extracted from François's own previously-published decks, not sourced fresh, so reuse in his own future personal talks is reasonable, but the underlying photographer/license isn't tracked here. If any of these need public redistribution beyond his own slides, verify the original source first.

Add to this pool over time: drop a new atmospheric image in this folder, add a row here with its source deck/page, resolution, **and an "eligible for" tag** (`title`, `section`, `end`, or any combination — default to all three unless the image's mood clearly belongs to only one, the way `dock-sunset.jpg` does), and it joins the rotation automatically — see SKILL.md.
