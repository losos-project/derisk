use super::*;

/// RFC 6238's SHA-1 test key.
fn rfc() -> Secret {
    Secret(b"12345678901234567890".to_vec())
}

#[test]
fn matches_rfc_6238() {
    // The RFC lists eight digits; six are their last six.
    for (time, code) in [
        (59, 287_082),
        (1_111_111_109, 81_804),
        (1_111_111_111, 50_471),
        (1_234_567_890, 5_924),
        (2_000_000_000, 279_037),
    ] {
        assert_eq!(rfc().code_at(time), code, "{time}");
    }
}

#[test]
fn a_step_either_side_counts() {
    let secret = rfc();
    let code = format!("{:06}", secret.code_at(1_111_111_109));
    assert!(secret.verify(&code, 1_111_111_109));
    assert!(secret.verify(&code, 1_111_111_109 + 30));
    assert!(!secret.verify(&code, 1_111_111_109 + 90));
    assert!(secret.verify(&format!("{} {}", &code[..3], &code[3..]), 1_111_111_109));
    assert!(!secret.verify("12345", 0));
    assert!(!secret.verify("abcdef", 0));
}

#[test]
fn base32_is_rfc_4648() {
    assert_eq!(base32(b""), "");
    assert_eq!(base32(b"f"), "MY");
    assert_eq!(base32(b"foobar"), "MZXW6YTBOI");
    assert_eq!(rfc().base32(), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
}

#[test]
fn the_link_names_the_account() {
    let uri = rfc().uri("ada", "LosOS on laptop");
    assert!(uri.starts_with("otpauth://totp/LosOS%20on%20laptop:ada?secret=GEZDG"));
    assert!(uri.ends_with("&issuer=LosOS%20on%20laptop&algorithm=SHA1&digits=6&period=30"));
}

#[test]
fn the_file_is_what_the_module_reads() {
    let text = file_text(&rfc(), &[12_345_678, 87_654_321]);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
    assert!(lines.contains(&"\" TOTP_AUTH"));
    assert_eq!(&lines[lines.len() - 2..], ["12345678", "87654321"]);
}

#[test]
fn the_file_is_owner_only_and_replaceable() {
    let dir = std::env::temp_dir().join(format!("derisk-totp-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(".google_authenticator");
    write_file(&path, "A\n").unwrap();
    write_file(&path, "B\n").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "B\n");
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o400);
    remove_file(&path).unwrap();
    remove_file(&path).unwrap();
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn recovery_codes_have_eight_digits() {
    let codes = recovery_codes().unwrap();
    assert_eq!(codes.len(), RECOVERY_CODES);
    assert!(codes.iter().all(|c| (10_000_000..100_000_000).contains(c)));
}
