//! Which typed text reads like an address to open.

/// The address `text` names, if it reads like one: a URL with a scheme
/// derisk opens, `localhost` with an optional port and path, or a host name
/// with a dot and a top-level domain of letters.
#[must_use]
pub fn address(text: &str) -> Option<String> {
    if text.is_empty() || text.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return (text.len() > lower.find("://")? + 3).then(|| text.to_owned());
    }
    let host_port = text.split(['/', '?', '#']).next()?;
    let host = host_port.split(':').next()?;
    if let Some(port) = host_port
        .strip_prefix(host)
        .and_then(|p| p.strip_prefix(':'))
        && !(1..=5).contains(&port.len()) | !port.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    if host.eq_ignore_ascii_case("localhost") {
        return Some(format!("http://{text}"));
    }
    let labels: Vec<&str> = host.split('.').collect();
    let valid = labels.len() >= 2
        && labels
            .iter()
            .all(|l| !l.is_empty() && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        && labels
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()));
    valid.then(|| format!("https://{text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_recognised() {
        assert_eq!(
            address("example.com").as_deref(),
            Some("https://example.com")
        );
        assert_eq!(
            address("localhost:8080/x").as_deref(),
            Some("http://localhost:8080/x")
        );
        assert_eq!(address("HTTP://a.b").as_deref(), Some("HTTP://a.b"));
        for not in [
            "files",
            "open firefox",
            "v1.2",
            "a.b:port",
            "notes.txt2",
            "https://",
        ] {
            assert_eq!(address(not), None, "{not}");
        }
    }
}
