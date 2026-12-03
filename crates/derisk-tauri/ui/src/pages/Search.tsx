/* Search results (`StoreApp::results`): the grid, or "No apps found". */

import { AppGrid, CardBox, EmptyState } from "../components.tsx";
import type { View } from "../types.ts";

type SearchView = Extract<View, { kind: "search" }>;

export function Search({ view, onOpen }: { view: SearchView; onOpen: (id: string) => void }) {
  if (view.empty !== null) {
    return (
      <CardBox>
        <EmptyState title={view.empty.title} text={view.empty.text} />
      </CardBox>
    );
  }
  return (
    <div className="df-scroll">
      <AppGrid apps={view.apps} onOpen={onOpen} />
    </div>
  );
}
