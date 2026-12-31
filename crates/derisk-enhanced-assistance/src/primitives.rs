//! Shared Enhanced Assistance modes and overlay annotation primitives.

use serde::{Deserialize, Serialize};

/// Whether Enhanced Assistance may inject pointer/keyboard input or only draw guidance.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnhancedAssistanceMode {
    /// Drives the desktop with synthetic input and a visible agent cursor.
    #[default]
    Act,
    /// Renders overlay annotations only and blocks synthetic input injection.
    Guide,
}

/// An 8-bit RGBA colour for overlay annotations and text cards.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Rgba {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    #[serde(default = "opaque")]
    pub a: u8,
}

const fn opaque() -> u8 {
    255
}

impl Rgba {
    /// Creates an RGBA colour.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Default cyan accent colour for highlights and rings.
    #[must_use]
    pub const fn accent() -> Self {
        Self::new(14, 165, 233, 235)
    }

    /// Default dark card surface colour.
    #[must_use]
    pub const fn surface() -> Self {
        Self::new(15, 23, 42, 235)
    }

    /// Packs this colour as a big-endian `0xRRGGBBAA` integer.
    #[must_use]
    pub const fn to_u32(self) -> u32 {
        u32::from_be_bytes([self.r, self.g, self.b, self.a])
    }

    /// Default light card text colour.
    #[must_use]
    pub const fn text() -> Self {
        Self::new(248, 250, 252, 255)
    }
}

/// One vector or text annotation drawn on the click-through overlay canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OverlayPrimitive {
    /// A pulsing ring or circle around a point of interest.
    Circle {
        /// Centre X in logical output pixels.
        x: f32,
        /// Centre Y in logical output pixels.
        y: f32,
        /// Circle radius in logical pixels.
        radius: f32,
        /// Optional stroke colour.
        #[serde(default)]
        color: Option<Rgba>,
        /// Optional short label placed near the circle.
        #[serde(default)]
        label: Option<String>,
    },
    /// A rounded highlight frame over a widget or area.
    RectHighlight {
        /// Left edge X.
        x: f32,
        /// Top edge Y.
        y: f32,
        /// Width in logical pixels.
        width: f32,
        /// Height in logical pixels.
        height: f32,
        /// Optional stroke colour.
        #[serde(default)]
        color: Option<Rgba>,
        /// Optional short label placed above the rectangle.
        #[serde(default)]
        label: Option<String>,
    },
    /// A pointer arrow from one screen point to another.
    Arrow {
        /// Start X.
        from_x: f32,
        /// Start Y.
        from_y: f32,
        /// Target X.
        to_x: f32,
        /// Target Y.
        to_y: f32,
        /// Optional colour.
        #[serde(default)]
        color: Option<Rgba>,
        /// Optional label near the start of the arrow.
        #[serde(default)]
        label: Option<String>,
    },
    /// Dims the screen outside the named rectangle to focus attention.
    Spotlight {
        /// Cutout left edge X.
        x: f32,
        /// Cutout top edge Y.
        y: f32,
        /// Cutout width.
        width: f32,
        /// Cutout height.
        height: f32,
        /// Dimming opacity (0..=255), defaulting to 140.
        #[serde(default)]
        dim_alpha: Option<u8>,
    },
    /// An on-screen text card with customizable colours.
    TextCard {
        /// Left edge X.
        x: f32,
        /// Top edge Y.
        y: f32,
        /// Message body.
        text: String,
        /// Optional background colour.
        #[serde(default)]
        bg: Option<Rgba>,
        /// Optional foreground text colour.
        #[serde(default)]
        fg: Option<Rgba>,
        /// Optional maximum width in logical pixels.
        #[serde(default)]
        max_width: Option<f32>,
    },
}
