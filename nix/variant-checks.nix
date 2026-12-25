# Clippy and the tests, once for each feature set the CI matrix builds.
{
  pkgs,
  craneLib,
  commonArgs,
  runtimeLibs,
  ocrModels,
  variants,
  depsFor,
}:
let
  inherit (pkgs) lib;

  # Clippy and the tests build with the dev profile, as the check job
  # does. Release is fat LTO with one codegen unit, and linking every
  # test binary that way, each carrying wasmtime for the palette's
  # plugins, beside the two packages' own links had the CI runner
  # shut down mid-build.
  deps = lib.mapAttrs (_: depsFor "dev") variants;
in
lib.concatMapAttrs (
  name: features:
  let
    args = commonArgs // {
      pname = "derisk-workspace";
      CARGO_PROFILE = "dev";
      cargoArtifacts = deps.${name};
      cargoExtraArgs = "--locked --workspace ${features}";
    };
  in
  {
    "clippy-${name}" = craneLib.cargoClippy (
      args
      // {
        cargoClippyExtraArgs = "--all-targets -- -D warnings";
      }
    );
    # With the OCR models, so derisk-redact's test reads a real
    # screenshot instead of skipping, and Mesa's software Vulkan
    # and a font, so derisk-skydive's test can draw its overlay.
    "test-${name}" = craneLib.cargoTest (
      args
      // {
        DERISK_OCR_MODELS = ocrModels;
        FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; };
        LD_LIBRARY_PATH = lib.makeLibraryPath (runtimeLibs ++ [ pkgs.vulkan-loader ]);
        VK_DRIVER_FILES = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.parsed.cpu.name}.json";
      }
    );
  }
) variants
