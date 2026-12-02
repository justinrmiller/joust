# joust landing site

The one-page website for joust, published at <https://www.justinrmiller.com/joust/>. Plain HTML,
CSS and JavaScript: no build step, no dependencies, no third-party fonts or trackers.

## Files

| File | What it is |
|---|---|
| `index.html` | The page. Every download link falls back to the GitHub releases page, so it works without JavaScript. |
| `styles.css` | Styles. Every colour comes from the theme in use, mixed the way `src/theme.rs` mixes the app's. |
| `themes.js` | The app's nine themes (from `src/theme.rs` and iced's built-in palettes) and the code that applies one to the page. Loaded in `<head>` so a saved theme applies before the first paint. |
| `main.js` | SQL colouring, the typing editor in the hero, the theme picker, the Enterprise screen switch, OS detection and the latest-release lookup. |
| `make_assets.py` | Makes everything in `assets/` from the screenshots in `docs/`. |
| `assets/` | Generated; don't edit by hand. `themes/`: the results view in every theme, full size and as thumbnails. `tour/`: the results pane cropped from five screenshots. `hub/`: a dataset opened from the Hugging Face Hub. `enterprise/`: the Function, Jobs and Dashboards screenshots. The icon as SVG and PNG, and `og-image.png`, the 1200×630 link preview. |

## What the scripts do

- **Themes.** The header picker and the theme tiles switch the whole page to any of the app's
  themes. The choice is kept in `localStorage`; "Match my system" (the default) follows the
  system's light or dark setting with Joust Light and Joust Dark. `?theme=nord` (or any theme's
  file name) shows the page in that theme without saving it, which is handy for links and
  screenshots. Secondary text, the label on a primary fill and focus rings are worked out to keep
  WCAG contrast in every theme, as the app does.
- **Latest release.** Fetches `api.github.com/repos/justinrmiller/joust/releases/latest` once per
  browser session, then points each download button at the matching archive
  (`joust-<version>-<target>.tar.gz`) and fills in the version and date. If the request fails or
  the unauthenticated rate limit (60 requests an hour per IP) is hit, the buttons keep linking to
  the releases page.
- **OS detection.** On macOS the shortcut keys read `Cmd`. The matching download card is marked
  "Your system".
- **Typing editor.** Types a few of the sample database's queries and presses Run. It pauses
  off-screen and in background tabs, and shows one still query when the visitor prefers reduced
  motion.

## Preview locally

```sh
python3 -m http.server 8000 --directory joust-landing-site
# open http://localhost:8000
```

Open it through a server rather than `file://` so the release lookup behaves as it will in
production.

## Publishing

`.github/workflows/pages.yml` publishes this folder to GitHub Pages whenever a push to `main`
changes it, and can also be run by hand from the Actions tab (**Landing site** → **Run
workflow**). Nothing else in the repository is published.

- **One-time setup:** Settings → Pages → Source: **GitHub Actions**. Until then the workflow fails
  at the deploy step.
- **CI:** pushes to `main` that only touch this folder or `pages.yml` skip the Rust CI
  (`paths-ignore` in `ci.yml`). Pull requests still run it, including ruff on `make_assets.py`.
- **Link previews:** `index.html` points `og:url`, `og:image` and the canonical link at
  `https://www.justinrmiller.com/joust/`. That domain comes from the custom domain on the
  `justinrmiller.github.io` user site, which `justinrmiller.github.io/joust/` redirects to; if it
  changes, update them.

## Keeping it in sync

The page describes what you can do with joust rather than how it's built; build details stay in
the joust README, which the download section links to. The copy matches joust 0.2.0, and the two
`data-version` spans in `index.html` say `joust 0.2.0` for visitors without JavaScript (the release
lookup replaces them); bump them with each release. When the app
gains features, loses a limitation or gets new screenshots, update `index.html` and run:

```sh
uv run joust-landing-site/make_assets.py
```

It recreates `assets/` from `docs/screenshots/` and `docs/themes/` (the crop boxes are at the top
of the script). A new theme needs an entry in `themes.js`, a tile in `index.html`, an option in the
header picker and its name in the script's `THEMES` list.

Keep the copy plain: short sentences that say what the app does, British spelling as in the
joust README, and no em dashes.
