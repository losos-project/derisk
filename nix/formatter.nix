# `nix fmt`: nixfmt for the Nix files and rustfmt for the Rust ones.
{ pkgs }:
pkgs.treefmt.withConfig {
  runtimeInputs = [
    pkgs.nixfmt
    pkgs.rustfmt
  ];
  settings = {
    tree-root-file = "flake.nix";
    formatter.nixfmt = {
      command = "nixfmt";
      includes = [ "*.nix" ];
    };
    formatter.rustfmt = {
      command = "rustfmt";
      options = [
        "--edition"
        "2024"
      ];
      includes = [ "*.rs" ];
    };
  };
}
