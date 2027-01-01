{
  description = "derisk: an adaptive, agent-first Wayland desktop shell built on mcsapi";

  # The packages CI built, in desktop's Nix cache.
  # Nix checks each one against these keys, and asks before it uses this
  # unless --accept-flake-config is given. With fallback it builds a
  # package itself when the cache does not answer.
  nixConfig = {
    extra-substituters = [ "https://losos-desktop-ghcr-cache.onrender.com" ];
    extra-trusted-public-keys = [
      "losos-desktop-1:dyW7JUBM96cVu8Ai3qEe0iubFqvI00IcOqyocI2Row0="
      "losos-derisk-1:4TJVvrpDe+4R4ge+3xBp4sclapqt2p6WO2vPpwkONjs="
    ];
    fallback = true;
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The toolchain comes from nixpkgs (rustc there is newer than the
    # workspace's rust-version), so its binary cache covers rustc, clippy and
    # rust-analyzer. crane has no inputs of its own, so it needs no `follows`.
    # mcsapi is not an input: Cargo.lock pins its git revision and crane
    # vendors it from there.
    crane.url = "github:ipetkov/crane";
    # cargo losos-rules, the code rules and Clippy lints every repository of
    # LosOS has. Its modules are not used, so nor are the inputs they have.
    common = {
      url = "git+https://github.com/losos-project/common?shallow=1";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.disko.follows = "";
      inputs.impermanence.follows = "";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      common,
    }:
    let
      inherit (nixpkgs) lib;
      # Wayland only: Smithay is Linux-only.
      systems = [ "x86_64-linux" ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      perSystem =
        pkgs:
        let
          craneLib = import ./nix/crane.nix { inherit crane pkgs; };
          lososRules = common.packages.${pkgs.stdenv.hostPlatform.system}.cargo-losos-rules;
          libs = import ./nix/libs.nix { inherit pkgs; };
          inherit (libs) runtimeLibs;
          commonArgs = import ./nix/common-args.nix { inherit pkgs libs; };

          # The models derisk-redact reads screenshots with.
          ocrModels = import ./nix/ocr-models.nix { inherit pkgs; };
          testEnvironment = import ./nix/test-environment.nix { inherit pkgs ocrModels; };

          # The CI matrix (default and host).
          variants = {
            default = "";
            host = "--features derisk/host";
          };

          depsFor =
            profile: features:
            craneLib.buildDepsOnly (
              commonArgs
              // {
                pname = "derisk-workspace";
                CARGO_PROFILE = profile;
                cargoExtraArgs = "--locked --workspace ${features}";
              }
            );
          releaseDeps = depsFor "release" variants.host;

          variantChecks = import ./nix/variant-checks.nix {
            inherit
              pkgs
              craneLib
              commonArgs
              runtimeLibs
              testEnvironment
              lososRules
              variants
              depsFor
              ;
          };

          # Binaries find the GL, Wayland and X11 libraries they dlopen, and
          # libpwquality, which says whether a new password is good enough. A
          # link leads to another package, whose own build has done this.
          withRuntimeRpath = ''
            for bin in $out/bin/*; do
              [ -L "$bin" ] || patchelf --add-rpath ${
                lib.makeLibraryPath (runtimeLibs ++ [ pkgs.libpwquality ])
              } "$bin"
            done
          '';

          packages = rec {
            derisk = import ./nix/derisk.nix {
              inherit
                craneLib
                commonArgs
                releaseDeps
                derisk-gpui
                ocrModels
                ;
              postFixup = withRuntimeRpath;
            };
            derisk-gpui = import ./nix/derisk-gpui.nix {
              inherit pkgs craneLib commonArgs;
              postFixup = withRuntimeRpath;
            };
            derisk-terminal = import ./nix/derisk-terminal.nix {
              inherit craneLib commonArgs;
              postFixup = withRuntimeRpath;
            };
            derisk-agent = import ./nix/derisk-agent.nix {
              inherit pkgs craneLib commonArgs;
              postFixup = withRuntimeRpath;
            };
            # The interface font, for the Flatpaks and for LosOS Desktop.
            slop-sans = import ./nix/slop-sans { inherit pkgs; };
            # Uploads what is in legacyPackages.flatpakApps, below.
            losos-flatpak-publish = import ./packaging/flatpak/publish-script.nix { inherit pkgs; };
            default = derisk;
          };

          # derisk and its apps as Flatpaks. A set of them and not a package,
          # which `nix flake check` refuses under `packages`.
          # `nix build .#flatpakApps.<slug>` finds it here.
          legacyPackages.flatpakApps = import ./packaging/flatpak/apps.nix {
            inherit pkgs;
            src = self;
            inherit (packages)
              derisk
              derisk-gpui
              derisk-terminal
              derisk-agent
              slop-sans
              ;
          };

          devShell = craneLib.devShell {
            inherit (commonArgs) LD_LIBRARY_PATH;
            inputsFrom = [ releaseDeps ];
            packages = with pkgs; [
              rust-analyzer
              bun # nix/check-code.ts
              lososRules # cargo losos-rules
              python3 # scripts/showcase.py
              # Nested sessions launch these; the DRM/udev backend links the rest.
              foot
              libinput
              udev
              libdrm
              libgbm
              seatd
            ];
          };
        in
        {
          inherit packages legacyPackages;

          checks =
            variantChecks
            // {
              # Every code rule and the design rules (nix/check-code.ts).
              code-rules = import ./nix/code-rules.nix {
                inherit pkgs lososRules;
                src = self;
              };
              fmt = craneLib.cargoFmt {
                inherit (commonArgs) src pname version;
                cargoExtraArgs = "--all";
              };
            }
            // lib.mapAttrs' (name: lib.nameValuePair "package-${name}") (removeAttrs packages [ "default" ]);

          devShells = {
            default = devShell;
            # What CI runs cargo in: the tests also need what a machine with
            # a screen has.
            test = devShell.overrideAttrs (_: testEnvironment);
          };
        };

      all = forAllSystems perSystem;
    in
    {
      packages = lib.mapAttrs (_: s: s.packages) all;
      legacyPackages = lib.mapAttrs (_: s: s.legacyPackages) all;
      checks = lib.mapAttrs (_: s: s.checks) all;
      devShells = lib.mapAttrs (_: s: s.devShells) all;
    };
}
