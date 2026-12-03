export type ThemeMode = "system" | "light" | "dark";
export type ResolvedTheme = "light" | "dark";
export type SuitePalette = "cobalt" | "emerald" | "sage" | "warm";

export interface SuitePaletteOption {
  id: SuitePalette;
  label: string;
  description: string;
  swatch: string;
}

export const SUITE_PALETTE_OPTIONS: SuitePaletteOption[] = [
  { id: "cobalt", label: "极光蓝调", description: "知序默认 · 纸白底与沉静墨蓝", swatch: "#34477e" },
  { id: "emerald", label: "翡翠私行", description: "知衡默认 · 纸白底与深青翠玉", swatch: "#1f5f58" },
  { id: "sage", label: "森系苔绿", description: "知律默认 · 纸白底与森林苔绿", swatch: "#2f5a3e" },
  { id: "warm", label: "晨曦暖金", description: "知脉默认 · 燕麦纸白与赭石暖金", swatch: "#8a5526" },
];

export interface SuiteAppearance {
  themeMode: ThemeMode;
  palette: SuitePalette;
}

export function resolveThemeMode(mode: ThemeMode): ResolvedTheme {
  if (mode === "light" || mode === "dark") return mode;
  if (typeof window !== "undefined" && typeof window.matchMedia === "function") {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return "light";
}

export function applySuiteAppearance(
  appearance: SuiteAppearance,
  target: HTMLElement = document.documentElement,
): ResolvedTheme {
  const resolved = resolveThemeMode(appearance.themeMode);
  target.dataset.ksTheme = resolved;
  target.dataset.ksPalette = appearance.palette;
  target.style.colorScheme = resolved;
  return resolved;
}

export function loadSuiteAppearance(
  storageKey: string,
  defaultPalette: SuitePalette,
  defaultThemeMode: ThemeMode = "system",
): SuiteAppearance {
  try {
    const raw = window.localStorage.getItem(storageKey);
    if (!raw) return { themeMode: defaultThemeMode, palette: defaultPalette };
    const parsed = JSON.parse(raw) as Partial<SuiteAppearance>;
    const themeMode: ThemeMode =
      parsed.themeMode === "light" || parsed.themeMode === "dark" || parsed.themeMode === "system"
        ? parsed.themeMode
        : defaultThemeMode;
    const palette: SuitePalette =
      parsed.palette === "cobalt" ||
      parsed.palette === "emerald" ||
      parsed.palette === "sage" ||
      parsed.palette === "warm"
        ? parsed.palette
        : defaultPalette;
    return { themeMode, palette };
  } catch {
    return { themeMode: defaultThemeMode, palette: defaultPalette };
  }
}

export function saveSuiteAppearance(storageKey: string, appearance: SuiteAppearance): void {
  try {
    window.localStorage.setItem(storageKey, JSON.stringify(appearance));
  } catch {
    // ignore storage quota / private mode failures
  }
}

export function watchSystemTheme(onChange: (resolved: ResolvedTheme) => void): () => void {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return () => {};
  }
  const mq = window.matchMedia("(prefers-color-scheme: dark)");
  const handler = (ev: MediaQueryListEvent) => onChange(ev.matches ? "dark" : "light");
  mq.addEventListener("change", handler);
  return () => mq.removeEventListener("change", handler);
}

/** Family name of the bundled serif that tokens.css registers with @font-face. */
export const KEEP_SERIF_FAMILY = "Keep Serif";

/**
 * Resolves once the bundled serif has downloaded, so canvas drawing (share posters) can
 * use it; CSS only fetches the font on first use. Never rejects: on failure canvas text
 * falls back to the next family in the stack.
 */
export function loadKeepSerif(): Promise<void> {
  if (typeof document === "undefined" || !document.fonts) return Promise.resolve();
  return Promise.all([
    document.fonts.load(`300 32px "${KEEP_SERIF_FAMILY}"`),
    document.fonts.load(`600 32px "${KEEP_SERIF_FAMILY}"`),
  ]).then(
    () => undefined,
    () => undefined,
  );
}
