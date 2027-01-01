# What the tests find through the environment, in the Nix checks and in the
# shell CI runs cargo in.
{ pkgs, ocrModels }:
{
  # The OCR models, so derisk-redact's test reads a real screenshot instead
  # of skipping.
  DERISK_OCR_MODELS = ocrModels;
  # The time zones, which Nix's sandbox has none of, so derisk-calendar's tests
  # can read a calendar in Bratislava.
  TZDIR = "${pkgs.tzdata}/share/zoneinfo";
  # A font and Mesa's software Vulkan, which draws on the processor, so
  # derisk-enhanced-assistance's test can draw its overlay without a graphics card.
  FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts ]; };
  VK_DRIVER_FILES = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.parsed.cpu.name}.json";
}
