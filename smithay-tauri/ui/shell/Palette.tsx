import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import {
  closeSelf,
  dispatch,
  paletteRows,
  type Action,
  type PaletteRow,
} from "../bindings/agent.ts";
import "./palette.css";

/** Category headings, as `Category::heading()` in derisk-plugin. */
const HEADINGS: Record<string, string> = {
  app: "Apps",
  "app-action": "App actions",
  window: "Windows",
  "app-command": "App commands",
  command: "Commands",
  workspace: "Workspaces",
  setting: "Settings",
  session: "Session",
  system: "System",
  file: "Files",
  ask: "Assistant",
  web: "Web",
  agent: "Agent",
  tab: "Tabs",
  extension: "Extensions",
};

const CLOSE_PALETTE: Action = { action: "palette", visible: false };

/** A theme icon as a PNG `data:` URL, or an emoji left as text. */
function RowIcon({ icon, category }: { icon: string; category: string }) {
  if (icon.startsWith("data:")) {
    const app = category === "app" || category === "app-action";
    const side = app ? 20 : 16;
    return <img className="dp-icon" src={icon} width={side} height={side} alt="" />;
  }
  return <span className="dp-icon">{icon}</span>;
}

/** Closes the shell's palette, then this overlay client. */
async function close(): Promise<void> {
  try {
    await dispatch([CLOSE_PALETTE]);
  } finally {
    await closeSelf();
  }
}

/** The web overlay palette, laid out as the egui palette (`ShellUi::palette`). */
export function Palette() {
  const [query, setQuery] = useState("");
  const [rows, setRows] = useState<PaletteRow[]>([]);
  const [selected, setSelected] = useState(0);
  const [armed, setArmed] = useState<number | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const seq = useRef(0);

  // Rows for the typed text, debounced a little so fast typing asks once.
  useEffect(() => {
    const mine = ++seq.current;
    const timer = setTimeout(() => {
      paletteRows(query).then(
        (next) => {
          if (mine !== seq.current) return;
          setRows(next);
          setSelected(0);
          setArmed(null);
        },
        () => {},
      );
    }, 40);
    return () => clearTimeout(timer);
  }, [query]);

  useEffect(() => {
    input.current?.focus();
  }, []);

  const run = async (index: number) => {
    const row = rows[index];
    if (row === undefined) return;
    if (row.confirm && armed !== index) {
      setArmed(index);
      setMessage(`Press Enter again to ${row.title.toLowerCase()}.`);
      return;
    }
    if (row.actions.length === 0) {
      setMessage(row.detail);
      return;
    }
    try {
      await dispatch([...row.actions, CLOSE_PALETTE]);
    } finally {
      await closeSelf();
    }
  };

  const onKey = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Escape" || (event.key === " " && event.metaKey)) {
      event.preventDefault();
      void close();
      return;
    }
    if (rows.length === 0) return;
    if (event.key === "ArrowDown" || (event.key === "Tab" && !event.shiftKey)) {
      event.preventDefault();
      setSelected((s) => (s + 1) % rows.length);
    } else if (event.key === "ArrowUp" || (event.key === "Tab" && event.shiftKey)) {
      event.preventDefault();
      setSelected((s) => (s + rows.length - 1) % rows.length);
    } else if (event.key === "Enter") {
      event.preventDefault();
      void run(selected);
    }
  };

  let heading: string | null = null;
  return (
    <div
      className="dp-backdrop"
      data-role="overlay"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) void close();
      }}
    >
      <div className="dp-card">
        <input
          ref={input}
          className="dp-input"
          value={query}
          placeholder="Search apps, windows, commands, files… or ask derisk"
          spellCheck={false}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={onKey}
        />
        <div className="dp-rule" />
        <div className="dp-list">
          {rows.length === 0 ? (
            <div className="dp-empty">Type to search, or ask in plain words.</div>
          ) : null}
          {rows.map((row, i) => {
            const showHeading = heading !== row.category;
            heading = row.category;
            return (
              <div key={`${row.category}:${row.title}:${i}`}>
                {showHeading ? (
                  <div className="dp-heading">{HEADINGS[row.category] ?? row.category}</div>
                ) : null}
                <div
                  className={i === selected ? "dp-row dp-selected" : "dp-row"}
                  onMouseEnter={() => setSelected(i)}
                  onClick={() => void run(i)}
                >
                  <RowIcon icon={row.icon} category={row.category} />
                  <span className="dp-title">{row.title}</span>
                  {row.detail !== "" ? <span className="dp-detail">{row.detail}</span> : null}
                  {row.shortcut ? <span className="dp-shortcut">{row.shortcut}</span> : null}
                </div>
              </div>
            );
          })}
        </div>
        {message !== null ? <div className="dp-message">{message}</div> : null}
        <div className="dp-footer">
          {"⬆⬇ select   Enter run   Esc close   > commands   @ windows   / files   ? ask"}
        </div>
      </div>
    </div>
  );
}
