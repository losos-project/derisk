//! Live compositor requests (including Enhanced Assistance overlay/control) and event
//! line builders for IPC subscribers.

mod events;

use derisk_dialogs::Question;
use derisk_enhanced_assistance::{EnhancedAssistanceMode, OverlayPrimitive};
use serde::Deserialize;
use serde_json::Value;

pub use events::EventLine;

use super::live::{ElementAction, InputEvent, TreeNode};

/// Requests that need the compositor, answered only by a live session.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum LiveRequest {
    /// The accessibility tree of the chrome and visible windows.
    Tree {
        /// Only this window's part.
        #[serde(default)]
        window: Option<u64>,
        /// Without the secrets, as in a screenshot, to send it elsewhere.
        #[serde(default)]
        redact: bool,
    },
    /// Elements whose role and name match.
    Find {
        /// Role, such as `button`, `text_input` or `switch`.
        #[serde(default)]
        role: Option<String>,
        /// Part of the name.
        #[serde(default)]
        name: Option<String>,
        /// Only in this window.
        #[serde(default)]
        window: Option<u64>,
    },
    /// Perform an action on an element, as a screen reader would.
    Act {
        /// Element ID from `tree` or `find`.
        element: u64,
        /// What to do.
        action: ElementAction,
        /// New text for `set_value`.
        #[serde(default)]
        value: Option<String>,
    },
    /// A PNG of the screen, written to a private file, with secrets blacked out.
    Screenshot {
        /// Also return the PNG inline, base64-encoded.
        #[serde(default)]
        inline: bool,
        /// The widest that inline PNG may be, for a model that sees no more
        /// detail; the file keeps every pixel.
        #[serde(default)]
        fit: Option<u32>,
        /// Exclude the Enhanced Assistance overlay and agent cursor from the capture.
        /// Defaults to `true` while Enhanced Assistance is active.
        #[serde(default)]
        exclude_overlay: Option<bool>,
    },
    /// Inject pointer and keyboard input.
    Input {
        /// Events, applied in order.
        events: Vec<InputEvent>,
    },
    /// Publish accessibility nodes for a window drawn out of process.
    RegisterTree {
        /// The window the nodes belong to.
        window: u64,
        /// The nodes; those no other node lists as a child are its top.
        nodes: Vec<TreeNode>,
    },
    /// Ask the person for an app. The answer comes later, as an `answer`
    /// event, unless the connection closes before.
    Question {
        /// What to ask.
        question: Question,
    },
    /// Ask the person to pick one of `options`.
    Choose {
        /// What the choice is for.
        #[serde(default)]
        title: Option<String>,
        /// What to choose from, answered as given.
        options: Vec<String>,
    },
    /// The connected monitors: where each is and what it can show. With
    /// `settings`, they are laid out so first, for as long as it takes to
    /// see whether that works: it ends after some seconds unless the
    /// settings file says the same by then.
    Monitors {
        /// Lines of the settings file, of its `monitors` group.
        #[serde(default)]
        settings: Option<String>,
        /// The monitor that was dropped where it is, and goes beside the
        /// nearest one.
        #[serde(default)]
        moved: Option<String>,
        /// The last answer. The next one then waits until it is another,
        /// but for half a minute at most.
        #[serde(default)]
        seen: Option<Value>,
    },
    /// Something the person did on the top bar, which the GPUI bar sends.
    Press {
        /// What they did.
        press: derisk_bar::Press,
    },
    /// Activate Enhanced Assistance in `mode` (`act` or `guide`).
    EnhancedAssistanceStart {
        /// Operating mode (defaults to `act`).
        #[serde(default)]
        mode: EnhancedAssistanceMode,
    },
    /// Be Enhanced Assistance's agent: this connection hears the `enhanced_assistance_*` events and
    /// may use the desktop only while Enhanced Assistance runs, in `act` mode.
    EnhancedAssistanceSubscribe,
    /// Say in the control pill what Enhanced Assistance's agent is doing.
    EnhancedAssistanceStatus {
        /// The line to show.
        text: String,
        /// Whether the microphone is on, when the agent turned it off.
        #[serde(default)]
        listening: Option<bool>,
    },
    /// Ask the person in the control pill whether the agent may go on with
    /// `what`. A `enhanced_assistance_reviewed` event brings the answer.
    EnhancedAssistanceReview {
        /// What it wants to do, or nothing to take the question back.
        what: Option<String>,
    },
    /// Immediately stop an active Enhanced Assistance session and clear overlays.
    EnhancedAssistanceStop,
    /// Replace the click-through Enhanced Assistance overlay annotations.
    OverlaySet {
        /// Vector and text primitives to draw.
        primitives: Vec<OverlayPrimitive>,
    },
    /// Remove all Enhanced Assistance overlay annotations.
    OverlayClear,
}

impl LiveRequest {
    /// Whether `line` asks something that only the person answers, whenever
    /// they are back at the computer.
    #[must_use]
    pub fn waits_for_person(line: &str) -> bool {
        matches!(live_request(line), Some(Ok(Self::Question { .. })))
    }
}

/// Parses a [`LiveRequest`], if `line` is one.
#[must_use]
pub fn live_request(line: &str) -> Option<Result<LiveRequest, String>> {
    const LIVE: [&str; 17] = [
        "tree",
        "find",
        "act",
        "screenshot",
        "input",
        "register_tree",
        "question",
        "choose",
        "monitors",
        "press",
        "enhanced_assistance_start",
        "enhanced_assistance_subscribe",
        "enhanced_assistance_status",
        "enhanced_assistance_review",
        "enhanced_assistance_stop",
        "overlay_set",
        "overlay_clear",
    ];

    let method = serde_json::from_str::<Value>(line)
        .ok()?
        .get("method")?
        .as_str()?
        .to_owned();
    LIVE.contains(&method.as_str())
        .then(|| serde_json::from_str::<LiveRequest>(line).map_err(|e| format!("bad request: {e}")))
}
