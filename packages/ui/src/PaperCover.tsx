import type { ReactNode } from "react";

/**
 * 森系手记 cover plate — the quiet fern and twig the share posters carry, drawn as one
 * outline path along a quadratic stem, behind a serif title. Shared by KeepPace,
 * KeepWise and KeepDesk; colours come from the --ks-plate / --ks-fern-* tokens.
 */

/** Stem from b through control c to tip t, with n leaf pairs (or alternating leaves). */
export function sprigPath(
  bx: number,
  by: number,
  cx: number,
  cy: number,
  tx: number,
  ty: number,
  n: number,
  maxLeaf: number,
  angle: number,
  alternate: boolean,
): string {
  const f = (v: number) => v.toFixed(1);
  const point = (t: number) => [
    (1 - t) ** 2 * bx + 2 * (1 - t) * t * cx + t * t * tx,
    (1 - t) ** 2 * by + 2 * (1 - t) * t * cy + t * t * ty,
  ];
  const tangent = (t: number) => [
    2 * (1 - t) * (cx - bx) + 2 * t * (tx - cx),
    2 * (1 - t) * (cy - by) + 2 * t * (ty - cy),
  ];
  let d = `M${f(bx)} ${f(by)} Q${f(cx)} ${f(cy)} ${f(tx)} ${f(ty)}`;
  for (let i = 0; i < n; i++) {
    const t = 0.1 + (0.86 * i) / n;
    const [px, py] = point(t);
    const [dx, dy] = tangent(t);
    const a = Math.atan2(dy, dx);
    const sides = alternate ? [i % 2 ? 1 : -1] : [1, -1];
    for (const side of sides) {
      const a2 = a + side * angle * (alternate ? 1 : 1 + 0.08 * Math.sin(i * 1.7));
      const len = maxLeaf * (alternate ? 1 - t * 0.45 : 1 - t * 0.72);
      const ex = px + Math.cos(a2) * len;
      const ey = py + Math.sin(a2) * len;
      const mx = (px + ex) / 2;
      const my = (py + ey) / 2;
      const w = len * (alternate ? 0.38 : 0.3);
      const pa = a2 + Math.PI / 2;
      d +=
        ` M${f(px)} ${f(py)} Q${f(mx + Math.cos(pa) * w)} ${f(my + Math.sin(pa) * w)} ${f(ex)} ${f(ey)}` +
        ` Q${f(mx - Math.cos(pa) * w)} ${f(my - Math.sin(pa) * w)} ${f(px)} ${f(py)}`;
    }
  }
  return d;
}

const FERN = sprigPath(318, 222, 252, 182, 150, 140, 14, 32, 1.0, false);
const TWIG = sprigPath(40, -10, 62, 26, 112, 52, 7, 17, 0.85, true);
const FERN_COMPACT = sprigPath(236, 170, 190, 140, 118, 112, 11, 26, 1.0, false);

/** Fern (bottom-right) and twig (top edge); the compact form keeps a smaller fern only. */
export function CoverSprigs({ compact = false }: { compact?: boolean }) {
  if (compact) {
    return (
      <svg className="ks-cover-art ks-cover-fern" width="240" height="170" viewBox="0 0 240 170" aria-hidden="true">
        <path
          d={FERN_COMPACT}
          fill="var(--ks-fern-fill)"
          stroke="var(--ks-fern-stroke)"
          strokeWidth="0.8"
          strokeLinejoin="round"
        />
      </svg>
    );
  }
  return (
    <>
      <svg className="ks-cover-art ks-cover-fern" width="300" height="210" viewBox="0 0 300 210" aria-hidden="true">
        <path d={FERN} fill="var(--ks-fern-fill)" stroke="var(--ks-fern-stroke)" strokeWidth="0.8" strokeLinejoin="round" />
      </svg>
      <svg className="ks-cover-art ks-cover-twig" width="170" height="84" viewBox="0 0 170 84" aria-hidden="true">
        <path d={TWIG} fill="var(--ks-fern-fill)" stroke="var(--ks-twig-stroke)" strokeWidth="0.7" strokeLinejoin="round" />
      </svg>
    </>
  );
}

export interface CoverPlateProps {
  /** Optional block before the copy, e.g. an app lockup on a header plate. */
  lead?: ReactNode;
  /** Small spaced line above the title, usually the date in Chinese numerals. */
  eyebrow?: ReactNode;
  title: ReactNode;
  /** One or two serif lines under the title. */
  sub?: ReactNode;
  /** Buttons on the right (wrap below the copy when space runs out). */
  actions?: ReactNode;
  /** Extra content inside the copy column, after the subtitle. */
  children?: ReactNode;
  /** Phone / tight-window form: smaller padding and title, fern only. */
  compact?: boolean;
  titleAs?: "h1" | "h2";
  className?: string;
  "aria-label"?: string;
}

export function CoverPlate({
  lead,
  eyebrow,
  title,
  sub,
  actions,
  children,
  compact = false,
  titleAs: Title = "h1",
  className,
  "aria-label": ariaLabel,
}: CoverPlateProps) {
  return (
    <section
      className={["ks-cover", compact ? "is-compact" : "", className ?? ""].filter(Boolean).join(" ")}
      aria-label={ariaLabel}
    >
      <CoverSprigs compact={compact} />
      {lead ? <div className="ks-cover-lead">{lead}</div> : null}
      <div className="ks-cover-copy">
        {eyebrow ? <div className="ks-cover-eyebrow">{eyebrow}</div> : null}
        <Title className="ks-cover-title">{title}</Title>
        {sub ? <p className="ks-cover-sub">{sub}</p> : null}
        {children}
      </div>
      {actions ? <div className="ks-cover-actions">{actions}</div> : null}
    </section>
  );
}

const CN_DIGITS = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
const CN_WEEKDAYS = ["日", "一", "二", "三", "四", "五", "六"];

/** 1–99 in Chinese numerals: 2 → 二, 12 → 十二, 21 → 二十一. */
export function chineseNumber(n: number): string {
  if (n < 10) return CN_DIGITS[n];
  const tens = Math.floor(n / 10);
  const ones = n % 10;
  return `${tens > 1 ? CN_DIGITS[tens] : ""}十${ones ? CN_DIGITS[ones] : ""}`;
}

/**
 * Cover eyebrow date in Chinese numerals, e.g. "十二月二日 · 星期三".
 * Takes a "YYYY-MM-DD" calendar date (read as-is) or a Date (read in local time).
 */
export function chineseDateLabel(date: string | Date, withWeekday = true): string {
  let month: number;
  let day: number;
  let dow: number;
  if (typeof date === "string") {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return date;
    month = Number(date.slice(5, 7));
    day = Number(date.slice(8, 10));
    dow = new Date(`${date}T12:00:00Z`).getUTCDay();
  } else {
    month = date.getMonth() + 1;
    day = date.getDate();
    dow = date.getDay();
  }
  const label = `${chineseNumber(month)}月${chineseNumber(day)}日`;
  return withWeekday ? `${label} · 星期${CN_WEEKDAYS[dow]}` : label;
}
