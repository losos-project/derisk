# The shell to build and try derisk in (`nix develop`).
{
  pkgs,
  craneLib,
  commonArgs,
  releaseDeps,
  lososRules,
}:
craneLib.devShell {
  inherit (commonArgs) LD_LIBRARY_PATH;
  inputsFrom = [ releaseDeps ];
  # The icons LosOS Desktop has, so that an app started here looks
  # as it does there.
  shellHook = ''
    export XDG_DATA_DIRS="${pkgs.papirus-icon-theme}/share:''${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
  '';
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
}
