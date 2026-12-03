"""
Bake vector (SVG) brand wordmarks, squircle emblems, master 1024px app icons,
Windows .ico bundles, Tauri icon sets, and Android mipmaps for 知系 · Keep Suite:
  - 知序 KeepDesk  (Default: Cobalt Blue)
  - 知衡 KeepWise  (Default: Emerald Private-Bank Green)
  - 知律 KeepPace  (Default: Sage Botanical Green)

Wordmark typography is outlined into SVG paths (no runtime font dependency):
  - Chinese: Noto Serif SC SemiBold (weight ~620-660)
  - English: Inter Medium (fallback: Segoe UI / Arial)

Usage: python scripts/bake-brand-assets.py [--wordmarks-only] [--app keepdesk|keepwise|keeppace]
"""

import json
import math
import os
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
BRAND_ASSETS_DIR = ROOT / "packages" / "brand" / "assets"
ICONS_OUT_DIR = ROOT / "generated-icons"

CN_FONT_CANDIDATES = [
    r"C:\Windows\Fonts\NotoSerifSC-VF.ttf",
    r"C:\Windows\Fonts\SourceHanSerifSC-SemiBold.otf",
    r"C:\Windows\Fonts\STSONG.TTF",
]
EN_FONT_CANDIDATES = [
    os.path.expandvars(r"%LOCALAPPDATA%\Microsoft\Windows\Fonts\Inter-Medium.ttf"),
    r"C:\Windows\Fonts\Inter-Medium.ttf",
    r"C:\Windows\Fonts\segoeuib.ttf",
    r"C:\Windows\Fonts\segoeui.ttf",
]


def pick_font(candidates: list[str]) -> str:
    for path in candidates:
        if os.path.exists(path):
            return path
    raise FileNotFoundError(f"None of the candidate fonts exist: {candidates}")


CN_FONT_PATH = pick_font(CN_FONT_CANDIDATES)
EN_FONT_PATH = pick_font(EN_FONT_CANDIDATES)

PALETTES = {
    "cobalt": {
        "light": {"g1": (79, 70, 229), "g2": (29, 78, 216), "en": (79, 70, 229)},
        "dark": {"g1": (99, 102, 241), "g2": (56, 189, 248), "en": (129, 140, 248)},
    },
    "emerald": {
        "light": {"g1": (16, 158, 144), "g2": (5, 134, 102), "en": (15, 118, 110)},
        "dark": {"g1": (20, 184, 166), "g2": (5, 142, 105), "en": (94, 234, 212)},
    },
    "sage": {
        "light": {"g1": (77, 141, 96), "g2": (50, 102, 68), "en": (50, 102, 68)},
        "dark": {"g1": (121, 184, 134), "g2": (78, 140, 96), "en": (158, 212, 169)},
    },
    "warm": {
        "light": {"g1": (168, 110, 56), "g2": (122, 72, 28), "en": (138, 85, 38)},
        "dark": {"g1": (220, 185, 140), "g2": (168, 114, 62), "en": (230, 201, 161)},
    },
}

APPS = [
    {"id": "keepdesk", "cn": "知序", "en": "KeepDesk", "default_palette": "cobalt"},
    {"id": "keepwise", "cn": "知衡", "en": "KeepWise", "default_palette": "emerald"},
    {"id": "keeppace", "cn": "知律", "en": "KeepPace", "default_palette": "sage"},
    {"id": "keepflow", "cn": "知脉", "en": "KeepFlow", "default_palette": "warm"},
]


def load_cn_font(size: int, weight: int = 650) -> ImageFont.FreeTypeFont:
    f = ImageFont.truetype(CN_FONT_PATH, size)
    try:
        f.set_variation_by_axes([weight])
    except Exception:
        pass
    return f


def load_en_font(size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(EN_FONT_PATH, size)


def _arc(cx: float, cy: float, r: float, a0: float, a1: float, n: int = 48) -> list[tuple[float, float]]:
    return [
        (cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n)))
        for i in range(n + 1)
    ]


