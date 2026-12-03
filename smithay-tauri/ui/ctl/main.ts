// smithay-tauri-ctl: drive a running smithay-tauri from a shell or a test.
// Built with `bun build --compile` into one executable.

import { Compositor } from "../bindings/client.ts";
import { defaultSocketPath, socketTransport } from "../bindings/socket.ts";

const USAGE = `usage: smithay-tauri-ctl [--socket PATH] COMMAND
  windows | outputs | status
  focus ID | close ID
  spawn CMD [ARGS...]
  screenshot PATH
  watch                                print events as JSON lines
  wait --app-id ID [--timeout SECONDS] wait for a window with that app id
  wait-shell [--timeout SECONDS]       wait until the shell surface is mapped
  quit`;

function usage(message?: string): never {
  if (message) console.error(`smithay-tauri-ctl: ${message}`);
  console.error(USAGE);
  process.exit(2);
}

function print(value: unknown): void {
  console.log(JSON.stringify(value));
}

function id(arg: string | undefined): number {
  const n = Number(arg);
  if (arg === undefined || !Number.isInteger(n) || n < 0) usage("expected a window id");
  return n;
}

function option(args: string[], name: string): string | undefined {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const value = args[i + 1];
  if (value === undefined) usage(`${name} needs a value`);
  args.splice(i, 2);
  return value;
}

async function poll(timeoutS: number, check: () => Promise<boolean>): Promise<boolean> {
  const deadline = Date.now() + timeoutS * 1000;
  while (Date.now() < deadline) {
    try {
      if (await check()) return true;
    } catch {
      // The compositor may not be listening yet.
    }
    await Bun.sleep(200);
  }
  return false;
}

async function main(argv: string[]): Promise<number> {
  const args = [...argv];
  if (args.length === 0 || args.includes("-h") || args.includes("--help")) usage();
  const socket = option(args, "--socket") ?? defaultSocketPath();
  const timeout = Number(option(args, "--timeout") ?? "30");
  const appId = option(args, "--app-id");
  const [command, ...rest] = args;
  if (command === undefined) usage();

  // Fresh connections per poll, so a compositor that is still starting is
  // retried rather than failing on the first refused connect.
  const once = async <T>(f: (c: Compositor) => Promise<T>): Promise<T> => {
    const transport = socketTransport(socket);
    try {
      return await f(new Compositor(transport));
    } finally {
      transport.close();
    }
  };

  switch (command) {
    case "windows":
      print(await once((c) => c.windows()));
      return 0;
    case "outputs":
      print(await once((c) => c.outputs()));
      return 0;
    case "status":
      print(await once((c) => c.status()));
      return 0;
    case "focus":
      await once((c) => c.focus(id(rest[0])));
      return 0;
    case "close":
      await once((c) => c.close(id(rest[0])));
      return 0;
    case "spawn":
      if (rest.length === 0) usage("spawn needs a command");
      print(await once((c) => c.spawn(rest)));
      return 0;
    case "screenshot":
      if (rest[0] === undefined) usage("screenshot needs a path");
      print(await once((c) => c.screenshot(rest[0] as string)));
      return 0;
    case "quit":
      await once((c) => c.quit());
      return 0;
    case "watch": {
      const transport = socketTransport(socket);
      await new Compositor(transport).onEvent(print);
      await new Promise(() => {});
      return 0;
    }
    case "wait": {
      if (appId === undefined) usage("wait needs --app-id");
      let found: unknown;
      const ok = await poll(timeout, async () => {
        const w = (await once((c) => c.windows())).find((w) => w.app_id === appId);
        found = w;
        return w !== undefined;
      });
      if (ok) print(found);
      else console.error(`no window with app id ${appId} after ${timeout}s`);
      return ok ? 0 : 1;
    }
    case "wait-shell": {
      const ok = await poll(timeout, async () => (await once((c) => c.status())).shell_mapped);
      if (!ok) console.error(`shell not mapped after ${timeout}s`);
      return ok ? 0 : 1;
    }
    default:
      usage(`unknown command ${command}`);
  }
}

try {
  process.exit(await main(Bun.argv.slice(2)));
} catch (e) {
  console.error(`smithay-tauri-ctl: ${e instanceof Error ? e.message : String(e)}`);
  process.exit(1);
}
