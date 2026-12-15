# Changelog

All notable changes to joust are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and joust uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Add each change under **Unreleased** as it lands. `make release VERSION=x.y.z`
turns that section into the release's section, and the release workflow puts
it at the top of the GitHub release notes.

## [Unreleased]

### Changed

- lancedb 0.41 → 0.42 and lance 14 → 15, with arrow 59.3 and DataFusion 55.3.
  Building from source needs Rust 1.95 or newer. The status bar names
  LanceDB 0.42.
- The Python scripts follow: lancedb 0.42 and pylance 15.
- Dependencies updated to their newest releases at least 14 days old: compatible
  updates across Cargo.lock and uv.lock, and in CI taiki-e/install-action
  2.90.11, setup-uv 10.4.0, cargo-llvm-cov 0.9.2 and cargo-deny 0.22.2.

### Fixed

- In the Open dialog's profile list, a long server address with no hyphen to
  break at ran out of the list and across the form beside it. It now wraps
  inside the list, as do long connection-check details and errors.
- In the sidebar, a long recent Enterprise connection (or Hugging Face dataset)
  in a narrow window squeezed its badge out of sight. The badge now keeps its
  place and the label is cut off at the sidebar's edge.
- Cargo.lock no longer locks yanked releases of serde, serde_core and
  serde_derive (1.0.229), pin-project-lite (0.2.17) and owned_ttf_parser
  (0.25.1). Their replacements are newer than 14 days because every older
  compatible release is yanked. owned_ttf_parser 0.25.3 made a field private
  that ab_glyph 0.2.32 reads, so ab_glyph (used on Linux for window
  decorations) moves to 0.2.33, released alongside it.
- serde_json 1.0.154 → 1.0.157 for RUSTSEC-2026-0649, RUSTSEC-2026-0650 and
  RUSTSEC-2026-0659 (raw-value handling that skipped JSON validation and the
  nesting limit, and a non-UTF-8 error message for `bool` map keys). The fix is
  newer than 14 days; security fixes skip the wait.

## [0.2.0] - 2026-12-01

joust now works with more than local folders: it connects to LanceDB
Enterprise servers, and opens Lance datasets on the Hugging Face Hub
read-only, without downloading them. It has an app icon, a lance, and on Linux
`install.sh` in the release archive adds joust to the app menu. It moves to
lancedb 0.41 and lance 14, and every button now follows one shared style in
all nine themes. joust also has a website:
<https://www.justinrmiller.com/joust/>. Prebuilt binaries are for the same
four platforms as 0.1.0. There was no 0.1.1 release (the `v0.1.1` tag's build
failed because `Cargo.toml` still said 0.1.0); its one fix, for building from
source, is in this release.

### Added