def _cubic(
    p0: tuple[float, float],
    p1: tuple[float, float],
    p2: tuple[float, float],
    p3: tuple[float, float],
    n: int = 36,
) -> list[tuple[float, float]]:
    pts = []
    for i in range(n + 1):
        t = i / n
        mt = 1.0 - t
        x = (mt**3) * p0[0] + 3 * (mt**2) * t * p1[0] + 3 * mt * (t**2) * p2[0] + (t**3) * p3[0]
        y = (mt**3) * p0[1] + 3 * (mt**2) * t * p1[1] + 3 * mt * (t**2) * p2[1] + (t**3) * p3[1]
        pts.append((x, y))
    return pts


# 知脉 KeepFlow「双脉汇流」：24 网格，与 BrandLockup.tsx SVG 一一对应
KEEPFLOW_GLYPH = [
    ("s", _arc(6.6, 5.4, 2.4, 0, 360)),
    ("s", _arc(6.6, 18.6, 2.4, 0, 360)),
    ("s", _arc(17.4, 7.4, 2.4, 0, 360)),
    ("s", [(6.6, 7.8), (6.6, 16.2)]),
    ("s", _cubic((17.4, 9.8), (17.4, 14.4), (10.6, 12.7), (6.6, 15.8))),
]


# 知衡 KeepWise「支点天平」：24 网格，与 packages/ui BrandLockup 的 SVG 字形一一对应
# ("s", pts) 描边折线；("fs", pts) 填充并描边的闭合形（秤盘）
KEEPWISE_GLYPH = [
    ("s", [(3.0, 5.4), (21.0, 5.4)]),
    ("s", [(12.0, 5.4), (12.0, 8.4)]),
    ("s", [(12.0, 8.4), (8.4, 18.8), (15.6, 18.8), (12.0, 8.4)]),
    ("s", [(2.0, 11.8), (4.6, 5.4), (7.2, 11.8)]),
    ("s", [(16.8, 11.8), (19.4, 5.4), (22.0, 11.8)]),
    ("fs", _arc(4.6, 11.8, 2.6, 0, 180)),
    ("fs", _arc(19.4, 11.8, 2.6, 0, 180)),
]


def draw_stroke_glyph(
    draw: ImageDraw.ImageDraw, prims: list, x0: float, y0: float, box: float, stroke_units: float, fill
) -> None:
    """Rasterize a 24-grid line glyph with round caps & joins (SVG stroke-linecap/linejoin=round)."""
    k = box / 24.0
    w = stroke_units * k
    r = w / 2.0
    for kind, pts in prims:
        pts = [(x0 + x * k, y0 + y * k) for x, y in pts]
        if kind == "fs":
            draw.polygon(pts, fill=fill)
            pts = pts + [pts[0]]
        draw.line(pts, fill=fill, width=max(1, int(round(w))))
        for cx, cy in pts:
            draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=fill)


