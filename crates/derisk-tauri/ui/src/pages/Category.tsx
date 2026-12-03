/* A category (`StoreApp::category`): "All" and its sections as choices,
 * then the grid of app tiles. Picking a section replaces the page rather
 * than stacking up Back (`store_go`). */

import { AppGrid } from "../components.tsx";
import type { View } from "../types.ts";

type CategoryView = Extract<View, { kind: "category" }>;

export function Category({
  view,
  onSection,
  onOpen,
}: {
  view: CategoryView;
  onSection: (section: string | null) => void;
  onOpen: (id: string) => void;
}) {
  return (
    <>
      {view.sections.length > 0 ? (
        <div className="df-sections">
          <button
            type="button"
            className={view.section === null ? "df-choice is-on" : "df-choice"}
            aria-pressed={view.section === null}
            onClick={() => onSection(null)}
          >
            All
          </button>
          {view.sections.map((section) => {
            const on = view.section === section.id;
            return (
              <button
                type="button"
                className={on ? "df-choice is-on" : "df-choice"}
                aria-pressed={on}
                key={section.id}
                onClick={() => onSection(section.id)}
              >
                {`${section.title} (${section.count})`}
              </button>
            );
          })}
        </div>
      ) : null}
      <div className="df-scroll">
        <AppGrid apps={view.apps} onOpen={onOpen} />
      </div>
    </>
  );
}
