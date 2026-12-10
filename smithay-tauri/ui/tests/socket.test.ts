import { afterEach, expect, test } from "bun:test";
import type { Socket } from "bun";
import { Compositor } from "../bindings/client.ts";
import { LineSplitter, defaultSocketPath, socketTransport } from "../bindings/socket.ts";
import type { CompositorEvent } from "../bindings/protocol.ts";

const foot = { id: 1, app_id: "foot", title: "foot", focused: true, x: 288, y: 8, width: 984, height: 780 };
const cleanups: (() => void)[] = [];
afterEach(() => {
  for (const c of cleanups.splice(0)) c();
});

function tempSocket(): string {
  return `${Bun.env.TMPDIR ?? "/tmp"}/st-test-${process.pid}-${Math.random().toString(36).slice(2)}.sock`;
}

// A fake compositor speaking the real wire format. `reorder` answers two
// requests in reverse order; every write is split in two to exercise
// partial lines.
function serve(path: string, opts: { reorder?: boolean; dropOnFocus?: boolean } = {}) {
  const splitters = new Map<Socket<undefined>, LineSplitter>();
  const held: string[] = [];
  // Writes are queued per connection so halves of different lines never
  // interleave; the pause between halves makes them separate chunks.
  const queues = new Map<Socket<undefined>, Promise<void>>();
  const write = (s: Socket<undefined>, line: string) => {
    const mid = Math.floor(line.length / 2);
    const prev = queues.get(s) ?? Promise.resolve();
    queues.set(
      s,
      prev.then(async () => {
        s.write(line.slice(0, mid));
        await Bun.sleep(5);
        s.write(line.slice(mid));
      }),
    );
  };
  const server = Bun.listen<undefined>({
    unix: path,
    socket: {
      open(s) {
        splitters.set(s, new LineSplitter());
      },
      data(s, chunk) {
        for (const line of splitters.get(s)?.push(chunk) ?? []) {
          const req = JSON.parse(line) as { id: number; method: string; params?: { window?: number } };
          if (req.method === "focus" && opts.dropOnFocus) {
            s.end();
            return;
          }
          let reply: object;
          if (req.method === "windows") reply = { id: req.id, ok: [foot] };
          else if (req.method === "focus") reply = req.params?.window === 1 ? { id: req.id, ok: null } : { id: req.id, error: "no window 9" };
          else if (req.method === "subscribe") {
            reply = { id: req.id, ok: null };
            setTimeout(() => {
              write(s, `${JSON.stringify({ event: "window_opened", window: foot })}\n`);
              write(s, `${JSON.stringify({ event: "focus_changed", id: null })}\n`);
            }, 20);
          } else reply = { id: req.id, error: `unknown ${req.method}` };
          const out = `${JSON.stringify(reply)}\n`;
          if (opts.reorder) {
            held.push(out);
            if (held.length === 2) {
              write(s, held[1] as string);
              setTimeout(() => write(s, held[0] as string), 15);
            }
          } else write(s, out);
        }
      },
    },
  });
  cleanups.push(() => server.stop(true));
}

test("round-trips calls and surfaces compositor errors", async () => {
  const path = tempSocket();
  serve(path);
  const t = socketTransport(path);
  cleanups.push(() => t.close());
  const c = new Compositor(t);
  expect(await c.windows()).toEqual([foot]);
  await c.focus(1);
  expect(c.focus(9)).rejects.toThrow("no window 9");
});

test("matches replies to requests by id when they arrive out of order", async () => {
  const path = tempSocket();
  serve(path, { reorder: true });
  const t = socketTransport(path);
  cleanups.push(() => t.close());
  const [windows, focus] = await Promise.all([t.call("windows"), t.call("focus", { window: 1 })]);
  expect(windows).toEqual([foot]);
  expect(focus).toBeNull();
});

test("delivers subscribed events in order", async () => {
  const path = tempSocket();
  serve(path);
  const t = socketTransport(path);
  cleanups.push(() => t.close());
  const seen: CompositorEvent[] = [];
  await t.subscribe((e) => seen.push(e));
  for (let i = 0; i < 50 && seen.length < 2; i++) await Bun.sleep(10);
  expect(seen).toEqual([{ event: "window_opened", window: foot }, { event: "focus_changed", id: null }]);
});

test("rejects a pending call when the socket closes", async () => {
  const path = tempSocket();
  serve(path, { dropOnFocus: true });
  const t = socketTransport(path);
  cleanups.push(() => t.close());
  expect(t.call("focus", { window: 1 })).rejects.toThrow(/closed/);
});

test("LineSplitter keeps a partial line until its newline arrives", () => {
  const s = new LineSplitter();
  const enc = new TextEncoder();
  expect(s.push(enc.encode('{"a":1}\n{"b"'))).toEqual(['{"a":1}']);
  expect(s.push(enc.encode(":2}\n"))).toEqual(['{"b":2}']);
});

test("defaultSocketPath prefers SMITHAY_TAURI_IPC, then derives from the session", () => {
  expect(defaultSocketPath({ SMITHAY_TAURI_IPC: "/x.sock" })).toBe("/x.sock");
  expect(defaultSocketPath({ XDG_RUNTIME_DIR: "/run/user/1000", WAYLAND_DISPLAY: "wayland-1" })).toBe(
    "/run/user/1000/smithay-tauri-wayland-1.sock",
  );
  expect(() => defaultSocketPath({})).toThrow(/SMITHAY_TAURI_IPC/);
});
