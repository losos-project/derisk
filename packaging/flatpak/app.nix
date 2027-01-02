# mkApp: a program built by Nix as a Flatpak app on Flathub's
# org.freedesktop.Platform, or on LosOS's hardened copy of it.
#
# The program keeps the C library and the libraries it was built with, in
# /app/store (relocate.nix), so it is the same build as outside Flatpak.
# What only the runtime can have, the graphics drivers above all, it finds
# through the sandbox's own ld.so.cache, which the loader reads after the
# program's own libraries. That needs a C library no older than the
# runtime's.
#
# No AppStream data goes in: Flatpak then tells polkit the app's name instead
# of its ref when somebody removes it, and LosOS Desktop's rule for derisk's
# Flatpaks goes by the ref.
#
# The result is an ostree repository with the app in it, `repo`, the `ref` it
# has there, and the `tag` of its image (publish-script.nix).
{
  pkgs,
  # When the source last changed, in seconds since 1970. Flatpak refuses to go
  # back to an older build.
  time,
}:

let
  inherit (pkgs) lib;
  inherit
    (import ./relocate.nix {
      inherit pkgs;
      inherit (pkgs.callPackage ./glibc-fixed.nix { glibcs = [ pkgs.glibc ]; }) inPlace;
    })
    relocate
    ;

  runtime = {
    branch = "26.08";
    glibc = "2.44";
  };
  malloc = pkgs.callPackage ./hardened-malloc.nix { };
  drivers = "/usr/lib/x86_64-linux-gnu/GL";

  # Flatpak gives each app folders of its own for settings and data. derisk's
  # programs work with the person's, as far as the sandbox has them: the look
  # they chose, the settings the session reads, the trash.
  folders =
    permissions:
    let
      filesystems = permissions.Context.filesystems or "";
      all = lib.hasInfix "home;" filesystems || lib.hasInfix "host;" filesystems;
    in
    lib.concatStrings (
      lib.mapAttrsToList
        (name: folder: ''
          export "XDG_${name}_HOME=''${HOST_XDG_${name}_HOME:-$HOME/${folder}}"
        '')
        (
          {
            CONFIG = ".config";
          }
          // lib.optionalAttrs (all || lib.hasInfix "xdg-data/" filesystems) { DATA = ".local/share"; }
          // lib.optionalAttrs all {
            CACHE = ".cache";
            STATE = ".local/state";
          }
        )
    );

  metadata =
    appId: slug: permissions:
    pkgs.writeText "${slug}-metadata" (
      lib.generators.toINI { } (
        lib.recursiveUpdate {
          Application = {
            name = appId;
            runtime = "org.freedesktop.Platform/x86_64/${runtime.branch}";
            sdk = "org.freedesktop.Sdk/x86_64/${runtime.branch}";
            command = slug;
          };
          Context = {
            shared = "ipc;";
            sockets = "wayland;fallback-x11;";
            devices = "dri;";
            filesystems = "xdg-config/derisk:ro;";
          };
          # The hardened runtime sets LD_PRELOAD as well; this is for
          # Flathub's. The rest is where the loaders of graphics drivers
          # from Nix would look in /run/opengl-driver.
          Environment = {
            LD_PRELOAD = "/app/lib/libhardened_malloc.so";
            __EGL_VENDOR_LIBRARY_DIRS = "${drivers}/glvnd/egl_vendor.d";
            LIBGL_DRIVERS_PATH = "${drivers}/lib/dri";
            GBM_BACKENDS_PATH = "${drivers}/lib/gbm";
            VK_DRIVER_FILES = "${drivers}/vulkan/icd.d";
          };
        } permissions
      )
    );
in
{
  mkApp =
    {
      appId,
      # The command and the image's tag; the attribute in `flatpakApps`.
      slug,
      # The command's script, for the runtime's sh.
      script,
      # The packages the script runs programs of.
      roots,
      desktopFile,
      # The icon, unless the desktop file's is the name of one in Papirus.
      icon ? null,
      # Sections and keys of the app's metadata, over the ones above.
      permissions ? { },
      # Files to put under /app, by their path there.
      files ? { },
    }:
    assert lib.assertMsg (lib.versionAtLeast pkgs.glibc.version runtime.glibc)
      "the runtime's drivers need glibc ${runtime.glibc}";
    let
      closure = relocate {
        name = "${slug}-store";
        prefix = "/app";
        inherit roots;
        postBuild = ''
          for cache in $store/*-glibc-*/etc; do
            ln -s /etc/ld.so.cache "$cache/ld.so.cache"
          done
        '';
      };
    in
    pkgs.runCommand "flatpak-${slug}"
      {
        nativeBuildInputs = with pkgs; [
          flatpak
          ostree
        ];
        script = ''
          #!/usr/bin/sh
          ${folders permissions}
          ${script}
        '';
        passAsFile = [ "script" ];
      }
      ''
        export HOME=$TMPDIR XDG_CACHE_HOME=$TMPDIR/cache
        # Flatpak refuses an icon it cannot read.
        export GDK_PIXBUF_MODULE_FILE=$(echo ${pkgs.librsvg}/lib/gdk-pixbuf-2.0/*/loaders.cache)
        mkdir -p app/files $out/repo
        cp -a ${closure}/store app/files/store
        chmod -R u+w app/files
        sed 's|/nix/store/|/app/store/|g' $scriptPath > script
        install -Dm755 script app/files/bin/${slug}
        install -Dm755 -t app/files/lib ${malloc}/lib/libhardened_malloc.so
        ${lib.concatStrings (
          lib.mapAttrsToList (path: file: ''
            mkdir -p "app/files/$(dirname ${path})"
            cp -r --no-preserve=ownership ${file} app/files/${path}
            [ -L app/files/${path} ] || chmod -R u+w app/files/${path}
          '') files
        )}
        # The session leaves a Flatpak that is older than the image's copy.
        mkdir -p app/files/share/derisk
        echo ${toString time} > app/files/share/derisk/built
        ! [ -e app/files/share/metainfo ] && ! [ -e app/files/share/appdata ]
        cp ${metadata appId slug permissions} app/metadata

        # Flatpak runs an Exec line in the app; derisk's own go through
        # `derisk launch`, whose --action becomes the app's argument.
        entry=app/files/share/applications/${appId}.desktop
        mkdir -p "$(dirname $entry)"
        sed -E -e 's/^Exec=(derisk launch ${appId}|[^ ]+)( --action)?/Exec=${slug}/' \
          -e '/^TryExec=/d' ${desktopFile} > $entry
        icon=${if icon == null then "" else icon}
        if [ -z "$icon" ]; then
          name=$(sed -n '0,/^Icon=/s/^Icon=//p' $entry)
          for icon in ${pkgs.papirus-icon-theme}/share/icons/Papirus/{64x64/{apps,devices,places},24x24/actions}/$name.svg; do
            [ ! -e "$icon" ] || break
          done
        fi
        sed -i 's/^Icon=.*/Icon=${appId}/' $entry
        install -Dm644 "$(readlink -f "$icon")" \
          app/files/share/icons/hicolor/scalable/apps/${appId}.svg
        for file in applications/${appId}.desktop icons/hicolor/scalable/apps/${appId}.svg; do
          install -Dm644 app/files/share/$file app/export/share/$file
        done

        ostree init --mode=archive --repo=$out/repo
        flatpak build-export --disable-sandbox \
          --timestamp=$(date --iso-8601=seconds --utc --date=@${toString time}) \
          $out/repo app stable
        echo app/${appId}/x86_64/stable > $out/ref
        echo ${slug}-x86_64 > $out/tag
      '';
}
