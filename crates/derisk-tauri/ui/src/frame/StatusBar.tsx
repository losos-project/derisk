/* The Store's status bar (`StoreApp::status_bar`) along the action bar at
 * the bottom: while the worker works, a spinner, what it is doing, its
 * progress and flatpak's last line; else the last result, with Dismiss;
 * else the idle line. Refresh at the right, as Settings has Save. */

import { Button } from "./Button.tsx";
import type { Status } from "../types.ts";

export function StatusBar({
  status,
  onRefresh,
  onDismiss,
}: {
  status: Status;
  onRefresh: () => void;
  onDismiss: () => void;
}) {
  return (
    <footer className="df-actions">
      <div className="df-actions__status">
        {status.doing !== null ? (
          <>
            <span className="df-spinner" role="status" aria-label={status.doing} />
            <span className="df-actions__text">{status.doing}</span>
            {status.progress !== null ? (
              <span className="df-progress">
                <progress max={1} value={status.progress} />
                <span>{Math.round(status.progress * 100)}%</span>
              </span>
            ) : null}
            {status.line !== "" ? <span className="df-note df-actions__line">{status.line}</span> : null}
          </>
        ) : status.message !== null ? (
          <span
            className={
              status.message.ok ? "df-actions__text" : "df-actions__text df-actions__text--error"
            }
          >
            {status.message.text}
          </span>
        ) : (
          <span className="df-note">{status.idleText}</span>
        )}
      </div>
      {status.message !== null && status.doing === null ? (
        <Button variant="ghost" onClick={onDismiss}>
          Dismiss
        </Button>
      ) : null}
      <Button
        variant="outline"
        enabled={status.refresh.enabled}
        tooltip={status.refresh.tooltip}
        onClick={onRefresh}
      >
        {status.refresh.label}
      </Button>
    </footer>
  );
}
