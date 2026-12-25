//! derisk Calculator: a keypad and an expression line with history.
//!
//! [`evaluate`] supports `+ - * / % ^`, parentheses, unary minus, the
//! constants `pi` and `e`, `ans` (the previous result), and the functions
//! `sqrt abs ln log sin cos tan asin acos atan floor ceil round`. Angles are
//! in radians.
//!
//! ```
//! assert_eq!(derisk_calculator::evaluate("2 + 3 * 4 ^ 2", 0.0), Ok(50.0));
//! assert_eq!(derisk_calculator::evaluate("-(ans - 1) / 2", 7.0), Ok(-3.0));
//! assert!(derisk_calculator::evaluate("1 / 0", 0.0).is_err());
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod parser;
mod token;

pub use parser::evaluate;

use derisk_nearest::Nearest;

/// Why an expression could not be evaluated.
#[derive(Clone, Debug, PartialEq, thiserror::Error, miette::Diagnostic)]
pub enum Error {
    /// A character that is not part of any token.
    #[error("unexpected `{0}`")]
    #[diagnostic(code(derisk_calculator::unexpected_char))]
    UnexpectedChar(char),
    /// The expression ended too early.
    #[error("incomplete expression")]
    #[diagnostic(code(derisk_calculator::unexpected_end))]
    UnexpectedEnd,
    /// A token in the wrong place.
    #[error("unexpected `{0}`")]
    #[diagnostic(code(derisk_calculator::unexpected_token))]
    UnexpectedToken(String),
    /// A name that is neither a constant nor a function.
    #[error("unknown name `{0}`")]
    #[diagnostic(code(derisk_calculator::unknown_name))]
    UnknownName(String),
    /// Division or remainder by zero.
    #[error("division by zero")]
    #[diagnostic(code(derisk_calculator::division_by_zero))]
    DivisionByZero,
    /// The result is not a finite number.
    #[error("result is not a finite number")]
    #[diagnostic(code(derisk_calculator::not_finite))]
    NotFinite,
}

/// Formats a result with up to 12 significant digits and no trailing zeros.
#[must_use]
pub fn format_number(value: f64) -> String {
    if value != 0.0 && !(1e-6..1e15).contains(&value.abs()) {
        return format!("{value:.6e}");
    }
    let integer_digits = if value.abs() < 1.0 {
        0
    } else {
        let zeros: usize = value.abs().log10().floor().nearest();
        zeros + 1
    };
    let digits = 12 - integer_digits.min(12);
    let text = format!("{value:.digits$}");
    let text = if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.')
    } else {
        &text
    };
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// The keypad, row by row, as `derisk-gpui` draws it.
pub const KEYS: [[&str; 5]; 5] = [
    ["C", "(", ")", "%", "⬅"],
    ["7", "8", "9", "÷", "√"],
    ["4", "5", "6", "×", "^"],
    ["1", "2", "3", "−", "pi"],
    ["0", ".", "ans", "+", "="],
];

/// The Calculator's state; `derisk-gpui` draws it.
#[derive(Debug, Default)]
pub struct CalculatorApp {
    /// The expression being typed.
    pub input: String,
    /// Evaluated expressions and results, oldest first.
    pub history: Vec<(String, f64)>,
    error: Option<Error>,
}

impl CalculatorApp {
    /// The previous result, or zero.
    #[must_use]
    pub fn ans(&self) -> f64 {
        self.history.last().map_or(0.0, |(_, value)| *value)
    }

    /// The error from the last [`CalculatorApp::submit`], if any.
    #[must_use]
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    /// Evaluates the input, records it, and replaces it with the result.
    pub fn submit(&mut self) {
        if self.input.trim().is_empty() {
            return;
        }
        match evaluate(&self.input, self.ans()) {
            Ok(value) => {
                self.history.push((std::mem::take(&mut self.input), value));
                self.input = format_number(value);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Applies one keypad key from [`KEYS`]: `C` clears, `⬅` deletes,
    /// `=` submits, `√` opens `sqrt(`, anything else is typed.
    pub fn press(&mut self, key: &str) {
        match key {
            "C" => {
                self.input.clear();
                self.error = None;
            }
            "⬅" => {
                self.input.pop();
            }
            "=" => self.submit(),
            "√" => self.input.push_str("sqrt("),
            key => self.input.push_str(key),
        }
    }
}
