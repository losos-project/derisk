/* derisk-frame's `header_with`, as the Store's `header()` uses it: the
 * title (26 px, strong) and the line under it, with the Back button
 * (Outline) and then the "Search Flathub"
 * field (220 px) at its right, centred on
 * the text. On a phone (under 600 px) they go under the title. */

import { Button } from "./Button.tsx";

export function Header({
  title,
  description,
  query,
  canGoBack,
  onQuery,
  onBack,
}: {
  title: string;
  description: string;
  query: string;
  canGoBack: boolean;
  onQuery: (query: string) => void;
  onBack: () => void;
}) {
  return (
    <header className="df-header">
      <div className="df-header__text">
        <h1 className="df-header__title">{title}</h1>
        {description !== "" ? <p className="df-header__description">{description}</p> : null}
      </div>
      <div className="df-header__actions">
        <Button variant="outline" enabled={canGoBack} onClick={onBack}>
          Back
        </Button>
        <input
          type="search"
          className="df-field"
          placeholder="Search Flathub"
          aria-label="Search Flathub"
          value={query}
          onChange={(event) => onQuery(event.target.value)}
        />
      </div>
    </header>
  );
}
