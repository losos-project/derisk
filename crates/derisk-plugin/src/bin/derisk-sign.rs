//! `derisk-sign plugin.wasm`: signs a plugin for this account.
//!
//! Makes the account's signing key the first time and trusts it, then
//! writes `plugin.wasm.sig` beside the plugin. Install both under
//! `$XDG_DATA_HOME/derisk/palette-plugins` or `widget-plugins`.

use std::{fs, path::PathBuf};

use derisk_plugin::{Locations, Signature, SigningKey, TrustStore};
use miette::{IntoDiagnostic, WrapErr, miette};

fn main() -> miette::Result<()> {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(plugin), None) = (arguments.next().map(PathBuf::from), arguments.next()) else {
        return Err(miette!("Usage: derisk-sign plugin.wasm"));
    };
    let locations = Locations::from_environment()?;
    let key = SigningKey::load_or_create(&locations.key())?;
    let mut trust = TrustStore::load(&locations.trusted())?;
    if !trust.trusts(&key.public_key_hex()) {
        trust.add(&key.public_key_hex(), &locations.trusted())?;
    }
    let payload = fs::read(&plugin)
        .into_diagnostic()
        .wrap_err_with(|| format!("Could not read {}", plugin.display()))?;
    let signature = Locations::signature_of(&plugin);
    fs::write(&signature, Signature::create(&key, &payload).to_text())
        .into_diagnostic()
        .wrap_err_with(|| format!("Could not write {}", signature.display()))?;
    println!("{}", signature.display());
    Ok(())
}
