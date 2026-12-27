# derisk-terminal, a build of its own so its Flatpak has the same binary
# the image ships (packaging/flatpak/apps.nix).
{
  craneLib,
  commonArgs,
  postFixup,
}:
craneLib.buildPackage (
  commonArgs
  // {
    pname = "derisk-terminal";
    cargoExtraArgs = "--locked -p derisk-terminal";
    doCheck = false;
    inherit postFixup;
    meta.mainProgram = "derisk-terminal";
  }
)
