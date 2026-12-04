# derisk-tauri

derisk's core apps as a Tauri v2 window: a WebKitGTK view drawn from
TypeScript, over Rust commands that reuse the crates the egui apps are made
of. The Store is the first app here; the others follow the same shape.

Part of [derisk](https://github.com/losos-project/derisk), built as a member
of its Cargo workspace.

## Layout

| Path | What it is |
| --- | --- |
| `src/store/` | The Store's backend: `derisk-store`'s worker, a model that folds its events, and the views the frontend draws. No Tauri types. |
| `src/commands.rs` | The `#[tauri::command]` functions, thin wrappers over the backend. |
| `src/shell.rs` | The window: the Tauri builder, its state and its setup. The only module that knows how the app is windowed, so a compositor host can call `shell::builder` and run it itself. |
| `ui/` | The frontend: strict TypeScript, bundled by Bun, with no runtime packages. |
| `ui/build.ts` | The bundler, compiled with `bun build --compile` into one executable that the Nix build runs. |

## Why it is built this way

- **Logic stays in Rust.** Ranking, search, categories, sections, the
  release feed and the flatpak orders all run in the backend, which hands
  the frontend one finished view per change. The TypeScript only draws a
  view and sends clicks back, so crossing the IPC boundary stays coarse.
- **One worker for both UIs.** The backend runs `derisk-store`'s own
  worker, so flatpak, the flatpak machine, ODRS reviews and `.flatpakref`
  files behave exactly as in the egui Store.
- **One binary.** The frontend is built before Cargo and embedded in the
  binary by `tauri-build`, so the installed app is one self-contained
  executable. Nothing runs a JavaScript runtime at run time.
- **Bun only at build time.** `ui/build.ts` uses `Bun.build`, and the Nix
  build compiles it with `bun build --compile` into a single-file
  executable before running it. The frontend uses Tauri's global API
  (`withGlobalTauri`), so there are no npm packages to vendor. Type
  checking uses `bun-types`, which brings in `@types/node` as its own
  dependency (type declarations only, nothing executes).

## Port plan

1. Store: Explore (categories, waiting updates, the release feed), a page
   per category and section, search, a page per app (release notes,
   links, ratings and reviews, install, open, update and remove with a
   confirmation), the installed apps, the status bar with progress, and
   opening `.flatpakref`/`.flatpakrepo` files.
2. Machines: `derisk-machines`' libvirt calls behind the same model, view
   and command split.
3. The palette: it lives in the compositor (`crates/derisk`) and needs the
   session's state and the plugin host, so it moves once the compositor
   can host this window.
4. The remaining core apps (Settings, Files, Editor, Monitor,
   Calculator, Android), one at a time, each replacing its egui app only
   when it reaches parity.

Licensed under GPL-3.0-only (see `LICENSE`).
