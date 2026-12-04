// The desktop shell: a sidebar in the strip the compositor reserves (280 px,
// --reserve-left), built from losos-ds components, over a wallpaper the
// managed windows tile on top of.

import { useCallback, useEffect, useState } from "react";
import { Button, Card, Chip, Desc, SideItem, Sidebar, StatusDot } from "losos-ds";
import type { Compositor, Window } from "../bindings/index.ts";

export function windowLabel(w: Window): string {
  return w.title ?? w.app_id ?? `Window ${w.id}`;
}

function useClock(): string {
  const format = () => new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  const [now, setNow] = useState(format);
  useEffect(() => {
    const timer = setInterval(() => setNow(format()), 10_000);
    return () => clearInterval(timer);
  }, []);
  return now;
}

export function App({ compositor }: { compositor: Compositor }) {
  const [windows, setWindows] = useState<Window[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [connected, setConnected] = useState(false);
  const clock = useClock();

  const refresh = useCallback(async () => {
    try {
      setWindows(await compositor.windows());
      setConnected(true);
      setError(null);
    } catch (e) {
      setConnected(false);
      setError(e instanceof Error ? e.message : String(e));
    }
  }, [compositor]);

  useEffect(() => {
    void refresh();
    let unlisten: (() => void) | undefined;
    void compositor.onEvent(() => void refresh()).then((stop) => {
      unlisten = stop;
    });
    return () => unlisten?.();
  }, [compositor, refresh]);

  const run = (action: Promise<unknown>) =>
    void action.catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));

  return (
    <div className="st-shell" data-testid="smithay-tauri-shell">
      <aside className="st-panel" aria-label="LosOS shell">
        <header className="st-head">
          <span className="st-brand">LosOS</span>
          <time className="st-clock">{clock}</time>
        </header>

        <Card title="Session" status={<StatusDot state={connected ? "up" : "checking"} label={connected ? "Compositor" : "Connecting"} />}>
          <Desc>
            {windows.length === 1 ? "1 window" : `${windows.length} windows`}
          </Desc>
          <Button onClick={() => run(compositor.spawn(["foot"]))}>New terminal</Button>
        </Card>

        <h2 className="st-section">Windows</h2>
        {windows.length === 0 ? (
          <Desc>No windows yet.</Desc>
        ) : (
          <Sidebar>
            {windows.map((w) => (
              <div className="st-window" key={w.id} aria-current={w.focused ? "true" : undefined}>
                <SideItem active={w.focused} onClick={() => run(compositor.focus(w.id))}>
                  {windowLabel(w)}
                  {w.app_id !== null && w.app_id !== windowLabel(w) ? <Chip>{w.app_id}</Chip> : null}
                </SideItem>
                <button
                  type="button"
                  className="st-close"
                  aria-label={`Close ${windowLabel(w)}`}
                  onClick={() => run(compositor.close(w.id))}
                >
                  ×
                </button>
              </div>
            ))}
          </Sidebar>
        )}

        {error !== null ? <p className="st-error" role="alert">{error}</p> : null}
      </aside>
      <main className="st-wallpaper" aria-hidden="true" />
    </div>
  );
}
