// joust landing site: the app's nine themes, applied to the page.
// The palettes and syntax colours are joust's own (src/theme.rs); the last six
// palettes are iced's built-in ones. Loaded in <head> without `defer`, so a
// theme picked on an earlier visit applies before the first paint.
"use strict";

const THEMES = {
  "joust-light": {
    name: "Joust Light", bg: "#ffffff", text: "#1f1f1f", primary: "#f2c200",
    syntax: { kw: "#0b57d0", fn: "#8430ce", str: "#1a7f37", num: "#b35900", com: "#8a8a8a", op: "#5c5c5c" },
  },
  "joust-dark": {
    name: "Joust Dark", bg: "#1b1b1d", text: "#e8e8e6", primary: "#ffd84d",
    syntax: { kw: "#ffd84d", fn: "#82aaff", str: "#9ece6a", num: "#ff9e64", com: "#7a7a7a", op: "#b8b8b8" },
  },
  "lance-midnight": {
    name: "Lance Midnight", bg: "#0e1022", text: "#e4e6f5", primary: "#8b7cf6",
    syntax: { kw: "#a99bff", fn: "#5ccfe6", str: "#3dd68c", num: "#f5b84c", com: "#6b6f99", op: "#b5b8d6" },
  },
  nord: {
    name: "Nord", bg: "#2e3440", text: "#eceff4", primary: "#8fbcbb",
    syntax: { kw: "#81a1c1", fn: "#88c0d0", str: "#a3be8c", num: "#b48ead", com: "#7b88a1", op: "#d8dee9" },
  },
  dracula: {
    name: "Dracula", bg: "#282a36", text: "#f8f8f2", primary: "#bd93f9",
    syntax: { kw: "#ff79c6", fn: "#50fa7b", str: "#f1fa8c", num: "#bd93f9", com: "#7c86b8", op: "#f8f8f2" },
  },
  "solarized-light": {
    name: "Solarized Light", bg: "#fdf6e3", text: "#657b83", primary: "#2aa198",
    syntax: { kw: "#6c7f00", fn: "#268bd2", str: "#1f8079", num: "#d33682", com: "#93a1a1", op: "#657b83" },
  },
  "gruvbox-dark": {
    name: "Gruvbox Dark", bg: "#282828", text: "#fbf1c7", primary: "#458588",
    syntax: { kw: "#fb4934", fn: "#fabd2f", str: "#b8bb26", num: "#d3869b", com: "#928374", op: "#ebdbb2" },
  },
  "tokyo-night": {
    name: "Tokyo Night", bg: "#1a1b26", text: "#9aa5ce", primary: "#2ac3de",
    syntax: { kw: "#bb9af7", fn: "#7aa2f7", str: "#9ece6a", num: "#ff9e64", com: "#5f6996", op: "#89ddff" },
  },
  "catppuccin-mocha": {
    name: "Catppuccin Mocha", bg: "#1e1e2e", text: "#cdd6f4", primary: "#89b4fa",
    syntax: { kw: "#cba6f7", fn: "#89b4fa", str: "#a6e3a1", num: "#fab387", com: "#7f849c", op: "#94e2d5" },
  },
};

const THEME_KEY = "joust-theme";
const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
const toHex = (c) => `#${c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("")}`;

/** `a` blended towards `b` by `t` (0 = a, 1 = b), like theme::mix. */
const mix = (a, b, t) => toHex(rgb(a).map((v, i) => v + (rgb(b)[i] - v) * t));

function luminance(hex) {
  const [r, g, b] = rgb(hex).map((v) => {
    v /= 255;
    return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

/** The first of `color` moved towards `towards` by each step that reaches `min` on `bg`. */
function readable(color, towards, bg, min, steps = [0, 0.15, 0.3, 0.45, 0.6, 0.75, 1]) {
  return steps.map((t) => mix(color, towards, t)).find((c) => contrast(c, bg) >= min) ?? towards;
}

/** The custom properties styles.css reads, for one theme. */
function themeTokens(theme) {
  const { bg, text, primary } = theme;
  // Label on a primary fill, as theme::label_on picks it.
  const onPrimary = contrast(text, primary) >= 4.5
    ? text
    : contrast("#000000", primary) >= contrast("#ffffff", primary) ? "#000000" : "#ffffff";
  const dark = luminance(bg) < 0.5;
  // Secondary text, then text for fine print. Both keep 4.5:1, moving towards
  // the text colour where the theme's own contrast is low.
  const muted = readable(mix(text, bg, 0.36), text, bg, 4.5, [0, 0.25, 0.5, 0.75, 1]);
  let soft = readable(mix(text, bg, 0.2), text, bg, 4.5, [0, 0.5, 1]);
  if (contrast(muted, bg) > contrast(soft, bg)) soft = muted;
  return {
    "--bg": bg,
    "--text": text,
    "--primary": primary,
    "--on-primary": onPrimary,
    // Hover and press move a primary fill away from its label, so it only gains contrast.
    "--away": luminance(onPrimary) < 0.5 ? "#ffffff" : "#000000",
    "--soft": soft,
    "--muted": muted,
    // The primary colour where it is used as text (4.5:1) or an outline (3:1).
    "--accent": readable(primary, text, bg, 4.5),
    "--focus": readable(primary, text, bg, 3),
    "--kw": theme.syntax.kw,
    "--fn": theme.syntax.fn,
    "--str": theme.syntax.str,
    "--num": theme.syntax.num,
    "--com": theme.syntax.com,
    "--op": theme.syntax.op,
    "color-scheme": dark ? "dark" : "light",
  };
}

function savedTheme() {
  try {
    const id = localStorage.getItem(THEME_KEY);
    return id in THEMES ? id : "auto";
  } catch {
    return "auto";
  }
}

/** The theme in effect for a choice: "auto" follows the system's light or dark setting. */
const resolveTheme = (choice) => (choice in THEMES ? choice : systemDark.matches ? "joust-dark" : "joust-light");

/** Applies a choice ("auto" or a theme id) to the page and remembers it. */
function applyTheme(choice, remember = false) {
  const id = resolveTheme(choice);
  const root = document.documentElement;
  for (const [name, value] of Object.entries(themeTokens(THEMES[id]))) root.style.setProperty(name, value);
  root.dataset.theme = id;
  root.dataset.themeChoice = choice;
  document.querySelector('meta[name="theme-color"]')?.setAttribute("content", THEMES[id].bg);
  if (remember) {
    try {
      if (choice === "auto") localStorage.removeItem(THEME_KEY);
      else localStorage.setItem(THEME_KEY, choice);
    } catch { /* storage unavailable: the choice lasts until the page is closed */ }
  }
  document.dispatchEvent(new CustomEvent("themechange", { detail: { id, choice } }));
}

document.documentElement.classList.add("js");
// ?theme=<id> shows the page in a theme without remembering it, for links and screenshots.
const linkedTheme = new URLSearchParams(location.search).get("theme");
applyTheme(linkedTheme in THEMES ? linkedTheme : savedTheme());
systemDark.addEventListener?.("change", () => {
  if (document.documentElement.dataset.themeChoice === "auto") applyTheme("auto");
});
