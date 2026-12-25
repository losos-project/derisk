//! Files refused and accepted by their signature, name and kind.

use super::*;
use crate::{SigningKey, bundled, palette};

fn no_assistant(_: &str) -> std::result::Result<Vec<String>, String> {
    Err("no assistant here".into())
}

#[test]
fn an_installed_plugin_needs_a_trusted_signature_and_a_free_name() {
    let dir = std::env::temp_dir().join(format!("derisk-plugin-signed-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let (plugins_dir, trust_dir) = (dir.join("plugins"), dir.join("trusted"));
    fs::create_dir_all(&plugins_dir).unwrap();
    fs::create_dir_all(&trust_dir).unwrap();
    let (_, web) = bundled::PALETTE.iter().find(|(n, _)| *n == "web").unwrap();
    let path = plugins_dir.join("web.wasm");
    fs::write(&path, web).unwrap();
    let mut plugins = palette::Plugins::bundled(no_assistant).unwrap();
    let refused = |plugins: &mut palette::Plugins, trust: &TrustStore| {
        let errors = plugins.load_signed(&plugins_dir, trust);
        assert_eq!(errors.len(), 1);
        errors[0].to_string()
    };

    let mut trust = TrustStore::load(&trust_dir).unwrap();
    let unsigned = refused(&mut plugins, &trust);
    assert!(unsigned.contains("no signature"), "{unsigned}");

    let key = SigningKey::load_or_create(&dir.join("key")).unwrap();
    let signature = Signature::create(&key, web).to_text();
    fs::write(plugins_dir.join("web.wasm.sig"), &signature).unwrap();
    let untrusted = refused(&mut plugins, &trust);
    assert!(!untrusted.contains("already loaded"), "{untrusted}");

    trust.add(&key.public_key_hex(), &trust_dir).unwrap();
    // Trusted, but it would stand in for the bundled web plugin.
    assert!(refused(&mut plugins, &trust).contains("already loaded"));

    // A file changed after signing is refused.
    let mut tampered = web.to_vec();
    tampered.push(0);
    fs::write(&path, tampered).unwrap();
    let tampered = refused(&mut plugins, &trust);
    assert!(!tampered.contains("already loaded"), "{tampered}");
    assert_eq!(plugins.len(), bundled::PALETTE.len());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_widget_plugin_is_not_a_palette_plugin() {
    let dir = std::env::temp_dir().join(format!("derisk-plugin-kind-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let key = SigningKey::load_or_create(&dir.join("key")).unwrap();
    let mut trust = TrustStore::load(&dir).unwrap();
    trust.add(&key.public_key_hex(), &dir).unwrap();
    let (_, clock) = bundled::WIDGETS
        .iter()
        .find(|(n, _)| *n == "clock")
        .unwrap();
    fs::write(dir.join("clock.wasm"), clock).unwrap();
    let signature = Signature::create(&key, clock).to_text();
    fs::write(dir.join("clock.wasm.sig"), &signature).unwrap();

    let mut plugins = palette::Plugins::bundled(no_assistant).unwrap();
    let errors = plugins.load_signed(&dir, &trust);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].to_string().contains("instantiate"),
        "{}",
        errors[0]
    );
    fs::remove_dir_all(&dir).unwrap();
}
