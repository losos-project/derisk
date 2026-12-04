/* Builds the Store's pages into dist/, which tauri's generate_context!
 * embeds into the derisk-tauri binary.
 *
 *   bun build.ts [--root DIR] [--outdir DIR]
 *
 * Also compiled with `bun build --compile`: then import.meta.dir is the
 * virtual /$bunfs, so the root falls back to the current directory. */


function option(name: string): string | undefined {
  const at = Bun.argv.indexOf(name);
  return at > 0 ? Bun.argv[at + 1] : undefined;
}

const here = import.meta.dir;
const root = option("--root") ?? (here.startsWith("/$bunfs") ? (Bun.env.PWD ?? process.cwd()) : here);
const join = (a: string, b: string) => `${a.replace(/\/+$/, "")}/${b}`;
const outdir = option("--outdir") ?? join(root, "dist");

function emojiFont(): string | undefined {
  const home = Bun.env.CARGO_HOME ?? (Bun.env.HOME ? `${Bun.env.HOME}/.cargo` : undefined);
  if (!home) return undefined;
  const glob = new Bun.Glob("registry/src/*/epaint_default_fonts-*/fonts/emoji-icon-font.ttf");
  for (const path of glob.scanSync({ cwd: home, absolute: true, onlyFiles: true })) {
    return path;
  }
  return undefined;
}


// losos-ds comes from the pinned `losos` flake input, as the
// `losos-ds-src` package (nix build .#losos-ds-src). LOSOS_DS names that
// directory; the pages import its files as "losos-ds/tokens.css" and
// "losos-ds/losos.css", and this plugin points those imports at it.
const ds = Bun.env.LOSOS_DS;
if (ds === undefined || ds === "") {
  throw new Error("LOSOS_DS is not set: point it at losos-ds-src (nix build .#losos-ds-src --print-out-paths)");
}
// Inter, the theme's default sans (mcsapi-theme Fonts::default): Inter
// 400, from the nixpkgs `inter` package, pointed at by INTER_FONT.
const inter = Bun.env.INTER_FONT;
if (inter === undefined || inter === "") {
  throw new Error("INTER_FONT is not set: point it at nixpkgs' inter InterVariable.ttf");
}
await Bun.write(join(root, "fonts/Inter-Variable.ttf"), Bun.file(inter));

// egui's fallback glyphs (🗀 for a folder) come from this face, bundled
// in epaint_default_fonts. INTER is the body; this is only for those
// symbols when the icon theme has no mask.
const emoji = Bun.env.EMOJI_FONT ?? emojiFont();
if (emoji === undefined || emoji === "") {
  throw new Error("EMOJI_FONT is not set and epaint_default_fonts was not found in CARGO_HOME");
}
await Bun.write(join(root, "fonts/emoji-icon-font.ttf"), Bun.file(emoji));

const lososDs: Bun.BunPlugin = {
  name: "losos-ds",
  setup(builder) {
    builder.onResolve({ filter: /^losos-ds\// }, (args) => ({
      path: join(ds, args.path.slice("losos-ds/".length)),
    }));
  },
};

const result = await Bun.build({
  entrypoints: [join(root, "index.html")],
  plugins: [lososDs],
  outdir,
  target: "browser",
  minify: true,
  throw: false,
  define: { "process.env.NODE_ENV": '"production"' },
  naming: {
    entry: "[name].[ext]",
    chunk: "assets/[name]-[hash].[ext]",
    asset: "assets/[name]-[hash].[ext]",
  },
});
if (!result.success) {
  for (const log of result.logs) console.error(log);
  throw new Error("building the Store's pages failed");
}
let total = 0;
for (const output of result.outputs) {
  total += output.size;
  console.log(`${output.path} ${output.size} bytes`);
}
console.log(`total ${total} bytes`);
