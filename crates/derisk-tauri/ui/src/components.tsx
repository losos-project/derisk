/* Pieces the Store's pages share, drawn as derisk-store/src/app.rs draws
 * them: cards, tiles, app cards, the release feed's cards, notes. */

import type { ReactNode } from "react";
import { useIcon } from "./icons.ts";
import type { BlockView, Card, NewsItem, ReleaseView } from "./types.ts";

export function CardBox({ children, className }: { children: ReactNode; className?: string }) {
  return <section className={className === undefined ? "df-card" : `df-card ${className}`}>{children}</section>;
}

export function Subheading({ children }: { children: ReactNode }) {
  return <h2 className="df-subheading">{children}</h2>;
}

export function EmptyState({ title, text, children }: { title: string; text: string; children?: ReactNode }) {
  return (
    <div className="df-empty">
      <p className="df-empty__title">{title}</p>
      {text !== "" ? <p className="df-note">{text}</p> : null}
      {children}
    </div>
  );
}

export function AppIcon({ file, name, size }: { file: string | null; name: string; size: number }) {
  const url = useIcon(file);
  const style = { width: size, height: size, borderRadius: size / 5, fontSize: size * 0.5 };
  if (url !== null) {
    return <img className="df-icon" style={style} src={url} alt="" />;
  }
  const initial = [...name][0]?.toUpperCase() ?? "";
  return (
    <span className="df-icon df-icon--letter" style={style} aria-hidden="true">
      {initial}
    </span>
  );
}

/** The folder glyph category tiles use when the category has no icon, as
 * derisk_icons::paint does for "folder". */
export function FolderIcon({ size }: { size: number }) {
  return (
    <svg
      className="df-category__icon"
      width={size}
      height={size}
      viewBox="0 0 16 16"
      aria-hidden="true"
    >
      <path
        fill="currentColor"
        d="M1.75 2.5A.75.75 0 0 1 2.5 1.75h3.38c.2 0 .39.08.53.22L7.72 3.28c.14.14.33.22.53.22h5.25a.75.75 0 0 1 .75.75v8.5a.75.75 0 0 1-.75.75h-11a.75.75 0 0 1-.75-.75v-10z"
      />
    </svg>
  );
}

/** An app's tile in a grid (`StoreApp::card`): 76 px tall, icon 48 px, name,
 * summary, and "Update ready" or "Installed", then "✔ Verified". */
export function AppCard({ card, onOpen }: { card: Card; onOpen: (id: string) => void }) {
  const marks = [
    ...(card.mark === null ? [] : [card.mark]),
    ...(card.verified ? ["✔ Verified"] : []),
  ];
  return (
    <button type="button" className="df-tile df-appcard" onClick={() => onOpen(card.id)}>
      <AppIcon file={card.icon} name={card.name} size={48} />
      <span className="df-appcard__text">
        <span className="df-strong df-truncate">{card.name}</span>
        <span className="df-note df-truncate">{card.summary}</span>
        {marks.length > 0 ? <span className="df-note df-truncate">{marks.join(" · ")}</span> : null}
      </span>
    </button>
  );
}

/** The grid of app tiles (`StoreApp::grid`): as many 280 px columns as fit. */
export function AppGrid({ apps, onOpen }: { apps: Card[]; onOpen: (id: string) => void }) {
  return (
    <div className="df-grid">
      {apps.map((card) => (
        <AppCard key={card.id} card={card} onOpen={onOpen} />
      ))}
    </div>
  );
}

export function Blocks({ blocks, atMost }: { blocks: BlockView[]; atMost?: number }) {
  const shown = atMost === undefined ? blocks : blocks.slice(0, atMost);
  return (
    <div className="df-blocks">
      {shown.map((block, index) =>
        block.kind === "item" ? (
          <div className="df-blocks__item" key={index}>
            <span aria-hidden="true">•</span>
            <span>{block.text}</span>
          </div>
        ) : (
          <p key={index}>{block.text}</p>
        ),
      )}
      {shown.length < blocks.length ? <p className="df-note">…</p> : null}
    </div>
  );
}

/** A release on an app's page (`release`): its title over its notes. */
export function Release({ release }: { release: ReleaseView }) {
  return (
    <div className="df-release">
      <p className="df-strong">{release.title}</p>
      {release.emptyText !== null ? (
        <p className="df-note">{release.emptyText}</p>
      ) : (
        <Blocks blocks={release.notes} />
      )}
    </div>
  );
}

/** One release in the feed (`StoreApp::news`): a card, a click opens the app. */
export function NewsCard({ item, onOpen }: { item: NewsItem; onOpen: (id: string) => void }) {
  return (
    <button type="button" className="df-card df-news" onClick={() => onOpen(item.id)}>
      <span className="df-news__head">
        <AppIcon file={item.icon} name={item.name} size={40} />
        <span className="df-news__text">
          <span className="df-strong df-truncate">{item.name}</span>
          <span className="df-note df-truncate">{item.line}</span>
        </span>
      </span>
      <Blocks blocks={item.notes} atMost={4} />
    </button>
  );
}
