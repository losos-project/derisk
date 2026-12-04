// The compositor's Unix socket from Bun: newline-delimited JSON, replies
// matched to requests by id. Bun only; the shell uses bindings/tauri.ts.

import type { Socket } from "bun";
import type { Transport } from "./client.ts";
import { type CompositorEvent, type Method, parseEvent, parseReply } from "./protocol.ts";

type Pending = { resolve: (v: unknown) => void; reject: (e: Error) => void };

/** Splits a byte stream into lines, keeping a partial line for the next chunk. */
export class LineSplitter {
  private readonly decoder = new TextDecoder();
  private rest = "";

  push(chunk: Uint8Array): string[] {
    this.rest += this.decoder.decode(chunk, { stream: true });
    const lines = this.rest.split("\n");
    this.rest = lines.pop() ?? "";
    return lines.filter((l) => l.trim() !== "");
  }
}

interface Connection {
  socket: Socket<undefined>;
  send(method: Method, params?: Record<string, unknown>): Promise<unknown>;
  closed: Promise<void>;
}

async function connect(path: string, onEvent?: (e: CompositorEvent) => void): Promise<Connection> {
  const pending = new Map<number, Pending>();
  const splitter = new LineSplitter();
  let nextId = 1;
  let markClosed: () => void = () => {};
  const closed = new Promise<void>((r) => {
    markClosed = r;
  });
  const failAll = (why: string) => {
    for (const p of pending.values()) p.reject(new Error(why));
    pending.clear();
    markClosed();
  };

  const socket = await Bun.connect({
    unix: path,
    socket: {
      data(_s, chunk) {
        for (const line of splitter.push(chunk)) {
          let value: unknown;
          try {
            value = JSON.parse(line);
          } catch {
            continue;
          }
          if (typeof value === "object" && value !== null && "event" in value) {
            onEvent?.(parseEvent(value));
            continue;
          }
          const reply = parseReply(value);
          const p = pending.get(reply.id);
          if (!p) continue;
          pending.delete(reply.id);
          if ("error" in reply) p.reject(new Error(reply.error));
          else p.resolve(reply.ok);
        }
      },
      close() {
        failAll("compositor socket closed");
      },
      error(_s, err) {
        failAll(`compositor socket error: ${err.message}`);
      },
    },
  });

  return {
    socket,
    closed,
    send(method, params) {
      const id = nextId++;
      const request = params === undefined ? { id, method } : { id, method, params };
      return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        socket.write(`${JSON.stringify(request)}\n`);
      });
    },
  };
}

export function socketTransport(path: string): Transport & { close(): void } {
  let calls: Promise<Connection> | undefined;
  const connection = () => (calls ??= connect(path));
  const subscriptions: Connection[] = [];
  return {
    async call(method, params) {
      return (await connection()).send(method, params);
    },
    async subscribe(onEvent) {
      const conn = await connect(path, onEvent);
      subscriptions.push(conn);
      await conn.send("subscribe");
      return () => conn.socket.end();
    },
    close() {
      void calls?.then(
        (c) => c.socket.end(),
        () => {},
      );
      for (const s of subscriptions) s.socket.end();
    },
  };
}

export function defaultSocketPath(env: Record<string, string | undefined> = Bun.env): string {
  if (env.SMITHAY_TAURI_IPC) return env.SMITHAY_TAURI_IPC;
  if (env.XDG_RUNTIME_DIR && env.WAYLAND_DISPLAY) {
    return `${env.XDG_RUNTIME_DIR}/smithay-tauri-${env.WAYLAND_DISPLAY}.sock`;
  }
  throw new Error("set SMITHAY_TAURI_IPC, or XDG_RUNTIME_DIR and WAYLAND_DISPLAY, or pass --socket");
}