def draw_squircle_icon(app_id: str, size: int, g1: tuple[int, int, int], g2: tuple[int, int, int]) -> Image.Image:
    ss = size * 2  # 2x supersampling
    img = Image.new("RGBA", (ss, ss), (0, 0, 0, 0))
    px = img.load()
    denom = max(1, 2 * ss - 2)
    for y in range(ss):
        for x in range(ss):
            t = (x + y) / denom
            r = int(g1[0] + (g2[0] - g1[0]) * t)
            g = int(g1[1] + (g2[1] - g1[1]) * t)
            b = int(g1[2] + (g2[2] - g1[2]) * t)
            # Subtle top-left specular sheen
            dx = (x / ss) - 0.22
            dy = (y / ss) - 0.14
            gloss = max(0.0, 1.0 - math.hypot(dx, dy) * 1.45) * 26.0
            px[x, y] = (
                min(255, int(r + gloss)),
                min(255, int(g + gloss)),
                min(255, int(b + gloss)),
                255,
            )

    mask = Image.new("L", (ss, ss), 0)
    mdraw = ImageDraw.Draw(mask)
    rad = int(ss * 0.25)
    mdraw.rounded_rectangle([0, 0, ss - 1, ss - 1], radius=rad, fill=255)

    draw = ImageDraw.Draw(img)
    pad = int(ss * 0.21)
    inner = ss - 2 * pad
    white = (255, 255, 255, 248)

    if app_id == "keepdesk":
        gap = max(2, int(inner * 0.13))
        cell = (inner - gap) // 2
        cr = max(3, int(cell * 0.24))
        sw = max(3, int(ss * 0.056))
        draw.rounded_rectangle([pad, pad, pad + cell, pad + cell], radius=cr, outline=white, width=sw)
        cx0, cy0 = pad + cell + gap, pad
        draw.ellipse([cx0, cy0, cx0 + cell, cy0 + cell], outline=white, width=sw)
        draw.rounded_rectangle([pad, pad + cell + gap, pad + cell, pad + 2 * cell + gap], radius=cr, outline=white, width=sw)
        draw.rounded_rectangle(
            [pad + cell + gap, pad + cell + gap, pad + 2 * cell + gap, pad + 2 * cell + gap],
            radius=cr,
            outline=white,
            width=sw,
        )
    elif app_id == "keepwise":
        # 描边 2.3/24 ≈ KeepDesk 烘焙线宽 (0.056 × 画布)
        draw_stroke_glyph(draw, KEEPWISE_GLYPH, pad, pad, inner, 2.3, white)
    elif app_id == "keepflow":
        draw_stroke_glyph(draw, KEEPFLOW_GLYPH, pad, pad, inner, 2.3, white)
    else:
        pts = [
            (0.02, 0.54),
            (0.24, 0.54),
            (0.36, 0.69),
            (0.50, 0.14),
            (0.65, 0.84),
            (0.76, 0.42),
            (0.84, 0.54),
            (0.98, 0.54),
        ]
        coords = [(pad + px_ * inner, pad + py_ * inner) for px_, py_ in pts]
        sw = max(4, int(ss * 0.072))
        draw.line(coords, fill=white, width=sw, joint="curve")
        r_cap = sw / 2.0
        for cx, cy in coords:
            draw.ellipse([cx - r_cap, cy - r_cap, cx + r_cap, cy + r_cap], fill=white)

    out = Image.new("RGBA", (ss, ss), (0, 0, 0, 0))
    out.paste(img, (0, 0), mask)
    return out.resize((size, size), Image.Resampling.LANCZOS)


def draw_wordmark_only(cn_text: str, en_text: str, mode: str, scale: int = 3) -> Image.Image:
    W = 190 * scale
    H = 38 * scale
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    cn_color = (15, 23, 42, 255) if mode == "light" else (241, 245, 249, 255)
    en_color = (100, 116, 139, 242) if mode == "light" else (148, 163, 184, 238)

    f_cn = load_cn_font(int(19.5 * scale), weight=660 if mode == "light" else 620)
    f_en = load_en_font(int(10.0 * scale))

    x = 2 * scale
    cur_x = x
    for ch in cn_text:
        draw.text((cur_x, int(1.0 * scale)), ch, font=f_cn, fill=cn_color)
        bb = draw.textbbox((cur_x, int(1.0 * scale)), ch, font=f_cn)
        cur_x = bb[2] + int(1.4 * scale)

    cur_x = x
    for ch in en_text:
        draw.text((cur_x, int(23.5 * scale)), ch, font=f_en, fill=en_color)
        bb = draw.textbbox((cur_x, int(23.5 * scale)), ch, font=f_en)
        cur_x = bb[2] + int(0.45 * scale)

    bbox = img.getbbox()
    if bbox:
        right = min(W, bbox[2] + 3 * scale)
        img = img.crop((0, 0, right, H))
    return img


WORDMARK_SCALE = 3


def _hex(rgb: tuple[int, ...]) -> str:
    return "#{:02x}{:02x}{:02x}".format(*rgb[:3])


def _num(v: float) -> str:
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return "0" if s in ("", "-0") else s


def _glyph_paths(font_path: str, text: str, origins: list[int], baseline: float, px_size: int, location=None) -> str:
    """Outline each character at its Pillow pen origin and return one SVG path `d` string (1x units)."""
    from fontTools.pens.svgPathPen import SVGPathPen
    from fontTools.pens.transformPen import TransformPen
    from fontTools.ttLib import TTFont

    font = TTFont(font_path, lazy=True)
    glyph_set = font.getGlyphSet(location=location) if location else font.getGlyphSet()
    cmap = font.getBestCmap()
    k = px_size / font["head"].unitsPerEm / WORDMARK_SCALE
    parts = []
    for ch, ox in zip(text, origins):
        pen = SVGPathPen(glyph_set, ntos=_num)
        glyph_set[cmap[ord(ch)]].draw(TransformPen(pen, (k, 0, 0, -k, ox / WORDMARK_SCALE, baseline / WORDMARK_SCALE)))
        parts.append(pen.getCommands())
    return "".join(parts)


