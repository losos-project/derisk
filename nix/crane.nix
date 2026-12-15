# crane's library, with Zed fetched shallow.
#
# Zed (GPUI) is a git dependency, and crane fetches a git dependency without
# a hash with every branch, tag and pull request ref of its repository, which
# for Zed is most of a gigabyte. Given the hash, crane takes the nixpkgs
# fetcher, which fetches the one pinned commit with depth 1. Moving the `rev`
# of the zed-industries/zed dependencies in Cargo.toml means taking this hash
# from the mismatch the build then reports.
{ crane, pkgs }:
(crane.mkLib pkgs).overrideScope (
  _final: prev: {
    downloadCargoPackageFromGit =
      args:
      prev.downloadCargoPackageFromGit (
        args
        // pkgs.lib.optionalAttrs (args.git == "https://github.com/zed-industries/zed") {
          hash = "sha256-qllXMPGCBVKY14MwcClqGEVAB36nJY+3/CF2MBe2IRw=";
        }
      );
  }
)
