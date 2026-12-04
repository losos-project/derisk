/* The global Tauri API (`withGlobalTauri`), the only part the Store uses. */
interface TauriGlobal {
  core: {
    invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  };
  event: {
    listen<T>(name: string, handler: (event: { payload: T }) => void): Promise<() => void>;
  };
}

interface Window {
  __TAURI__?: TauriGlobal;
}
