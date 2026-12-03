"""
Sync generated Tauri desktop icons & Android mipmaps from keep-suite-kit/generated-icons/
into the three independent sibling repositories:
  - ../KeepDesk (知序 KeepDesk)
  - ../KeepWise/apps/keepwise-tauri (知衡 KeepWise)
  - ../KeepPace (知律 KeepPace)
"""

import shutil
from pathlib import Path

KIT_ROOT = Path(__file__).resolve().parent.parent
GITHUB_ROOT = KIT_ROOT.parent
ICONS_SRC = KIT_ROOT / "generated-icons"

TARGETS = {
    "keepdesk": {
        "tauri": GITHUB_ROOT / "KeepDesk" / "src-tauri" / "icons",
    },
    "keepwise": {
        "tauri": GITHUB_ROOT / "KeepWise" / "apps" / "keepwise-tauri" / "src-tauri" / "icons",
        "android": GITHUB_ROOT / "KeepWise" / "apps" / "keepwise-tauri" / "src-tauri" / "gen" / "android" / "app" / "src" / "main" / "res",
    },
    "keeppace": {
        "tauri": GITHUB_ROOT / "KeepPace" / "src-tauri" / "icons",
        "android": GITHUB_ROOT / "KeepPace" / "src-tauri" / "gen" / "android" / "app" / "src" / "main" / "res",
    },
    "keepflow": {
        "tauri": GITHUB_ROOT / "KeepFlow" / "src-tauri" / "icons",
    },
}


def copy_tree_files(src: Path, dst: Path) -> int:
    count = 0
    if not src.exists():
        return 0
    dst.mkdir(parents=True, exist_ok=True)
    for item in src.rglob("*"):
        if item.is_file():
            rel = item.relative_to(src)
            target = dst / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(item, target)
            count += 1
    return count


def main() -> None:
    for app_id, paths in TARGETS.items():
        tauri_src = ICONS_SRC / app_id / "tauri"
        tauri_dst = paths["tauri"]
        n_tauri = copy_tree_files(tauri_src, tauri_dst)
        print(f"[{app_id}] Synced {n_tauri} desktop icons -> {tauri_dst}")

        android_dst = paths.get("android")
        if android_dst and android_dst.exists():
            n_android = copy_tree_files(ICONS_SRC / app_id / "android", android_dst)
            print(f"[{app_id}] Synced {n_android} Android mipmaps -> {android_dst}")
        elif android_dst:
            print(f"[{app_id}] Android res dir not generated yet ({android_dst}); skipped mipmaps")


if __name__ == "__main__":
    main()
