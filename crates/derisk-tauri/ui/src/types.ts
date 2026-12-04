/* Mirrors crates/derisk-tauri/src/store/view.rs and src/theme.rs: serde
 * camelCase fields, enums tagged on "kind". */

export type Page =
  | { kind: "explore" }
  | { kind: "category"; category: string; section: string | null }
  | { kind: "app"; id: string }
  | { kind: "installed" }
  | { kind: "search"; query: string };

export interface Card {
  id: string;
  name: string;
  summary: string;
  developer: string;
  icon: string | null;
  installed: boolean;
  update: boolean;
  verified: boolean;
  mark: string | null;
}

export interface Message {
  ok: boolean;
  text: string;
}

export type Action =
  | "install"
  | "open"
  | "update"
  | "remove"
  | "confirmRemove"
  | "cancelRemove"
  | "updateAll"
  | "refresh";

export interface ActionView {
  action: Action;
  label: string;
  enabled: boolean;
  destructive: boolean;
  outline: boolean;
  tooltip: string | null;
}

export interface Status {
  place: string | null;
  doing: string | null;
  progress: number | null;
  line: string;
  message: Message | null;
  idleText: string;
  idle: boolean;
  refresh: ActionView;
}

export interface Header {
  title: string;
  description: string;
}

export interface Empty {
  title: string;
  text: string;
}

export interface NavCategory {
  id: string;
  title: string;
  count: number;
  countText: string;
}

export interface Nav {
  categories: NavCategory[];
  page: Page;
  canGoBack: boolean;
  installedLabel: string;
}

export interface BlockView {
  kind: "paragraph" | "item";
  text: string;
}

export interface ReleaseView {
  title: string;
  version: string;
  date: string;
  notes: BlockView[];
  emptyText: string | null;
}

export interface DetailRow {
  label: string;
  value: string;
}

export interface LinkView {
  name: string;
  url: string;
}

export interface SectionLink {
  id: string;
  title: string;
}

export interface CategoryLink {
  id: string;
  title: string;
  sections: SectionLink[];
}

export interface Section {
  id: string;
  title: string;
  count: number;
}

export interface NewsItem {
  id: string;
  name: string;
  icon: string | null;
  version: string;
  when: string;
  line: string;
  notes: BlockView[];
}

export interface RatingsView {
  average: number;
  total: number;
  stars: number[];
  starsText: string;
}

export interface ReviewView {
  summary: string;
  text: string;
  stars: number;
  author: string;
  by: string;
  when: string;
  version: string;
}

export interface AppPage {
  id: string;
  name: string;
  summary: string;
  developer: string;
  icon: string | null;
  installed: boolean;
  update: boolean;
  verified: boolean;
  description: BlockView[];
  latest: ReleaseView | null;
  earlier: ReleaseView[];
  license: string;
  details: DetailRow[];
  missing: Empty | null;
  links: LinkView[];
  categories: CategoryLink[];
  actions: ActionView[];
  confirmText: string | null;
  confirmRemove: boolean;
  ratings: RatingsView | null;
  reviews: ReviewView[];
  reviewsState: string;
  reviewsNote: string | null;
  reviewsError: string | null;
}

export interface InstalledRow {
  card: Card;
  version: string;
  branch: string;
  installation: string;
  update: boolean;
}

export type View =
  | {
      kind: "loading";
      doing: string | null;
      error: string | null;
      reading: string;
      retry: ActionView;
      empty: Empty | null;
    }
  | {
      kind: "explore";
      categories: NavCategory[];
      catalogText: string;
      updates: Card[];
      updatesText: string;
      updateAllEnabled: boolean;
      yours: NewsItem[];
      news: NewsItem[];
      feedNote: string;
      feedEmpty: string | null;
      folderIcon: string | null;
    }
  | {
      kind: "category";
      id: string;
      title: string;
      description: string;
      sections: Section[];
      section: string | null;
      apps: Card[];
    }
  | ({ kind: "app" } & AppPage)
  | {
      kind: "installed";
      apps: InstalledRow[];
      updates: number;
      updatesText: string;
      updateAllEnabled: boolean;
      empty: Empty | null;
    }
  | { kind: "search"; query: string; apps: Card[]; empty: Empty | null };

export interface Snapshot {
  header: Header;
  nav: Nav;
  status: Status;
  view: View;
}

export interface ThemeTokens {
  background: string;
  foreground: string;
  card: string;
  muted: string;
  mutedForeground: string;
  primary: string;
  primaryForeground: string;
  secondary: string;
  hover: string;
  destructive: string;
  destructiveForeground: string;
  border: string;
  ring: string;
  overlay: string;
  field: string;
  radius: number;
}

export interface IconEvent {
  file: string;
  url: string | null;
}
