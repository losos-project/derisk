//! The numbers both sides calculate with: group 5 of RFC 3526.

use alloc::vec::Vec;

use num_bigint::BigUint;
use zeroize::Zeroizing;

use crate::Error;

/// The group, and a private number in it.
pub(crate) struct Group {
    prime: BigUint,
}

impl Group {
    pub(crate) fn new() -> Self {
        let digits = concat!(
            "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74",
            "020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f1437",
            "4fe1356d6d51c245e485b576625e7ec6f44c42e9a637ed6b0bff5cb6f406b7ed",
            "ee386bfb5a899fa5ae9f24117c4b1fe649286651ece45b3dc2007cb8a163bf05",
            "98da48361c55d39a69163fa8fd24cf5f83655d23dca3ad961c62f356208552bb",
            "9ed529077096966d670c354e4abc9804f1746c08ca237327ffffffffffffffff",
        );
        let prime = BigUint::parse_bytes(digits.as_bytes(), 16);
        Self {
            prime: prime.unwrap_or_default(),
        }
    }

    /// A private number, smaller than half the prime.
    pub(crate) fn private() -> Result<Zeroizing<Vec<u8>>, Error> {
        let mut number = Zeroizing::new(alloc::vec![0; 192]);
        getrandom::fill(&mut number).map_err(|_| Error::Random)?;
        if let Some(first) = number.first_mut() {
            *first &= 0x7f;
        }
        Ok(number)
    }

    /// The public number that goes with `private`.
    pub(crate) fn public(&self, private: &[u8]) -> Vec<u8> {
        let public = BigUint::from(2_u8).modpow(&BigUint::from_bytes_be(private), &self.prime);
        public.to_bytes_be()
    }

    /// What only the two sides know: one's `private` number with the public
    /// one of the other, `peer`. Nothing when that one would give it away.
    pub(crate) fn shared(&self, private: &[u8], peer: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let peer = BigUint::from_bytes_be(peer);
        let one = BigUint::from(1_u8);
        if peer <= one || peer >= &self.prime - &one {
            return None;
        }
        let shared = peer.modpow(&BigUint::from_bytes_be(private), &self.prime);
        Some(Zeroizing::new(shared.to_bytes_be()))
    }
}
