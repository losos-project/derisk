# What this is

derisk, the desktop of LosOS Desktop (losos-project/desktop): a Wayland
compositor, its shell, login screen, portal and apps, in Rust. Read `README.md`
first; the documentation is in losos-project/desktop, under `docs/`.

# Code rules

These are LosOS's (dasmatus/losos), and CI holds every one of them: the
`code-rules` workflow and flake check run `bun nix/check-code.ts`, and the
`pr-rules` workflow reads each pull request.

1. No file over 200 lines, no function over 100. `nix/check-lines.ts` fails on
   a new long file and on any file in `nix/line-limit.json` that grows. Split
   by purpose, one job per file with a name that says it, then run
   `bun nix/check-lines.ts --update`.
2. Clippy's `all`, `pedantic`, `perf` and `too_many_lines` are denied through
   `cargo losos-rules --clippy`, never silenced by an `allow` or `expect`
   attribute.
3. `cargo losos-rules` holds the rest for Rust: every function a method
   (`main` and test code aside), no `const` or `static` (an enum instead), doc
   comments of five lines at most, no one-letter names, no `pub` fields, tests
   in their own files (a source file only declares `#[cfg(test)] mod tests;`),
   `[lints] workspace = true` in every member, and `#![no_std]` with `alloc`
   unless the crate's `[package.metadata.losos]` says why not. Only a crate
   that does nothing but call one C library may hold `unsafe` code, and names
   it there.
4. `nix/check-rules.ts` holds TypeScript to the same: short doc comments, enums
   instead of SCREAMING_CASE constants, no open fields of a class, tests in
   test files, and nothing from `node:` that Bun has itself. In every text file
   it refuses em dashes, links to an agent's session, and comments that silence
   a linter.
5. `nix/check-tree.ts`: no film, sound, office document, archive or disk image
   in the repository; one `Cargo.lock` and one `bun.lock`; no linter but Bun's
   and Cargo's; and a new dependency only with its reason under `why` in
   `nix/tree-rules.json`. A crate lists another one of the workspace only when
   its code uses it, and Cargo denies what no member takes from
   `[workspace.dependencies]`.
6. What was there before is listed in `nix/line-limit.json`,
   `nix/code-rules.json`, `nix/tree-rules.json`, `nix/cargo-rules.json` and
   `nix/rule-debt/`. Never add to a list or raise a number by hand:
   `nix/check-baselines.ts` compares each with main's. After a cleanup,
   `--update` writes the lower numbers down.
7. Conventional Commits. No `Co-Authored-By`, `Generated with` or session links
   in commits, pull requests or branch names.
8. A pull request follows `.github/pull_request_template.md`, every section
   filled, with a picture before and after of anything a person can see, or
   "No visible change." and why. Say what did not run. An attribution block,
   when one is required, is the first two lines. Try a draft with
   `bun .github/scripts/pr-rules.ts --file BODY.md "TITLE"`.

# Unfinished work

What is missing is a checklist in losos-project/desktop: `docs/not-done.md`, and
"What is missing" in `docs/derisk.md`. The pull request that finishes a point
ticks its box (`- [x]`) and leaves the point there. Tick only what a test, a CI
run or an installed system has shown to work, and say in the pull request which
one. What is done in part becomes two points, one ticked and one open. What a
pull request leaves undone gets an open box.

A point finished here is ticked there by the pull request that takes derisk's
change in, so name the point in your pull request.

# Before pushing

Run `cargo fmt --all`, `bun nix/check-code.ts`, `cargo losos-rules --clippy
--workspace --all-targets` and `nix flake check`. CI runs the same checks, and
they are not to be skipped. `nix develop` has the programs for all of them.
