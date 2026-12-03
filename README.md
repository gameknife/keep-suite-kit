# 知系 · Keep Suite Kit (`keep-suite-kit`)

共享前端包与 Rust Crates，统一 **知序 `KeepDesk`**、**知衡 `KeepWise`**、**知律 `KeepPace`** 与 **知脉 `KeepFlow`** 的视觉基因、品牌固化资产、窗口外壳与 COS 端到端加密同步引擎。

## 套件映射

| 产品 | 默认主题色 | 目标平台 | COS 独立通道 | 仓库 |
| :--- | :--- | :--- | :--- | :--- |
| **知序 KeepDesk** | 极光蓝调 (`cobalt`) | 纯桌面 App (Win/macOS/Linux) | `keepdesk-sync/{ws}` (`kdsksync1_`) | [gameknife/KeepDesk](https://github.com/gameknife/KeepDesk) |
| **知衡 KeepWise** | 翡翠私行 (`emerald`) | 桌面 App + Android | `keepwise-sync/{ws}` (`kwsync2_`) | [gameknife/KeepWise](https://github.com/gameknife/KeepWise) |
| **知律 KeepPace** | 森系苔绿 (`sage`) | 桌面 App + Android | `keeppace-sync/{ws}` (`kpcsync1_`) | [gameknife/KeepPace](https://github.com/gameknife/KeepPace) |
| **知脉 KeepFlow** | 晨曦暖金 (`warm`) | 纯桌面 App (Win/macOS/Linux) | `keepflow-sync/{ws}` (`kflsync1_`) | [gameknife/KeepFlow](https://github.com/gameknife/KeepFlow) |

## 目录结构

- `packages/brand` (`@keep-suite/brand`): 矢量 SVG 品牌字标（字形已转路径）、应用元数据与默认色板映射
- `packages/tokens` (`@keep-suite/tokens`): 玉瓷浅色 / 曜石深色 × 4 套共享色板 CSS Token 与主题工具
- `packages/ui` (`@keep-suite/ui`): 全留空悬浮标题栏 (`OverlayTitlebar`)、`BrandLockup`、`UtilityCluster`、`MobileHeader`、`FocusSheet` / `BottomSheet`、`CosSyncPanel` 与 `useCosSync`
- `crates/keep-tauri-core`: 便携/安装双路径解析、Windows `.private/webview` 隔离、无边框悬浮标题栏与安全外链
- `crates/keep-sync-cos`: 通用腾讯云 COS 端到端加密同步引擎（Argon2 + XChaCha20-Poly1305 + BLAKE3 + S3 SigV4，含进程内同步锁与脏锁自愈）
- `scripts/bake-brand-assets.py`: 思源宋体 + Inter 矢量字标（字形转路径）与多端应用图标一键烘焙脚本（`--wordmarks-only` 仅重烘字标）
- `scripts/sync-app-icons.py`: 将烘焙好的桌面/Android 图标同步到同级 `KeepDesk` / `KeepWise` / `KeepPace`
- `scripts/check-suite.ps1`: 跨四仓一键构建与单测校验
- `scripts/build-desktop-suite.ps1`: 一键构建三款 Windows 单文件桌面应用
