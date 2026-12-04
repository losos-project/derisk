/* The installed apps (`StoreApp::installed_page`): Updates with Update all
 * and "Your apps" when updates wait, then a card of the installed apps by
 * name, each with its icon, name and version. */

import { AppIcon, CardBox, EmptyState, Subheading } from "../components.tsx";
import type { View } from "../types.ts";
import { Updates } from "./Updates.tsx";

type InstalledView = Extract<View, { kind: "installed" }>;

export function Installed({
  view,
  onOpen,
  onUpdate,
  onUpdateAll,
}: {
  view: InstalledView;
  onOpen: (id: string) => void;
  onUpdate: (id: string) => void;
  onUpdateAll: () => void;
}) {
  const waiting = view.apps.filter((row) => row.update).map((row) => row.card);
  return (
    <div className="df-scroll">
      {waiting.length > 0 ? (
        <>
          <Subheading>Updates</Subheading>
          <Updates
            updates={waiting}
            updatesText={view.updatesText}
            updateAllEnabled={view.updateAllEnabled}
            onOpen={onOpen}
            onUpdate={onUpdate}
            onUpdateAll={onUpdateAll}
          />
          <Subheading>Your apps</Subheading>
        </>
      ) : null}
      <CardBox>
        {view.empty !== null ? <EmptyState title={view.empty.title} text={view.empty.text} /> : null}
        {view.apps.map((row) => (
          <div className="df-installed__row" key={row.card.id}>
            <AppIcon file={row.card.icon} name={row.card.name} size={40} />
            <span className="df-installed__text">
              <button type="button" className="df-link df-strong" onClick={() => onOpen(row.card.id)}>
                {row.card.name}
              </button>
              <span className="df-note">{row.version}</span>
            </span>
          </div>
        ))}
      </CardBox>
    </div>
  );
}
