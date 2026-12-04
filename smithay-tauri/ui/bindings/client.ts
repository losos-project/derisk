// A typed compositor client over any transport: the Tauri bridge in the
// shell, the Unix socket in smithay-tauri-ctl and the tests.

import {
  type CompositorEvent,
  type Method,
  type Output,
  type Status,
  type Window,
  parseOutputs,
  parseStatus,
  parseWindows,
} from "./protocol.ts";

export interface Transport {
  call(method: Method, params?: Record<string, unknown>): Promise<unknown>;
  subscribe(onEvent: (event: CompositorEvent) => void): Promise<() => void>;
}

function positiveInt(v: unknown, what: string): number {
  if (typeof v !== "number" || !Number.isInteger(v) || v < 0) {
    throw new TypeError(`${what}: expected a non-negative integer`);
  }
  return v;
}

function fields(v: unknown, what: string): Record<string, unknown> {
  if (typeof v !== "object" || v === null || Array.isArray(v)) {
    throw new TypeError(`${what}: expected an object`);
  }
  return v as Record<string, unknown>;
}

export class Compositor {
  constructor(private readonly transport: Transport) {}

  async windows(): Promise<Window[]> {
    return parseWindows(await this.transport.call("windows"));
  }

  async outputs(): Promise<Output[]> {
    return parseOutputs(await this.transport.call("outputs"));
  }

  async status(): Promise<Status> {
    return parseStatus(await this.transport.call("status"));
  }

  async focus(id: number): Promise<void> {
    await this.transport.call("focus", { window: id });
  }

  async close(id: number): Promise<void> {
    await this.transport.call("close", { window: id });
  }

  async spawn(command: string[]): Promise<{ pid: number }> {
    if (command.length === 0) throw new TypeError("spawn: empty command");
    const o = fields(await this.transport.call("spawn", { command }), "spawn");
    return { pid: positiveInt(o["pid"], "spawn.pid") };
  }

  async screenshot(path: string): Promise<{ width: number; height: number }> {
    const o = fields(await this.transport.call("screenshot", { path }), "screenshot");
    return { width: positiveInt(o["width"], "screenshot.width"), height: positiveInt(o["height"], "screenshot.height") };
  }

  async quit(): Promise<void> {
    await this.transport.call("quit");
  }

  onEvent(callback: (event: CompositorEvent) => void): Promise<() => void> {
    return this.transport.subscribe(callback);
  }
}
