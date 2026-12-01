import { ChevronLeft } from "lucide-react";
import type { KeepAppId, ResolvedTheme } from "@keep-suite/brand";
import { BrandLockup } from "./BrandLockup";
import { UtilityCluster, type SyncIndicatorState } from "./UtilityCluster";

export interface MobileHeaderProps {
  appId: KeepAppId;
  theme: ResolvedTheme;
  /** When provided, switches header to sub-page mode with ← back button */
  backTitle?: string;
  backSubtitle?: string;
  onBack?: () => void;
  syncState?: SyncIndicatorState;
  syncTitle?: string;
  onSyncClick?: () => void;
  privacyMasked?: boolean;
  onTogglePrivacy?: () => void;
  onOpenSettings?: () => void;
}

export function MobileHeader({
  appId,
  theme,
  backTitle,
  backSubtitle,
  onBack,
  syncState,
  syncTitle,
  onSyncClick,
  privacyMasked,
  onTogglePrivacy,
  onOpenSettings,
}: MobileHeaderProps) {
  return (
    <header className="ks-mobile-header">
      <div className="ks-mobile-header-left">
        {backTitle && onBack ? (
          <>
            <button
              type="button"
              className="ks-tool-btn"
              onClick={onBack}
              aria-label="返回"
              title="返回"
            >
              <ChevronLeft size={20} strokeWidth={2} />
            </button>
            <div style={{ minWidth: 0 }}>
              <h1 className="ks-mobile-header-title">{backTitle}</h1>
              {backSubtitle && <p className="ks-mobile-header-sub">{backSubtitle}</p>}
            </div>
          </>
        ) : (
          <BrandLockup appId={appId} theme={theme} iconSize={28} wordmarkHeight={30} />
        )}
      </div>

      <UtilityCluster
        syncState={syncState}
        syncTitle={syncTitle}
        onSyncClick={onSyncClick}
        privacyMasked={privacyMasked}
        onTogglePrivacy={onTogglePrivacy}
        onOpenSettings={onOpenSettings}
        hideThemeToggle
      />
    </header>
  );
}
