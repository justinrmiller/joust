// joust landing site: SQL colouring, the typing editor in the hero, the theme
// picker, the Enterprise screen switch, OS-aware download links and the
// latest-release lookup. Plain ES2020, no dependencies. Without JavaScript the
// page still works: the links fall back to the GitHub releases page.
"use strict";

const REPO = "justinrmiller/joust";
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");

/* ----------------------------------------------------------- SQL colours */

// The same rules as the app's highlighter (src/highlight.rs): keywords, names
// followed by "(" as functions, strings, numbers, "--" comments and operators.
const KEYWORDS = new Set([
  "ALL", "ALTER", "AND", "AS", "ASC", "BETWEEN", "BY", "CASE", "CAST", "CREATE", "CROSS",
  "DELETE", "DESC", "DESCRIBE", "DISTINCT", "DROP", "ELSE", "END", "EXCEPT", "EXISTS",
  "EXPLAIN", "ANALYZE", "FALSE", "FILTER", "FROM", "FULL", "GROUP", "HAVING", "IF", "ILIKE",
  "IN", "INNER", "INSERT", "INTERSECT", "INTERVAL", "INTO", "IS", "JOIN", "LEFT", "LIKE",
  "LIMIT", "NOT", "NULL", "OFFSET", "ON", "OR", "ORDER", "OUTER", "OVER", "PARTITION",
  "REPLACE", "RIGHT", "SELECT", "SET", "SHOW", "TABLE", "THEN", "TRUE", "UNION", "UPDATE",
  "USING", "VALUES", "VIEW", "WHEN", "WHERE", "WINDOW", "WITH",
]);
const TOKEN = /(--[^\n]*)|('(?:[^']|'')*'?)|("[^"]*"?)|(\d[\w.]*)|([A-Za-z_]\w*)(?=(\s*\()?)|([=<>!+*/%|-])/g;

/** Returns `sql` as HTML with each token in a span of its class. */
function highlightSql(sql) {
  const escape = (s) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  let html = "";
  let last = 0;
  for (const m of sql.matchAll(TOKEN)) {
    const [text, comment, string, quoted, number, word, call, operator] = m;
    let cls = null;
    if (comment) cls = "com";
    else if (string) cls = "str";
    else if (quoted) cls = null; // quoted identifiers stay uncoloured, as in the app
    else if (number) cls = "num";
    else if (word) cls = KEYWORDS.has(word.toUpperCase()) ? "kw" : call ? "fn" : null;
    else if (operator) cls = "op";
    html += escape(sql.slice(last, m.index));
    html += cls ? `<span class="${cls}">${escape(text)}</span>` : escape(text);
    last = m.index + text.length;
  }
  return html + escape(sql.slice(last));
}

document.querySelectorAll("code.sql").forEach((el) => { el.innerHTML = highlightSql(el.textContent); });

/* ------------------------------------------------------- Typing editor */

(() => {
  const typed = document.getElementById("typed");
  const run = document.querySelector(".run-chip");
  if (!typed || !run) return;
  const queries = [
    "SELECT title, year, genre, poster FROM movies ORDER BY genre, year;",
    "SELECT title, _distance FROM vector_search('movies', 'vector', '[0.75, 0.1, 0, 0, 0, 0.55, 0, 0.35]', 8);",
    "SELECT id, title, _score FROM fts('movies', '{\"match\": {\"column\": \"title\", \"terms\": \"die hard\"}}');",
    "SELECT title, media_duration(clip) AS seconds, media_codec(clip) AS codec FROM trailers;",
    "CREATE TABLE miyazaki AS SELECT title, year FROM movies WHERE director = 'Hayao Miyazaki';",
  ];
  // The page loads with the first query already typed.
  let query = 0, shown = queries[0].length, timer = 0, visible = false;

  function show(text) {
    typed.innerHTML = highlightSql(text);
    typed.scrollLeft = typed.scrollWidth; // keep the end of the line in view
    typed.classList.toggle("scrolled", typed.scrollLeft > 0);
  }

  function next() {
    query = (query + 1) % queries.length;
    shown = 0;
    typed.classList.add("caret");
    tick();
  }

  /** Presses Run, holds the query for a moment, then starts the next one. */
  function finish() {
    typed.classList.remove("caret");
    run.classList.add("pressed");
    setTimeout(() => run.classList.remove("pressed"), 180);
    timer = setTimeout(next, 2600);
  }

  function tick() {
    const sql = queries[query];
    if (shown >= sql.length) return finish();
    shown += 1;
    show(sql.slice(0, shown));
    timer = setTimeout(tick, 28 + Math.random() * 40);
  }

  // Runs only while the editor is on screen, the tab is visible and motion is welcome.
  function update() {
    clearTimeout(timer);
    if (reducedMotion.matches || !visible || document.hidden) {
      typed.classList.remove("caret");
      if (reducedMotion.matches) {
        shown = queries[query].length;
        show(queries[query]);
      }
      return;
    }
    typed.classList.add("caret");
    timer = setTimeout(tick, 900);
  }

  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; update(); }).observe(typed);
  document.addEventListener("visibilitychange", update);
  reducedMotion.addEventListener?.("change", update);
})();

/* ----------------------------------------------------------------- Themes */

