#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow>=11"]
# ///
"""Makes the landing site's images from the screenshots in docs/.

Run it again whenever those screenshots change:

    uv run joust-landing-site/make_assets.py

It writes assets/: the results view in every theme (full size and a thumbnail),
the tour crops, the Hugging Face and LanceDB Enterprise shots, the icons and the
link preview.
It also writes the app's own icon, ../assets/icon.png, which joust shows on its
window, in the taskbar and in the macOS Dock.
"""

import shutil
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

SITE = Path(__file__).resolve().parent
DOCS = SITE.parent / "docs"
ASSETS = SITE / "assets"
APP_ICON = SITE.parent / "assets" / "icon.png"

THEMES = [
    "joust-light",
    "joust-dark",
    "lance-midnight",
    "nord",
    "dracula",
    "solarized-light",
    "gruvbox-dark",
    "tokyo-night",
    "catppuccin-mocha",
]

# The screenshots are 1440x900. This box is the results pane: its tabs, the
# grid or the view in use, and the inspector, without the status bar.
RESULTS_PANE = (303, 345, 1440, 873)

TOUR = {
    "results": ("results.png", RESULTS_PANE),
    "columns": ("columns.png", RESULTS_PANE),
    "media": ("video.png", RESULTS_PANE),
    "plan": ("plan.png", RESULTS_PANE),
    "chart": ("chart.png", RESULTS_PANE),
}
# Full windows: a dataset opened from the Hugging Face Hub, and the Enterprise screens.
HUB = "hugging-face-dataset.png"
ENTERPRISE = ["function", "jobs", "dashboards"]

# Joust Dark, for the icon and the link preview.
DARK_BG = (0x1B, 0x1B, 0x1D)
GOLD = (0xFF, 0xD8, 0x4D)
TEXT = (0xE8, 0xE8, 0xE6)
MUTED = (0xA3, 0xA3, 0xA2)


def save_webp(image: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    # Quality 90 keeps the UI text sharp at about a quarter of the PNG size.
    image.convert("RGB").save(path, "WEBP", quality=90, method=6)
    kb = path.stat().st_size // 1024
    print(f"{path.relative_to(SITE)}  {image.width}x{image.height}  {kb} KB")


# The icon: a lance on a rounded square, on a 64x64 grid. The lance's outline
# is given along its length (u, from the butt of the grip to the tip) and
# across it (v): the grip, the flared vamplate that guards the hand, and the
# long tapering shaft.
LANCE = [
    (2, 2.6),
    (10, 2.6),
    (10, 9.5),
    (15.5, 3.8),
    (60, 0),
    (15.5, -3.8),
    (10, -9.5),
    (10, -2.6),
    (2, -2.6),
]
# Where the butt sits, and the lance pointing up and to the right.
BUTT = (10.5, 53.5)
ALONG = (2**-0.5, -(2**-0.5))
ACROSS = (2**-0.5, 2**-0.5)


def lance_points() -> list[tuple[float, float]]:
    return [
        (BUTT[0] + u * ALONG[0] + v * ACROSS[0], BUTT[1] + u * ALONG[1] + v * ACROSS[1])
        for u, v in LANCE
    ]


def icon_svg() -> str:
    points = " ".join(f"{x:.2f},{y:.2f}" for x, y in lance_points())
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">\n'
        '  <rect width="64" height="64" rx="14" fill="#1b1b1d"/>\n'
        f'  <polygon points="{points}" fill="#ffd84d"/>\n'
        "</svg>\n"
    )


def draw_icon(size: int) -> Image.Image:
    """The same icon as icon_svg(), as a size x size image."""
    scale = size * 4 / 64  # drawn at 4x, then scaled down for smooth edges
    big = Image.new("RGBA", (size * 4, size * 4), (0, 0, 0, 0))
    draw = ImageDraw.Draw(big)
    draw.rounded_rectangle(
        (0, 0, size * 4 - 1, size * 4 - 1), radius=14 * scale, fill=DARK_BG
    )
    draw.polygon([(x * scale, y * scale) for x, y in lance_points()], fill=GOLD)
    return big.resize((size, size), Image.LANCZOS)


