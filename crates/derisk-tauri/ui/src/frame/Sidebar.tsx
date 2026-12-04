/* derisk-frame's `navigation`, for the Store's pages: a full-height panel
 * down the left, 20 % of the window clamped to 200..248 px, filled with the
 * card colour; on a narrow window (under 560 px) a row of tabs across the
 * top that scrolls sideways. Section titles are left out of the tabs.
 * losos-ds's Sidebar is a bordered box with top borders and accent text, so
 * this is a local component on losos-ds tokens. */

import type { ReactNode } from "react";

export function Sidebar({ label, children }: { label: string; children: ReactNode }) {
  return (
    <nav className="df-nav" aria-label={label}>
      <div className="df-nav__list">{children}</div>
    </nav>
  );
}

export function SidebarSection({ title }: { title: string }) {
  return <div className="df-nav__section">{title}</div>;
}

export function SidebarEntry({
  label,
  open,
  onClick,
}: {
  label: string;
  open: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      className={open ? "df-nav__entry is-open" : "df-nav__entry"}
      aria-current={open ? "page" : undefined}
      onClick={onClick}
    >
      {open ? <span className="df-nav__bar" aria-hidden="true" /> : null}
      <span className="df-nav__label">{label}</span>
    </button>
  );
}
