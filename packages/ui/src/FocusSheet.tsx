import { useEffect, type ReactNode } from "react";

export interface FocusSheetProps {
  open: boolean;
  onClose: () => void;
  /** 'focus' = full-bleed frosted desk sheet, 'modal' = centered dialog, 'bottom' = mobile bottom sheet */
  variant?: "focus" | "modal" | "bottom";
  maxWidth?: number;
  children: ReactNode;
}

export function FocusSheet({
  open,
  onClose,
  variant = "focus",
  maxWidth,
  children,
}: FocusSheetProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onClose]);

  if (!open) return null;

  const variantClass =
    variant === "modal" ? "is-modal" : variant === "bottom" ? "is-bottom" : "";

  return (
    <div
      className={`ks-sheet-backdrop ${variantClass}`.trim()}
      role="dialog"
      aria-modal="true"
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className="ks-sheet-panel"
        style={maxWidth ? { maxWidth } : undefined}
        onClick={(e) => e.stopPropagation()}
      >
        {variant === "bottom" && <div className="ks-sheet-handle" aria-hidden="true" />}
        {children}
      </div>
    </div>
  );
}
