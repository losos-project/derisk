/* Before the catalogue is read (`StoreApp::loading`): a spinner and what is
 * being read, or why it could not be, with Try again. */

import { CardBox, EmptyState } from "../components.tsx";
import { Button } from "../frame/Button.tsx";
import type { View } from "../types.ts";

type LoadingView = Extract<View, { kind: "loading" }>;

export function Loading({ view, onRetry }: { view: LoadingView; onRetry: () => void }) {
  return (
    <CardBox>
      {view.empty !== null ? (
        <EmptyState title={view.empty.title} text={view.empty.text}>
          <div className="df-centered">
            <Button enabled={view.retry.enabled} onClick={onRetry}>
              {view.retry.label}
            </Button>
          </div>
        </EmptyState>
      ) : (
        <div className="df-loading">
          <span className="df-spinner" role="status" aria-label={view.reading} />
          <span>{view.reading}</span>
        </div>
      )}
    </CardBox>
  );
}
