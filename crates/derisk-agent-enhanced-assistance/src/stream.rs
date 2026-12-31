//! Reading steps out of a reply while the model is still writing it.

use serde_json::Value;

use crate::{parse::parse_steps, protocol::EnhancedAssistanceStep, screen::Screen};

/// A reply that comes in pieces.
pub(super) struct StepStream {
    screen: Screen,
    text: String,
    /// Where the steps not read yet begin, once the list has.
    unread: Option<usize>,
    /// Whether a step was read.
    given: bool,
}

impl StepStream {
    pub(super) fn new(screen: Screen) -> Self {
        Self {
            screen,
            text: String::new(),
            unread: None,
            given: false,
        }
    }

    /// Adds `piece`, and gives the steps it completes.
    pub(super) fn push(&mut self, piece: &str) -> Vec<EnhancedAssistanceStep> {
        self.text.push_str(piece);
        let mut steps = Vec::new();
        if piece.contains('}') {
            while let Some(step) = self.step() {
                steps.push(step);
            }
        }
        self.given |= !steps.is_empty();
        steps
    }

    /// The reply is over: gives the steps of one that is no plain list. One
    /// cut off after some steps is as good as those.
    pub(super) fn finish(self) -> Result<Vec<EnhancedAssistanceStep>, String> {
        if self.given {
            return Ok(Vec::new());
        }
        parse_steps(&self.text, self.screen)
    }

    fn step(&mut self) -> Option<EnhancedAssistanceStep> {
        let from = self.unread.or_else(|| self.list())?;
        self.unread = Some(from);
        let rest = self.text[from..].trim_start_matches([' ', '\n', '\r', '\t', ',']);
        if !rest.starts_with('{') {
            return None;
        }
        let begins = self.text.len() - rest.len();
        let mut values = serde_json::Deserializer::from_str(rest).into_iter::<Value>();
        let mut value = values.next()?.ok()?;
        self.unread = Some(begins + values.byte_offset());
        self.screen.place(&mut value);
        serde_json::from_value(value).ok()
    }

    /// Where the list of steps begins, in `[` or in `{"steps": [`.
    fn list(&self) -> Option<usize> {
        let text = self.text.trim_start();
        let inside = text.strip_prefix('[').or_else(|| {
            let key = text.strip_prefix('{')?.trim_start();
            let colon = key.strip_prefix("\"steps\"")?.trim_start();
            colon.strip_prefix(':')?.trim_start().strip_prefix('[')
        })?;
        Some(self.text.len() - inside.len())
    }
}

#[cfg(test)]
mod tests {
    use super::{Screen, StepStream};
    use crate::EnhancedAssistanceStep;

    const SCREEN: Screen = Screen {
        width: 2000,
        height: 1000,
    };

    #[test]
    fn a_step_is_there_as_soon_as_it_is_written() {
        let mut stream = StepStream::new(SCREEN);
        assert_eq!(stream.push("{\"steps\": [{\"step\":\"cli").len(), 0);
        let first = stream.push("ck\",\"x\":500,\"y\":10}, {\"st");
        let [EnhancedAssistanceStep::Click { x: 1000, y: 10, .. }] = first[..] else {
            panic!("{first:?}");
        };
        let rest = stream.push("ep\":\"overlay_clear\"},{\"step\":\"done\",\"summary\":\"}\"}]}");
        assert_eq!(rest.len(), 2);
        assert_eq!(stream.finish(), Ok(Vec::new()));
    }

    #[test]
    fn a_lone_step_is_read_at_the_end_and_a_list_cut_short_as_far_as_it_goes() {
        let mut lone = StepStream::new(SCREEN);
        assert_eq!(lone.push(r#"{"step":"overlay_clear"}"#).len(), 0);
        assert_eq!(
            lone.finish(),
            Ok(vec![EnhancedAssistanceStep::OverlayClear])
        );

        let mut cut = StepStream::new(SCREEN);
        assert_eq!(cut.push(r#"[{"step":"overlay_clear"},{"step":"#).len(), 1);
        assert_eq!(cut.finish(), Ok(Vec::new()));
        assert!(StepStream::new(SCREEN).finish().is_err());
    }
}
