/* The Store window, laid out as `StoreApp::ui` lays it out: the sidebar
 * down the left, the status bar along the bottom, and the page (wide) in
 * between with its header. */

import { useCallback, useEffect, useState } from "react";
import * as api from "./api.ts";
import { StoreSidebar } from "./StoreSidebar.tsx";
import { Header } from "./frame/Header.tsx";
import { StatusBar } from "./frame/StatusBar.tsx";
import { AppPage } from "./pages/AppPage.tsx";
import { Category } from "./pages/Category.tsx";
import { Explore } from "./pages/Explore.tsx";
import { Installed } from "./pages/Installed.tsx";
import { Loading } from "./pages/Loading.tsx";
import { Search } from "./pages/Search.tsx";
import type { Action, Page, Snapshot } from "./types.ts";

export function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [query, setQuery] = useState("");

  const refresh = useCallback(() => {
    api.snapshot().then(setSnapshot, () => undefined);
  }, []);

  useEffect(() => {
    if (!api.inTauri()) return;
    refresh();
    let stop: (() => void) | undefined;
    void api.onChanged(refresh).then((unlisten) => {
      stop = unlisten;
    });
    return () => stop?.();
  }, [refresh]);

  const onGo = (page: Page) => {
    setQuery("");
    void api.go(page).then(setSnapshot);
  };
  const onOpen = (id: string) => onGo({ kind: "app", id });
  const onBack = () => {
    setQuery("");
    void api.back().then(setSnapshot);
  };
  const onQuery = (next: string) => {
    setQuery(next);
    void api.search(next).then(setSnapshot);
  };
  const onAct = (action: Action, id: string | null) => {
    void api.act(action, id).then(refresh, refresh);
  };

  if (snapshot === null) return <div className="df-store" />;

  const searching = query.trim() !== "";
  const view = snapshot.view;
  let page;
  switch (view.kind) {
    case "loading":
      page = <Loading view={view} onRetry={() => onAct("refresh", null)} />;
      break;
    case "explore":
      page = (
        <Explore
          view={view}
          onOpen={onOpen}
          onCategory={(category) => onGo({ kind: "category", category: category.id, section: null })}
          onUpdate={(id) => onAct("update", id)}
          onUpdateAll={() => onAct("updateAll", null)}
        />
      );
      break;
    case "category":
      page = (
        <Category
          view={view}
          onSection={(section) => onGo({ kind: "category", category: view.id, section })}
          onOpen={onOpen}
        />
      );
      break;
    case "app":
      page = (
        <AppPage
          view={view}
          onAct={onAct}
          onCategory={(id, section) => onGo({ kind: "category", category: id, section })}
          onLink={(url) => void api.openLink(url)}
        />
      );
      break;
    case "installed":
      page = (
        <Installed
          view={view}
          onOpen={onOpen}
          onUpdate={(id) => onAct("update", id)}
          onUpdateAll={() => onAct("updateAll", null)}
        />
      );
      break;
    case "search":
      page = <Search view={view} onOpen={onOpen} />;
      break;
  }

  return (
    <div className="df-store">
      <StoreSidebar nav={snapshot.nav} searching={searching} onGo={onGo} />
      <div className="df-store__main">
        <main className="df-page">
          <div className="df-page__column">
            <Header
              title={snapshot.header.title}
              description={snapshot.header.description}
              query={query}
              canGoBack={snapshot.nav.canGoBack}
              onQuery={onQuery}
              onBack={onBack}
            />
            {page}
          </div>
        </main>
        <StatusBar
          status={snapshot.status}
          onRefresh={() => onAct("refresh", null)}
          onDismiss={() => void api.dismiss().then(setSnapshot)}
        />
      </div>
    </div>
  );
}
