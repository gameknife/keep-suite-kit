# 知系 · Keep Suite Kit (`keep-suite-kit`)

共享前端包与 Rust Crates，统一 **知序 `KeepDesk`**、**知衡 `KeepWise`** 与 **知律 `KeepPace`** 的视觉基因、品牌固化资产、窗口外壳与 COS 端到端加密同步引擎。

## 套件映射

| 产品 | 默认主题色 | 目标平台 | COS 独立通道 |
| :--- | :--- | :--- | :--- |
| **知序 KeepDesk** | 极光蓝调 (`cobalt`) | 纯桌面 App (Win/macOS/Linux) | `keepdesk-sync/{ws}` (`kdsksync1_`) |
| **知衡 KeepWise** | 翡翠私行 (`emerald`) | 桌面 App + Android | `keepwise-sync/{ws}` (`kwsync2_`) |
| **知律 KeepPace** | 森系苔绿 (`sage`) | 桌面 App + Android | `keeppace-sync/{ws}` (`kpcsync1_`) |

## 目录结构

- `packages/brand` (`@keep-suite/brand`): 矢量 SVG 品牌字标（字形已转路径）、应用元数据与默认色板映射
- `packages/tokens` (`@keep-suite/tokens`): 玉瓷浅色 / 曜石深色 × 4 套共享色板 CSS Token 与主题工具
- `packages/ui` (`@keep-suite/ui`): 全留空悬浮标题栏 (`OverlayTitlebar`)、`BrandLockup`、`UtilityCluster`、`MobileHeader`、`FocusSheet` / `BottomSheet`、`CosSyncPanel` 与 `useCosSync`
- `crates/keep-tauri-core`: 便携/安装双路径解析、Windows `.private/webview` 隔离、无边框悬浮标题栏与安全外链
- `crates/keep-sync-cos`: 通用腾讯云 COS 端到端加密同步引擎（Argon2 + XChaCha20-Poly1305 + BLAKE3 + S3 SigV4）
- `scripts/bake-brand-assets.py`: 思源宋体 + Inter 矢量字标（字形转路径）与多端应用图标一键烘焙脚本（`--wordmarks-only` 仅重烘字标）
