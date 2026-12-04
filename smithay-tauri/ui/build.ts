// Bundles the shell into dist/, which tauri::generate_context! embeds into
// the smithay-tauri binary.

const outdir = new URL("./dist/", import.meta.url).pathname;
await Bun.$`rm -rf ${outdir}`;
const result = await Bun.build({
  entrypoints: [new URL("./shell/index.html", import.meta.url).pathname],
  outdir,
  minify: true,
  // React's production build: without it the bundle carries the dev checks.
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
});
if (!result.success) {
  for (const log of result.logs) console.error(log);
  process.exit(1);
}
let total = 0;
for (const out of result.outputs) {
  total += out.size;
  console.log(`${out.path.replace(outdir, "dist/")}  ${out.size} B`);
}
console.log(`total ${total} B`);
