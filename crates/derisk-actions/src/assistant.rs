//! The built-in assistant: turns short natural-language requests into
//! [`Action`]s. External LLM agents use the same actions through IPC.

mod clause;
mod words;

use crate::action::Action;
use clause::Clause;

/// A request clause the assistant did not understand.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error, miette::Diagnostic)]
#[error("I don't know how to \"{0}\"")]
#[diagnostic(code(crate::assistant::not_understood))]
pub struct NotUnderstood(pub String);

/// Interprets a request such as "open firefox and snap it left, then go to
/// workspace 2". Clauses are split on `,`, `;`, "and" and "then".
///
/// # Errors
/// A clause is not one the assistant knows, or there is none.
pub fn interpret(text: &str) -> Result<Vec<Action>, NotUnderstood> {
    let normalized = text
        .replace([',', ';'], " | ")
        .split_whitespace()
        .map(|w| match w.to_lowercase().as_str() {
            "and" | "then" | "&" => "|".to_owned(),
            _ => w.to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" ");
    let actions: Vec<Action> = normalized
        .split('|')
        .map(str::trim)
        .filter(|c| !c.is_empty())
        .map(Clause::parse)
        .collect::<Result<_, _>>()?;
    if actions.is_empty() {
        return Err(NotUnderstood(text.trim().to_owned()));
    }
    Ok(actions)
}
