import keepdeskLight from "../assets/wordmark_keepdesk_light.png";
import keepdeskDark from "../assets/wordmark_keepdesk_dark.png";
import keepwiseLight from "../assets/wordmark_keepwise_light.png";
import keepwiseDark from "../assets/wordmark_keepwise_dark.png";
import keeppaceLight from "../assets/wordmark_keeppace_light.png";
import keeppaceDark from "../assets/wordmark_keeppace_dark.png";

export type KeepAppId = "keepdesk" | "keepwise" | "keeppace";
export type SuitePaletteId = "cobalt" | "emerald" | "sage" | "warm";
export type ResolvedTheme = "light" | "dark";

export interface KeepAppMeta {
  id: KeepAppId;
  cnName: string;
  enName: string;
  fullName: string;
  defaultPalette: SuitePaletteId;
  identifier: string;
  executableName: string;
  cosPrefix: string;
  shareCodePrefix: string;
  supportsMobile: boolean;
  tagline: string;
}

export const SUITE_APPS: Record<KeepAppId, KeepAppMeta> = {
  keepdesk: {
    id: "keepdesk",
    cnName: "知序",
    enName: "KeepDesk",
    fullName: "知序 · KeepDesk",
    defaultPalette: "cobalt",
    identifier: "com.gameknife.keepdesk",
    executableName: "KeepDesk.exe",
    cosPrefix: "keepdesk-sync",
    shareCodePrefix: "kdsksync1_",
    supportsMobile: false,
    tagline: "井然有序 · 每日序章",
  },
  keepwise: {
    id: "keepwise",
    cnName: "知衡",
    enName: "KeepWise",
    fullName: "知衡 · KeepWise",
    defaultPalette: "emerald",
    identifier: "com.gameknife.keepwise",
    executableName: "KeepWise.exe",
    cosPrefix: "keepwise-sync",
    shareCodePrefix: "kwsync2_",
    supportsMobile: true,
    tagline: "知盈亏 · 衡资产",
  },
  keeppace: {
    id: "keeppace",
    cnName: "知律",
    enName: "KeepPace",
    fullName: "知律 · KeepPace",
    defaultPalette: "sage",
    identifier: "com.gameknife.keeppace",
    executableName: "KeepPace.exe",
    cosPrefix: "keeppace-sync",
    shareCodePrefix: "kpcsync1_",
    supportsMobile: true,
    tagline: "守心律 · 循节律",
  },
};

export const WORDMARK_ASSETS: Record<KeepAppId, Record<ResolvedTheme, string>> = {
  keepdesk: { light: keepdeskLight, dark: keepdeskDark },
  keepwise: { light: keepwiseLight, dark: keepwiseDark },
  keeppace: { light: keeppaceLight, dark: keeppaceDark },
};

export function getWordmarkSrc(appId: KeepAppId, theme: ResolvedTheme): string {
  return WORDMARK_ASSETS[appId][theme];
}
