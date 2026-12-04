/* The Store's sidebar, as `StoreApp::sidebar` lists it: "Flathub" with
 * Explore and "Installed (n to update)", then "Categories" with the
 * categories that have apps. While a search is typed, no item is marked. */

import { Sidebar, SidebarEntry, SidebarSection } from "./frame/Sidebar.tsx";
import type { Nav, Page } from "./types.ts";

export function StoreSidebar({
  nav,
  searching,
  onGo,
}: {
  nav: Nav;
  searching: boolean;
  onGo: (page: Page) => void;
}) {
  const page = nav.page;
  return (
    <Sidebar label="Store pages">
      <SidebarSection title="Flathub" />
      <SidebarEntry
        label="Explore"
        open={page.kind === "explore" && !searching}
        onClick={() => onGo({ kind: "explore" })}
      />
      <SidebarEntry
        label={nav.installedLabel}
        open={page.kind === "installed" && !searching}
        onClick={() => onGo({ kind: "installed" })}
      />
      <SidebarSection title="Categories" />
      {nav.categories.map((category) => (
        <SidebarEntry
          key={category.id}
          label={category.title}
          open={!searching && page.kind === "category" && page.category === category.id}
          onClick={() => onGo({ kind: "category", category: category.id, section: null })}
        />
      ))}
    </Sidebar>
  );
}
