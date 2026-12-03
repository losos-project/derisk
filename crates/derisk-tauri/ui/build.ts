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

const ds = Bun.env.LOSOS_DS;
if (ds !== undefined && ds !== "") {
  for (const name of ["tokens.css", "losos.css"]) {
    await Bun.write(join(join(root, "vendor/losos-ds"), name), Bun.file(join(ds, name)));
  }
  for await (const file of new Bun.Glob("react/src/**/*").scan({ cwd: ds, onlyFiles: true })) {
    await Bun.write(join(join(root, "vendor/losos-ds"), file), Bun.file(join(ds, file)));
  }
}

const result = await Bun.build({
  entrypoints: [join(root, "index.html")],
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
