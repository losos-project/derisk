//! GPUI click-through annotation overlay and floating control pill for
//! real-time desktop computer use.

mod clamp;
mod place;
mod primitives;
mod state;
mod wire;

#[cfg(feature = "gpui")]
mod canvas;
#[cfg(feature = "gpui")]
mod drag;
#[cfg(feature = "gpui")]
mod pill;
#[cfg(feature = "gpui")]
mod shapes;
#[cfg(feature = "gpui")]
mod view;

pub use derisk_settings_model::{ActionSpeed, PillPlace};
pub use primitives::{EnhancedAssistanceMode, OverlayPrimitive, Rgba};
pub use state::{EnhancedAssistanceAction, EnhancedAssistanceUiState, PromptSource};
pub use wire::Wire;

#[cfg(feature = "gpui")]
pub use mcsapi_components_gpui::Assets;
#[cfg(feature = "gpui")]
pub use view::{EnhancedAssistanceOverlay, start};
