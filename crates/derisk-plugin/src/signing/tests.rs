use std::fs;

use super::{Signature, SigningKey, TrustStore};

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("derisk-signing-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_trusted_key_verifies_the_bytes_it_signed_and_nothing_else() {
    let dir = scratch("verify");
    let key = SigningKey::load_or_create(&dir.join("key")).unwrap();
    let mut trust = TrustStore::load(&dir.join("trusted")).unwrap();
    let signature = Signature::create(&key, b"plugin");
    let refused = signature.verify(b"plugin", &trust).unwrap_err().to_string();
    assert!(refused.contains("not trusted"), "{refused}");
    trust
        .add(&key.public_key_hex(), &dir.join("trusted"))
        .unwrap();
    signature.verify(b"plugin", &trust).unwrap();
    let changed = signature
        .verify(b"plugin!", &trust)
        .unwrap_err()
        .to_string();
    assert!(changed.contains("does not match"), "{changed}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_sig_file_round_trips_and_malformed_ones_are_refused() {
    let dir = scratch("text");
    let key = SigningKey::load_or_create(&dir.join("key")).unwrap();
    let signature = Signature::create(&key, b"plugin");
    assert_eq!(
        Signature::from_text(&signature.to_text()).unwrap(),
        signature
    );
    assert!(Signature::from_text("").is_err());
    let other = signature.to_text().replace("ed25519", "rsa");
    assert!(Signature::from_text(&other).is_err());
    let short = signature.to_text().replace("signature: ", "signature: 00");
    assert!(Signature::from_text(&short).is_err());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_key_open_to_others_is_refused_and_trust_survives_a_reload() {
    let dir = scratch("modes");
    let path = dir.join("key");
    let key = SigningKey::load_or_create(&path).unwrap();
    let mut trust = TrustStore::load(&dir.join("trusted")).unwrap();
    trust
        .add(&key.public_key_hex(), &dir.join("trusted"))
        .unwrap();
    assert!(
        TrustStore::load(&dir.join("trusted"))
            .unwrap()
            .trusts(&key.public_key_hex())
    );
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(SigningKey::load_or_create(&path).is_err());
    fs::remove_dir_all(&dir).unwrap();
}
