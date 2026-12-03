import { expect, test } from "bun:test";

// Needs ui/losos-ds (bun run link-ds, or the Nix build's copy).
test("the shell bundles into an index.html and a script that renders the shell", async () => {
  const outdir = `${Bun.env.TMPDIR ?? "/tmp"}/st-build-${process.pid}`;
  const result = await Bun.build({
    entrypoints: [new URL("../shell/index.html", import.meta.url).pathname],
    outdir,
    minify: true,
  });
  expect(result.logs.filter((l) => l.level === "error")).toEqual([]);
  expect(result.success).toBe(true);
  const names = result.outputs.map((o) => o.path.slice(outdir.length + 1));
  expect(names).toContain("index.html");
  const js = result.outputs.filter((o) => o.path.endsWith(".js"));
  expect(js.length).toBeGreaterThan(0);
  const source = (await Promise.all(js.map((o) => o.text()))).join("");
  expect(source).toContain("smithay-tauri-shell");
  expect(source).toContain("plugin:smithay-tauri|");
  const css = result.outputs.filter((o) => o.path.endsWith(".css"));
  const styles = (await Promise.all(css.map((o) => o.text()))).join("");
  expect(styles).toContain("--ls-accent");
  await Bun.$`rm -rf ${outdir}`;
});
