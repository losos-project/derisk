# The `derisk` package: the shell with its host, the portal backend, and the
# units, portal files and models they need.
{
  craneLib,
  commonArgs,
  releaseDeps,
  derisk-gpui,
  ocrModels,
  postFixup,
}:
craneLib.buildPackage (
  commonArgs
  // {
    pname = "derisk";
    cargoArtifacts = releaseDeps;
    # derisk-faces: the privacy display's face counter, which the
    # session runs from PATH beside derisk.
    cargoExtraArgs = "--locked -p derisk -p derisk-portal -p derisk-faces --features derisk/host";
    doCheck = false;
    postInstall = ''
      # derisk looks for it beside its own executable.
      ln -s ${derisk-gpui}/bin/derisk-gpui $out/bin/derisk-gpui
      install -Dm644 -t $out/share/systemd/user crates/derisk/data/systemd/user/* crates/derisk-portal/data/systemd/user/*
      # The OCR models redacted screenshots are read with, where
      # derisk looks: share/derisk/ocr beside its bin.
      install -Dm644 -t $out/share/derisk/ocr ${ocrModels}/*
      # The top bar's drawing of app updates, for LosOS's own updates of them.
      install -Dm644 -t $out/share/derisk/indicators crates/derisk-store/data/app-updates.svg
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
    inherit postFixup;
    meta.mainProgram = "derisk";
  }
)