def draw_wordmark_svg(cn_text: str, en_text: str, mode: str) -> str:
    """Vector twin of draw_wordmark_only: same pen positions, glyphs converted to outlines.

    Layout (origins, baselines, crop width) is measured with Pillow exactly as the raster bake did,
    so the SVG drops in at the same 1x size (height 38) with no font dependency at runtime.
    """
    scale = WORDMARK_SCALE
    weight = 660 if mode == "light" else 620
    f_cn = load_cn_font(int(19.5 * scale), weight=weight)
    f_en = load_en_font(int(10.0 * scale))
    probe = ImageDraw.Draw(Image.new("RGBA", (1, 1)))

    def origins(text: str, font: ImageFont.FreeTypeFont, y: int, gap: float) -> list[int]:
        out, cur = [], 2 * scale
        for ch in text:
            out.append(cur)
            cur = probe.textbbox((cur, y), ch, font=font)[2] + int(gap * scale)
        return out

    cn_y, en_y = int(1.0 * scale), int(23.5 * scale)
    cn_d = _glyph_paths(
        CN_FONT_PATH, cn_text, origins(cn_text, f_cn, cn_y, 1.4), cn_y + f_cn.getmetrics()[0], int(19.5 * scale),
        location={"wght": weight},
    )
    en_d = _glyph_paths(
        EN_FONT_PATH, en_text, origins(en_text, f_en, en_y, 0.45), en_y + f_en.getmetrics()[0], int(10.0 * scale)
    )

    width = draw_wordmark_only(cn_text, en_text, mode, scale=scale).size[0] / scale
    height = 38
    cn_color = (15, 23, 42) if mode == "light" else (241, 245, 249)
    en_color, en_alpha = ((100, 116, 139), 242) if mode == "light" else ((148, 163, 184), 238)
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{_num(width)}" height="{height}" '
        f'viewBox="0 0 {_num(width)} {height}" role="img" aria-label="{cn_text} {en_text}">'
        f'<path fill="{_hex(cn_color)}" d="{cn_d}"/>'
        f'<path fill="{_hex(en_color)}" fill-opacity="{_num(en_alpha / 255)}" d="{en_d}"/>'
        "</svg>\n"
    )


def bake_wordmarks(manifest: dict) -> None:
    """Write wordmark_<app>_<mode>.svg and drop the superseded raster wordmarks."""
    for app in APPS:
        for mode in ("light", "dark"):
            fname = f"wordmark_{app['id']}_{mode}.svg"
            out_path = BRAND_ASSETS_DIR / fname
            out_path.write_text(draw_wordmark_svg(app["cn"], app["en"], mode), encoding="utf-8", newline="\n")
            legacy_png = BRAND_ASSETS_DIR / f"wordmark_{app['id']}_{mode}.png"
            if legacy_png.exists():
                legacy_png.unlink()
            manifest["wordmarks"][f"{app['id']}_{mode}"] = {"file": fname, "bytes": out_path.stat().st_size}


