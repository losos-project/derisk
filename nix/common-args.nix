# What every build of the workspace shares, whichever crates it is for.
{ pkgs, libs }:
{
  src = import ./source.nix { inherit (pkgs) lib; };
  strictDeps = true;
  pname = "derisk-workspace";
  version = "0.1.0";
  nativeBuildInputs = [
    pkgs.pkg-config
    # nixpkgs' rustc carries wasm32-unknown-unknown's std, for the
    # palette plugins, but links it with lld from PATH rather than
    # a bundled rust-lld.
    pkgs.lld
    # libfacedetection-sys generates its bindings with bindgen,
    # which needs libclang and the C++ headers' paths.
    pkgs.rustPlatform.bindgenHook
  ];
  buildInputs = libs.buildLibs;
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath libs.runtimeLibs;
  # The checks build with the dev profile (variant-checks.nix); without debug
  # info its test binaries are a fraction of the disk and memory.
  CARGO_PROFILE_DEV_DEBUG = "0";
}
