{
  description = "derisk: an adaptive, agent-first Wayland desktop shell built on mcsapi";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The toolchain comes from nixpkgs (rustc there is newer than the
    # workspace's rust-version), so its binary cache covers rustc, clippy and
    # rust-analyzer. crane has no inputs of its own, so it needs no `follows`.
    # mcsapi is not an input: Cargo.lock pins its git revision and crane
    # vendors it from there.
    crane.url = "github:ipetkov/crane";
    # The losos design system (admin-ui/design-system: losos-ds' React
    # components, tokens.css and losos.css), which the Tauri Store's pages
    # are built from. Sources only, pinned in flake.lock; `nix flake update
    # losos` moves it. Shallow: the history is not needed.
    losos = {
      url = "git+https://github.com/dasmatus/losos?shallow=1";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      losos,
    }:
    let
      inherit (nixpkgs) lib;
      # Wayland only: Smithay is Linux-only.
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      perSystem =
        pkgs:
        let
          craneLib = crane.mkLib pkgs;

          # Cargo sources plus runtime and test data.
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./crates/derisk/data
              ./crates/derisk-portal/data
              ./crates/derisk-apps/data
              # The store's AppStream fixture, which its tests include_str!.
              ./crates/derisk-store/tests/data
              # The Agent's built-in skills, which it include_str!s.
              ./crates/derisk-agent/skills
              # The screenshot derisk-redact's OCR test redacts.
              ./crates/derisk-redact/tests/data
              (lib.fileset.fileFilter (f: f.hasExt "rs" || f.name == "Cargo.toml") ./crates)
              # The palette's and the overview's plugins, which
              # derisk-plugin's build script compiles to WebAssembly, and the
              # interfaces they are built against.
              (lib.fileset.fileFilter (f: f.hasExt "rs" || f.name == "Cargo.toml") ./plugins)
              ./crates/derisk-plugin/wit
              # libfacedetection's C++ source, built into the privacy
              # display's face counter.
              ./crates/libfacedetection-sys/vendor
            ];
          };

          # ocrs' two models, with which derisk-redact reads a screenshot's
          # text to black out its secrets: one finds the words, the other
          # reads each line. ocrs publishes them at unversioned URLs, so the
          # hashes are the pin. derisk finds them in share/derisk/ocr beside
          # its bin; the tests, in $DERISK_OCR_MODELS.
          ocrModels = pkgs.linkFarm "ocrs-models" [
            {
              name = "text-detection.onnx";
              path = pkgs.fetchurl {
                url = "https://ocrs-models.s3-accelerate.amazonaws.com/text-detection.onnx";
                hash = "sha256-qReyPb2VJLRl336SJkGz/ymBYj303tWgI0AE7y/ufP4=";
              };
            }
            {
              name = "text-recognition.onnx";
              path = pkgs.fetchurl {
                url = "https://ocrs-models.s3-accelerate.amazonaws.com/text-recognition.onnx";
                hash = "sha256-hsFFwu25bIyu1bHruPRNcGQIkiIRRRwwnGJRV91gYcU=";
              };
            }
          ];

          # Linked at build time by Smithay and eframe.
          buildLibs = with pkgs; [
            libxkbcommon
            wayland
            libGL
            # The lock screen authenticates through PAM.
            linux-pam
            # mcsapi-compositor's bare-seat backend: libinput for input, udev
            # to find the GPU, GBM and libdrm for scanout, libseat for the
            # seat itself.
            libinput
            udev
            libgbm
            libdrm
            seatd
            # derisk-machines talks to libvirt through its own C library.
            libvirt
          ];

          # dlopen'd at run time by winit, Smithay's EGL renderer and eframe.
          runtimeLibs = with pkgs; [
            libGL
            libxkbcommon
            wayland
            libx11
            libxcursor
            libxi
            libxrandr
            libxcb
          ];

          commonArgs = {
            inherit src;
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
            buildInputs = buildLibs;
            LD_LIBRARY_PATH = lib.makeLibraryPath runtimeLibs;
            # The checks build with the dev profile (below); without debug
            # info its test binaries are a fraction of the disk and memory.
            CARGO_PROFILE_DEV_DEBUG = "0";
          };

          # The CI matrix (default and host) plus the apps' preview window.
          variants = {
            default = "";
            host = "--features derisk/host,derisk-apps/preview";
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
          # Clippy and the tests build with the dev profile, as the check job
          # does. Release is fat LTO with one codegen unit, and linking every
          # test binary that way, each carrying wasmtime for the palette's
          # plugins, beside the two packages' own links had the CI runner
          # shut down mid-build.
          deps = lib.mapAttrs (_: depsFor "dev") variants;
          releaseDeps = depsFor "release" variants.host;

          variantChecks = lib.concatMapAttrs (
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
              # screenshot instead of skipping.
              "test-${name}" = craneLib.cargoTest (args // { DERISK_OCR_MODELS = ocrModels; });
            }
          ) variants;

          # Binaries find the GL, Wayland and X11 libraries they dlopen.
          withRuntimeRpath = ''
            for bin in $out/bin/*; do
              patchelf --add-rpath ${lib.makeLibraryPath runtimeLibs} "$bin"
            done
          '';

          packages = rec {
            derisk = craneLib.buildPackage (
              commonArgs
              // {
                pname = "derisk";
                cargoArtifacts = releaseDeps;
                # derisk-faces: the privacy display's face counter, which the
                # session runs from PATH beside derisk.
                cargoExtraArgs = "--locked -p derisk -p derisk-portal -p derisk-faces --features derisk/host";
                doCheck = false;
                postInstall = ''
                  install -Dm644 -t $out/share/systemd/user crates/derisk/data/systemd/user/* crates/derisk-portal/data/systemd/user/*
                  # The OCR models redacted screenshots are read with, where
                  # derisk looks: share/derisk/ocr beside its bin.
                  install -Dm644 -t $out/share/derisk/ocr ${ocrModels}/*
                  # Run this build's derisk, not whichever one is on the manager's PATH.
                  substituteInPlace $out/share/systemd/user/derisk-agent.service \
                    --replace-fail "ExecStart=derisk " "ExecStart=$out/bin/derisk "
                  # The portal backend: xdg-desktop-portal finds derisk.portal and the
                  # portals.conf under share/, and D-Bus needs an absolute Exec=.
                  install -Dm644 -t $out/share/xdg-desktop-portal/portals crates/derisk-portal/data/portal/derisk.portal
                  install -Dm644 -t $out/share/xdg-desktop-portal crates/derisk-portal/data/portal/derisk-portals.conf
                  install -Dm644 -t $out/share/dbus-1/services crates/derisk-portal/data/dbus-1/services/*
                  substituteInPlace $out/share/dbus-1/services/org.freedesktop.impl.portal.desktop.derisk.service \
                    --replace-fail "Exec=xdg-desktop-portal-derisk" "Exec=$out/bin/xdg-desktop-portal-derisk"
                  substituteInPlace $out/share/systemd/user/xdg-desktop-portal-derisk.service \
                    --replace-fail "ExecStart=xdg-desktop-portal-derisk" "ExecStart=$out/bin/xdg-desktop-portal-derisk"
                '';
                postFixup = withRuntimeRpath;
                meta.mainProgram = "derisk";
              }
            );
            derisk-preview = craneLib.buildPackage (
              commonArgs
              // {
                pname = "derisk-preview";
                cargoArtifacts = releaseDeps;
                cargoExtraArgs = "--locked -p derisk-apps --features preview --bin derisk-preview";
                doCheck = false;
                postFixup = withRuntimeRpath;
                meta.mainProgram = "derisk-preview";
              }
            );
            default = derisk;
            inherit losos-ds-src;
          };

          # Only the design system out of the losos tree, so the pages'
          # build does not depend on the rest of it.
          losos-ds-src = pkgs.runCommand "losos-ds-src" { } ''
            mkdir -p $out/react
            cp ${losos}/admin-ui/design-system/tokens.css ${losos}/admin-ui/design-system/losos.css $out/
            cp -R ${losos}/admin-ui/design-system/react/src $out/react/src
          '';
        in
        {
          inherit packages;

          checks =
            variantChecks
            // {
              fmt = craneLib.cargoFmt {
                inherit (commonArgs) src pname version;
                cargoExtraArgs = "--all";
              };
            }
            // lib.mapAttrs' (name: lib.nameValuePair "package-${name}") (
              removeAttrs packages [
                "default"
                "losos-ds-src"
              ]
            );

          devShells.default = craneLib.devShell {
            inherit (commonArgs) LD_LIBRARY_PATH;
            inputsFrom = [ releaseDeps ];
            # The Store's pages letter themselves in Inter, the theme's
            # default sans (mcsapi-theme Fonts::default).
            INTER_FONT = "${pkgs.inter}/share/fonts/truetype/InterVariable.ttf";
            packages = with pkgs; [
              rust-analyzer
              python3 # scripts/showcase.py
              inter
              # Nested sessions launch these; the DRM/udev backend links the rest.
              foot
              libinput
              udev
              libdrm
              libgbm
              seatd
            ];
          };

          formatter = pkgs.treefmt.withConfig {
            runtimeInputs = [
              pkgs.nixfmt
              pkgs.rustfmt
            ];
            settings = {
              tree-root-file = "flake.nix";
              formatter.nixfmt = {
                command = "nixfmt";
                includes = [ "*.nix" ];
              };
              formatter.rustfmt = {
                command = "rustfmt";
                options = [
                  "--edition"
                  "2024"
                ];
                includes = [ "*.rs" ];
              };
            };
          };
        };

      all = forAllSystems perSystem;
    in
    {
      packages = lib.mapAttrs (_: s: s.packages) all;
      checks = lib.mapAttrs (_: s: s.checks) all;
      devShells = lib.mapAttrs (_: s: s.devShells) all;
      formatter = lib.mapAttrs (_: s: s.formatter) all;
    };
}