(() => {
  const select = document.getElementById("theme-select");
  const tiles = document.querySelectorAll(".theme-tile");
  const status = document.getElementById("theme-status");
  const heroImg = document.getElementById("hero-img");
  const heroAlt = heroImg.alt;
  let announce = false;

  function sync({ id, choice }) {
    select.value = choice;
    tiles.forEach((tile) => tile.setAttribute("aria-pressed", String(tile.dataset.theme === id)));
    // The <source> only covers the no-JavaScript case; from here on the script picks the shot.
    document.getElementById("hero-dark")?.remove();
    heroImg.src = `assets/themes/${id}.webp`;
    heroImg.alt = `${heroAlt} Shown in the ${THEMES[id].name} theme.`;
    const auto = choice === "auto" ? " (matching your system)" : "";
    status.textContent = announce ? `This page is now in ${THEMES[id].name}${auto}.` : `This page is in ${THEMES[id].name}${auto}.`;
  }

  document.addEventListener("themechange", (e) => sync(e.detail));
  select.addEventListener("change", () => { announce = true; applyTheme(select.value, true); });
  tiles.forEach((tile) => tile.addEventListener("click", () => {
    announce = true;
    applyTheme(tile.dataset.theme, true);
  }));
  const root = document.documentElement;
  sync({ id: root.dataset.theme, choice: root.dataset.themeChoice });
})();

/* ----------------------------------------------- Enterprise screen switch */

(() => {
  const tabs = [...document.querySelectorAll('.segmented [role="tab"]')];
  if (!tabs.length) return;

  function select(tab, focus = false) {
    for (const t of tabs) {
      const on = t === tab;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
      document.getElementById(t.getAttribute("aria-controls")).hidden = !on;
    }
    if (focus) tab.focus();
  }

  tabs.forEach((tab, i) => {
    tab.addEventListener("click", () => select(tab));
    tab.addEventListener("keydown", (e) => {
      const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
      if (step) select(tabs[(i + step + tabs.length) % tabs.length], true);
      else if (e.key === "Home") select(tabs[0], true);
      else if (e.key === "End") select(tabs[tabs.length - 1], true);
      else return;
      e.preventDefault();
    });
  });
  select(tabs[0]);
})();

/* ------------------------------------------------------ Platform tweaks */

function detectOS() {
  const ua = navigator.userAgent;
  const platform = navigator.userAgentData?.platform || navigator.platform || "";
  if (/Android|iPhone|iPad|iPod/i.test(ua)) return "mobile";
  if (/mac/i.test(platform) || /Mac OS X/.test(ua)) return "mac";
  if (/linux|x11|cros/i.test(platform) || /Linux|X11/.test(ua)) return "linux";
  if (/win/i.test(platform)) return "windows";
  return "other";
}

const os = detectOS();
const heroDownload = document.getElementById("hero-download");

if (os === "mac") {
  heroDownload.textContent = "Download for Mac";
  document.querySelectorAll("kbd[data-mod]").forEach((k) => { k.textContent = "Cmd"; });
  const note = document.querySelector(".mod-note");
  if (note) note.textContent = "Shown for macOS. On Linux, use Ctrl where you see Cmd.";
} else if (os === "linux") {
  heroDownload.textContent = "Download for Linux";
} else {
  heroDownload.textContent = "Download for Linux or macOS";
}
document.querySelectorAll(`[data-platform="${os}"]`).forEach((el) => el.classList.add("recommended"));

/* --------------------------------------------------------- Latest release */

// Release archives are named joust-<version>-<target>.tar.gz (scripts/package.sh).
const ASSET_PATTERNS = {
  "mac-arm": /-aarch64-apple-darwin\.tar\.gz$/,
  "mac-intel": /-x86_64-apple-darwin\.tar\.gz$/,
  "linux-x86": /-x86_64-unknown-linux-gnu\.tar\.gz$/,
  "linux-arm": /-aarch64-unknown-linux-gnu\.tar\.gz$/,
};
const CACHE_KEY = "joust-latest-release";

async function fetchLatestRelease() {
  try {
    const cached = sessionStorage.getItem(CACHE_KEY);
    if (cached) return JSON.parse(cached);
  } catch { /* storage unavailable: fall through to the network */ }

  const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
    headers: { Accept: "application/vnd.github+json" },
  });
  if (!res.ok) throw new Error(`GitHub API ${res.status}`);
  const json = await res.json();
  const release = {
    tag: json.tag_name,
    published: json.published_at,
    assets: (json.assets || []).map((a) => ({ name: a.name, url: a.browser_download_url })),
  };
  try { sessionStorage.setItem(CACHE_KEY, JSON.stringify(release)); } catch { /* ignore */ }
  return release;
}

function applyRelease(release) {
  document.querySelectorAll("[data-asset]").forEach((link) => {
    const pattern = ASSET_PATTERNS[link.dataset.asset];
    const asset = pattern && release.assets.find((a) => pattern.test(a.name));
    if (asset) link.href = asset.url;
  });
  if (release.tag) {
    document.querySelectorAll("[data-version]").forEach((el) => { el.textContent = `joust ${release.tag.replace(/^v/, "")}`; });
  }
  if (release.published) {
    const date = new Date(release.published).toLocaleDateString(undefined, {
      year: "numeric", month: "short", day: "numeric",
    });
    document.querySelectorAll("[data-release-date]").forEach((el) => { el.textContent = `, released ${date}`; });
  }
}

// Links already point at the GitHub releases page, so a failure here is harmless.
fetchLatestRelease().then(applyRelease).catch(() => {});
