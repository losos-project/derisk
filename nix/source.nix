# What the crates are built from: Cargo sources plus runtime and test data.
{ lib }:
lib.fileset.toSource {
  root = ../.;
  fileset = lib.fileset.unions [
    ../Cargo.toml
    ../Cargo.lock
    # The names clippy lets doc comments write without backticks.
    ../clippy.toml
    ../crates/derisk/data
    ../crates/derisk-portal/data
    ../crates/derisk-apps/data
    # The store's AppStream fixture, which its tests include_str!.
    ../crates/derisk-store/tests/data
    # Its drawing for the top bar.
    ../crates/derisk-store/data
    # The Agent's built-in skills, which it include_str!s.
    ../crates/derisk-agent-core/skills
    # The page Settings prints as a test, which it include_bytes!s.
    ../crates/derisk-system-settings/data
    # The screenshot derisk-redact's OCR test redacts.
    ../crates/derisk-redact/tests/data
    (lib.fileset.fileFilter (f: f.hasExt "rs" || f.hasExt "webp" || f.name == "Cargo.toml") ../crates)
    # The palette's and the overview's plugins, which
    # derisk-plugin's build script compiles to WebAssembly, and the
    # interfaces they are built against.
    (lib.fileset.fileFilter (f: f.hasExt "rs" || f.name == "Cargo.toml") ../plugins)
    ../crates/derisk-plugin/wit
    # The translations, which derisk-words builds in.
    (lib.fileset.fileFilter (f: f.hasExt "toml") ../locales)
    # libfacedetection's C++ source, built into the privacy
    # display's face counter.
    ../crates/libfacedetection-sys/vendor
  ];
}
