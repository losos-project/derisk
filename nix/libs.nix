# The system libraries derisk links and the ones it opens at run time.
{ pkgs }:
{
  # Linked at build time by Smithay and GPUI.
  buildLibs = with pkgs; [
    libxkbcommon
    wayland
    libGL
    # The lock screen authenticates through PAM.
    linux-pam
    # The compositor's bare-seat backend.
    libinput
    udev
    libgbm
    libdrm
    seatd
    fontconfig
    freetype
    # GPUI's X11 side, which a whole app links.
    libxcb
  ];

  # dlopen'd at run time by winit, Smithay's EGL renderer and GPUI.
  runtimeLibs = with pkgs; [
    libGL
    libxkbcommon
    wayland
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
    fontconfig
    vulkan-loader
  ];
}
