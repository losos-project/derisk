//! `XF86_Display`: cycling connected monitors.
//!
//! The compositor is DRM master, and mcsapi has no command yet to enable
//! or disable outputs. The session still consumes the key so it does not
//! reach a window.

/// Would cycle connected displays. Does nothing until the compositor can.
pub fn cycle() {}