def bake_tauri_and_android_icons(app_id: str, master_1024: Image.Image) -> None:
    app_dir = ICONS_OUT_DIR / app_id
    tauri_dir = app_dir / "tauri"
    android_dir = app_dir / "android"
    tauri_dir.mkdir(parents=True, exist_ok=True)
    android_dir.mkdir(parents=True, exist_ok=True)

    # Standard Tauri desktop icons
    master_1024.save(tauri_dir / "icon.png", optimize=True)
    for fname, sz in [
        ("32x32.png", 32),
        ("64x64.png", 64),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
        ("Square30x30Logo.png", 30),
        ("Square44x44Logo.png", 44),
        ("Square71x71Logo.png", 71),
        ("Square89x89Logo.png", 89),
        ("Square107x107Logo.png", 107),
        ("Square142x142Logo.png", 142),
        ("Square150x150Logo.png", 150),
        ("Square284x284Logo.png", 284),
        ("Square310x310Logo.png", 310),
        ("StoreLogo.png", 50),
    ]:
        master_1024.resize((sz, sz), Image.Resampling.LANCZOS).save(tauri_dir / fname, optimize=True)

    # Multi-resolution Windows .ico
    master_1024.save(
        tauri_dir / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    # macOS .icns（Pillow 由 1024 母版逐级缩放 16–1024）
    master_1024.save(tauri_dir / "icon.icns", format="ICNS")

    # Android mipmaps (KeepWise & KeepPace)
    if app_id in ("keepwise", "keeppace"):
        for density, sz, fg_sz in [
            ("mipmap-mdpi", 48, 108),
            ("mipmap-hdpi", 72, 162),
            ("mipmap-xhdpi", 96, 216),
            ("mipmap-xxhdpi", 144, 324),
            ("mipmap-xxxhdpi", 192, 432),
        ]:
            d_dir = android_dir / density
            d_dir.mkdir(parents=True, exist_ok=True)
            resized = master_1024.resize((sz, sz), Image.Resampling.LANCZOS)
            resized.save(d_dir / "ic_launcher.png", optimize=True)
            resized.save(d_dir / "ic_launcher_round.png", optimize=True)
            # Adaptive icon foreground (centered with safe zone)
            fg = Image.new("RGBA", (fg_sz, fg_sz), (0, 0, 0, 0))
            inner_sz = int(fg_sz * 0.66)
            offset = (fg_sz - inner_sz) // 2
            fg.paste(master_1024.resize((inner_sz, inner_sz), Image.Resampling.LANCZOS), (offset, offset))
            fg.save(d_dir / "ic_launcher_foreground.png", optimize=True)


def main() -> None:
    import sys

    BRAND_ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    ICONS_OUT_DIR.mkdir(parents=True, exist_ok=True)

    manifest_path = BRAND_ASSETS_DIR / "manifest.json"
    manifest = {"cn_font": CN_FONT_PATH, "en_font": EN_FONT_PATH, "wordmarks": {}, "icons": {}}

    # 1. Vector wordmarks (light & dark), glyphs outlined from Noto Serif SC + Inter
    bake_wordmarks(manifest)

    if "--wordmarks-only" in sys.argv:
        if manifest_path.exists():
            manifest["icons"] = json.loads(manifest_path.read_text(encoding="utf-8")).get("icons", {})
        manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        for k, v in manifest["wordmarks"].items():
            print(f"  {k}: {v['file']} ({v['bytes']} bytes)")
        return

    # --app <id>：只重烘单个应用的图标，其余应用的清单条目保留
    only = sys.argv[sys.argv.index("--app") + 1] if "--app" in sys.argv else None
    if only and only not in {a["id"] for a in APPS}:
        raise SystemExit(f"unknown app id: {only}")
    if only and manifest_path.exists():
        manifest["icons"] = json.loads(manifest_path.read_text(encoding="utf-8")).get("icons", {})

    for app in APPS:
        app_id = app["id"]
        if only and app_id != only:
            continue
        pal = PALETTES[app["default_palette"]]

        for mode in ("light", "dark"):
            # 2. Squircle icon @3x for README / about dialogs
            sq = draw_squircle_icon(app_id, 128, pal[mode]["g1"], pal[mode]["g2"])
            sq_name = f"icon_{app_id}_{mode}.png"
            sq.save(BRAND_ASSETS_DIR / sq_name, optimize=True)
            manifest["icons"][f"{app_id}_{mode}"] = sq_name

        # 3. Master 1024x1024 app icon + Tauri & Android icon sets
        master = draw_squircle_icon(app_id, 1024, pal["light"]["g1"], pal["light"]["g2"])
        master.save(BRAND_ASSETS_DIR / f"appicon_{app_id}.png", optimize=True)
        bake_tauri_and_android_icons(app_id, master)

    (BRAND_ASSETS_DIR / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print("Baked brand assets successfully:")
    for k, v in manifest["wordmarks"].items():
        print(f"  {k}: {v['file']} ({v['bytes']} bytes)")


if __name__ == "__main__":
    main()
