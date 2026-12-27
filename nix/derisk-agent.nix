# derisk-agent, a build of its own so its Flatpak has the same binary
# the image ships (packaging/flatpak/apps.nix). GPUI's X11 libraries and
# rustls's aws-lc, as in derisk-gpui.nix.
{
  pkgs,
  craneLib,
  commonArgs,
  postFixup,
}:
craneLib.buildPackage (
  commonArgs
  // {
    pname = "derisk-agent";
    cargoExtraArgs = "--locked -p derisk-agent";
    buildInputs = commonArgs.buildInputs ++ [
      pkgs.libxcb
      pkgs.libx11
      pkgs.aws-lc
    ];
    doCheck = false;
    inherit postFixup;
    meta.mainProgram = "derisk-agent";
  }
)
