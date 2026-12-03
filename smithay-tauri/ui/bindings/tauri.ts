// The shell's transport: the `smithay-tauri` Tauri plugin's commands and its
// `smithay-tauri://event` events.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Transport } from "./client.ts";
import { parseEvent } from "./protocol.ts";

export const EVENT_NAME = "smithay-tauri://event";

export function tauriTransport(): Transport {
  return {
    call: (method, params) => invoke(`plugin:smithay-tauri|${method}`, params ?? {}),
    subscribe: async (onEvent) =>
      listen<unknown>(EVENT_NAME, (e) => {
        onEvent(parseEvent(e.payload));
      }),
  };
}
