# crane's library, with GPUI and Zed fetched shallow.
#
# GPUI and the Zed crates beside it are git dependencies, and crane fetches a
# git dependency without a hash with every branch, tag and pull request ref of
# its repository, which for Zed is most of a gigabyte. Given the hash, crane
# takes the nixpkgs fetcher, which fetches the one pinned commit with depth 1.
# Moving the `rev` of one of them in Cargo.toml means taking its hash from the
# mismatch the build then reports.
{ crane, pkgs }:
let
  hashes = {
    "https://github.com/zed-industries/gpui" = "sha256-5zRpa7MdeFxwDaGclUTapL7G//3rwyglmeD4cBE36yo=";
    "https://github.com/zed-industries/zed" = "sha256-7LY1sjsd0YqokV/kcVJSh8OKAw1V596OCsrLgwAgJVw=";
  };
in
(crane.mkLib pkgs).overrideScope (
  _final: prev: {
    downloadCargoPackageFromGit =
      args:
      prev.downloadCargoPackageFromGit (
        args // pkgs.lib.optionalAttrs (hashes ? ${args.git}) { hash = hashes.${args.git}; }
      );
  }
)
