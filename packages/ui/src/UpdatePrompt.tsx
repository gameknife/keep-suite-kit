import { useCallback, useEffect, useRef, useState } from "react";
import { Download, X } from "lucide-react";

/** Mirrors `keep_tauri_core::updater::UpdateInfo`. */
export interface UpdateInfo {
  current_version: string;
  version: string;
  notes_url?: string | null;
  pub_date?: string | null;
}

export interface UpdateProgress {
  downloaded: number;
  total: number | null;
}

/**
 * App-provided bridge to the Rust updater commands, e.g.
 * `check: () => invoke("keep_update_check")`,
 * `install: () => invoke("keep_update_install")`,
 * `onProgress: (cb) => listen("keep-update-progress", (e) => cb(e.payload))`,
 * `openNotes: () => invoke("keep_update_open_notes")`.
 */
export interface UpdateApi {
  check(): Promise<UpdateInfo | null>;
  install(): Promise<void>;
  onProgress?(cb: (progress: UpdateProgress) => void): Promise<() => void>;
  /** e.g. `() => invoke("keep_update_open_notes")` */
  openNotes?(): Promise<void>;
}

export interface UseAppUpdateOptions {
  /** Delay before the first check after launch. */
  initialDelayMs?: number;
  /** Re-check while the app stays open. */
  intervalHours?: number;
  enabled?: boolean;
}

export type UpdatePhase = "idle" | "available" | "installing" | "error";

export interface AppUpdateController {
  phase: UpdatePhase;
  update: UpdateInfo | null;
  progress: UpdateProgress | null;
  error: string | null;
  checkNow(): Promise<UpdateInfo | null>;
  install(): Promise<void>;
  dismiss(): void;
}

export function useAppUpdate(api: UpdateApi, options: UseAppUpdateOptions = {}): AppUpdateController {
  const { initialDelayMs = 4000, intervalHours = 6, enabled = true } = options;
  const [phase, setPhase] = useState<UpdatePhase>("idle");
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [progress, setProgress] = useState<UpdateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const dismissedVersion = useRef<string | null>(null);
  const busy = useRef(false);

  const checkNow = useCallback(async () => {
    if (busy.current) return null;
    try {
      const info = await api.check();
      if (info && info.version !== dismissedVersion.current) {
        setUpdate(info);
        setError(null);
        setPhase("available");
      }
      return info;
    } catch {
      // Offline or rate limited: stay quiet, the next interval retries.
      return null;
    }
  }, [api]);

  useEffect(() => {
    if (!enabled) return;
    const first = window.setTimeout(() => void checkNow(), initialDelayMs);
    const every = window.setInterval(() => void checkNow(), intervalHours * 3600 * 1000);
    return () => {
      window.clearTimeout(first);
      window.clearInterval(every);
    };
  }, [enabled, initialDelayMs, intervalHours, checkNow]);

  const install = useCallback(async () => {
    busy.current = true;
    setPhase("installing");
    setError(null);
    setProgress(null);
    let unlisten: (() => void) | undefined;
    try {
      try {
        unlisten = await api.onProgress?.(setProgress);
      } catch {
        // Progress is cosmetic; installing must not depend on event permissions.
      }
      await api.install(); // restarts the app on success
    } catch (e) {
      setError(typeof e === "string" ? e : e instanceof Error ? e.message : "更新失败，请稍后重试。");
      setPhase("error");
    } finally {
      unlisten?.();
      busy.current = false;
    }
  }, [api]);

  const dismiss = useCallback(() => {
    dismissedVersion.current = update?.version ?? null;
    setPhase("idle");
  }, [update]);

  return { phase, update, progress, error, checkNow, install, dismiss };
}

export interface UpdatePromptProps {
  api: UpdateApi;
  /** Display name, e.g. "知衡". */
  appName: string;
  options?: UseAppUpdateOptions;
  /** Share a controller (e.g. with a "检查更新" button in settings). */
  controller?: AppUpdateController;
}

function formatMb(bytes: number) {
  return (bytes / 1024 / 1024).toFixed(1);
}

/** Quiet floating card that offers a new version and installs it in place. */
export function UpdatePrompt({ api, appName, options, controller }: UpdatePromptProps) {
  const own = useAppUpdate(api, { ...options, enabled: !controller && (options?.enabled ?? true) });
  const { phase, update, progress, error, install, dismiss } = controller ?? own;
  if (phase === "idle" || !update) return null;

  const pct =
    progress && progress.total ? Math.min(100, Math.round((progress.downloaded / progress.total) * 100)) : null;

  return (
    <div className="ks-update-card" role="status" aria-live="polite">
      <div className="ks-update-head">
        <span className="ks-update-icon">
          <Download size={15} strokeWidth={2} />
        </span>
        <div className="ks-update-text">
          <div className="ks-update-title">
            {appName} {update.version} 已发布
          </div>
          <div className="ks-update-sub">
            当前版本 {update.current_version}
            {api.openNotes && (
              <>
                {" · "}
                <button type="button" className="ks-update-link" onClick={() => void api.openNotes?.().catch(() => {})}>
                  更新说明
                </button>
              </>
            )}
          </div>
        </div>
        {phase !== "installing" && (
          <button type="button" className="ks-update-close" aria-label="稍后提醒" onClick={dismiss}>
            <X size={14} strokeWidth={2} />
          </button>
        )}
      </div>

      {phase === "installing" && (
        <div className="ks-update-progress">
          <div className="ks-update-bar">
            <span style={{ width: pct === null ? "35%" : `${pct}%` }} className={pct === null ? "is-indeterminate" : ""} />
          </div>
          <div className="ks-update-sub">
            {progress
              ? progress.total
                ? `正在下载 ${formatMb(progress.downloaded)} / ${formatMb(progress.total)} MB`
                : `正在下载 ${formatMb(progress.downloaded)} MB`
              : "正在准备更新…"}
            {pct === 100 && "，正在安装并重启…"}
          </div>
        </div>
      )}

      {phase === "error" && error && <div className="ks-update-error">{error}</div>}

      {phase !== "installing" && (
        <div className="ks-update-actions">
          <button type="button" className="ks-btn" onClick={dismiss}>
            稍后
          </button>
          <button type="button" className="ks-btn ks-btn-primary" onClick={() => void install()}>
            {phase === "error" ? "重试" : "更新并重启"}
          </button>
        </div>
      )}
    </div>
  );
}
