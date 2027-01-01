# What the Flatpaks carry of Papirus and of the file types: an app in its
# sandbox sees no icon theme of the system. Each is a set of files for mkApp.
{ pkgs }:

let
  papirus = "${pkgs.papirus-icon-theme}/share/icons/Papirus";
in
rec {
  # The icons the Store draws for the apps of other systems.
  icons."share/icons/Papirus/64x64/apps" = pkgs.runCommand "papirus-apps" { } ''
    cp -rL ${papirus}/64x64/apps $out
  '';
  # The other systems' logos.
  logos."share/icons/Papirus/64x64/apps" = pkgs.runCommand "papirus-logos" { } ''
    mkdir $out
    cp -L ${papirus}/64x64/apps/distributor-logo-* $out
  '';
  # What Files draws beside places, drives, network shares and folders of apps,
  # and on its tools.
  symbols."share/icons/Papirus/16x16/symbolic" = pkgs.runCommand "papirus-symbols" { } ''
    mkdir -p $out/categories $out/apps
    cd ${papirus}/16x16/symbolic
    cp -rL places devices actions $out
    cp -L categories/applications-all-symbolic.svg $out/categories
    cp -L apps/utilities-terminal-symbolic.svg $out/apps
  '';
  # The icons of files and folders, and which files have which. Every app that
  # shows a file has them.
  types."share/icons/Papirus/16x16/mimetypes" = pkgs.runCommand "papirus-types" { } ''
    cp -rL ${papirus}/16x16/mimetypes $out
  '';
  types."share/icons/Papirus/16x16/places" = pkgs.runCommand "papirus-folder" { } ''
    mkdir $out
    cp -L ${papirus}/16x16/places/folder.svg $out
  '';
  types."share/mime" = mimeTypes;
  mimeTypes = pkgs.runCommand "mime-types" { } ''
    mkdir $out
    cp ${pkgs.shared-mime-info}/share/mime/{globs2,icons,generic-icons,subclasses,aliases} $out
  '';
}
