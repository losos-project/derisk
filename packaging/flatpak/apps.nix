# derisk's apps as Flatpaks (app.nix), one attribute for each. The whole
# desktop is one more, shell.nix.
#
# The core apps are one binary, derisk-gpui, which opens the app it is named
# for, with derisk's own .desktop files (crates/derisk-apps/data). The portal
# backend is not an app: a computer's portal looks for it among the
# computer's own files, where no Flatpak can put it.
{
  pkgs,
  src,
  derisk,
  derisk-gpui,
  derisk-terminal,
  derisk-agent,
  slop-sans,
}:

let
  inherit (pkgs) lib;
  inherit
    (import ./app.nix {
      inherit pkgs;
      time = src.lastModified;
    })
    mkApp
    ;
  host = import ./host.nix { inherit pkgs; };

  # The interface font, Inter for a theme that names it, and the terminal's
  # with its icons.
  fonts = {
    "share/fonts/slop-sans" = "${slop-sans}/share/fonts/truetype";
    "share/fonts/inter" = "${pkgs.inter}/share/fonts/truetype";
  };
  monospace = {
    "share/fonts/hack" = "${pkgs.nerd-fonts.hack}/share/fonts/truetype";
  };

  # Every file, also on drives and memory cards, or those of the person. In
  # xdg-run/derisk the session answers, and xdg-run/losos-router has the files
  # of the computer's other systems.
  files.Context.filesystems = "host;xdg-run/derisk;xdg-run/losos-router;";
  # And which of the computer's own drives LosOS has open.
  drives.Context.filesystems = files.Context.filesystems + "/run/losos-files-drives:ro;";
  home.Context.filesystems = "home;xdg-run/derisk;";
  # For what shows or runs machines: org.losos.Machines, which keeps them and
  # asks polkit about each caller, and what every account may read of them.
  keeper = "/var/lib/losos-machine-definitions:ro;/run/losos-machines:ro;/run/losos-machine-screens;";
  machines = bus [ "org.losos.Machines" ] // {
    Context.filesystems = home.Context.filesystems + keeper;
  };
  network.Context.shared = "ipc;network;";
  bus = names: { "System Bus Policy" = lib.genAttrs names (_: "talk"); };
  merge = lib.foldl' lib.recursiveUpdate { };

  # A core app that stays in its sandbox.
  core = coreWith { };
  coreWith =
    extra: name: permissions:
    mkApp {
      appId = "org.derisk.${name}";
      slug = "derisk-${name}";
      script = ''exec ${derisk-gpui}/bin/derisk-gpui org.derisk.${name} "$@"'';
      roots = [ derisk-gpui ];
      desktopFile = "${src}/crates/derisk-apps/data/org.derisk.${name}.desktop";
      files = fonts // extra;
      permissions = merge permissions;
    };

  inherit (import ./icons.nix { inherit pkgs; })
    icons
    logos
    symbols
    types
    mimeTypes
    ;

  # A core app that works with the computer's own tools (host.nix).
  system =
    files: name: permissions:
    mkApp {
      appId = "org.derisk.${name}";
      slug = "derisk-${name}";
      script = ''
        ${host.path}
        exec ${derisk-gpui}/bin/derisk-gpui org.derisk.${name} "$@"
      '';
      roots = [ derisk-gpui ];
      desktopFile = "${src}/crates/derisk-apps/data/org.derisk.${name}.desktop";
      files = fonts // host.files // files;
      permissions = merge ([ host.permissions ] ++ permissions);
    };
in
{
  derisk-shell = import ./shell.nix {
    inherit
      pkgs
      mkApp
      host
      derisk
      derisk-terminal
      derisk-agent
      src
      keeper
      mimeTypes
      ;
    fonts = fonts // monospace;
    permissions = merge [
      host.permissions
      machines
      network
    ];
  };

  derisk-calculator = core "calculator" [ ];
  derisk-editor = coreWith types "editor" [ files ];
  derisk-viewer = coreWith types "viewer" [ files ];
  # A sandbox has its own processes, and only those are listed.
  derisk-monitor = coreWith symbols "monitor" [ ];

  derisk-files = system (logos // symbols // types) "files" [ drives ];
  derisk-settings = system symbols "settings" [
    # The names of the computer's parts, for the About page.
    { Context.filesystems = home.Context.filesystems + "/run/udev:ro;"; }
    network
    (bus [
      "org.freedesktop.home1"
      "org.freedesktop.hostname1"
      "org.freedesktop.login1"
      "org.freedesktop.NetworkManager"
      "org.freedesktop.timedate1"
    ])
  ];
  derisk-store = system (icons // symbols // types) "store" [
    network
    {
      Context.filesystems = lib.concatStrings [
        # A .flatpakref or .flatpakrepo can be anywhere.
        "host:ro;"
        "/var/lib/flatpak:ro;"
        "xdg-data/flatpak:ro;"
        "xdg-config/derisk:ro;"
        # The lists and icons of other systems' apps, and what the phone has.
        "/var/lib/losos-catalogues:ro;"
        "xdg-cache/losos-catalogues:ro;"
        "xdg-data/android-app-support:ro;"
      ];
    }
  ];
  derisk-machines = system symbols "machines" [ machines ];
  derisk-compatibility = system (logos // symbols) "compatibility" [ machines ];

  derisk-terminal = mkApp {
    appId = "org.derisk.terminal";
    slug = "derisk-terminal";
    script = host.terminal derisk-terminal;
    roots = [ derisk-terminal ];
    desktopFile = ./org.derisk.terminal.desktop;
    files = fonts // monospace // host.files;
    permissions = merge [
      host.permissions
      files
    ];
  };

  derisk-agent = mkApp {
    appId = "org.derisk.agent";
    slug = "derisk-agent";
    script = ''
      ${host.path}
      exec ${derisk-agent}/bin/derisk-agent "$@"
    '';
    roots = [ derisk-agent ];
    desktopFile = "${src}/crates/derisk-agent/data/org.derisk.agent.desktop";
    files = fonts // symbols // host.files // types;
    permissions = merge [
      host.permissions
      files
      network
    ];
  };
}
