# Compatibility's sandbox reaches every program its pages run by name
# (host.nix). One left out is only missed once a person presses its button,
# which a copy of the app outside a sandbox would not show.
{ pkgs, src }:

let
  host = import ./host.nix { inherit pkgs; };
in
pkgs.runCommand "derisk-host-tools-check" { } ''
  guests=${src}/crates/derisk-guests/src
  tr -d ' \n' < $guests/worker/obey.rs | grep -oE 'ran\("[^"]+"' | cut -d'"' -f2 > programs
  grep -oE '"[a-z0-9-]+-app-support"' $guests/guest.rs | tr -d '"' >> programs
  grep -qx systemctl programs
  while read -r program; do
    [ -L ${host.files."host/bin"}/"$program" ] || missing="''${missing-} $program"
  done < programs
  if [ -n "''${missing-}" ]; then
    echo "not in packaging/flatpak/host.nix:$missing" >&2
    exit 1
  fi
  touch $out
''
