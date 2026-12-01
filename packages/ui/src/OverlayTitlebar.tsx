import { useEffect, useState } from "react";

export interface OverlayWindowActions {
  startDragging?: () => Promise<void> | void;
  minimize?: () => Promise<void> | void;
  toggleMaximize?: () => Promise<boolean | void> | boolean | void;
  close?: () => Promise<void> | void;
  isMaximized?: () => Promise<boolean>;
}

export interface OverlayTitlebarProps {
  /** Platform mode: 'windows' renders top-right — □ × controls; 'macos' leaves only blank overlay drag strip; 'none' hides */
  platform?: "windows" | "macos" | "linux" | "none";
  /** Subtle frosted surface when main content is scrolled */
  scrolled?: boolean;
  actions?: OverlayWindowActions;
}

export function detectDesktopPlatform(): "windows" | "macos" | "linux" | "none" {
  if (typeof window === "undefined") return "none";
  const w = window as unknown as Record<string, unknown>;
  const hint = w.__KEEP_PLATFORM__ ?? w.__PH_PLATFORM__;
  if (hint === "windows" || hint === "macos" || hint === "linux") return hint;
  const ua = navigator.userAgent || "";
  if (/Android|iPhone|iPad/i.test(ua)) return "none";
  if (/Windows/i.test(ua)) return "windows";
  if (/Mac OS X|Macintosh/i.test(ua)) return "macos";
  return "linux";
}

/**
 * 34px COMPLETELY BLANK transparent overlay titlebar.
 * Zero title text, zero bottom divider at rest — giving top-left brand lockups
 * uninterrupted breathing room all the way to y = 0.
 */
export function OverlayTitlebar({
  platform,
  scrolled = false,
  actions,
}: OverlayTitlebarProps) {
  const resolvedPlatform = platform ?? detectDesktopPlatform();
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let active = true;
    if (resolvedPlatform === "windows" && actions?.isMaximized) {
      void actions.isMaximized().then((v) => {
        if (active) setMaximized(Boolean(v));
      }).catch(() => {});
    }
    return () => {
      active = false;
    };
  }, [resolvedPlatform, actions]);

  if (resolvedPlatform === "none") return null;

  const handleToggleMax = async () => {
    const res = await actions?.toggleMaximize?.();
    if (typeof res === "boolean") {
      setMaximized(res);
    } else if (actions?.isMaximized) {
      try {
        setMaximized(Boolean(await actions.isMaximized()));
      } catch {
        // ignore
      }
    }
  };

  return (
    <div
      className={`ks-overlay-titlebar ${scrolled ? "is-scrolled" : ""}`}
      role="presentation"
    >
      <div
        className="ks-overlay-titlebar-drag"
        data-tauri-drag-region
        onMouseDown={(e) => {
          if (e.buttons === 1 && e.detail === 1) {
            void actions?.startDragging?.();
          }
        }}
        onDoubleClick={() => {
          void handleToggleMax();
        }}
      />
      {resolvedPlatform === "windows" && (
        <div className="ks-overlay-titlebar-controls">
          <button
            type="button"
            className="ks-win-btn"
            aria-label="最小化"
            title="最小化"
            onClick={() => void actions?.minimize?.()}
          >
            <svg width="10" height="10" viewBox="0 0 12 12" stroke="currentColor" strokeWidth="1.25">
              <path d="M2 6h8" />
            </svg>
          </button>
          <button
            type="button"
            className="ks-win-btn"
            aria-label={maximized ? "还原窗口" : "最大化"}
            title={maximized ? "还原" : "最大化"}
            onClick={() => void handleToggleMax()}
          >
            {maximized ? (
              <svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.15">
                <rect x="2" y="3.5" width="6.5" height="6.5" rx="0.8" />
                <path d="M3.8 3.5V2.2a.8.8 0 0 1 .8-.8h5.2a.8.8 0 0 1 .8.8v5.2a.8.8 0 0 1-.8.8H8.5" />
              </svg>
            ) : (
              <svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.2">
                <rect x="2" y="2" width="8" height="8" rx="1" />
              </svg>
            )}
          </button>
          <button
            type="button"
            className="ks-win-btn is-close"
            aria-label="关闭窗口"
            title="关闭"
            onClick={() => void actions?.close?.()}
          >
            <svg width="10" height="10" viewBox="0 0 12 12" stroke="currentColor" strokeWidth="1.25" strokeLinecap="round">
              <path d="M2.5 2.5l7 7M9.5 2.5l-7 7" />
            </svg>
          </button>
        </div>
      )}
    </div>
  );
}
