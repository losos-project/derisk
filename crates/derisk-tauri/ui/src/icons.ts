/* App icons: asked of the backend once per file, then kept as data URLs.
 * The backend answers at once if it has the icon, else later with a
 * "store://icon" event. */

import { useSyncExternalStore } from "react";
import * as api from "./api.ts";

const icons = new Map<string, string | null>();
const asked = new Set<string>();
const listeners = new Set<() => void>();

function changed(): void {
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Starts listening for icons the backend finishes reading. */
export function listenForIcons(): void {
  if (!api.inTauri()) return;
  void api.onIcon(({ file, url }) => {
    icons.set(file, url);
    changed();
  });
}

function ask(file: string): void {
  if (asked.has(file) || !api.inTauri()) return;
  asked.add(file);
  void api.icon(file).then((url) => {
    if (url !== null) {
      icons.set(file, url);
      changed();
    }
  });
}

/** The data URL of `file`'s icon, or null while it is not read. */
export function useIcon(file: string | null): string | null {
  return useSyncExternalStore(subscribe, () => {
    if (file === null) return null;
    ask(file);
    return icons.get(file) ?? null;
  });
}
