//! Where a screenshot may show secrets, for `derisk_redact` to black out.

use derisk_nearest::Nearest;
use mcsapi::WindowId;
use mcsapi_compositor::{a11y::Snapshot, accesskit::Role};

/// Parts of the app IDs of password managers and authenticators, whose
/// windows a redacted screenshot shows black: everything in them is a
/// secret, and much of it (a TOTP code, a short password) looks like
/// nothing to a pattern.
const SECRET_APPS: &[&str] = &[
    "keepass",
    "bitwarden",
    "1password",
    "enpass",
    "keeweb",
    "proton.pass",
    "org.gnome.seahorse",
    "org.gnome.world.secrets",
    "passwordsafe",
    "kwalletmanager",
    "com.belmoussaoui.authenticator",
    "org.gnome.authenticator",
    "keysmith",
];

/// Whether `app_id` is a password manager's or an authenticator's.
#[must_use]
pub fn secret_app(app_id: &str) -> bool {
    let app_id = app_id.to_ascii_lowercase();
    SECRET_APPS.iter().any(|part| app_id.contains(part))
}

/// What the accessibility tree says about where secrets are on screen, in
/// logical coordinates: password fields and password managers' windows are
/// black whatever they show, and every other element's text is checked for
/// secrets with the screen's. `app_id` names a window's app.
pub fn redaction_hints(
    snapshot: &Snapshot,
    app_id: impl Fn(WindowId) -> Option<String>,
) -> Vec<derisk_redact::Hint> {
    use derisk_redact::{Hint, Kind};
    let mut hints = Vec::new();
    for e in &snapshot.elements {
        let Some(rect) = e.bounds.and_then(logical_rect) else {
            continue;
        };
        if e.role == Role::PasswordInput {
            hints.push(Hint::Secret {
                rect,
                kind: Kind::Password,
            });
        } else if e.role == Role::Window {
            // A window's name is its title, which OCR reads in the title
            // bar where it is; checked against the whole window it would
            // black out everything in it.
            if e.window.and_then(&app_id).is_some_and(|a| secret_app(&a)) {
                hints.push(Hint::Secret {
                    rect,
                    kind: Kind::Window,
                });
            }
        } else {
            let text = [Some(e.name.as_str()), e.value.as_deref()]
                .into_iter()
                .flatten()
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join("\n");
            if !text.is_empty() {
                hints.push(Hint::Text { rect, text });
            }
        }
    }
    hints
}

/// `hints` in logical coordinates moved to a screenshot's pixels, `scale`
/// pixels to the logical unit, rounded outwards.
#[must_use]
pub fn scale_hints(hints: Vec<derisk_redact::Hint>, scale: f64) -> Vec<derisk_redact::Hint> {
    use derisk_redact::{Hint, Rect};
    let scale_rect = |r: Rect| {
        let x = (f64::from(r.x) * scale).floor();
        let y = (f64::from(r.y) * scale).floor();
        let right = (f64::from(r.x + r.width) * scale).ceil();
        let bottom = (f64::from(r.y + r.height) * scale).ceil();
        Rect {
            x: x.nearest(),
            y: y.nearest(),
            width: (right - x).nearest(),
            height: (bottom - y).nearest(),
        }
    };
    hints
        .into_iter()
        .map(|hint| match hint {
            Hint::Secret { rect, kind } => Hint::Secret {
                rect: scale_rect(rect),
                kind,
            },
            Hint::Text { rect, text } => Hint::Text {
                rect: scale_rect(rect),
                text,
            },
        })
        .collect()
}

/// An element's bounds as a redaction rectangle, cut to what is right of
/// and below the output's corner; `None` when nothing of it is.
fn logical_rect(b: mcsapi::Geometry) -> Option<derisk_redact::Rect> {
    let on_screen = |at: i32| at.max(0).unsigned_abs();
    let (x, y) = (on_screen(b.loc.x), on_screen(b.loc.y));
    let right = on_screen(b.loc.x + b.size.w);
    let bottom = on_screen(b.loc.y + b.size.h);
    (right > x && bottom > y).then(|| derisk_redact::Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    })
}

#[cfg(test)]
mod tests;
