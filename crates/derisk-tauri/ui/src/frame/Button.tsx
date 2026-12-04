/* mcsapi-components' Button as the Store uses it: Default (primary fill),
 * Outline (transparent with a 1 px border, hover fill), Destructive (red
 * fill) and Ghost. losos-ds's buttons differ (its outline is a link with
 * an ink border), so this is a small local component on losos-ds tokens. */

import type { ReactNode } from "react";

export type ButtonVariant = "default" | "outline" | "destructive" | "ghost";

export function Button({
  variant = "default",
  enabled = true,
  tooltip,
  onClick,
  children,
}: {
  variant?: ButtonVariant;
  enabled?: boolean;
  tooltip?: string | null;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      className={`df-button df-button--${variant}`}
      disabled={!enabled}
      title={tooltip ?? undefined}
      onClick={onClick}
    >
      {children}
    </button>
  );
}
