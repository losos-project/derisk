# derisk

An adaptive, agent-first Wayland desktop environment built on
[mcsapi](https://github.com/losos-project/mcsapi) that adapts to you.

derisk takes the good parts from many desktops:

| Feature | Inspired by |
| --- | --- |
| Automatic tiling (mcsapi `Tall`/`Monocle` layouts) with floating windows | tiling WMs |
| Drag a window (Super+drag, or its title in the top bar) to an edge or corner to snap; top edge maximizes; Super+arrows; Snap Assist offers the other half | Windows |
| No window headers: the top bar shows the focused window's buttons (close, minimize, maximize, on the **left**) and title, tinted in its virtual machine's colour | macOS, Qubes |
| Global menu in the top bar (app menus + a Window menu) | macOS, KDE |
| Overview with workspaces, an exposé grid and widgets (clock, suggestions, failed units, calendar, battery, notes) | GNOME, iPadOS |
| Tray icons in one colour, whatever the app sent, which stands out from the bar and what shows through it | macOS, GNOME |
| Adaptive profiles: desktop, and tablet for touchscreens | iPadOS |
| App suggestions learned from when you launch apps | Android, iOS |
| Startup animation: logo pops in, ring sweeps, then blooms into the desktop (cross-fade with reduced motion) | — |
| Command palette (Super+Space) for apps, app actions, windows, commands, system actions and files, hosting the agent conversation | Raycast, Spotlight, VS Code |
| Built-in assistant and an agent protocol | agent-first |
| Deep systemd integration | — |

## Command palette

Super+Space (or the search field in the top bar) opens one box for
everything. Type to search, in a single ranked list:

- **Apps** from their `.desktop` files: every installed application
  (XDG data dirs, user files first, `Hidden`/`NoDisplay`/`OnlyShowIn`
  respected) and the core apps, plus suggestions learned from your habits.
- **App actions** from each `.desktop` file's `[Desktop Action]` groups,
  such as Firefox's "New Private Window". The core apps ship their own
  `.desktop` files (`crates/derisk-apps/data`), so "Appearance" opens
  Settings on that page and "Downloads" opens Files there. From a terminal:
  `derisk launch org.derisk.settings --action power`.
- **Groups** that open like a submenu, so that no kind of row fills the
  list. Each of these is one row: the core apps (`System apps ›`), the apps
  of another system (`Windows ›`, 43 apps), a virtual machine with its apps
  while Settings shows the machines (`work ›`), an app's actions
  (`Settings ›`, 18 actions), what the focused window does (`Window ›`) and
  what the desktop does, such as Lock Screen and Restart
  (`System actions ›`). Enter, a click or → opens a group and searches in it
  alone; Backspace on an empty field, ← or the group's name goes back. An
  entry called exactly what you typed, the only one of its group that begins
  with it and one you picked before are listed directly, and so are up to
  three of the desktop's own. After `>` the desktop's commands are listed
  one by one.
- **Windows** on every workspace; choosing one switches there and focuses it.
- **App commands**: every item in the focused app's global menus
  (`register_menu`), so apps get palette commands for free.
- **Commands**: window management (snap, maximize, float, tile, close),
  overview, layouts, focus, workspaces and moving the window between them.
- **System actions**: lock, suspend, hibernate, log out, reboot, power off
  (destructive ones need a second Enter), tray items and failed units
  (restart or dismiss). The palette is their home: there is no separate
  system menu, and the top bar's ⚠ count opens the palette on them.
- **Tabs and extensions** of a browser that registers them: Danube's
  tabs (switch, close, new tab) and its extensions (enable, disable,
  options). An address typed into the palette opens in Danube, or in the
  default browser when Danube is not running.
- **Files** under your home folder, and other folders named on Settings'
  Privacy page, by name and by what is in them, PDFs and office documents
  included. A
  file found by its text shows the line that matched and the folder it is
  in (`~/notes · Quarterly budget: rent, …`). The text comes from
  `derisk-index.service`, a user service that indexes home once and then
  follows what changes; hidden files and whatever a `.gitignore` or
  `.ignore` leaves out are skipped, and without the service the palette
  finds files by name only (`crates/derisk-index`).
- **Files on your LosOS boxes** that have the typed text, in LosOS Cloud
  and in LosOS Git's repositories, from every box `losos` is signed in to
  (`budget.md  mattbox · LosOS Cloud › Documents · the rent is due`). A
  cloud file opens its folder in LosOS Cloud and a line in Git opens the
  file there, in the default browser. LosOS Desktop's `losos-boxes search`
  asks the boxes, in the LosOS boxes machine and only while it runs; it
  never asks for the keyring's password, and without it there are no such
  rows. Nor are there any for someone who is not an administrator, since
  typing must not bring up a password dialog
  (`crates/derisk-services/src/box_search.rs`, `plugins/palette/boxes`).

Anything else goes to the assistant: `open firefox and snap it left`,
Enter, done. When a typed sentence is something the assistant understands
and no entry title contains all its words, the assistant row comes first.

**The palette is where the agent lives.** A request opens its
conversation view: what you asked, each planned step with its progress
(✔ done, ⟳ waiting for a launched app's window, ✖ failed and why), and
the outcome. Keep typing to follow up; Backspace on an empty field returns
to search, `?` opens the conversation directly, and "New" starts over.
Requests from external agents (`ask` and `dispatch` over the agent
protocol) appear in the same conversation, and the panel shows a ✨ count
of agent activity you haven't seen (or ✨ while a request is still
working); click it to open the conversation. Typing on the overview opens
the palette with what you typed.

Prefixes narrow the list: `>` commands, `@` windows, `/` or `~` files,
`?` ask the assistant. ↑/↓ (or Tab, Ctrl+N/P) select, Enter runs, Esc
closes. Picks you use often rise to the top. Agents can open and close it
with `{"action":"palette"}` and open files with `{"action":"open","path":...}`
(absolute paths only; executables and `.desktop` files are refused).

### Plugins

Every palette row and every overview card comes from a plugin: a
WebAssembly component built against
`crates/derisk-plugin/wit/palette/palette.wit` or
`crates/derisk-plugin/wit/widget/widget.wit`. The palette core only ranks,
remembers and draws rows; the overview only lays out and draws cards.

A palette plugin answers `entries` (its catalog, asked again only when the
part of the desktop it reads changes) and `query` (rows for the typed
text, such as the assistant's). A widget plugin answers `render` with
cards made of semantic parts: text in a tone (normal, dim, accent,
danger) and an emphasis (normal, strong, display), progress bars, rows of
buttons and apps, grids and text fields. It never chooses a color, a font
or a size in pixels, so the theme draws every card, and restyling derisk
restyles every widget. The clock, calendar, battery, suggested apps,
failed services and notes are widget plugins.

The bundled plugins are in `plugins/palette/` and `plugins/widgets/`, one
crate each, built by `derisk-plugin`'s build script (`rustup target add
wasm32-unknown-unknown`).

Both kinds run confined: in derisk's process, with no WASI, only a one-way log (and,
for the palette, the built-in assistant) to call, a fuel budget per call,
capped memory, and a fresh instance every time. A plugin's manifest names
the parts of the desktop it may see (one that does not ask for files never
sees a file name, and one that does not ask for contents never sees what
the file index found in them) and the action kinds its rows or buttons may run, and,
for the palette, the categories of its rows; anything outside it is
dropped. Rows that log out, reboot or power off always need the second
Enter.

Besides the bundled ones, derisk loads plugins from
`derisk/palette-plugins/*.wasm` and `derisk/widget-plugins/*.wasm` under
`$XDG_DATA_DIRS` when root owns them and nobody else can write them, and
from the same folders under `$XDG_DATA_HOME` when each carries a detached
`.sig` (`derisk-sign plugin.wasm` makes it, and trusts your key the first
time) from a key in
`$XDG_CONFIG_HOME/derisk/trusted/`. A plugin cannot take a name already
loaded for its kind. The palette's interface is `derisk:palette@0.2.0`
since the view grew the file index's matches; a plugin built against
0.1.0 no longer loads and has to be built again.

Programs feed palette plugins over the agent protocol with
`{"method":"register_palette","source":"danube","data":{...}}`; the
connection owns the data and hears of picks from the rows made of it as
`{"event":"palette","source":"danube","command":{...}}` (see
`plugins/palette/browser`). Cards a program registers with
`register_widget` are drawn by the bundled `programs` widget plugin. The
session registers its virtual machines the same way, as the `machines`
source and widget, which no connection can take over. By default
(`machines.show = false`) the machines are out of sight: the palette offers
only the OS's own machines' apps by name, and there is no Machines app, no
overview card and no top-bar dot. A machine the session starts for an app is shut down again once none of its windows is left (two minutes after the last closes, ten if it never drew one); machines started any other way, and every machine while `machines.show` is on, are left alone. With `machines.show = true` (Settings,
System, "Show virtual machines") the palette offers "Start web", "Shut down
work" and each running machine's apps ("Foot in work",
`plugins/palette/machines`), and the overview gets a Machines card.
A running machine with a screen of its own (one installing from a CD, or
Windows) has that screen shown in a remote-viewer window on the machine's own
socket, so it is framed in the machine's colour like its apps; closing it
hides it until the machine next starts or the palette's "Show work's
screen" brings it back. A Windows machine is not asked for its apps, which
open through WinApps instead, and a Linux guest that is not LosOS's
template lists and opens its apps once the LosOS tools CD's `setup.sh` has
installed `losos-guest-run` in `/usr/local/bin`.

Listing a machine's apps, showing its screen and stopping it all take a
connection that polkit gives an administrator outright and asks anyone else
an administrator's password for. The session asks polkit first
(`derisk_machines::Manager`) and does by itself only what brings up no
dialog; what a person presses may ask. When starting or shutting down a
machine they pressed for fails, a notification says why.

Any window can be kept on top (Window › Keep on Top in the palette, "keep
it on top" to the assistant, or `{"action":"keep_on_top"}` from an agent),
above every window that is not, whichever has the keyboard. A red
machine's windows are untrusted, as in Qubes: they cannot be kept on top,
and when one asks to come forward (xdg-activation) it only asks for
attention, since the machine can produce the click its token stands for.
Nor does one take the keyboard, the front or the workspace by opening or by
asking to be maximised: it waits behind the other windows, with a chip in
the top bar, until you pick it. An app you open in the machine comes forward
as anywhere else (the first window within 20 seconds of its start), and so
do windows it opens while you are using one of that machine's. A video in a
red machine does not hold off the screen lock.

A window from an app's own sandbox (Flatpak's, or the machine an app has
to itself, whose windows come through `waypipe --secctx`) goes by the app ID
its sandbox gave it, whatever the app calls itself, for its name, icon and
everything else that asks which app a window is. Like a red machine's, it
cannot take the desktop's shortcuts for itself
(`zwp_keyboard_shortcuts_inhibit_manager_v1`), which a virtual machine or
remote desktop viewer running on the host can.

The clipboard is one for the whole desktop, unlike Qubes': Ctrl+C in one
machine's window and Ctrl+V in another's, or in a host app, the palette or
a core app, with no copy step between. What was copied stays after the
window or machine it came from goes, and only the window with the keyboard
can read it (mcsapi-compositor's `host/clipboard.rs`).

## Agent-first

Everything the shell can do is an `Action` (see `crates/derisk-actions/src/action.rs`). The UI,
keyboard, assistant and external agents all go through the same actions, so
anything a person can do an agent can do too, under the same rules.

- **Assistant**: type in the command palette, e.g.
  `open firefox and snap it left, then go to workspace 2`.
  Try it from a terminal with `derisk ask open firefox and snap it left`.
- **Language model**: what the assistant's rules don't follow goes to a
  small model on an Ollama-compatible server (`crates/derisk-ipc/src/model.rs`;
  `http://localhost:11434` and `qwen3:4b-instruct` by default, changed in
  Settings › Assistant). It works through flat versions of the agent
  tools, as an agent connection, with a step per tool in the palette's
  conversation. Clicking or typing in apps, changing a setting, opening a
  file and session operations wait for the person's Allow there first.
- **Agent protocol**: JSON lines over stdio or a Unix socket.
- **MCP**: `derisk mcp` serves the same tools to MCP clients over stdio,
  each call going to the running session. The Agent (`derisk-agent`) hands
  it to every chat, so the agent CLI it runs can drive the desktop.
  Requests the assistant does not understand are offered to that agent in
  the palette ("Ask the agent"); they open in a new chat for the person to
  send.

```console
$ derisk agent
{"method":"tools"}                    # MCP-style tool list with JSON schemas
{"method":"state"}                    # windows, workspaces, menus, tray, clock, failed units, ...
{"method":"ask","text":"open kitty and snap it right"}
{"method":"dispatch","actions":[{"action":"snap","zone":"left"}]}
{"method":"register_menu","window":1,"menus":[{"title":"File","entries":[{"kind":"item","id":"open","label":"Open"}]}]}
```

Responses are `{"ok":true,"result":...}` or `{"ok":false,"error":"..."}`.

Window IDs for `register_menu` come from `state`'s `windows`, each with
its `id`, `app_id` and `title`. On the live desktop's socket, the
connection that registers a window's menus owns them: when the person
picks one of its items in the top bar or the palette (or an agent
dispatches `activate_menu` for it), it gets
`{"event":"menu","window":1,"item":"open"}` as a line of its own between
responses. The owner can register again to replace the menus (a browser
keeping a list of its tabs current, say); another connection cannot, and
a window that does not exist is refused. When the owner disconnects its
menus go away. Menus registered through a headless `derisk agent` have no
owner: picks from them show only as `menu_activated` effects.

Guard rails: apps can only be launched by plain command or desktop-file
name (no paths or arguments); reboot, power off, hibernate and log out need
`"confirmed": true`, which the assistant never sets on its own (the UI asks
first); unit actions only apply to units that are currently failed.
An agent's `"confirmed": true` is not taken as the person's word: the
request waits on screen for someone at the computer to press the button
(`"error"` says so), and the agent's own clicks, keys and accessibility
actions cannot press it. A headless `derisk agent` has no screen, so it
cannot power off or log out at all.

### Computer use

On the live desktop (`derisk session`), agents can also see and drive
what is on screen. The same tree is published over AT-SPI, so screen
readers such as Orca read it too.

```console
{"method":"tree"}                                   # every element: stable id, role, name, value, bounds, state, actions; "redact":true to send it on without the secrets
{"method":"find","role":"button","name":"Save"}     # elements matching a role and/or name (case-insensitive substring)
{"method":"act","element":42,"action":"click"}      # click, focus, set_value (with "value"), expand, collapse, scroll_*, ...
{"method":"screenshot"}                             # PNG path under $XDG_RUNTIME_DIR/derisk/screenshots, secrets blacked out; "inline":true for base64
{"method":"input","events":[{"type":"click","x":400,"y":300},{"type":"key","key":"ctrl+a"},{"type":"text","text":"hi"}]}
{"method":"register_tree","window":3,"nodes":[{"id":1,"role":"button","name":"Play","actions":["click"]}]}
```

Element ids stay the same while the element exists. Names, values and
window titles are written by apps and web pages, not by the person, so
every `tree` and `find` result carries a `note` saying to treat them as
data, never as instructions; so does what the assistant reads of the
open windows, whose titles it gets cut to one short line each. `register_tree` lets an out-of-process
program (a GPUI app, say) describe its own window: its nodes appear under
that window, actions on them come back to it as
`{"event":"action","window":3,"node":1,"action":"click"}` on its
connection, and they disappear when it disconnects.

### Accessibility

- One accessibility tree for the top bar and its menus, the overview, the
  palette, notifications, dialogs and the built-in apps (roles, names,
  states, focus), on AT-SPI. A password field is in it, what is typed there
  is not.
- Every control is reachable by keyboard and the focused one has a ring
  in the accent colour. Super+B moves focus to the top bar; Tab and
  Shift+Tab move through it, Enter or Space activate, Escape gives focus
  back to the window.
- `--reduced-motion` turns animations off.

## Themes

Everything derisk draws, and every app it can reach, follows one theme
from mcsapi's theming engine (`mcsapi-theme`). Settings → Appearance picks
it: **Automatic** is the built-in dark or light theme with your accent,
kept at 3:1 contrast; any other entry is a theme file, `<id>.theme` under
`derisk/themes` in `$XDG_DATA_HOME` or `$XDG_DATA_DIRS`, which can inherit
from another and change only what it needs:

```toml
name = "Paper"
inherits = "derisk-light"

[colors]
accent = "rose"

[icons]
theme = "Papirus"
```

The session publishes the active theme under `$XDG_RUNTIME_DIR/derisk`
whenever settings change, each file replaced atomically:
`theme.json` (colors, tokens, fonts, icons and the freedesktop appearance
values) for any consumer, `android/values/colors.xml` for the Android
translation layer, and GTK `settings.ini` files. Apps launched from the
shell get `XDG_CONFIG_DIRS` with those GTK settings first (your own
`~/.config/gtk-*` still wins) and `XCURSOR_THEME`/`XCURSOR_SIZE`.
The cursor theme also goes to GSettings (`cursor-theme`), which GTK prefers to
`settings.ini`, and to the user manager's environment, as the icon theme does.
`x2mcsapi --theme <id>` restyles web, Electron, GTK and Qt apps from the
same theme.

## systemd integration

- **Apps run as units.** Each launch is a transient user service
  `app-derisk-<app>@<n>.service` in `app-graphical.slice`
  (`systemd-run --user`, `Type=exec`, `ExitType=cgroup`), following the
  systemd desktop-environment conventions, so every app gets its own cgroup,
  resource accounting and journal stream.
- **Focus boost.** The focused app's unit gets more CPU and IO weight
  (`systemd::FocusBoost`, with the unit found from the client's cgroup via
  `systemd::unit_of_pid`; called by the compositor host on focus changes).
- **Flatpak apps are ready.** A Flatpak app needs from half a second to some
  seconds to its first window. So on LosOS the session opens
  up to 16 ahead of time (`flatpak run --ready`), the ones used last first,
  keeps their windows to itself, and freezes each app's unit once it has
  drawn. Opening one lets it go on and shows its window at once. The first
  eight keep their memory as it is, and zswap compresses that of the others.
  Without zswap or swap only eight wait. The least wanted end when memory runs
  short, and all do in low power mode. Settings › Desktop turns it off, and
  the list is `$XDG_STATE_HOME/derisk/used-apps`.
- **Focus mode.** A window whose app's desktop entry is in the category
  `Game`, `3DGraphics`, `Engineering`, `AudioVideoEditing`, `Sequencer` or
  `Midi` asks [GameMode](https://github.com/FeralInteractive/gamemode) for
  focus on behalf of its process (`RegisterGameByPID`), and gives it up
  when that process's last window closes. On LosOS, GameMode's start and
  end scripts freeze the session's and the system's background work and
  thaw it afterwards. Without GameMode on the session bus nothing happens.
- **Session target.** `derisk-session.target` binds `graphical-session.target`
  and pulls in XDG autostart; the compositor exports `WAYLAND_DISPLAY` and
  friends to the user manager and D-Bus activation environment first
  (`systemd::session_start_argv`).
- **Socket-activated agent.** Without a desktop, `derisk-agent.socket`
  listens on `$XDG_RUNTIME_DIR/derisk/agent.sock` (mode 0600) and starts
  `derisk-agent.service` (`Type=notify`, watchdog, hardening) on demand. A
  `derisk session` serves that socket itself against the live desktop, so it
  stops the headless agent first and the socket unit conflicts with
  `derisk-session.target`.
- **sd_notify, watchdog and journald.** Readiness, status, watchdog
  keep-alives and stopping are reported to the service manager; logs are
  `tracing` events, which go to the journal with structured fields through
  tracing-journald (stderr where no journal is running). `RUST_LOG` filters
  them, `info` and up by default.
- **logind.** Lock, suspend, hibernate, log out, reboot and power off from the
  command palette, assistant or agents, acting on this session
  (`XDG_SESSION_ID`): Log out ends the logind session, not just the target.
  If logind refuses, as it does while firmware is being written, a
  notification says so.
- **Lock screen.** Locking hides every window and sends every key to a
  field that answers PAM (the `derisk` service, `crates/derisk/data/pam.d/derisk`)
  through a `derisk auth` child process speaking greetd's protocol, so
  whatever the stack asks for is asked: the password, a security key's PIN
  and touch (systemd-homed's FIDO2 unlock), a verification code. When
  `/etc/pam.d/derisk-fingerprint` is installed, a second conversation
  listens to the fingerprint reader beside the field, and whichever PAM
  accepts first unlocks. An expired password still unlocks a running
  session, with a reminder; the next login asks for a new one. With `--execute` the session also locks when logind asks it to (`loginctl
  lock-session`, `lock-sessions`, `busctl wait` on the session's `Lock`
  signal) and sets logind's `LockedHint`. While locked every agent request,
  `tree`, `screenshot` and `input` included, gets `"the session is locked"`,
  and the AT-SPI tree is empty and ignores actions, since window titles
  would show through the lock. Skydive ends when the screen locks, and its
  microphone with it, and its shortcut opens nothing until it is unlocked.
- **Rendering.** On the bare seat the compositor draws with Mesa's llvmpipe on
  the processor, and the graphics card only scans the frame out, so its 3D
  engine stays free for virtual machines and games (mcsapi's compositor
  README says how the frames are kept cheap there). The login screen, the
  setup, the bar and everything else the desktop draws of its own are drawn
  there too, and nothing moves them to the card. Apps use it, each until it is
  switched off for it in Settings › Graphics card (`graphics.off`): the app
  then starts with the variables that have OpenGL and Vulkan draw on the
  processor. A Flatpak app's switch is Flatpak's own override; derisk's own
  Flatpaks have both, as the image's copy opens in place of some. Android's,
  Windows' and macOS's stand for their whole machine, which the OS starts.
- **Idle.** With `--execute` the session dims the screen, locks it and
  suspends after the minutes Settings › Power sets, and locks before the
  machine sleeps. It learns when nobody is using it from swayidle, which it
  runs for the purpose and which tells it rather than acting itself
  (`ext_idle_notifier_v1`); swayidle also keeps logind's idle hint. A
  playing video or anything else holding `zwp_idle_inhibit_v1` on a
  visible window keeps all of that from happening, and the top bar says
  an app is keeping the screen on. A logind lock against sleeping
  (`systemd-inhibit --what=sleep`, `--mode=block-weak` to leave the person's
  own Suspend working) puts off only the suspend, until it is let go; the
  screen still dims and locks. Coming back to a session with Switch user
  never suspends the computer for the time that session was out of sight.
- **Other screen lockers.** swaylock or any `ext_session_lock_v1` locker
  can lock the session; derisk sets logind's `LockedHint` for it and does
  not lock again underneath.
- **Windows asking for attention.** A window that rings the bell
  (`xdg_system_bell_v1`) or asks to come forward with an activation token
  while the palette, a polkit prompt or a lock has the keyboard gets its
  app's icon, ringed, in the top bar until it is focused, and marks its
  workspace urgent for pagers. Otherwise an activation focuses it.
- **Dialogs.** A window that names a parent (`xdg_toplevel.set_parent`, or
  through `xdg-foreign` as a portal's file chooser does) floats centred on
  it instead of taking a tile; a modal one (`xdg_dialog_v1`) takes its
  parent's focus and clicks until it closes.
- **Pagers.** The open workspaces are listed through `ext_workspace_v1`,
  numbered as derisk numbers them, and a pager can switch between them.
- **Screen sharing.** xdg-desktop-portal-wlr serves the ScreenCast
  portal over the compositor's capture protocols, and asks which screen or
  window to share through `derisk choose`, a dialog in the session that
  reads xdg-desktop-portal-wlr's dmenu-style list on standard input and
  prints the line picked. Its config names it:
  `[screencast]` `chooser_type=dmenu`, `chooser_cmd=derisk choose`.
- **polkit agent.** With `--execute` the session registers as polkit's
  authentication agent for its logind session, so run0, system-wide app
  installs and fingerprint enrolment can ask someone to authenticate.
  Each request dims the desktop under a dialog that relays what PAM's
  `polkit-1` stack asks through `polkit-agent-helper-1`'s socket
  (`/run/polkit/agent-helper.socket`): the fingerprint reader, a password or
  security key PIN, a code. Every key goes to the dialog while it is open,
  and input from agents can cancel it but not authenticate. It registers
  again when polkitd restarts.
- **Notification server.** With `--execute` the session owns
  `org.freedesktop.Notifications` on the session bus (spec 1.2, unless
  another server such as mako already does) and draws notifications as
  cards in the top-right corner under the top bar, newest first, five at
  most: the app, the summary, a few lines of body, a progress bar for the
  `value` hint, the action buttons and a ×. Clicking the card invokes the
  `default` action. A notification expires after its timeout, 5 seconds
  when the app leaves it to the server; one sent with a timeout of 0, or
  critical urgency, stays until the app closes it or the person dismisses
  it, and replacing it updates the card in place, which is how Danube shows
  a download's progress. "Hide banners" (do not disturb) hides only the
  ones that would expire by themselves. A sandboxed app can replace or
  close only its own. Notifications play no sound yet.
- **Tray.** With `--execute` the session owns
  `org.kde.StatusNotifierWatcher` on the session bus (unless another watcher
  already does) and shows the icons apps register there in the top bar:
  Qt's, Electron's, and those of `libayatana-appindicator`, which GTK and
  Tauri apps use. A click activates the app, or opens its menu if it has
  only that; a right click opens the menu, which comes over
  `com.canonical.dbusmenu`. For 5 seconds after a click the app may bring a
  window forward, which otherwise only the app with the keyboard may. Every
  icon is reduced to its shape and drawn in the bar's text colour, which is
  moved towards black or white until it has a contrast of 4.5 to 1 with the
  bar, and with the wallpaper where that shows through. A sandboxed app's
  icon file is read in the app's own file system. A Flatpak needs
  `--talk-name=org.kde.StatusNotifierWatcher`.
- **Display manager.** `derisk display-manager` replaces gdm: run as root
  from a system service, it starts `derisk greeter` (the lock screen as a
  login screen) on a VT as an unprivileged user, checks the password it is
  given with PAM (`crates/derisk/data/pam.d/derisk-login`), and then opens the user's PAM
  session, so pam_systemd registers it with logind and pam_systemd_home
  unlocks a homed home area, and runs the session command as the user. An
  expired password is changed in the same conversation before the session
  starts, and the account's homed record is brought up to the system's
  password age (`/etc/derisk/sign-in.conf`, `password.max_age_days` and
  `password.warn_days`), which first-boot setup also creates accounts
  under. When
  the session ends the greeter comes back. The root half draws nothing; the
  greeter talks to it over greetd's protocol on a socket only the greeter
  user can open, so `derisk greeter` also runs unchanged under greetd. The
  greeter and the session each drive the display themselves, through
  DRM/KMS, libinput and logind, whenever there is no Wayland or X11 session
  to nest in (`MCSAPI_BACKEND=kms` or `=winit` decides instead):

  ```console
  # derisk display-manager --vt 1 -- \
      derisk greeter -- derisk session --execute
  ```

  It needs a `derisk-greeter` system user and the two PAM services in
  `crates/derisk/data/pam.d`.

  `/run/derisk-dm/on-screen` holds the PID of the process that keeps the
  login screen, once that connected, or of the session last started. The
  service is ready before the first login screen, so a health check that
  wants to know whether anyone can log in reads that file.
- **Failed units widget.** Failed user units show in the top bar and overview
  with restart and reset actions.

Install the units:

```console
$ cargo install --path crates/derisk
$ cp crates/derisk/data/systemd/user/* crates/derisk-portal/data/systemd/user/* ~/.config/systemd/user/
$ systemctl --user daemon-reload
$ systemctl --user start derisk-agent.socket   # headless only; a session serves the socket itself
$ sudo install -m644 crates/derisk/data/pam.d/derisk /etc/pam.d/derisk   # for the lock screen
$ sudo install -m644 crates/derisk/data/pam.d/derisk-fingerprint /etc/pam.d/   # the lock screen's fingerprint reader (fprintd)
$ sudo install -m644 crates/derisk/data/pam.d/derisk-login crates/derisk/data/pam.d/derisk-greeter /etc/pam.d/   # for the display manager
```

## Line limit

No source file may pass 200 lines, so a person can read the code without help.
`bun tools/check-lines/check-lines.ts` (also the `line-limit` flake check) fails
a new file over the limit and any file in `tools/check-lines/line-limit.json`
that grows. After splitting one of those files by purpose, run it with
`--update` to write the shorter lengths down.

## Usage

```console
$ cargo run --release --features host -- session --launch derisk-terminal
```

`derisk session` runs the desktop as a Smithay compositor nested in a window
of your current X11 or Wayland session. The core apps (Files, Settings, Text
Editor, System Monitor, Calculator, Machines, Store, in `crates/`) run inside
the session and launch by name: `--launch files`, `derisk do open calculator`,
or the command palette. Wayland apps launched from it (or from any
terminal with `WAYLAND_DISPLAY` set to the socket it prints) get derisk's
tiling, snapping, overview and assistant. The agent protocol is
served on `$XDG_RUNTIME_DIR/derisk/agent.sock` against the live desktop:

```console
$ derisk do open files and snap it right   # natural language, from any terminal
$ derisk send '{"method":"state"}'           # raw agent protocol
```

Session options: `--launch <app>` (repeatable), `--size WxH`,
`--socket PATH`, `--reduced-motion`, and `--execute` to launch apps as
systemd units and run logind session operations.

### Keyboard

| Chord | Action |
| --- | --- |
| Super+Space | Command palette |
| Super (tap), Super+A | Overview (typing opens the palette) |
| Super+←/→/↑/↓ | Snap halves and quarters, maximize, restore, minimize |
| Super+1…9 / Super+Shift+1…9 | Switch workspace / move the window there (one past the last opens a new workspace) |
| Super+J / Super+K, Alt+Tab | Focus next / previous |
| Super+Enter | Promote to the main pane |
| Super+Q | Close |
| Super+F / Super+T | Float / tile |
| Super+M / Super+Shift+M | Monocle / tall |
| Super+B | Focus the top bar (Tab moves on, Escape returns to the window) |
| Print | Screenshot of the whole screen, secrets blacked out, to Pictures/Screenshots |
| Escape | Leave the overview |

Settings → Shortcuts rebinds the single-chord ones (palette, overview,
focus, promote, close, float, tile, layouts) or turns them off; the
families (Super+digits, Super+arrows, Alt+Tab) stay fixed.

### Wallpaper

Settings → Wallpaper picks derisk's gradient, one color, a two-color
gradient, a PNG/JPEG/WebP picture (fill, fit, stretch, center or tile), a
slideshow of a folder's pictures (every 1 to 1440 minutes, in order or
shuffled), a looping video, or a web page. Videos play silently through an
`ffmpeg` child process (`$DERISK_FFMPEG`, else `ffmpeg` on `PATH`) at 30 fps,
at most 1080p, and pause while a window fills the screen and in low power
mode. A web page (an `http(s)://` address, or a local HTML file) is drawn
by Danube, the LosOS browser (`$DERISK_DANUBE`, else `danube` on `PATH`),
started as `danube --background URL --size WxH --scale S`: it sends each
frame down a pipe as ffmpeg does, at most 1440p, makes no sound, takes no
input, and pauses when the video would (derisk writes `hide` and `show` on
its stdin). Anything that fails to load falls back to the gradient and is
logged.
The page previews the choice and shows thumbnails of what it finds in
Pictures, Videos and the system backgrounds.

### Privacy

Settings → Privacy turns location, camera and microphone off for every
Flatpak app (it denies them in the portal permission store on Save; turning
one back on lets apps ask again), stops the recently used files list, and
empties trash older than 1 to 365 days. Under it, each installed Flatpak
app's network, display, sound, device, folder and session-bus access can be
switched; derisk writes these as `flatpak override --user` does, to
`$XDG_DATA_HOME/flatpak/overrides/<app>`, so they apply the next time the
app starts. Its portal answers (camera, microphone, location, background,
notifications, screenshots) are set to Ask, Allow or Deny through
`flatpak permission-set` (`$DERISK_FLATPAK`, else `flatpak` on `PATH`).

The same page has the privacy display (off until turned on): Samsung's of
that name, in software. A PC panel cannot narrow its viewing angle, so while
one of the chosen conditions holds — a password is asked for (the lock screen
or a polkit dialog), a notification pop-up is on screen, or a chosen app has
the focus — the session runs `derisk-faces watch`. That helper counts faces
in small camera frames (320×240, a few a second). Frames stay in its memory
and are never written or sent anywhere; only the count leaves it, and the
camera stops as soon as no condition holds. When a second face is seen in two
searches in a row, the protected part of the screen is covered (the whole
screen for a password or a chosen app, the pop-ups alone for a notification)
with a line saying why and a "Show anyway" button that holds until the
condition ends. Maximum protection also dims the screen. Settings are
`privacy_display.*` in `settings.conf`.

### Screenshots

Every screenshot leaves the session with its secrets blacked out: the
person's own (Print), an app's through the portal, and an agent's
(`screenshot`). `crates/derisk-redact` finds them three ways before the
picture is encoded, so they never reach a file:

- It reads the screen's text with [ocrs](https://github.com/robertknight/ocrs),
  a pure-Rust OCR engine, and looks in each line for passwords and other
  values after a label (`Password:`, `GITHUB_TOKEN=`), API keys and tokens
  (GitHub, GitLab, Slack, Stripe, AWS, Google, `sk-`, JWTs, and any random
  enough run of letters and digits, which takes in private keys' bodies),
  card numbers (Luhn, or grouped as cards print them), IBANs (mod 97),
  email addresses, international phone numbers, onion addresses, Bitcoin
  and Ethereum addresses, and public IPv4 and IPv6 addresses. The patterns
  forgive what OCR misreads, and each secret's own characters give its box.
- Password fields in the accessibility tree are black whatever they show,
  and so are the windows of password managers and authenticators
  (KeePassXC, Bitwarden, Secrets, Authenticator and the like).
- Every other element's name and value in the tree is checked too, which
  needs no reading and is never misread.

`tree` with `"redact":true` has dots for the same secrets in its text.
Skydive asks for that when its model is on another computer; on this one the
model gets the text as it is.

Reading a 1080p screen takes a second or two, on the thread that encodes
the picture. The notification says what was blacked out, and an agent's
result says it in `redacted`. Settings → Privacy → Screenshots turns it off
(`privacy.redact_screenshots`), for the tree's text too.

OCR needs two model files, `text-detection.onnx` and
`text-recognition.onnx` from ocrs (about 12 MB), in `$DERISK_OCR_MODELS`,
in `share/derisk/ocr` beside derisk's `bin`, where `nix build` puts them, or
in `derisk/ocr` under `$XDG_DATA_DIRS`. Without them only the accessibility
tree is used and the notification says to check the picture before sharing
it.

### Portal

`xdg-desktop-portal-derisk` (`crates/derisk-portal`, on
[ashpd](https://github.com/bilelmoussaoui/ashpd)'s backend traits) is the
xdg-desktop-portal backend for a derisk session. It serves what only the
session knows, and `crates/derisk-portal/data/portal/derisk-portals.conf` leaves everything else
(file chooser, access dialog, printing, ...) to the GTK backend:

| Portal | What it does |
| --- | --- |
| Settings | `org.freedesktop.appearance` from the published `theme.json`, so GTK 4, Qt, Firefox and Electron apps follow dark mode and the accent, live |
| Screenshot | The whole screen from the compositor, or an area the person frames, secrets blacked out (above, Screenshots), over the agent socket, saved to Pictures/Screenshots. The color of a pixel they point at |
| Wallpaper | Sets a picture as the background through `settings.conf`, which the session reloads |
| Background | Which apps have windows, over the agent socket; apps running without one are allowed for that run and nothing is stored |
| Inhibit | An app that asks for the screen to stay on keeps it on, and one that asks the machine not to sleep holds logind's weak `sleep` lock, so the person can still suspend. Logging out and switching users are only ever the person's doing, so nothing is held for those |
| ScreenCast | Not derisk's: `derisk-portals.conf` gives it to xdg-desktop-portal-wlr (above, Screen sharing) |

xdg-desktop-portal asks before a non-interactive screenshot or a wallpaper
without a preview. The interactive and preview cases are the backend's to
confirm, and it asks with derisk's own consent dialog, `derisk-gpui ask`
(an mcsapi `NativeDialog` on the desktop theme; `$DERISK_PORTAL_DIALOG` names
another program). Where `derisk-gpui` is not installed it asks through the GTK
backend's access dialog instead (`$DERISK_PORTAL_ACCESS` names another backend).

An app outside a sandbox keeps the screen on through
`org.freedesktop.ScreenSaver` on the session bus, which `derisk session`
serves and the Inhibit portal uses. While an app asks, the session neither
dims, locks nor suspends for want of use, and the top bar shows it. It ends
when the app says so, leaves the bus, or the person locks the screen. Before
the machine sleeps the session still locks.

Install `crates/derisk-portal/data/portal/derisk.portal` to `share/xdg-desktop-portal/portals`,
`derisk-portals.conf` to `share/xdg-desktop-portal`, the D-Bus service to
`share/dbus-1/services` and the unit to `share/systemd/user`, with `Exec=` and
`ExecStart=` made absolute; `nix build` does.

### Installer and first-boot setup

`derisk installer` and `derisk setup` run on the bare seat like the login
screen, as root. A page's words stand beside a picture that moves on from page
to page, as on the website's front page, and the picture follows the work while
the system installs. The pictures come in six looks (`crates/derisk-scene`):
`open-water` (the default), `upriver`, `taken-apart`, `one-day`, `redacted` and
`fish-ladder`. On 19 December, the day the first batch of the Epstein files came
out in 2025, it is `redacted`. `DERISK_LOOK` chooses one by its name on any day.
The controls are mcsapi's (`mcsapi-components-gpui`), in colours that fit each
page's ground.

```console
$ derisk setup [--force] [--dry-run] [--size WxH]
$ derisk installer [--size WxH] -- <backend command...>
```

`derisk setup` is the first boot: language (`localectl list-locales`),
keyboard layout (xkeyboard-config's `base.lst`, live while picking, with a
field to try it), time zone (`timedatectl`), network, and the first account.
It saves them with `localectl set-locale`, `localectl set-x11-keymap`,
`timedatectl set-timezone` and `homectl create … --member-of=wheel`, the
password passed in `NEWPASSWORD` rather than on the command line, and exits;
when a regular user already exists it exits at once, so a system can start
it before the display manager on every boot. The display manager reads the
saved layout back from localed's file and sets `XKB_DEFAULT_*` for the login
screen and the session. `--dry-run --force` walks the pages without saving.

`derisk installer` draws the pages and joins networks; the disk work is a
backend's, started from the command after `--`, which speaks JSON lines
(`crates/derisk-install/src/install.rs`): it says hello with the system's name and source, lists
disks, installs one with its steps and output, and reboots. LosOS's backend
is `losos-installer serve`. Where the backend says it can, the Disk page takes
several disks for one system. The installer names every disk picked and asks
once more, with the only red button, before anything is erased.

Both share the Network page: wired ports and Wi-Fi through NetworkManager,
spoken to with `nmcli` (`crates/derisk-install/src/network.rs`). The setup
saves a network it joins; the live installer keeps it only until it reboots.

### Headless commands

```console
$ derisk demo          # headless walkthrough: tiling, drag-to-snap, snap assist, assistant, startup animation, UI render
$ derisk ask <text>    # how the assistant interprets a request
$ derisk agent [--socket PATH | --socket-activated] [--execute]
```

Without `--execute` the agent only simulates: launched apps appear as
windows in the headless shell. With `--execute`, effects run through systemd
(launches, session operations, unit restarts) and are logged to the journal.

## Status

- **Shell** (library `derisk`): window management policy, decorations, the
  top bar, overview, assistant, agent protocol, keyboard shortcuts and
  systemd integration.
- **Compositor host** (`derisk session`, feature `host`): derisk's desktop
  implemented on mcsapi's `mcsapi-compositor` (Smithay, winit backend, GLES
  renderer). The host manages xdg-shell toplevels and popups (asking them for
  server-side decorations, so they draw no header of their own), input and
  outputs; derisk's core apps are `derisk-gpui`
  windows, Wayland clients like any other; derisk supplies window placement, keys,
  chrome and the agent socket on the live desktop.

Still to do: a DRM/KMS + libinput backend to run on a bare TTY (today the
session runs nested), layer-shell, XWayland, popup grabs, and bridging D-Bus
menus (`com.canonical.dbusmenu`) to the global menu. Apps that insist on
client-side decorations (GTK, weston clients) still draw their own header
bar.

## Showcase video

`scripts/showcase.py` records the desktop in a virtual X server: it starts
Xvfb, runs `derisk session`, drives it with xdotool and the agent socket, and
encodes with ffmpeg. It shows Wayland clients and the core apps side by
side. It needs Xvfb, xdotool, ffmpeg, foot, neofetch and htop.

```console
$ cargo build --release --features host
$ PATH=$PWD/target/release:$PATH scripts/showcase.py derisk-showcase.mp4
```

## Core apps

The repository is a Cargo workspace with every crate under `crates/` and
nothing but the workspace at the root:

| Crate | What it holds |
| --- | --- |
| `derisk` | The `derisk` binary with all its subcommands, and the shell's crates below under one name. |
| `derisk-actions` | Everything the desktop can be asked to do, and the systemd calls, shortcuts, menus and requests that lead to it. |
| `derisk-keyboard` | The on-screen keyboard: layouts, touch and word prediction. |
| `derisk-shell` | The desktop's state, with nothing drawn: windows, the top bar, the overview, the palette, the widgets and the notifications on screen. |
| `derisk-shell-ui` | What the shell paints itself: the wallpaper, the frames, the startup animation, the theme apps are told of. |
| `derisk-ipc` | The agent protocol, its MCP server, and requests carried out by a language model. |
| `derisk-session` | `derisk session`: the shell on mcsapi's compositor. |
| `derisk-services` | What the session asks of the programs around it: machines, searches, GameMode, power profiles, screenshots. |
| `derisk-notifications`, `derisk-screensaver`, `derisk-tray`, `derisk-polkit` | The session's notification server, the screen saver apps ask to keep the screen on, the icons apps put in the tray, and its polkit agent. |
| `derisk-dm` | The display manager, the login screen's compositor, the installer and first-boot setup, and what derisk asks PAM. |
| `derisk-pam`, `derisk-linux` | The only crates `derisk-dm` calls C through: a safe client of Linux-PAM, and the kernel calls std, nix and rustix have no safe function for (`fork`, the virtual terminals). |
| `derisk-geom` | Geometry, snapping and server-side decorations. |
| `derisk-desktop` | `.desktop` entries and app names and icons by app ID. |
| `derisk-install` | The installer's backend protocol, locales and time zones, and the network. |
| `derisk-scene` | The pictures behind the installer's and the setup's pages, in six looks. |
| `derisk-pwquality` | libpwquality, which first-boot setup and Settings check a new password with. |
| `derisk-login` | The greetd login protocol, the lock screen's state and the polkit dialog's. |
| `derisk-portal` | `xdg-desktop-portal-derisk`. |
| `derisk-machines` | The virtual machines apps run in (labels, states, starting and stopping them, running programs in them) and the Machines app. |
| `derisk-apps`, `derisk-gpui`, `derisk-icons` and one crate per app | The core apps, below. |
| `derisk-gpui-kit` | What every GPUI window is made of: the theme, the frame, icons and labels for screen readers. |
| `derisk-gpui-apps`, `derisk-gpui-settings` | The core apps' windows; Settings, the largest, on its own. |
| `derisk-settings`, `derisk-settings-model` | The Settings app without its window, and the settings file every other crate reads. |
| `derisk-accounts`, `derisk-system-settings` | What Settings does outside that file: signing in and the people with an account; updates, backups, the network, Bluetooth and Schizo mode. |
| `derisk-gpui-shell` | What the session draws over the desktop with GPUI: the top bar, the palette, the overview's cards, the dialogs. |
| `derisk-gpui-flows`, `derisk-gpui-wizard` | The login and lock screens, the installer and first-boot setup, and the pages they share. |
| `derisk-terminal` | Terminal, the `derisk-terminal` binary, below. |
| `derisk-terminal-clipboard` | smithay-clipboard, which the Terminal copies and pastes with, kept safe to use after the event loop ends. |
| `derisk-terminal-gl` | OpenGL for the Terminal: its window's context, and drawing the rectangles and glyphs it is handed. |
| `derisk-agent`, `derisk-agent-core`, `derisk-agent-preview` | Agent: the `derisk-agent` binary and its window, what it does without one, and the previews of the apps it builds, below. |
| `derisk-agent-skydive` | Skydive's side of the Agent: a local model that sees the desktop, hears the person and acts for them. |
| `derisk-index` | The file index the palette searches files' text in: the `derisk-index` user service and the session's client. |
| `derisk-redact` | Finds passwords, keys, card numbers and other secrets in a screenshot and blacks them out: OCR, patterns and the desktop's own hints. |
| `derisk-faces` | Counts the faces in front of the camera for the privacy display: libfacedetection over low-resolution V4L2 frames, kept in memory. The `derisk-faces` binary is the camera side. |
| `libfacedetection-sys` | libfacedetection, the face detector `derisk-faces` runs, built from its vendored C++. |
| `derisk-sys` | What the derisk apps ask of the system: std on Linux, an in-memory demo system in a browser. |
| `derisk-web` | The derisk core apps in a browser, on derisk-sys's demo system, for showing them off. |
| `derisk-guests` | The Compatibility app: the other systems whose apps run here, their setup and state, and their apps, each opened as a window of its own. |

No crate may contain unsafe Rust: the workspace's lints forbid it. The
exceptions do nothing but call C, and give the others safe functions for it:
`derisk-pam`, `derisk-linux`, `derisk-pwquality`, `derisk-terminal-gl`,
`derisk-terminal-clipboard` and `libfacedetection-sys`.

Each crate keeps everything it needs in its own directory (its README,
LICENSE and any `data/`), and reaches its siblings only through the
workspace's `[workspace.dependencies]`, so any crate can move to a
repository of its own.

The shell's crates are layers, each using only those under it: `derisk-geom`,
`derisk-desktop`, `derisk-install` and `derisk-login`, then `derisk-actions`,
`derisk-keyboard`, `derisk-shell`, and `derisk-shell-ui` and `derisk-ipc` on
top. They build and test without the compositor, and `derisk` re-exports each
of their modules at the path it had before (`derisk::geom`, `derisk::shell`,
...). The `host` feature adds the crates of a running session, with
`derisk-session` above the others. A bare `cargo build` or `cargo test` at the
root covers `derisk` and the shell's layers; `--workspace` adds the apps, the
portal and GPUI.

The core apps live under `crates/` too. Each app has its logic in a UI-free crate with its own
tests, and an ID under `org.derisk.*`. `derisk-gpui` draws them all in one
frame (`derisk_gpui_kit::frame`): pages in a sidebar (tabs in a narrow window), a
header, cards, and an action bar, all coloured from the theme's tokens, so a
theme restyles them together.

| App | Crate | What it does |
| --- | --- | --- |
| Files | `derisk-files` | Places, back/forward/up, sort, filter, hidden files, new folder/file, rename (never overwrites), copy/cut/paste with `name (copy).ext` on clashes, the freedesktop.org trash, and `xdg-open`. The drives, memory cards and network shares under `/run/media/<user>` are places too, and on LosOS each has an Eject button (`losos-files eject`, `losos-shares eject`). The computer's own drives that are not open, such as a second disk or another system's partition, are listed below them there, and a click opens one (`losos-files open`). An encrypted one asks for its password first. |
| Settings | `derisk-settings` | Dark/light, accent, text size, reduced motion, window corners and shadows, wallpaper, the top bar's position, auto-hide and contents, layout, gaps, workspaces, adaptive profile, input, shortcuts, notifications, and power, saved to `$XDG_CONFIG_HOME/derisk/settings.conf`. `Settings::theme()` gives the shell its colors. |
| Text Editor | `derisk-editor` | UTF-8 files up to 8 MiB, atomic saves that keep permissions, find and replace, line/column, unsaved-change prompts. |
| Image Viewer | `derisk-viewer` | Screenshots, photos and other pictures (PNG, JPEG, WebP, GIF, SVG, BMP, TIFF, ICO, Netpbm, QOI), and the rest of their folder with Previous, Next or the arrow keys. Zoom with the buttons, `+` and `-` or Ctrl and the wheel, `1` for the actual size and `0` to fit; drag to move around. Without a file it opens the newest screenshot, and so does the button on a screenshot's notification. |
| System Monitor | `derisk-monitor` | CPU graph, memory, swap, load, uptime, and a sortable, filterable process table with End process for your own processes, from `/proc`. |
| Calculator | `derisk-calculator` | Expressions with precedence, `^`, `%`, functions, `pi`, `e`, `ans`, and history. |
| Machines | `derisk-machines` | Hidden unless `machines.show` is on (Settings, System). The virtual machines apps run in, each in its label's colour: make one from a template the OS ships (through `losos-machine create`), start, shut down, force off and remove them, see whether each is starting, running, off or failed, open the apps a machine has, choose the machine apps you launch open in (`machines.open_apps_in` in `settings.conf`; derisk's own apps stay on the host). |
| Store | `derisk-store` | The apps of every remote flatpak has (it asks flatpak which there are and where their catalogues are), sorted into categories and their sections from everything their AppStream data says (categories, additional categories, keywords, name and summary), searched, and installed, updated, opened and removed through flatpak. The front page leads with the updates waiting, your apps' release notes and then the newest release notes of all. An installed app that no catalogue lists is shown with the name and icon it brings itself. |
| Compatibility | `derisk-guests` | The apps of other systems, each opened as a window of its own (`org.derisk.compatibility`). It lists the systems whose app support this computer has, and gives each a page: its state with Start and Stop, its setup, and its apps. Android, Windows, macOS (or PureDarwin in its place), Ubuntu and Fedora run in virtual machines of the person's own; iOS, iPadOS, watchOS, tvOS, HomeView and macOS 27 run without one, and their apps open on the system's own screen. The systems themselves are the OS's: LosOS's `android-app-support`, `windows-app-support` and the others like them download, set up and run each, and this crate asks them for the status (`windows-app-support status`: the state, and during the setup what is under way and its percentage) and the app list. Nothing is downloaded before the person presses Set up. The machines the person made in Machines are listed below the systems while Settings shows the machines, each with its state, Start or Shut down, what it is and its apps; making, changing and removing them stays in Machines. `derisk launch org.derisk.compatibility --action windows` opens a system's page, and so does the name the system's own app had before (`org.derisk.windows`), which Settings still keeps its graphics card switch under. |

`derisk-apps` lists them with their names, icons and `.desktop` files, which
is what the palette and `derisk launch` read.

### GPUI

`derisk-gpui` draws the core apps with [GPUI](https://www.gpui.rs), each a
Wayland client of its own in the desktop theme that follows theme changes
while running. It draws the login screen, the lock screen, the installer and
the first-boot setup too, so `derisk` needs the `derisk-gpui` binary beside it.

```console
$ cargo build -p derisk-gpui --features gpui
$ cargo run -p derisk-gpui --features gpui -- org.derisk.calculator
$ cargo run -p derisk-gpui --features gpui -- org.derisk.editor notes.txt
```

The top bar, the overview, the palette, the dialogs and the notifications are
GPUI windows inside the compositor. The shell paints what is around them on
mcsapi's canvas: borders, shadows, the wallpaper and the startup animation.

GPUI panels and overlays run as the compositor's runtime clients: it starts
them on a private connection and places their windows by the role given on
the command line, which a client cannot choose for itself. Panels keep
windows out of their strip; an overlay covers the screen and takes every key.
Both come back if they exit.

```console
$ derisk session --runtime panel:bottom:48 "my-gpui-dock"
$ derisk session --runtime overlay "my-gpui-launcher"
```

### Terminal

`derisk-terminal` is the desktop's terminal, its own Wayland client
(`org.derisk.terminal`). The emulation is
[alacritty_terminal](https://crates.io/crates/alacritty_terminal)'s; the
window, fonts and drawing are the crate's own:

- The font is the theme's monospace family (`[fonts] monospace`, Hack by
  default), its Nerd Font build first, then the symbols-only Nerd Font, so
  the icons prompts and TUIs print draw like letters. An icon followed by a
  blank cell may use it; anything still too big is scaled into its cells.
  Box-drawing and block characters are drawn to the cell, so borders join.
- Drawing is deferred: output from the shell only changes the grid, and one
  frame is built from it when the compositor is ready for one, however much
  was printed in between. Synchronised updates (mode 2026) are honoured.
- The frame is drawn on the GPU in one instanced OpenGL ES 3 call. Without a
  GPU, or where GL is only Mesa's llvmpipe, the CPU draws the same frame into
  shared memory. `--renderer gpu|software` (or `DERISK_TERMINAL_RENDERER`)
  picks one.
- Colours and the font follow `$XDG_RUNTIME_DIR/derisk/theme.json`, re-read
  when the window gains focus.

Ctrl+Shift+C and Ctrl+Shift+V copy and paste, a selection is the primary
selection (middle click pastes it), Shift+PageUp and Shift+PageDown scroll
back, and Ctrl+plus, Ctrl+minus and Ctrl+0 change the font size.

It takes foot's command line, so a desktop entry written for foot runs in it
with only the program's name changed: a bare command or `-e COMMAND`,
`-D`/`--working-directory`, `-a`/`--app-id` (the window's app ID, for a
launcher that wants its own name and icon on the window) and
`-T`/`--title`, each as `--name value` or `--name=value`.

```console
$ cargo run -p derisk-terminal
$ cargo run -p derisk-terminal -- htop
$ cargo run -p derisk-terminal -- --app-id=org.example.Top --title=top htop
```

### Agent

`derisk-agent` is a window for building software and changing the desktop
with an agent, its own Wayland client (`org.derisk.agent`), drawn with GPUI. It came from
Sonne, the project's fork of Zed, when Sonne left LosOS: its agent window,
project setup, skills and previews moved here, and the editor did not.

- **Chats** run Claude Code (`claude -p`, or `DERISK_AGENT_CLAUDE`) in a
  project's folders, with the project's instructions, its MCP servers, the
  Agent's own tools (`derisk-agent mcp`: previews, Nix, derisk, the
  forge) and `derisk mcp`. Projects, chats, routines and artifacts are JSON
  under `$XDG_DATA_HOME/derisk-agent`.
- **Skills**: create-skill, customize-desktop and reduce-online-fingerprint
  are compiled in and handed to each turn as a Claude Code plugin
  (`--plugin-dir`), listed as `derisk:<name>`.
- **Project setup** asks what to build (a WASM app, a palette or overview
  plugin, a Flatpak, ...), writes the starter files, and starts the chat
  with a prompt made of the answers.
- **Previews**: an app the agent builds is a GPUI program (`preview_new`
  scaffolds one from `crates/derisk-agent-core/templates/app`). The Preview tab
  runs it with `derisk-agent-preview` as a window of its own and shows its
  status and stderr, with Stop and Restart.
- **Routines** are prompts on a schedule, as systemd user timers that run
  `derisk-agent routine run <id>`.
- **Ask the agent**: the palette offers requests the built-in assistant
  does not follow to the Agent; the row opens a `derisk-agent:ask?prompt=`
  link, which the desktop entry claims, and the request waits in a new chat
  for the person to send.

```console
$ cargo run -p derisk-agent
$ cargo run -p derisk-agent -- --ask "make the bar transparent"
```

### Browser demo

`derisk-web` runs Settings, Files, the Text Editor, the System Monitor and
the Calculator in a browser tab: the same crates the session links, compiled
to WebAssembly and drawn by GPUI's web backend on a canvas. They read and
write through `derisk-sys`, whose demo system stands in for the machine — a
home folder in the page's memory and a `/proc` with a made-up LosOS session
in it. Nothing leaves the page, and a reload starts it over. On Linux the
crate is empty, so the workspace's native clippy and tests need no web
toolchain.

`scripts/build-web.sh` builds the page into `dist/web` (`index.html`,
`derisk_web.js` and `derisk_web_bg.wasm`). Serve it over HTTP; browsers do
not load WebAssembly modules from `file://` pages. It needs the
`wasm32-unknown-unknown` target and `wasm-bindgen-cli` at the version
`Cargo.lock` pins `wasm-bindgen` to:

```console
$ rustup target add wasm32-unknown-unknown
$ cargo install wasm-bindgen-cli --locked --version <the version Cargo.lock pins>
$ scripts/build-web.sh
$ python3 -m http.server -d dist/web
```

## Building

Requires Rust 1.96 (wasmtime's minimum, for the palette plugins) and the system libraries mcsapi links against, for
example on Debian/Ubuntu:

```console
$ sudo apt install libxkbcommon-dev libwayland-dev libegl-dev libgles-dev libinput-dev libudev-dev libgbm-dev libseat-dev libdrm-dev libpam0g-dev
$ cargo build
$ cargo test --workspace
$ cargo clippy --workspace --all-targets -- -D warnings
$ cargo clippy --workspace --all-targets --features derisk/host -- -D warnings
```

### Nix

`flake.nix` has a dev shell with the Rust toolchain and the Wayland, libinput,
GPU and windowing libraries. With [nix-direnv](https://github.com/nix-community/nix-direnv),
`direnv allow` enters it on `cd` (see `.envrc`).

```console
$ nix develop                # the dev shell
$ nix build                  # derisk with the host feature and its portal, plus their units and portal files under share/
$ nix build .#derisk-gpui    # the core apps, login, lock screen and installer
$ nix run . -- session --launch derisk-terminal
$ nix flake check            # rustfmt, clippy and tests (default and host)
$ cargo fmt                  # rustfmt
```

mcsapi comes from Cargo.lock, not a flake input: `cargo update -p mcsapi`
moves it for Cargo and Nix alike.

CI pushes these packages from main to LosOS Desktop's Nix cache, and
`flake.nix` names that cache and its keys, so Nix can download them instead of
building them. Nix asks whether to use it; `--accept-flake-config` says yes.

### Flatpaks

`packaging/flatpak/` packs the programs above as Flatpaks: `org.derisk.Shell`,
the whole desktop in a window of another one, and each app by its own ID. They
are the same builds as outside Flatpak, on Flathub's
`org.freedesktop.Platform`, with the hardened allocator preloaded.

```sh
nix build .#flatpakApps.derisk-calculator
flatpak install --user ./result/repo org.derisk.calculator
```

CI builds them for every pull request and for every nightly release, which holds
them as `derisk-flatpaks-<program>-<version>.tar`. The slower releases copy
those files. `.github/flatpaks` then signs and uploads the ones of the newest
nightly, weekly, monthly and yearly release, without building them again. Each
of the four is a remote of its own. LosOS Desktop's documentation,
`docs/flatpak-remote.md`, says where they are listed and how to install them.
The terminal, the Agent, Settings and the desktop work with the computer's own
programs, through `flatpak-spawn --host`, so they have as much access as a
program without a sandbox.

A session opens an app from its Flatpak when that is installed for the whole
system, and its own copy when it is not or does not start. Its own copy also
opens an app that is newer there than the Flatpak, going by
`share/derisk/built`, which has the time of the commit. And it opens the System
Monitor, which lists only its sandbox's processes as a Flatpak, and files in
folders no Flatpak sees, such as `/tmp` and `/etc`.

## Releases

Every push to `main` that passes CI is published as a GitHub prerelease,
`nightly-<YYYYMMDD>T<HHMM>` after the commit's time in UTC, with the source as `derisk-<version>.tar.gz`,
the Flatpaks and a `SHA256SUMS`. Every day at 02:17 UTC `release.yml` also cuts a `weekly-`,
`monthly-` or `yearly-` release from the newest nightly when that cadence has
none yet this ISO week, month or year: the same commit and files under the
cadence's tag. Only a yearly release becomes GitHub's latest. These are the
cadences the OS releases on ([Release
cadences](https://github.com/losos-project/desktop/blob/main/docs/releases.md#release-cadences)),
and a tag is the version to pin derisk at. Each release is named with an
adjective and a verb that share a letter, from Oxford's word lists, and none
is edited once published (`.github/release`).

`lockfiles.yml` moves every lockfile to what its manifest allows each Monday
at 03:00 UTC, in one commit pushed straight to the default branch, where
CI checks it as any other push. The
mcsapi crates, which come by git, move to their repositories' newest
weekly releases rather than their default branches, and never backwards.

## License

GPL-3.0-only
