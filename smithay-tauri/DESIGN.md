# smithay-tauri design

## What it is

A Smithay Wayland compositor whose desktop shell is a Tauri v2 webview.
Plain Tauri is a Wayland client inside somebody else's compositor; here the
same binary is the compositor, and the webview is one privileged client of
it.

## Architecture (chosen: shell as a privileged Wayland client)

```
smithay-tauri (one binary)
├── compositor process  (calloop + smithay 0.7)
│   ├── backends: headless (Pixman, CPU, offscreen) | winit (nested, GLES)
│   ├── protocols: wl_compositor, wl_subcompositor, wl_shm, xdg_wm_base,
│   │   wl_seat, wl_output + xdg_output, wl_data_device_manager
│   ├── public socket  wayland-N           -> ordinary clients (foot, ...)
│   ├── private socketpair, WAYLAND_SOCKET -> the shell, tagged ClientRole::Shell
│   └── IPC server  $XDG_RUNTIME_DIR/smithay-tauri-<wayland-N>.sock (JSON lines)
└── shell process = the same executable re-exec'd as `smithay-tauri shell`
    ├── Tauri v2 + WebKitGTK, GDK_BACKEND=wayland, frontend embedded
    └── tauri plugin "smithay-tauri": IPC client -> invoke commands + events
```

Why not render the webview offscreen inside the compositor (option b):
WebKitGTK has no supported offscreen API on GTK3 (WPE is the offscreen port,
and Tauri does not run on WPE); OffscreenWindow + manual input injection
breaks IME, accessibility, popups and damage tracking, and it would put a
GTK main loop inside the compositor's event loop, so a hung page would hang
the compositor. A separate client process keeps the compositor alive when
the webview crashes (it can respawn it) and needs nothing from WebKit but
plain Wayland. This is the cosmic-comp/niri model (panel and launcher are
clients), with the shell made privileged by how it connects, not by a
protocol any client could bind.

Privilege: the shell's connection is created by the compositor with
`UnixStream::pair()` and inserted with `DisplayHandle::insert_client`; the
other end is inherited by the child as `WAYLAND_SOCKET`. No race, no PID
matching, no special global.

Shell surface placement: the shell's xdg_toplevel is configured fullscreen
at the output size and kept at the bottom of the stack; it is never listed
as a managed window. Managed windows are tiled (master/stack) inside the
work area: the output minus the shell's reserved left strip
(`--reserve-left`, default 280 logical px).

Rendering is on the CPU (AGENTS.md): the headless backend uses Smithay's
PixmanRenderer. The winit backend is for nested development and uses GLES,
which is llvmpipe on a machine without a GPU. A udev/DRM backend with
Pixman + dumb buffers is the remaining backend for real sessions.

The shell is told to avoid GPU paths: WEBKIT_DISABLE_DMABUF_RENDERER=1 and
WEBKIT_DISABLE_COMPOSITING_MODE=1, so WebKitGTK and GTK commit wl_shm
buffers.

## IPC protocol (JSON lines over a Unix stream socket)

Request: `{"id": <u64>, "method": "<name>", "params": {...}}` (params
omitted when empty).

| method      | params                        | ok result            |
|-------------|-------------------------------|----------------------|
| windows     |                               | `Window[]`           |
| outputs     |                               | `Output[]`           |
| focus       | `{"window": <u64>}`           | `null`               |
| close       | `{"window": <u64>}`           | `null`               |
| spawn       | `{"command": ["foot", ...]}`  | `{"pid": <u32>}`     |
| screenshot  | `{"path": "/abs/file.png"}`   | `{"width","height"}` |
| subscribe   |                               | `null`, then events  |
| quit        |                               | `null`               |

Response: `{"id": n, "ok": <result>}` or `{"id": n, "error": "<message>"}`.

Event (only after subscribe): `{"event": "window_opened", "window": Window}`,
`window_changed` (same shape), `window_closed` `{"id"}`,
`focus_changed` `{"id": <u64>|null}`, `shell_mapped` `{}`.

`Window = {id, app_id, title, focused, x, y, width, height}`;
`Output = {name, x, y, width, height, refresh_mhz}`.

## JS side

`ui/` is one Bun workspace, strict TypeScript only:

