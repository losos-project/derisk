// Copies the losos design system (admin-ui/design-system in dasmatus/losos,
// pinned as the flake's `losos` input) into ui/losos-ds, which is
// gitignored. A copy rather than a symlink, so its `react` imports resolve
// from ui/node_modules. The Nix build does the same from the store path.

const target = new URL("../losos-ds/", import.meta.url).pathname;
const flakeRoot = new URL("../../", import.meta.url).pathname;

const source =
  Bun.env.LOSOS_DS_SRC ??
  (await (async () => {
    const proc = Bun.spawn(["nix", "build", "--no-link", "--print-out-paths", `${flakeRoot}#losos-ds-src`], {
      stdout: "pipe",
      stderr: "inherit",
    });
    const out = (await new Response(proc.stdout).text()).trim();
    if ((await proc.exited) !== 0 || out === "") throw new Error("nix build .#losos-ds-src failed");
    return out;
  })());

await Bun.$`rm -rf ${target}`;
await Bun.$`cp -R ${source}/. ${target}`;
await Bun.$`chmod -R u+w ${target}`;
console.log(`losos-ds: ${source} -> ${target}`);
