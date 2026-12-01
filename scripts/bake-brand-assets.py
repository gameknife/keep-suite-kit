"""
Bake static @3x Retina brand wordmarks, squircle emblems, master 1024px app icons,
Windows .ico bundles, Tauri icon sets, and Android mipmaps for 知系 · Keep Suite:
  - 知序 KeepDesk  (Default: Cobalt Blue)
  - 知衡 KeepWise  (Default: Emerald Private-Bank Green)
  - 知律 KeepPace  (Default: Sage Botanical Green)

Typography baked into static PNG pixels:
  - Chinese: Noto Serif SC SemiBold (weight ~650-660)
  - English: Inter Medium (fallback: Segoe UI / Arial)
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
}

APPS = [
    {"id": "keepdesk", "cn": "知序", "en": "KeepDesk", "default_palette": "cobalt"},
    {"id": "keepwise", "cn": "知衡", "en": "KeepWise", "default_palette": "emerald"},
    {"id": "keeppace", "cn": "知律", "en": "KeepPace", "default_palette": "sage"},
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
    white_soft = (255, 255, 255, 224)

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
        bar_w = int(inner * 0.23)
        bar_r = max(2, int(bar_w * 0.32))
        x0 = pad + int(inner * 0.06)
        draw.rounded_rectangle([x0, pad, x0 + bar_w, ss - pad], radius=bar_r, fill=white)
        mx = x0 + bar_w + int(inner * 0.09)
        my = ss // 2
        rx = ss - pad - int(inner * 0.04)
        arm = int(inner * 0.22)
        draw.polygon([(mx, my), (rx - arm, pad), (rx, pad), (mx + arm, my)], fill=white_soft)
        draw.polygon([(mx, my), (mx + arm, my), (rx, ss - pad), (rx - arm, ss - pad)], fill=white)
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
    BRAND_ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    ICONS_OUT_DIR.mkdir(parents=True, exist_ok=True)

    manifest = {"cn_font": CN_FONT_PATH, "en_font": EN_FONT_PATH, "wordmarks": {}, "icons": {}}

    for app in APPS:
        app_id = app["id"]
        pal = PALETTES[app["default_palette"]]

        # 1. Compact @3x static transparent PNG wordmarks (light & dark)
        for mode in ("light", "dark"):
            wm = draw_wordmark_only(app["cn"], app["en"], mode, scale=3)
            fname = f"wordmark_{app_id}_{mode}.png"
            out_path = BRAND_ASSETS_DIR / fname
            wm.save(out_path, optimize=True)
            manifest["wordmarks"][f"{app_id}_{mode}"] = {
                "file": fname,
                "size": list(wm.size),
                "bytes": out_path.stat().st_size,
            }

            # 2. Squircle icon @3x for README / about dialogs
            sq = draw_squircle_icon(app_id, 128, pal[mode]["g1"], pal[mode]["g2"])
            sq_name = f"icon_{app_id}_{mode}.png"
            sq.save(BRAND_ASSETS_DIR / sq_name, optimize=True)
            manifest["icons"][f"{app_id}_{mode}"] = sq_name

        # 3. Master 1024x1024 app icon + Tauri & Android icon sets
        master = draw_squircle_icon(app_id, 512, pal["light"]["g1"], pal["light"]["g2"]).resize(
            (1024, 1024), Image.Resampling.LANCZOS
        )
        master.save(BRAND_ASSETS_DIR / f"appicon_{app_id}.png", optimize=True)
        bake_tauri_and_android_icons(app_id, master)

    (BRAND_ASSETS_DIR / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8"
    )
    print("Baked brand assets successfully:")
    for k, v in manifest["wordmarks"].items():
        print(f"  {k}: {v['file']} ({v['size'][0]}x{v['size'][1]}, {v['bytes']} bytes)")


if __name__ == "__main__":
    main()
