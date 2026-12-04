/* The front page (`StoreApp::explore`): Updates, What's new in your apps,
 * Categories as tiles, Just released on Flathub. */

import { FolderIcon, NewsCard, Subheading } from "../components.tsx";
import type { NavCategory, View } from "../types.ts";
import { Updates } from "./Updates.tsx";

type ExploreView = Extract<View, { kind: "explore" }>;

export function Explore({
  view,
  onOpen,
  onCategory,
  onUpdate,
  onUpdateAll,
}: {
  view: ExploreView;
  onOpen: (id: string) => void;
  onCategory: (category: NavCategory) => void;
  onUpdate: (id: string) => void;
  onUpdateAll: () => void;
}) {
  return (
    <div className="df-scroll">
      {view.updates.length > 0 ? (
        <>
          <Subheading>Updates</Subheading>
          <Updates
            updates={view.updates}
            updatesText={view.updatesText}
            updateAllEnabled={view.updateAllEnabled}
            onOpen={onOpen}
            onUpdate={onUpdate}
            onUpdateAll={onUpdateAll}
          />
        </>
      ) : null}
      {view.yours.length > 0 ? (
        <>
          <Subheading>What&apos;s new in your apps</Subheading>
          {view.yours.map((item) => (
            <NewsCard key={item.id} item={item} onOpen={onOpen} />
          ))}
        </>
      ) : null}
      <Subheading>Categories</Subheading>
      <div className="df-categories">
        {view.categories.map((category) => (
          <button
            type="button"
            className="df-tile df-category"
            key={category.id}
            onClick={() => onCategory(category)}
          >
            <FolderIcon src={view.folderIcon} size={28} />
            <span className="df-category__text">
              <span className="df-strong df-truncate">{category.title}</span>
              <span className="df-note df-truncate">{category.countText}</span>
            </span>
          </button>
        ))}
      </div>
      <Subheading>Just released on Flathub</Subheading>
      <p className="df-note">{view.feedNote}</p>
      {view.feedEmpty !== null ? <p>{view.feedEmpty}</p> : null}
      {view.news.map((item) => (
        <NewsCard key={item.id} item={item} onOpen={onOpen} />
      ))}
    </div>
  );
}
