//! The values of a `.desktop` file: strings, lists and command lines.

/// Unescapes a string value (`\s`, `\n`, `\t`, `\r`, `\\`).
pub(super) fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            // An escaped backslash, or one with nothing after it.
            Some('\\') | None => out.push('\\'),
            // Other backslashes belong to the value (for example Exec
            // quoting) and are kept.
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    out
}

/// Splits a list value (`a;b;c;`), honoring `\;`.
pub(super) fn list(value: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(';') => current.push(';'),
                Some(other) => {
                    current.push('\\');
                    current.push(other);
                }
                None => {}
            },
            ';' => items.push(unescape(&std::mem::take(&mut current))),
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        items.push(unescape(&current));
    }
    items.retain(|i| !i.is_empty());
    items
}

/// Splits an `Exec` line into arguments and drops field codes.
///
/// Arguments may be double-quoted, with `\"`, `` \` ``, `\$` and `\\`
/// escapes inside quotes. File and URL codes (`%f %F %u %U`) are dropped
/// because the palette launches without files; `%c` becomes the name,
/// `%i` becomes `--icon <icon>`, and `%%` a literal `%`. Returns an empty
/// list for a malformed line.
#[must_use]
pub fn exec_argv(exec: &str, name: &str, icon: &str) -> Vec<String> {
    // Values are string-unescaped first, then split.
    let exec = unescape(exec);
    let mut args: Vec<(String, bool)> = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut in_word = false;
    let mut arg_quoted = false;
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        if quoted {
            match c {
                '"' => quoted = false,
                '\\' => match chars.next() {
                    Some(e @ ('"' | '`' | '$' | '\\')) => current.push(e),
                    Some(other) => {
                        current.push('\\');
                        current.push(other);
                    }
                    None => return Vec::new(),
                },
                _ => current.push(c),
            }
            continue;
        }
        match c {
            ' ' | '\t' => {
                if in_word {
                    args.push((std::mem::take(&mut current), arg_quoted));
                    in_word = false;
                    arg_quoted = false;
                }
            }
            '"' => {
                // Field codes are not allowed in quoted arguments, so those
                // are kept literally.
                quoted = true;
                in_word = true;
                arg_quoted = true;
            }
            _ => {
                current.push(c);
                in_word = true;
            }
        }
    }
    if quoted {
        return Vec::new();
    }
    if in_word {
        args.push((current, arg_quoted));
    }

    let mut out = Vec::new();
    for (arg, quoted) in args {
        if quoted {
            out.push(arg);
            continue;
        }
        match arg.as_str() {
            "%f" | "%F" | "%u" | "%U" | "%d" | "%D" | "%n" | "%N" | "%v" | "%m" | "%k" => {}
            "%i" => {
                if !icon.is_empty() {
                    out.push("--icon".to_owned());
                    out.push(icon.to_owned());
                }
            }
            _ => {
                let mut expanded = String::new();
                let mut chars = arg.chars();
                while let Some(c) = chars.next() {
                    if c != '%' {
                        expanded.push(c);
                        continue;
                    }
                    match chars.next() {
                        Some('%') => expanded.push('%'),
                        Some('c') => expanded.push_str(name),
                        // Other codes inside an argument expand to nothing.
                        _ => {}
                    }
                }
                if !expanded.is_empty() {
                    out.push(expanded);
                }
            }
        }
    }
    out
}
