"""
Build the shared Keep Suite serif: packages/tokens/fonts/keep-serif.woff2

A subset of Noto Serif SC (SIL OFL 1.1) for the 森系手记 paper tone: cover titles,
card titles and light numerals in KeepPace, KeepWise and KeepDesk. Bundling it keeps the
type identical on every machine instead of falling back to SimSun or a system serif.

  - Glyphs: printable ASCII, common CJK punctuation, GB2312 level-1 hanzi (3755 most
    common characters) and every CJK character found in the kit and the three apps'
    sources. Anything a user types outside that set falls back to the next font.
  - Weight: the variable wght axis limited to 300-600 (numerals use 300).

Usage: python scripts/build-serif-font.py [path/to/NotoSerifSC-VF.ttf]
Requires: fontTools, brotli
"""

import pathlib
import re
import sys

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer

KIT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else r"C:\Windows\Fonts\NotoSerifSC-VF.ttf")
OUTPUT = KIT / "packages" / "tokens" / "fonts" / "keep-serif.woff2"

# Sources whose literal text may be set in the serif. Missing folders are skipped.
SCAN = [
    KIT / "packages",
    KIT.parent / "KeepPace" / "src",
    KIT.parent / "KeepPace" / "public",
    KIT.parent / "KeepWise" / "apps" / "keepwise-tauri" / "src",
    KIT.parent / "KeepDesk" / "src",
]
SKIP_DIRS = {"node_modules", "dist", "target"}


def charset() -> set[str]:
    chars = {chr(c) for c in range(0x20, 0x7F)}
    chars |= set("·—–‘’“”…、。，：；！？（）《》〈〉「」『』【】～￥％＋－×÷°′″℃•→←↑↓−")
    for hi in range(0xB0, 0xD8):  # GB2312 level-1 hanzi
        for lo in range(0xA1, 0xFF):
            try:
                chars.add(bytes([hi, lo]).decode("gb2312"))
            except UnicodeDecodeError:
                pass
    for folder in SCAN:
        if not folder.is_dir():
            print(f"skip {folder}")
            continue
        for f in folder.rglob("*"):
            if any(part in SKIP_DIRS for part in f.parts):
                continue
            if f.suffix in (".ts", ".tsx", ".js", ".mjs", ".json", ".css") and f.is_file():
                text = f.read_text(encoding="utf-8", errors="ignore")
                chars |= set(re.findall(r"[\u3000-\u9fff\uff00-\uffef]", text))
    return chars


def main() -> None:
    chars = charset()
    font = TTFont(SOURCE)
    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]  # keep copyright + OFL license metadata
    options.notdef_outline = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=[ord(c) for c in chars])
    subsetter.subset(font)
    font = instancer.instantiateVariableFont(font, {"wght": (300, 600)})
    font.flavor = "woff2"
    OUTPUT.parent.mkdir(parents=True, exist_ok=True)
    font.save(OUTPUT)
    print(f"{OUTPUT.relative_to(KIT)}: {len(chars)} characters, {OUTPUT.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
