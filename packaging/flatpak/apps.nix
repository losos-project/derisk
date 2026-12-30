# derisk and its core apps as Flatpaks on the Platform runtime
# (export.nix says how a Nix tree becomes an app commit;
# scripts/flatpak-build.sh builds these and uploads them to the LosOS
# remote, ghcr.io/losos-project/derisk/flatpak, beside the desktop's).
#
# The core apps are one binary, derisk-gpui, which opens the app it is
# named for, so each app here is that binary behind a launcher named for
# the app, with derisk's own .desktop file (crates/derisk-apps/data)
# rewritten from `derisk launch` to the launcher. The portal backend
# (xdg-desktop-portal-derisk) is not an app and has no Flatpak: a portal
# backend is the session's, installed with the session.
{
  pkgs,
  src,
  derisk,
  deriskGpui,
  deriskTerminal,
  deriskAgent,
}:

let
  inherit (import ./export.nix { inherit pkgs; }) mkApp;

  wayland = [
    "--socket=wayland"
    "--socket=fallback-x11"
    "--share=ipc"
    "--device=dri"
  ];

  gpuiApp =
    id: slug: name: summary: extra:
    mkApp {
      appId = id;
      inherit slug name summary;
      payload = deriskGpui;
      command = slug;
      launchers.${slug} = ''exec /app/bin/derisk-gpui ${id} "$@"'';
      desktopSource = "${src}/crates/derisk-apps/data/${id}.desktop";
      finishArgs = wayland ++ extra;
      license = "GPL-3.0-only";
      homepage = "https://github.com/losos-project/derisk";
    };

  # The core apps that run machines and other systems.
  machineApp =
    name: title: summary:
    gpuiApp "org.derisk.${name}" "derisk-${name}" title summary machines;

  machines = [
    "--device=kvm"
    "--share=network"
    "--filesystem=home"
    "--system-talk-name=org.libvirt.XX"
    "--talk-name=org.freedesktop.Notifications"
  ];
in
{
  # derisk itself: the compositor session, nested. What --execute drives
  # through the host's systemd user manager stays the host session's.
  derisk-shell = mkApp {
    appId = "org.derisk.Shell";
    slug = "derisk-shell";
    payload = derisk;
    command = "derisk-shell";
    launchers.derisk-shell = ''exec /app/bin/derisk session "$@"'';
    name = "derisk";
    summary = "The derisk desktop session, nested in your compositor";
    license = "GPL-3.0-only";
    homepage = "https://github.com/losos-project/derisk";
    finishArgs = wayland ++ [
      "--device=kvm"
      "--share=network"
      "--filesystem=home"
      "--filesystem=xdg-run/derisk"
      "--own-name=org.freedesktop.Notifications"
      "--own-name=org.freedesktop.ScreenSaver"
      "--system-talk-name=org.freedesktop.login1"
      "--system-talk-name=org.freedesktop.home1"
      "--system-talk-name=org.freedesktop.timedate1"
      "--system-talk-name=org.freedesktop.hostname1"
      "--system-talk-name=org.libvirt.XX"
    ];
    desktop.categories = "System;";
  };

  derisk-files = gpuiApp "org.derisk.files" "derisk-files" "Files" "Browse, copy, rename, and trash files" [
    "--filesystem=home"
    "--talk-name=org.freedesktop.FileManager1"
    "--talk-name=org.freedesktop.Trash"
    "--talk-name=org.freedesktop.Notifications"
  ];
  derisk-settings =
    gpuiApp "org.derisk.settings" "derisk-settings" "Settings"
      "Appearance, wallpaper, network, users, privacy, power and updates" [
        "--filesystem=home"
        "--share=network"
        "--system-talk-name=org.freedesktop.home1"
        "--system-talk-name=org.freedesktop.timedate1"
        "--system-talk-name=org.freedesktop.hostname1"
        "--system-talk-name=org.freedesktop.login1"
        "--system-talk-name=org.freedesktop.NetworkManager"
        "--talk-name=org.freedesktop.Notifications"
      ];
  derisk-editor =
    gpuiApp "org.derisk.editor" "derisk-editor" "Text Editor" "Edit plain-text files" [
      "--filesystem=home"
    ];
  derisk-viewer =
    gpuiApp "org.derisk.viewer" "derisk-viewer" "Image Viewer" "Look at screenshots, photos and other pictures" [
      "--filesystem=home"
    ];
  derisk-calculator =
    gpuiApp "org.derisk.calculator" "derisk-calculator" "Calculator" "Arithmetic and scientific functions" [ ];
  derisk-monitor =
    gpuiApp "org.derisk.monitor" "derisk-monitor" "System Monitor" "CPU, memory, and running processes" [
      "--filesystem=/proc:ro"
    ];
  derisk-store = gpuiApp "org.derisk.store" "derisk-store" "Store" "Find, install and update apps from Flathub" [
    "--share=network"
    "--system-talk-name=org.freedesktop.Flatpak.SystemHelper"
    "--talk-name=org.freedesktop.Flatpak"
  ];
  derisk-machines = machineApp "machines" "Machines" "Make, start and stop the machines apps run in";
  derisk-android = machineApp "android" "Android" "Your own Pixel, and its apps in windows of their own";
  derisk-windows = machineApp "windows" "Windows" "Your own Windows, and its apps in windows of their own";
  derisk-macos = machineApp "macos" "macOS" "Your own macOS, and its apps in windows of their own";
  derisk-ios = machineApp "ios" "iOS" "Your own iOS, without a virtual machine";
  derisk-ipados = machineApp "ipados" "iPadOS" "Your own iPadOS, without a virtual machine";
  derisk-watchos = machineApp "watchos" "watchOS" "Your own watchOS, without a virtual machine";

  derisk-terminal = mkApp {
    appId = "org.derisk.terminal";
    slug = "derisk-terminal";
    payload = deriskTerminal;
    command = "derisk-terminal";
    name = "Terminal";
    summary = "Use the command line";
    license = "GPL-3.0-only";
    homepage = "https://github.com/losos-project/derisk";
    finishArgs = wayland ++ [ "--filesystem=home" ];
    desktop.categories = "System;TerminalEmulator;";
  };

  derisk-agent = mkApp {
    appId = "org.derisk.agent";
    slug = "derisk-agent";
    payload = deriskAgent;
    command = "derisk-agent";
    name = "Agent";
    summary = "Build apps, change the desktop and run routines with an agent";
    license = "GPL-3.0-only";
    homepage = "https://github.com/losos-project/derisk";
    finishArgs = wayland ++ [
      "--share=network"
      "--filesystem=home"
      "--filesystem=xdg-run/derisk"
    ];
    desktop.categories = "Development;Utility;";
  };
}
