/* The updates waiting (`StoreApp::updates_section`), in a card with Update
 * all over it, on Explore and on Installed. */

import { AppIcon, CardBox } from "../components.tsx";
import { Button } from "../frame/Button.tsx";
import type { Card } from "../types.ts";

export function Updates({
  updates,
  updatesText,
  updateAllEnabled,
  onOpen,
  onUpdate,
  onUpdateAll,
}: {
  updates: Card[];
  updatesText: string;
  updateAllEnabled: boolean;
  onOpen: (id: string) => void;
  onUpdate: (id: string) => void;
  onUpdateAll: () => void;
}) {
  return (
    <CardBox>
      <div className="df-updates__head">
        <span className="df-note">{updatesText}</span>
        <Button enabled={updateAllEnabled} onClick={onUpdateAll}>
          Update all
        </Button>
      </div>
      {updates.map((card) => (
        <div className="df-updates__row" key={card.id}>
          <AppIcon file={card.icon} name={card.name} size={32} />
          <button type="button" className="df-link df-strong" onClick={() => onOpen(card.id)}>
            {card.name}
          </button>
          <span className="df-spacer" />
          <Button variant="outline" enabled={updateAllEnabled} onClick={() => onUpdate(card.id)}>
            Update
          </Button>
        </div>
      ))}
    </CardBox>
  );
}
