/* The Store's commands, one function each, over window.__TAURI__. Outside
 * Tauri (a browser opening dist/ directly) every call rejects. */

import type { Action, IconEvent, Page, Snapshot, ThemeTokens } from "./types.ts";

function tauri(): TauriGlobal {
  const api = window.__TAURI__;
  if (api === undefined) throw new Error("not running in Tauri");
  return api;
}

export function inTauri(): boolean {
  return window.__TAURI__ !== undefined;
}

export function snapshot(): Promise<Snapshot> {
  return tauri().core.invoke<Snapshot>("store_snapshot");
}

export function go(page: Page): Promise<Snapshot> {
  return tauri().core.invoke<Snapshot>("store_go", { page });
}

export function back(): Promise<Snapshot> {
  return tauri().core.invoke<Snapshot>("store_back");
}

export function search(query: string): Promise<Snapshot> {
  return tauri().core.invoke<Snapshot>("store_search", { query });
}

export function act(action: Action, id: string | null): Promise<void> {
  return tauri().core.invoke<void>("store_act", { action, id });
}

export function icon(file: string): Promise<string | null> {
  return tauri().core.invoke<string | null>("store_icon", { file });
}

export function openLink(url: string): Promise<void> {
  return tauri().core.invoke<void>("store_open_link", { url });
}

export function dismiss(): Promise<Snapshot> {
  return tauri().core.invoke<Snapshot>("store_dismiss");
}

export function theme(): Promise<ThemeTokens> {
  return tauri().core.invoke<ThemeTokens>("store_theme");
}

export function onChanged(handler: () => void): Promise<() => void> {
  return tauri().event.listen("store://changed", handler);
}

export function onIcon(handler: (event: IconEvent) => void): Promise<() => void> {
  return tauri().event.listen<IconEvent>("store://icon", ({ payload }) => handler(payload));
}
