# Clippy and the tests, once for each feature set the CI matrix builds.
{
  pkgs,
  craneLib,
  commonArgs,
  runtimeLibs,
  testEnvironment,
  lososRules,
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
    "clippy-${name}" = craneLib.mkCargoDerivation (
      args
      // {
        pnameSuffix = "-clippy";
        nativeBuildInputs = args.nativeBuildInputs ++ [
          pkgs.clippy
          lososRules
        ];
        buildPhaseCargoCommand = "cargo losos-rules --clippy --profile dev --locked --workspace ${features} --all-targets";
      }
    );
    "test-${name}" = craneLib.cargoTest (
      args
      // testEnvironment
      // {
        LD_LIBRARY_PATH = lib.makeLibraryPath (runtimeLibs ++ [ pkgs.vulkan-loader ]);
        # A home that is there, as a person's is: the builder's
        # /homeless-shelter is not, and Files' `~` opens it.
        preCheck = ''
          export HOME=$(mktemp -d)
        '';
      }
    );
  }
) variants
