"""Prepare the performance HUD's embedded Victoria artwork.

The source artwork lives in the repository's `assets` directory:
`victoria-fin-transparent.png` (the full-resolution Victoria script wordmark
with transparent ground) and `victoria-icon.png` (the high-resolution master
of `victoria-icon-256.png`). Both carry a wide transparent margin, and the
wordmark has faint stray pixels across its canvas, so crop by alpha before
downscaling to the handful of sizes the HUD actually draws at (up to 4x).

Run from anywhere:

    python crates/larp-overlay/assets/make-images.py
"""

from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[3] / "assets"


def trimmed(name: str) -> Image.Image:
    image = Image.open(ASSETS / name).convert("RGBA")
    alpha = image.getchannel("A").point(lambda value: 255 if value > 8 else 0)
    bounds = alpha.getbbox()
    if bounds is None:
        raise SystemExit(f"{name} has no visible pixels")
    return image.crop(bounds)


def write(image: Image.Image, width: int | None, height: int | None, name: str) -> None:
    if width is not None:
        height = round(image.height * width / image.width)
    elif height is not None:
        width = round(image.width * height / image.height)
    else:
        width, height = image.size
    resized = image if image.size == (width, height) else image.resize((width, height), Image.Resampling.LANCZOS)
    resized.save(HERE / name, optimize=True)
    print(f"{name}: {resized.width}x{resized.height}")


write(trimmed("victoria-fin-transparent.png"), 640, None, "victoria-wordmark.png")
write(trimmed("victoria-icon.png"), None, 192, "victoria-icon.png")
