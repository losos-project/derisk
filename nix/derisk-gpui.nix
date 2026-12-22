# What draws the core apps, the login and lock screens, the installer and the
# first-boot setup. A build of its own: cargo would unify the features the
# portal and GPUI want of ashpd, which refuses both at once.
{
  pkgs,
  craneLib,
  commonArgs,
  postFixup,
}:
craneLib.buildPackage (
  commonArgs
  // {
    pname = "derisk-gpui";
    cargoExtraArgs = "--locked -p derisk-gpui --features derisk-gpui/gpui";
    buildInputs = commonArgs.buildInputs ++ [
      pkgs.libxcb
      pkgs.libx11
    ];
    doCheck = false;
    inherit postFixup;
    meta.mainProgram = "derisk-gpui";
  }
)
