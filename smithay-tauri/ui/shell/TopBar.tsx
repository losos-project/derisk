// derisk's top bar, as egui's ShellUi::top_bar draws it (crates/derisk/src/ui.rs):
// left to right the overview button, the search button, the focused window's
// Close/Minimize/Maximize, its title, and the global menus; on the right,
// right to left, the clock, battery, indicators (attention, per-VM machine
// dots, kept awake, failed units, agent activity), the keyboard button and
// the tray. Data comes from derisk's agent socket.

import { useEffect, useRef, useState } from "react";
import {
  dateLabel,
  dispatch,
  focusedWindow,
  labelColour,
  timeLabel,
  timeLabel12h,
  type Action,
  type Menu,
  type MenuEntry,
  type State,
} from "../bindings/agent.ts";
import { Icon } from "./Icon.tsx";

const run = (actions: Action[]) =>
  void dispatch(actions).catch((e: unknown) => console.error("dispatch failed", e));

function IconButton({
  icon,
  label,
  size = 16,
  onClick,
}: {
  icon: Parameters<typeof Icon>[0]["name"];
  label: string;
  size?: number;
  onClick: () => void;
}) {
  return (
    <button type="button" className="dt-button" aria-label={label} title={label} onClick={onClick}>
      <Icon name={icon} size={size} />
    </button>
  );
}

function MenuEntries({
  entries,
  window,
  onDone,
}: {
  entries: MenuEntry[];
  window: number | undefined;
  onDone: () => void;
}) {
  return (
    <ul className="dt-menu" role="menu">
      {entries.map((entry, i) => {
        if (entry.kind === "separator") return <li key={i} className="dt-separator" role="separator" />;
        if (entry.kind === "submenu") {
          return (
            <li key={i} className="dt-submenu" role="none">
              <span className="dt-menu-item" role="menuitem" aria-haspopup="menu">
                {entry.label}
                <span aria-hidden="true">›</span>
              </span>
              <MenuEntries entries={entry.entries} window={window} onDone={onDone} />
            </li>
          );
        }
        return (
          <li key={i} role="none">
            <button
              type="button"
              role="menuitem"
              className="dt-menu-item"
              disabled={entry.enabled === false}
              onClick={() => {
                run([{ action: "activate_menu", window, item: entry.id }]);
                onDone();
              }}
            >
              <span>{entry.label}</span>
              {entry.shortcut !== undefined ? <span className="dt-shortcut">{entry.shortcut}</span> : null}
            </button>
          </li>
        );
      })}
    </ul>
  );
}

function MenuButton({ menu, window }: { menu: Menu; window: number | undefined }) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (ref.current !== null && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [open]);
  return (
    <div className="dt-menu-button" ref={ref}>
      <button
        type="button"
        className="dt-button dt-menu-title"
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((o) => !o)}
      >
        {menu.title}
      </button>
      {open ? <MenuEntries entries={menu.entries} window={window} onDone={() => setOpen(false)} /> : null}
    </div>
  );
}

/** Close, Minimize and Maximize, then the focused window's title. */
function WindowControls({ state }: { state: State }) {
  const focused = focusedWindow(state);
  if (focused === undefined) return null;
  const window = focused.id;
  const title = focused.title !== "" ? focused.title : focused.app_id;
  return (
    <>
      <span className="dt-window-controls">
        <IconButton icon="close" label="Close" size={14} onClick={() => run([{ action: "close", window }])} />
        <IconButton
          icon="minimize"
          label="Minimize"
          size={14}
          onClick={() => run([{ action: "minimize", window }])}
        />
        <IconButton
          icon="maximize"
          label="Maximize"
          size={14}
          onClick={() => run([{ action: "toggle_maximize", window }])}
        />
      </span>
      <span className="dt-title" onDoubleClick={() => run([{ action: "toggle_maximize", window }])}>
        {title}
      </span>
    </>
  );
}

export function TopBar({ state }: { state: State | null }) {
  const focused = state === null ? undefined : focusedWindow(state);
  const menus = state?.menus ?? [];
  return (
    <header className={`dt-bar${focused !== undefined ? " dt-bar-focused" : ""}`} aria-label="Top bar">
      <div className="dt-left">
        <IconButton icon="overview" label="Overview" onClick={() => run([{ action: "overview" }])} />
        <IconButton
          icon="search"
          label="Search or ask (Super+Space)"
          onClick={() => run([{ action: "palette" }])}
        />
        {state !== null ? <WindowControls state={state} /> : null}
        {menus.map((menu, i) => (
          <MenuButton key={`${menu.title}-${i}`} menu={menu} window={focused?.id} />
        ))}
      </div>
      <div className="dt-right">
        {state !== null ? (
          <span className="dt-clock">
            {`${dateLabel(state.clock)}  ${timeLabel(state.clock)}`}
          </span>
        ) : null}
        {state?.battery != null ? (
          <span className="dt-battery" aria-label={`Battery ${state.battery.percent}%`}>
            {state.battery.percent}%
          </span>
        ) : null}
        {state !== null && state.machines.length > 0 ? (
          <span className="dt-machines">
            {state.machines.map((m) => (
              <button
                key={m.name}
                type="button"
                className="dt-machine"
                title={`${m.name} is running`}
                aria-label={`${m.name} is running`}
                onClick={() => run([{ action: "launch", app: "org.derisk.machines" }])}
              >
                <span className="dt-dot" style={{ background: labelColour(m.label) }} />
              </button>
            ))}
          </span>
        ) : null}
        {state !== null && state.failed_units.length > 0 ? (
          <button
            type="button"
            className="dt-button"
            title="Failed user services: restart or dismiss them"
            onClick={() => run([{ action: "palette", visible: true }])}
          >
            <Icon name="warning" size={14} />
            <span>{state.failed_units.length}</span>
          </button>
        ) : null}
        {state !== null && state.tray.length > 0 ? (
          <span className="dt-tray">
            {state.tray.map((title, i) => (
              <span key={`${title}-${i}`} className="dt-tray-item" title={title}>
                {title}
              </span>
            ))}
          </span>
        ) : null}
      </div>
    </header>
  );
}

export { timeLabel12h };
