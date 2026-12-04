// The compositor's JSON-lines protocol (DESIGN.md), as the wire carries it:
// snake_case fields, events tagged by `event`. Every value that crosses the
// socket or the Tauri bridge goes through one of the parsers below.

export interface Window {
  id: number;
  app_id: string | null;
  title: string | null;
  focused: boolean;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface Output {
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  refresh_mhz: number;
}

export interface Status {
  shell_mapped: boolean;
  windows: number;
  wayland_display: string;
}

export type CompositorEvent =
  | { event: "window_opened"; window: Window }
  | { event: "window_changed"; window: Window }
  | { event: "window_closed"; id: number }
  | { event: "focus_changed"; id: number | null }
  | { event: "shell_mapped" };

export type Method =
  | "windows"
  | "outputs"
  | "focus"
  | "close"
  | "spawn"
  | "screenshot"
  | "status"
  | "subscribe"
  | "quit";

export type Reply = { id: number; ok: unknown } | { id: number; error: string };

type Fields = Record<string, unknown>;

function record(v: unknown, what: string): Fields {
  if (typeof v !== "object" || v === null || Array.isArray(v)) {
    throw new TypeError(`${what}: expected an object, got ${describe(v)}`);
  }
  return v as Fields;
}

function describe(v: unknown): string {
  if (v === null) return "null";
  if (Array.isArray(v)) return "an array";
  return typeof v;
}

function int(o: Fields, key: string, what: string): number {
  const v = o[key];
  if (typeof v !== "number" || !Number.isInteger(v)) {
    throw new TypeError(`${what}.${key}: expected an integer, got ${describe(v)}`);
  }
  return v;
}

function str(o: Fields, key: string, what: string): string {
  const v = o[key];
  if (typeof v !== "string") throw new TypeError(`${what}.${key}: expected a string, got ${describe(v)}`);
  return v;
}

function optStr(o: Fields, key: string, what: string): string | null {
  const v = o[key];
  if (v === null || v === undefined) return null;
  if (typeof v !== "string") throw new TypeError(`${what}.${key}: expected a string or null, got ${describe(v)}`);
  return v;
}

function bool(o: Fields, key: string, what: string): boolean {
  const v = o[key];
  if (typeof v !== "boolean") throw new TypeError(`${what}.${key}: expected a boolean, got ${describe(v)}`);
  return v;
}

export function parseWindow(v: unknown): Window {
  const o = record(v, "window");
  return {
    id: int(o, "id", "window"),
    app_id: optStr(o, "app_id", "window"),
    title: optStr(o, "title", "window"),
    focused: bool(o, "focused", "window"),
    x: int(o, "x", "window"),
    y: int(o, "y", "window"),
    width: int(o, "width", "window"),
    height: int(o, "height", "window"),
  };
}

export function parseWindows(v: unknown): Window[] {
  if (!Array.isArray(v)) throw new TypeError(`windows: expected an array, got ${describe(v)}`);
  return v.map(parseWindow);
}

export function parseOutput(v: unknown): Output {
  const o = record(v, "output");
  return {
    name: str(o, "name", "output"),
    x: int(o, "x", "output"),
    y: int(o, "y", "output"),
    width: int(o, "width", "output"),
    height: int(o, "height", "output"),
    refresh_mhz: int(o, "refresh_mhz", "output"),
  };
}

export function parseOutputs(v: unknown): Output[] {
  if (!Array.isArray(v)) throw new TypeError(`outputs: expected an array, got ${describe(v)}`);
  return v.map(parseOutput);
}

export function parseStatus(v: unknown): Status {
  const o = record(v, "status");
  return {
    shell_mapped: bool(o, "shell_mapped", "status"),
    windows: int(o, "windows", "status"),
    wayland_display: str(o, "wayland_display", "status"),
  };
}

export function parseEvent(v: unknown): CompositorEvent {
  const o = record(v, "event");
  const name = str(o, "event", "event");
  switch (name) {
    case "window_opened":
    case "window_changed":
      return { event: name, window: parseWindow(o["window"]) };
    case "window_closed":
      return { event: name, id: int(o, "id", "event") };
    case "focus_changed":
      return { event: name, id: o["id"] === null ? null : int(o, "id", "event") };
    case "shell_mapped":
      return { event: name };
    default:
      throw new TypeError(`event: unknown event ${JSON.stringify(name)}`);
  }
}

export function parseReply(v: unknown): Reply {
  const o = record(v, "reply");
  const id = int(o, "id", "reply");
  if ("error" in o) return { id, error: str(o, "error", "reply") };
  if ("ok" in o) return { id, ok: o["ok"] };
  throw new TypeError("reply: has neither ok nor error");
}
