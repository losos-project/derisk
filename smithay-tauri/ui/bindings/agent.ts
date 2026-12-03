// derisk's agent socket, reached through the `smithay-tauri` Tauri plugin's
// `agent` command (the webview cannot open Unix sockets itself). Requests are
// derisk's agent protocol: {"method":"state"}, {"method":"dispatch",...},
// {"method":"palette_rows","query":...}.

import { invoke } from "@tauri-apps/api/core";

export type Label =
  | "red"
  | "orange"
  | "yellow"
  | "green"
  | "gray"
  | "blue"
  | "purple"
  | "black";

/** Qubes' label colours, as derisk-machines draws them (Tango). */
export const LABEL_COLOURS: Record<Label, string> = {
  red: "#cc0000",
  orange: "#f57900",
  yellow: "#edd400",
  green: "#73d216",
  gray: "#888a85",
  blue: "#3465a4",
  purple: "#75507b",
  black: "#2e3436",
};

export function labelColour(label: string): string {
  return (LABEL_COLOURS as Record<string, string>)[label] ?? LABEL_COLOURS.gray;
}

export interface WindowState {
  id: number;
  app_id: string;
  title: string;
  workspace: number;
  focused: boolean;
  minimized: boolean;
  /** The app's icon, a PNG `data:` URL, 17 px as egui paints it. */
  icon?: string | null;
  /** The same icon at 34 px, for HiDPI. */
  icon_2x?: string | null;
}

export interface MenuEntryItem {
  kind: "item";
  id: string;
  label: string;
  shortcut?: string;
  enabled?: boolean;
}
export interface MenuEntrySubmenu {
  kind: "submenu";
  label: string;
  entries: MenuEntry[];
}
export interface MenuEntrySeparator {
  kind: "separator";
}
export type MenuEntry = MenuEntryItem | MenuEntrySubmenu | MenuEntrySeparator;

export interface Menu {
  title: string;
  entries: MenuEntry[];
}

export interface Clock {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  weekday: number;
}

export interface Battery {
  percent: number;
  charging: boolean;
}

export interface Machine {
  name: string;
  label: string;
}

export interface State {
  active_workspace: number;
  workspaces: number[];
  windows: WindowState[];
  overview: boolean;
  palette: boolean;
  menus: Menu[];
  tray: string[];
  clock: Clock;
  battery: Battery | null;
  failed_units: string[];
  machines: Machine[];
  tray_items: TrayItem[];
  attention: AttentionWindow[];
  kept_awake: boolean;
  agent_turns: AgentTurn[];
  focused_machine: Machine | null;
}

export interface TrayItem {
  id: string;
  title: string;
  /** PNG `data:` URL. */
  icon: string;
}

export interface AttentionWindow {
  window: number;
  app_id: string;
  title: string;
}

export interface AgentTurn {
  id: number;
  from_agent: boolean;
  settled: boolean;
}

export type Action = Record<string, unknown> & { action: string };

export interface PaletteRow {
  category: string;
  title: string;
  detail: string;
  icon: string;
  shortcut: string | null;
  actions: Action[];
  confirm: boolean;
}

export type ChromeRole = "panel" | "overlay" | "app";

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null;
}

export async function agentRequest(request: Record<string, unknown>): Promise<unknown> {
  return invoke("plugin:smithay-tauri|agent", { request });
}

export async function state(): Promise<State> {
  const result = await agentRequest({ method: "state" });
  if (!isRecord(result)) throw new Error("state: expected an object");
  return result as unknown as State;
}

export async function dispatch(actions: Action[]): Promise<unknown> {
  return agentRequest({ method: "dispatch", actions });
}

export async function paletteRows(query: string): Promise<PaletteRow[]> {
  const result = await agentRequest({ method: "palette_rows", query });
  if (!Array.isArray(result)) throw new Error("palette_rows: expected an array");
  return result as PaletteRow[];
}

export async function chromeRole(): Promise<ChromeRole> {
  const role = await invoke<string>("plugin:smithay-tauri|chrome_role");
  return role === "overlay" ? "overlay" : role === "app" ? "app" : "panel";
}

export async function closeSelf(): Promise<void> {
  await invoke("plugin:smithay-tauri|close_self");
}

const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

const pad = (n: number) => String(n).padStart(2, "0");

/** `HH:MM`, as Clock::time_label. */
export function timeLabel(c: Clock): string {
  return `${pad(c.hour)}:${pad(c.minute)}`;
}

/** `h:MM AM`, as Clock::time_label_12h. */
export function timeLabel12h(c: Clock): string {
  const hour = c.hour % 12 === 0 ? 12 : c.hour % 12;
  return `${hour}:${pad(c.minute)} ${c.hour < 12 ? "AM" : "PM"}`;
}

/** `Wed 28 Oct`, as Clock::date_label. */
export function dateLabel(c: Clock): string {
  const weekday = WEEKDAYS[c.weekday % 7] ?? "";
  const month = MONTHS[Math.min(Math.max(c.month, 1), 12) - 1] ?? "";
  return `${weekday} ${c.day} ${month}`;
}

export function focusedWindow(s: State): WindowState | undefined {
  return s.windows.find((w) => w.focused);
}
