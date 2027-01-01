# Slop Sans, the interface font: an Inter that draws a red line under stock
# English phrases by itself. LosOS's web interface has it too, from the same
# release. build.py puts the release's letters and rules in Inter, which has the
# weights, italics and rarer accents that the release lacks. Its passage scoring
# is left out, so the file holds nothing under the scorer's own licence. Both
# fonts are under the SIL Open Font License, kept beside it.
#
# LosOS Desktop installs it from here, for the whole system.
{ pkgs }:
let
  release = "5773ac559bea48bc2d12abc88c2ef1474c092f9d"; # 3.100
  fetch =
    file: hash:
    pkgs.fetchurl {
      url = "https://raw.githubusercontent.com/context-dot-dev/slopsans/${release}/dist/${file}";
      inherit hash;
    };
  font = fetch "SlopSans.ttf" "sha256-X0ldIM5T5pZ2uJwarKnkHNaKwS7yjDiK6/5DACxa7sQ=";
  licence = fetch "OFL.txt" "sha256-XdVI0xqF91bgHWPgDX+vHjJBA+0+kQL8u6vyzC223Tk=";
  inter = "${pkgs.inter}/share/fonts/truetype";
in
pkgs.runCommand "slop-sans-3.100"
  {
    nativeBuildInputs = [
      (pkgs.buildPackages.python3.withPackages (ps: [
        ps.fonttools
        ps.uharfbuzz
      ]))
    ];
    meta.license = pkgs.lib.licenses.ofl;
  }
  ''
    fonts=$out/share/fonts/truetype
    mkdir -p $fonts
    python3 ${./.}/build.py ${font} ${inter}/InterVariable.ttf ${inter}/InterVariable-Italic.ttf \
      $fonts/SlopSans.ttc
    python3 ${./.}/check.py ${font} $fonts/SlopSans.ttc
    install -Dm444 ${licence} $out/share/licenses/slop-sans/OFL.txt
  ''
