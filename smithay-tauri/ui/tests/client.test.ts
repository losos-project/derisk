import { expect, test } from "bun:test";
import { Compositor, type Transport } from "../bindings/client.ts";
import type { CompositorEvent, Method } from "../bindings/protocol.ts";

function fake(replies: Partial<Record<Method, unknown>>) {
  const calls: { method: Method; params?: Record<string, unknown> }[] = [];
  let emit: ((e: CompositorEvent) => void) | undefined;
  const transport: Transport = {
    async call(method, params) {
      calls.push(params === undefined ? { method } : { method, params });
      if (!(method in replies)) throw new Error(`no reply for ${method}`);
      return replies[method];
    },
    async subscribe(onEvent) {
      emit = onEvent;
      return () => {
        emit = undefined;
      };
    },
  };
  return { calls, transport, emit: (e: CompositorEvent) => emit?.(e) };
}

const foot = { id: 3, app_id: "foot", title: "Terminal", focused: true, x: 288, y: 8, width: 984, height: 780 };

test("sends the documented methods and params", async () => {
  const f = fake({ windows: [foot], focus: null, close: null, spawn: { pid: 42 }, screenshot: { width: 1280, height: 800 } });
  const c = new Compositor(f.transport);
  expect(await c.windows()).toEqual([foot]);
  await c.focus(3);
  await c.close(3);
  expect(await c.spawn(["foot", "-e", "htop"])).toEqual({ pid: 42 });
  expect(await c.screenshot("/tmp/s.png")).toEqual({ width: 1280, height: 800 });
  expect(f.calls).toEqual([
    { method: "windows" },
    { method: "focus", params: { window: 3 } },
    { method: "close", params: { window: 3 } },
    { method: "spawn", params: { command: ["foot", "-e", "htop"] } },
    { method: "screenshot", params: { path: "/tmp/s.png" } },
  ]);
});

test("rejects malformed results instead of passing them on", async () => {
  const c = new Compositor(fake({ windows: [{ ...foot, focused: "yes" }], spawn: { pid: -1 } }).transport);
  expect(c.windows()).rejects.toThrow(/window\.focused/);
  expect(c.spawn(["foot"])).rejects.toThrow(/spawn\.pid/);
});

test("refuses an empty spawn without calling the compositor", async () => {
  const f = fake({});
  expect(new Compositor(f.transport).spawn([])).rejects.toThrow(/empty command/);
  expect(f.calls).toEqual([]);
});

test("delivers events and stops after unsubscribing", async () => {
  const f = fake({});
  const seen: CompositorEvent[] = [];
  const stop = await new Compositor(f.transport).onEvent((e) => seen.push(e));
  f.emit({ event: "window_closed", id: 3 });
  stop();
  f.emit({ event: "window_closed", id: 4 });
  expect(seen).toEqual([{ event: "window_closed", id: 3 }]);
});