- LanceDB Enterprise support (#4):
  - One Open dialog for a local folder or a server, using the `lancedb` CLI's
    profiles and credential order. **Test connection** reports what the server
    supports.
  - Server-side SQL, one request per statement, with cancel, **Next page** for
    paged `SHOW` results, a live row count and `EXPLAIN ANALYZE` plans.
  - Tables, views and materialized views grouped by namespace, and a
    **Database** picker that switches databases.
  - Functions and computed columns: source, signature, packages and versions,
    freshness counts with **Refresh** and **Errors**, and SQL templates.
  - A Jobs screen (filters, search, progress, events, Pause / Resume / Cancel)
    and Dashboards over the `system.public` metering views.
- Lance datasets on the Hugging Face Hub: the Open dialog's new **Hugging
  Face** tab opens one by name (`lance-format/laion-1m`), `hf://` path or
  huggingface.co address, finding the folder that holds its tables, and
  reads it over HTTPS without downloading it. Hub databases are read-only:
  `CREATE TABLE … AS`, `INSERT`, `DROP TABLE`, indexing and media imports are
  refused. Gated and private datasets use `HF_TOKEN` (#22).
- An app icon, a lance, on the window and in the taskbar, and in the Dock on
  macOS (#23).
- Linux release archives include a desktop entry, the icon and `install.sh`,
  which installs joust in `~/.local` (or another `PREFIX`) so it is in the app
  menu and the dock shows its icon, Wayland included. The window's app id is
  now `joust` to match the entry (#23).
- A website, <https://www.justinrmiller.com/joust/>: a tour of joust that can
  show itself in any of the app's nine themes. `.github/workflows/pages.yml`
  publishes it from `joust-landing-site/` when a push to `main` changes it, and
  pushes to `main` that only change the site skip CI (#23).
- `scripts/load_lance.py` loads a Lance dataset (a local `*.lance` directory or
  an object store / `hf://` URI) into a table of a LanceDB database (#3).
- CI on every pull request and push to `main`: rustfmt; clippy and the tests on
  Linux and macOS, with the 90% coverage gate on Linux; cargo-deny; and ruff,
  ty, pytest and the lancedb / pylance pin check for the Python scripts.
- `make release VERSION=x.y.z` bumps the version, rolls this changelog, commits
  and tags. The release workflow fails a tag whose version has no section here.
- Dependabot for Cargo, GitHub Actions and the scripts' uv project, and a
  pre-commit configuration.

### Changed

- lancedb 0.39 → 0.41 and lance 12 → 14 (#4).
- The Python scripts follow: lancedb 0.41 and pylance 14, on Python 3.11 or
  newer.
- Dependencies updated to their newest releases at least 14 days old (#20):
  base64 0.23, dirs 7, rfd 0.18 and sha2 0.11, compatible updates across
  Cargo.lock (among them arrow 58.4.2 and DataFusion 54.2.0), pyarrow 26 for
  the Python scripts, and in CI the GitHub Actions and cargo-deny 0.21.
- Consistent theming: every button is primary, secondary, ghost or danger at
  one of three shared sizes, so buttons side by side match in font, height,
  radius and padding (the empty-state card's **Create sample database** no
  longer stands apart from **Browse…** and **Open…**). Pressed states are
  distinct from hover, button labels keep 4.5:1 contrast in every theme and
  state, and disabled buttons of every role share one muted look that keeps
  3:1 (the disabled **Run** button was hard to read). Plan view modes
  toggle like the other segmented buttons, tabs no longer turn bold when
  active, pick lists and their menus match the outlined buttons, and headings
  use two shared sizes.

### Fixed

- Building from source failed after bigdecimal 0.4.11 was removed from
  crates.io; Cargo.lock pins 0.4.10.
- Cargo.lock no longer locks yanked releases of async-executor, libsais-rs
  and yoke-derive.
- Headings and bold labels rendered in a serif face (such as URW Bookman) on
  systems without Open Sans: they asked for a semibold weight that the usual
  fallback fonts lack, and now use bold.

### Security

- Updated locked dependencies with published advisories: rustls 0.23.46
  (RUSTSEC-2026-0346, -0347, -0348, -0349), rustls-webpki 0.103.17
  (RUSTSEC-2026-0382), tokio 1.54.1 (RUSTSEC-2026-0386), url 2.5.9
  (RUSTSEC-2026-0592), zstd 0.13.5 (RUSTSEC-2026-0391) and zstd-safe 7.4.1
  (RUSTSEC-2026-0398, -0403).

## [0.1.0] - 2026-09-28

First release, with prebuilt binaries for Linux (x86-64, ARM64) and macOS
(Apple silicon, Intel).

### Added

- SQL over a local LanceDB database through DataFusion: joins, aggregates,
  window functions, CTEs, `EXPLAIN`, `INSERT INTO`, `CREATE TABLE … AS SELECT`
  and `DROP TABLE`.
- `vector_search` and `fts` table functions, and **Find similar** on a vector
  cell.
- A database explorer with row counts, versions, sizes and indexes, and
  one-click scalar, vector and full-text index builds.
- A SQL editor with syntax highlighting, selection runs, cancel and history.
- A virtualised results grid with sorting, resizing, a cell inspector and CSV
  export.
- Column profiles, a query-plan visualiser and bar, line, scatter and
  histogram charts.
- Images, audio, video and PDFs as first-class values: descriptions, previews,
  a media gallery, video filmstrips, media SQL functions, **Import media…** and
  colour-vector similarity search.
- Nine themes and a sample database.

[Unreleased]: https://github.com/justinrmiller/joust/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/justinrmiller/joust/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/justinrmiller/joust/releases/tag/v0.1.0
