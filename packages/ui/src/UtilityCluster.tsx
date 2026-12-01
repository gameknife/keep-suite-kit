import { Eye, EyeOff, Moon, RefreshCw, Settings, Sun } from "lucide-react";
import type { ResolvedTheme } from "@keep-suite/tokens";

export type SyncIndicatorState = "unconfigured" | "ok" | "syncing" | "pending" | "error";

export interface UtilityClusterProps {
  syncState?: SyncIndicatorState;
  syncTitle?: string;
  onSyncClick?: () => void;
  theme?: ResolvedTheme;
  onToggleTheme?: () => void;
  privacyMasked?: boolean;
  onTogglePrivacy?: () => void;
  onOpenSettings?: () => void;
  hideThemeToggle?: boolean;
  className?: string;
}

export function UtilityCluster({
  syncState = "unconfigured",
  syncTitle = "COS 云同步",
  onSyncClick,
  theme = "light",
  onToggleTheme,
  privacyMasked = false,
  onTogglePrivacy,
  onOpenSettings,
  hideThemeToggle = false,
  className = "",
}: UtilityClusterProps) {
  const dotClass =
    syncState === "ok"
      ? "is-ok"
      : syncState === "error"
      ? "is-warn"
      : syncState === "pending" || syncState === "syncing"
      ? "is-pending"
      : "";

  return (
    <div className={`ks-utility-cluster ${className}`.trim()}>
      {onSyncClick && (
        <button
          type="button"
          className="ks-tool-btn"
          title={syncTitle}
          aria-label={syncTitle}
          onClick={onSyncClick}
        >
          <RefreshCw size={15} strokeWidth={1.8} className={syncState === "syncing" ? "ks-spin" : ""} />
          {syncState !== "unconfigured" && <span className={`ks-sync-dot ${dotClass}`} />}
        </button>
      )}
      {!hideThemeToggle && onToggleTheme && (
        <button
          type="button"
          className="ks-tool-btn"
          title={theme === "dark" ? "切换到玉瓷浅色" : "切换到曜石深色"}
          aria-label="切换浅色/深色主题"
          onClick={onToggleTheme}
        >
          {theme === "dark" ? <Moon size={15} strokeWidth={1.8} /> : <Sun size={15} strokeWidth={1.8} />}
        </button>
      )}
      {onTogglePrivacy && (
        <button
          type="button"
          className={`ks-tool-btn ${privacyMasked ? "is-active" : ""}`}
          title={privacyMasked ? "关闭隐私遮罩" : "开启隐私遮罩"}
          aria-label="切换隐私遮罩"
          onClick={onTogglePrivacy}
        >
          {privacyMasked ? <EyeOff size={15} strokeWidth={1.8} /> : <Eye size={15} strokeWidth={1.8} />}
        </button>
      )}
      {onOpenSettings && (
        <button
          type="button"
          className="ks-tool-btn"
          title="偏好设置与 COS 同步"
          aria-label="打开偏好设置"
          onClick={onOpenSettings}
        >
          <Settings size={15} strokeWidth={1.8} />
        </button>
      )}
    </div>
  );
}
