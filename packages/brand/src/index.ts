import keepdeskLight from "../assets/wordmark_keepdesk_light.svg";
import keepdeskDark from "../assets/wordmark_keepdesk_dark.svg";
import keepwiseLight from "../assets/wordmark_keepwise_light.svg";
import keepwiseDark from "../assets/wordmark_keepwise_dark.svg";
import keeppaceLight from "../assets/wordmark_keeppace_light.svg";
import keeppaceDark from "../assets/wordmark_keeppace_dark.svg";
import keepflowLight from "../assets/wordmark_keepflow_light.svg";
import keepflowDark from "../assets/wordmark_keepflow_dark.svg";

export type KeepAppId = "keepdesk" | "keepwise" | "keeppace" | "keepflow";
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
  keepflow: {
    id: "keepflow",
    cnName: "知脉",
    enName: "KeepFlow",
    fullName: "知脉 · KeepFlow",
    defaultPalette: "warm",
    identifier: "com.gameknife.keepflow",
    executableName: "KeepFlow.exe",
    cosPrefix: "keepflow-sync",
    shareCodePrefix: "kflsync1_",
    supportsMobile: false,
    tagline: "通代码之脉 · 续思维之流",
  },
};

export const WORDMARK_ASSETS: Record<KeepAppId, Record<ResolvedTheme, string>> = {
  keepdesk: { light: keepdeskLight, dark: keepdeskDark },
  keepwise: { light: keepwiseLight, dark: keepwiseDark },
  keeppace: { light: keeppaceLight, dark: keeppaceDark },
  keepflow: { light: keepflowLight, dark: keepflowDark },
};

export function getWordmarkSrc(appId: KeepAppId, theme: ResolvedTheme): string {
  return WORDMARK_ASSETS[appId][theme];
}
