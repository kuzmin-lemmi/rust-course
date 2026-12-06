"""Render SVG course diagrams to crisp 2x Retina PNGs using resvg-py."""

import base64
from pathlib import Path
import resvg_py


ROOT = Path(__file__).resolve().parent.parent
DIAGRAMS_DIR = ROOT / "assets" / "diagrams" / "stage-1"
AVATAR_PATH = ROOT / "assets" / "branding" / "avatar-stage1.jpg"


def get_avatar_data_uri() -> str:
    raw = AVATAR_PATH.read_bytes()
    b64 = base64.b64encode(raw).decode("ascii")
    return f"data:image/jpeg;base64,{b64}"


def render_all() -> None:
    avatar_uri = get_avatar_data_uri()
    svg_files = sorted(DIAGRAMS_DIR.glob("*.svg"))
    if not svg_files:
        raise SystemExit(f"No SVG files found in {DIAGRAMS_DIR}")

    for svg_path in svg_files:
        svg_text = svg_path.read_text(encoding="utf-8")
        if "__AVATAR_DATA_URI__" in svg_text:
            svg_text = svg_text.replace("__AVATAR_DATA_URI__", avatar_uri)

        png_bytes = resvg_py.svg_to_bytes(
            svg_string=svg_text,
            zoom=2,
        )
        out_path = svg_path.with_suffix(".png")
        out_path.write_bytes(png_bytes)
        print(f"Rendered {out_path.relative_to(ROOT)} ({len(png_bytes):,} bytes)")


if __name__ == "__main__":
    render_all()