- `bindings/`: the typed client. `protocol.ts` validates every value off the
  wire, `client.ts` is transport-agnostic, `tauri.ts` is the shell's
  transport (the plugin's commands and events), `socket.ts` is Bun's
  (`Bun.connect({ unix })`) for tools and tests.
- `shell/`: the React 19 shell, built from losos-ds components and styled by
  its `--ls-*` tokens. losos-ds comes from the flake's pinned `losos` input
  (dasmatus/losos, `admin-ui/design-system`); `bun run link-ds` copies it
  into the gitignored `ui/losos-ds`, and the Nix build does the same.
- `ctl/`: `smithay-tauri-ctl`, compiled with `bun build --compile` into one
  executable.
- `tests/`: `bun test`, including the Rust golden file
  `tests/fixtures/protocol.json`.

`bun run build` writes `ui/dist`, which `tauri::generate_context!` embeds
into the `smithay-tauri` binary.

## Web chrome on derisk (`--chrome web`)

smithay-tauri no longer runs a compositor of its own: derisk's
mcsapi-compositor does. `derisk session --chrome web` leaves the top bar
and the command palette to webview runtime clients, and the egui ones are
not drawn:

- `ShellUi::web_chrome` makes `ShellUi::show` skip `top_bar` and `palette`.
- `Shell::set_top_bar_height(Some(0))` sets the bar height the shell keeps
  room for to 0. The override is kept when the output changes
  (`Shell::set_output`), so the runtime panel's reserved top strip
  (`panel:top:28`, the desktop profile's `top_bar`) is the only room taken
  along the top edge.

The default, `--chrome egui`, is unchanged.

## Agent socket contract for the webview chrome

Socket: `$XDG_RUNTIME_DIR/derisk/agent.sock`, one JSON request per line,
one response per line: `{"ok":true,"result":...}` or
`{"ok":false,"error":"..."}`.

### `{"method":"state"}`

`result` is `ipc::State`. Besides the fields it already had (output,
workspaces, active workspace, windows, menus of the focused window, tray
titles, clock, battery, ...), it carries:

```json
"machines": [{"name": "work", "label": "blue"}]
```

The virtual machines that run, in the order the top bar draws their dots.
`label` is the label's name: `red`, `orange`, `yellow`, `green`, `gray`,
`blue`, `purple` or `black`.

The top bar also uses these, each read from the same `Shell` field or
method the egui bar draws from:

```json
"tray_items": [{"id": "org.kde.StatusNotifierItem-1-1", "title": "Network", "icon": "data:image/png;base64,..."}],
"attention": [{"window": 3, "app_id": "foot", "title": "foot"}],
"kept_awake": false,
"agent_turns": [{"id": 1, "from_agent": true, "settled": true}],
"focused_machine": {"name": "work", "label": "blue"}
```

- `tray_items`: the items `Shell::tray` holds, in their order, with the
  icon egui uploads as a texture (`ShellUi::tray_icons`), PNG-encoded.
- `attention`: `Shell::wanting_attention()`, oldest first.
- `kept_awake`: `Shell::kept_awake`.
- `agent_turns`: `Shell::conversation` turns, oldest first. egui counts the
  unseen agent turns as those with `id > palette.seen`, where `seen` is the
  last turn id when the conversation was last shown (a UI-side value), and
  shows "working" while any turn is unsettled. The webview keeps its own
  `seen`.
- `focused_machine`: the focused window's `Shell::window_machine`, for the
  pill before its title; `null` for a host window.

`crates/derisk/tests/web_chrome_state.rs` checks these against the shell.

### `{"method":"palette_rows","query":"..."}`

The rows the egui command palette lists for `query`, in the same order,
built by the same code (`PaletteUi::listed_rows`). A query starting with
`?` is the conversation, which lists no rows. `result` is an array of:

```json
{
  "category": "app",
  "title": "Files",
  "detail": "Browse files",
  "icon": "system-file-manager",
  "shortcut": null,
  "actions": [{"action": "launch", "app": "org.derisk.files"}],
  "confirm": false
}
```

`category` is the palette plugin category (`app`, `app-action`, `window`,
`app-command`, `command`, `workspace`, `setting`, `session`, `system`,
`tab`, `extension`, `file`, `ask`, `web`, `agent`). Choosing a row sends its
`actions` with `{"method":"dispatch","actions":[...]}`; `confirm` rows need
a second Enter, as in egui.
