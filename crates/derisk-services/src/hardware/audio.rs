//! Volume and mute on the default sink and source, through `wpctl`.

use super::{Change, Hardware, run_argv};

const SINK: &str = "@DEFAULT_AUDIO_SINK@";
const SOURCE: &str = "@DEFAULT_AUDIO_SOURCE@";

/// `wpctl` arguments for a volume or mute key.
#[must_use]
pub fn volume_argv(action: Hardware) -> Option<Vec<String>> {
    let argv = match action {
        Hardware::Volume { down: true } => vec!["wpctl", "set-volume", SINK, "5%-"],
        Hardware::Volume { down: false } => {
            vec!["wpctl", "set-volume", "-l", "1.0", SINK, "5%+"]
        }
        Hardware::Mute => vec!["wpctl", "set-mute", SINK, "toggle"],
        Hardware::MicMute => vec!["wpctl", "set-mute", SOURCE, "toggle"],
        _ => return None,
    };
    Some(argv.into_iter().map(str::to_owned).collect())
}

pub(super) fn apply(action: Hardware) -> Result<Option<Change>, String> {
    let argv = volume_argv(action).ok_or("not an audio key")?;
    run_argv(&argv)?;
    let device = if action == Hardware::MicMute {
        SOURCE
    } else {
        SINK
    };
    let said = run_argv(&["wpctl", "get-volume", device].map(str::to_owned))?;
    Ok(Change::heard(action, &said))
}