def app_icon(size: int) -> Image.Image:
    """The icon with the margin of Apple's icon grid (824 of 1024), so it sits
    at the same size as other apps in the Dock."""
    body = round(size * 824 / 1024)
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    offset = (size - body) // 2
    canvas.alpha_composite(draw_icon(body), (offset, offset))
    return canvas


def font(spec: str, size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    """A system font matching a fontconfig pattern, or Pillow's own."""
    try:
        path = subprocess.run(
            ["fc-match", "-f", "%{file}", spec],
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        return ImageFont.truetype(path, size)
    except (OSError, subprocess.CalledProcessError):
        return ImageFont.load_default(size)


def og_image() -> Image.Image:
    """The 1200x630 link preview: the name on the left, the app on the right."""
    card = Image.new("RGB", (1200, 630), DARK_BG)
    shot = Image.open(DOCS / "themes" / "joust-dark.png").convert("RGB")
    shot = shot.resize((800, 500), Image.LANCZOS)
    x, y = 520, 150
    shadow = Image.new("L", card.size, 0)
    ImageDraw.Draw(shadow).rounded_rectangle(
        (x, y + 16, x + 800, y + 516), radius=12, fill=200
    )
    card.paste((0, 0, 0), (0, 0), shadow.filter(ImageFilter.GaussianBlur(28)))
    mask = Image.new("L", shot.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, 799, 499), radius=12, fill=255)
    card.paste(shot, (x, y), mask)
    ImageDraw.Draw(card).rounded_rectangle(
        (x, y, x + 800, y + 500), radius=12, outline=(0x3A, 0x3A, 0x3D), width=2
    )

    card.paste(draw_icon(88), (72, 96), draw_icon(88))
    draw = ImageDraw.Draw(card)
    draw.text((72, 210), "joust", font=font("Lato:black", 96), fill=TEXT)
    body = font("Lato:bold", 34)
    for i, line in enumerate(["A desktop SQL", "workbench for", "LanceDB"]):
        draw.text((74, 340 + i * 46), line, font=body, fill=GOLD if i == 2 else TEXT)
    draw.text((74, 512), "Linux and macOS", font=font("Lato", 24), fill=MUTED)
    return card


def main() -> None:
    if ASSETS.exists():
        shutil.rmtree(ASSETS)

    for name in THEMES:
        shot = Image.open(DOCS / "themes" / f"{name}.png")
        save_webp(shot, ASSETS / "themes" / f"{name}.webp")
        save_webp(
            shot.resize((480, 300), Image.LANCZOS),
            ASSETS / "themes" / f"{name}-thumb.webp",
        )

    for name, (source, box) in TOUR.items():
        save_webp(
            Image.open(DOCS / "screenshots" / source).crop(box),
            ASSETS / "tour" / f"{name}.webp",
        )

    save_webp(Image.open(DOCS / "screenshots" / HUB), ASSETS / "hub" / "dataset.webp")

    for name in ENTERPRISE:
        save_webp(
            Image.open(DOCS / "screenshots" / f"{name}.png"),
            ASSETS / "enterprise" / f"{name}.webp",
        )

    (ASSETS / "favicon.svg").write_text(icon_svg())
    draw_icon(64).save(ASSETS / "favicon.png")
    draw_icon(180).save(ASSETS / "apple-touch-icon.png")
    og_image().save(ASSETS / "og-image.png", optimize=True)
    print("assets/favicon.svg, favicon.png, apple-touch-icon.png, og-image.png")

    APP_ICON.parent.mkdir(exist_ok=True)
    app_icon(512).save(APP_ICON, optimize=True)
    print(f"{APP_ICON.relative_to(SITE.parent)} (the app's icon)")


if __name__ == "__main__":
    main()
