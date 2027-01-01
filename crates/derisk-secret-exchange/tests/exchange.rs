//! Both sides of an exchange, the keyring's done by hand.

use aes::Aes128;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use cbc::{
    Decryptor,
    cipher::{BlockModeDecrypt as _, KeyIvInit as _, block_padding::Pkcs7},
};
use derisk_secret_exchange::{Error, Exchange};
use hkdf::Hkdf;
use num_bigint::BigUint;
use sha2::Sha256;

fn value(note: &str, name: &str) -> Vec<u8> {
    let line = note.lines().find_map(|line| line.strip_prefix(name));
    STANDARD
        .decode(line.unwrap().strip_prefix('=').unwrap())
        .unwrap()
}

#[test]
fn the_keyring_reads_what_was_typed() {
    let prime = "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a637ed6b0bff5cb6f406b7edee386bfb5a899fa5ae9f24117c4b1fe649286651ece45b3dc2007cb8a163bf0598da48361c55d39a69163fa8fd24cf5f83655d23dca3ad961c62f356208552bb9ed529077096966d670c354e4abc9804f1746c08ca237327ffffffffffffffff";
    let prime = BigUint::parse_bytes(prime.as_bytes(), 16).unwrap();
    let private = BigUint::from(0x1234_5678_9abc_def0_u64);
    let public = BigUint::from(2_u8).modpow(&private, &prime);
    let hello = STANDARD.encode(public.to_bytes_be());

    let mut dialog = Exchange::new().unwrap();
    assert_eq!(dialog.send("early"), Err(Error::Early));
    dialog
        .hear(&format!("[sx-aes-1]\npublic={hello}\n"))
        .unwrap();
    let sent = dialog.send("päss wörd").unwrap();
    assert!(sent.starts_with("[sx-aes-1]\n"));
    assert_eq!(value(&sent, "public"), value(&dialog.hello(), "public"));

    let peer = BigUint::from_bytes_be(&value(&sent, "public"));
    let shared = peer.modpow(&private, &prime).to_bytes_be();
    let mut key = [0; 16];
    Hkdf::<Sha256>::new(None, &shared)
        .expand(&[], &mut key)
        .unwrap();
    let cipher = Decryptor::<Aes128>::new_from_slices(&key, &value(&sent, "iv")).unwrap();
    let typed = cipher.decrypt_padded_vec::<Pkcs7>(&value(&sent, "secret"));
    assert_eq!(typed.unwrap(), "päss wörd".as_bytes());
}

#[test]
fn a_number_that_gives_the_key_away_is_refused() {
    let mut dialog = Exchange::new().unwrap();
    let one = STANDARD.encode([1]);
    let huge = STANDARD.encode([0xff; 192]);
    for said in [
        "",
        "[sx-aes-1]\npublic=?",
        &format!("[sx-aes-1]\npublic={one}"),
        &format!("[sx-aes-1]\npublic={huge}"),
    ] {
        assert_eq!(dialog.hear(said), Err(Error::Peer), "{said}");
    }
}
