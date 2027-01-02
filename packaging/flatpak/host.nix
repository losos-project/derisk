# What an app needs to run the computer's own programs from its sandbox: the
# shell its terminal opens, the tools Settings works with, the apps a
# session opens. Flatpak calls this talking to org.freedesktop.Flatpak, and
# it is as much access as a program outside a sandbox has.
{ pkgs }:

let
  # Everything derisk runs by name that is the computer's and not derisk's.
  # The sandbox's own programs come first on PATH, except xdg-open: the
  # sandbox's would open files outside the session that asked.
  tools = [
    "android-app-support"
    "bluetoothctl"
    "busctl"
    "cancel"
    "cargo"
    "claude"
    "dbus-update-activation-environment"
    "dconf"
    "derisk"
    "derisk-faces"
    "flatpak"
    "fprintd-delete"
    "fprintd-enroll"
    "fprintd-list"
    "fedora-app-support"
    "gh"
    "git"
    "homectl"
    "homeview-app-support"
    "ios-app-support"
    "ipados-app-support"
    "localectl"
    "loginctl"
    "losos-account"
    "losos-adblock"
    "losos-adblock-encrypted-dns"
    "losos-admin-call"
    "losos-backup"
    "losos-boxes"
    "losos-catalogues"
    "losos-files"
    "losos-machine"
    "losos-packages"
    "losos-router"
    "losos-schizo"
    "losos-secure-boot"
    "losos-shares"
    "losos-system"
    "losos-update-channel"
    "lp"
    "lpoptions"
    "lpq"
    "lpstat"
    "macos-app-support"
    "macos-arm64-app-support"
    "nix"
    "nmcli"
    "powerprofilesctl"
    "pw-record"
    "remote-viewer"
    "systemctl"
    "systemd-analyze"
    "systemd-run"
    "timedatectl"
    "tvos-app-support"
    "ubuntu-app-support"
    "userdbctl"
    "varlinkctl"
    "virt-viewer"
    "watchos-app-support"
    "waypipe"
    "windows-app-support"
    "wpctl"
  ];

  # `host-run COMMAND...` runs a command on the computer, and a link to it
  # named for a tool runs that tool. The command draws in the display this
  # program does, which a path names for both sides.
  run = pkgs.writeTextFile {
    name = "host-run";
    executable = true;
    text = ''
      #!/usr/bin/sh
      name=''${0##*/}
      [ "$name" = host-run ] || set -- "$name" "$@"
      # derisk's own programs are here, not there.
      own=$(PATH=/app/bin:''${DERISK_PROGRAMS-} command -v -- "$1")
      case $own in
        /*)
          shift
          exec "$own" "$@"
          ;;
      esac
      display=''${WAYLAND_DISPLAY:-wayland-0}
      case $display in /*) ;; *) display=$XDG_RUNTIME_DIR/$display ;; esac
      set -- "--env=WAYLAND_DISPLAY=$display" "$@"
      for name in LC_ALL TERM COLORTERM TERM_PROGRAM XCURSOR_THEME XCURSOR_SIZE; do
        eval "value=\''${$name-}"
        [ -z "$value" ] || set -- "--env=$name=$value" "$@"
      done
      exec flatpak-spawn --host --watch-bus "--directory=$PWD" "$@"
    '';
  };
in
{
  files = {
    "host/bin" = pkgs.runCommand "derisk-host-tools" { } ''
      mkdir $out
      for tool in ${toString tools}; do ln -s /app/bin/host-run $out/$tool; done
    '';
    "bin/host-run" = run;
    "bin/host-shell" = ./host-shell.py;
  };
  permissions."Session Bus Policy"."org.freedesktop.Flatpak" = "talk";
  # For the scripts of apps that have the files above.
  # Their temporary files are where the computer's programs find them too.
  path = ''
    export PATH=$PATH:/app/host/bin
    export TMPDIR=$XDG_RUNTIME_DIR/app/$FLATPAK_ID
  '';
  # The script that opens derisk-terminal with a shell of the computer's.
  terminal = package: ''
    terminal=${package}/bin/derisk-terminal
    if [ "''${1-}" = -e ]; then
      shift
      exec "$terminal" -e /app/bin/host-shell "$@"
    fi
    exec "$terminal" "$@" -e /app/bin/host-shell
  '';
}
