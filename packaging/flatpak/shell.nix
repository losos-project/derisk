# The whole derisk desktop as one Flatpak, org.derisk.Shell: the session with
# its bars, the core apps, the terminal, the Agent, the icons and the fonts,
# in a window of the desktop it is started from.
#
# The computer's own apps are listed in it too, and run on the computer
# (host.nix) with their windows in the session. For that the session's
# socket has to be where both sides see it: the folder of the app under
# XDG_RUNTIME_DIR, which Flatpak shares at one path.
#
# In a window, locking the screen is left to the desktop around it, as there
# is no PAM in a sandbox that could unlock it
# (crates/derisk-session/src/idle.rs).
#
# An operating system can also start derisk from the installed files as its
# own desktop, outside the sandbox, as LosOS Desktop does: with the folder
# `files` mounted at /app, the programs in /app/system/bin are its login
# screen, session, lock screen and portal backend. They use the computer's
# PAM modules and graphics drivers, which need a C library no older than the
# one they were built with; /app/system/glibc says which version is here.
{
  pkgs,
  mkApp,
  host,
  derisk,
  derisk-terminal,
  derisk-agent,
  src,
  fonts,
  permissions,
  keeper,
  mimeTypes,
}:

let
  inherit (pkgs) lib;

  terminal = pkgs.writeTextFile {
    name = "derisk-terminal";
    executable = true;
    text = "#!/usr/bin/sh\n${host.terminal derisk-terminal}";
  };
  programs = pkgs.runCommand "derisk-shell-programs" { } ''
    mkdir $out
    ln -s ${terminal} $out/derisk-terminal
    ln -s ${derisk-agent}/bin/derisk-agent $out/derisk-agent
    ln -s ${pkgs.poppler-utils}/bin/pdftotext $out/pdftotext
    ln -s ${pkgs.waypipe}/bin/waypipe $out/waypipe
  '';
  # The links lead where the store is in the Flatpak (relocate.nix).
  system = pkgs.runCommand "derisk-system-programs" { } ''
    mkdir -p $out/bin
    for program in derisk derisk-gpui xdg-desktop-portal-derisk; do
      [ -x ${derisk}/bin/$program ]
      ln -s ${lib.replaceStrings [ "/nix/store/" ] [ "/app/store/" ] "${derisk}"}/bin/$program $out/bin/
    done
    echo ${pkgs.glibc.version} > $out/glibc
  '';
in
mkApp {
  appId = "org.derisk.Shell";
  slug = "derisk-shell";
  script = ''
    outer=$XDG_RUNTIME_DIR
    inner=$outer/app/$FLATPAK_ID
    case ''${WAYLAND_DISPLAY-} in
      "" | /*) ;;
      *) export WAYLAND_DISPLAY=$outer/$WAYLAND_DISPLAY ;;
    esac
    for socket in bus pulse pipewire-0; do
      [ ! -e "$outer/$socket" ] || ln -sfn "$outer/$socket" "$inner/$socket"
    done
    export XDG_RUNTIME_DIR=$inner

    share=/app/share
    for dir in "$HOME/.local/share" "$HOME/.local/share/flatpak/exports/share" \
      /var/lib/flatpak/exports/share /run/host/share /run/host/usr/local/share \
      /run/host/usr/share; do
      share=$share:$dir
    done
    export XDG_DATA_DIRS=$share:/usr/share
    export DERISK_HOST_RUN=/app/bin/host-run
    export XCURSOR_THEME=phinger-cursors-light XCURSOR_PATH=/app/share/icons
    export DERISK_PROGRAMS=${programs}
    export PATH=/app/open:/app/bin:$DERISK_PROGRAMS:$PATH:/app/host/bin
    exec ${derisk}/bin/derisk session "$@"
  '';
  roots = [
    derisk
    programs
  ];
  desktopFile = pkgs.writeText "org.derisk.Shell.desktop" ''
    [Desktop Entry]
    Type=Application
    Name=derisk
    GenericName=Desktop
    Comment=The derisk desktop, in a window
    Icon=user-desktop
    Exec=derisk-shell
    Categories=System;
    NotShowIn=derisk;
  '';
  files =
    fonts
    // host.files
    // {
      inherit system;
      "share/applications/org.derisk.terminal.desktop" = ./org.derisk.terminal.desktop;
      "share/applications/org.derisk.agent.desktop" =
        "${src}/crates/derisk-agent/data/org.derisk.agent.desktop";
      "open/xdg-open" = pkgs.runCommand "xdg-open" { } "ln -s /app/bin/host-run $out";
      "share/mime" = mimeTypes;
      "share/icons/Papirus" = "${pkgs.papirus-icon-theme}/share/icons/Papirus";
      "share/icons/Papirus-Dark" = "${pkgs.papirus-icon-theme}/share/icons/Papirus-Dark";
      "share/icons/Papirus-Light" = "${pkgs.papirus-icon-theme}/share/icons/Papirus-Light";
      "share/icons/phinger-cursors-light" = "${pkgs.phinger-cursors}/share/icons/phinger-cursors-light";
      "share/icons/phinger-cursors-dark" = "${pkgs.phinger-cursors}/share/icons/phinger-cursors-dark";
    };
  permissions = lib.recursiveUpdate permissions {
    Context = {
      sockets = "wayland;fallback-x11;pulseaudio;";
      # The camera, for the privacy display that counts faces.
      devices = "all;";
      filesystems = "host;/var/lib/flatpak:ro;xdg-run/pipewire-0;${keeper}";
    };
    "Session Bus Policy" = {
      "org.freedesktop.Notifications" = "talk";
      "org.mpris.MediaPlayer2.*" = "talk";
    };
    "System Bus Policy" = lib.genAttrs [
      "net.hadess.PowerProfiles"
      "org.bluez"
      "org.freedesktop.home1"
      "org.freedesktop.hostname1"
      "org.freedesktop.login1"
      "org.freedesktop.NetworkManager"
      "org.freedesktop.timedate1"
      "org.freedesktop.UPower"
    ] (_: "talk");
  };
}
