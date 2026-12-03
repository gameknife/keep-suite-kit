import type { KeepAppId, ResolvedTheme } from "@keep-suite/brand";
import { SUITE_APPS, getWordmarkSrc } from "@keep-suite/brand";

export interface BrandLockupProps {
  appId: KeepAppId;
  theme: ResolvedTheme;
  /** Render emblem only (e.g. collapsed desktop sidebar) */
  collapsed?: boolean;
  iconSize?: number;
  wordmarkHeight?: number;
  className?: string;
}

export function BrandEmblem({ appId, size = 34 }: { appId: KeepAppId; size?: number }) {
  const radius = Math.round(size * 0.27);
  const glyphSize = Math.round(size * (appId === "keeppace" ? 0.62 : 0.58));

  return (
    <span
      className="ks-brand-emblem"
      aria-hidden="true"
      style={{ width: size, height: size, borderRadius: radius }}
    >
      {appId === "keepdesk" ? (
        <svg
          width={glyphSize}
          height={glyphSize}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <rect x="2.8" y="2.8" width="7.8" height="7.8" rx="1.8" />
          <circle cx="17.3" cy="6.7" r="3.9" />
          <rect x="2.8" y="13.4" width="7.8" height="7.8" rx="1.8" />
          <rect x="13.4" y="13.4" width="7.8" height="7.8" rx="1.8" />
        </svg>
      ) : appId === "keepwise" ? (
        <svg
          width={glyphSize}
          height={glyphSize}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M3 5.4h18M12 5.4v3M12 8.4l-3.6 10.4h7.2ZM2 11.8l2.6-6.4 2.6 6.4M16.8 11.8l2.6-6.4 2.6 6.4" />
          <path d="M2 11.8a2.6 2.6 0 0 0 5.2 0ZM16.8 11.8a2.6 2.6 0 0 0 5.2 0Z" fill="currentColor" />
        </svg>
      ) : appId === "keepflow" ? (
        <svg
          width={glyphSize}
          height={glyphSize}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2.1"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <circle cx="6.6" cy="5.4" r="2.4" />
          <circle cx="6.6" cy="18.6" r="2.4" />
          <circle cx="17.4" cy="7.4" r="2.4" />
          <path d="M6.6 7.8v8.4" />
          <path d="M17.4 9.8c0 4.6-6.8 2.9-10.8 6.0" />
        </svg>
      ) : (
        <svg
          width={glyphSize}
          height={glyphSize}
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2.1"
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="M1.8 12.6h4.4l2.5 3.4L11.6 4.5l3.2 15 2.5-9.5 1.7 2.6h3.2" />
        </svg>
      )}
    </span>
  );
}

export function BrandLockup({
  appId,
  theme,
  collapsed = false,
  iconSize = 36,
  wordmarkHeight = 38,
  className = "",
}: BrandLockupProps) {
  const meta = SUITE_APPS[appId];
  const src = getWordmarkSrc(appId, theme);

  return (
    <div
      className={`ks-brand-lockup ${className}`.trim()}
      title={meta.fullName}
      aria-label={meta.fullName}
    >
      <BrandEmblem appId={appId} size={iconSize} />
      {!collapsed && (
        <img
          src={src}
          alt={meta.fullName}
          className="ks-brand-wordmark"
          style={{ height: wordmarkHeight }}
          draggable={false}
        />
      )}
    </div>
  );
}
