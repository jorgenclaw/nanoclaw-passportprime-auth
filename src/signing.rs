//! 🔴 SPINE LANE (Opus-owned) — software secp256k1 signer.
//!
//! SIM STAND-IN for `os/security`. The decided design (PROTOCOL.md §5) is a secp256k1 key derived
//! from the 24-word seed and signed in software — the ATECC608C guards the *seed*, not the per-sig
//! key. On real hardware this derivation + signing lives in `os/security` and the app never sees the
//! private scalar; in the simulator we stand it in here so Approve produces a genuine signature over
//! the canonical `response_hash` that the gateway's verifier (verify.ts, @noble/curves) accepts.
//!
//! secp256k1 = the Bitcoin/Lightning/Nostr curve (sovereignty ethos), low-S normalized so the
//! gateway's `lowS` check passes, signature emitted as 64-byte r‖s.

use k256::ecdsa::signature::hazmat::PrehashSigner;
use k256::ecdsa::{Signature, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

pub struct DeviceSigner {
    key: SigningKey,
}

impl DeviceSigner {
    /// Derive a stable signer from a fixed DEMO seed. PLACEHOLDER: on device the scalar is derived
    /// from the real seed inside os/security and never leaves it. The label + domain separation
    /// mirror how the real derivation will be namespaced.
    pub fn from_demo_seed() -> Self {
        let mut h = Sha256::new();
        h.update(crate::canonical::DOMAIN);
        h.update(b"signer-key-v1");
        h.update(b"DEMO-SEED-simulator-only-do-not-use-with-real-funds");
        let scalar = h.finalize();
        let key = SigningKey::from_bytes(&scalar).expect("demo scalar is a valid secp256k1 key");
        Self { key }
    }

    /// 33-byte compressed pubkey — exactly what goes into the canonical response (`signer_pubkey`).
    pub fn pubkey_compressed(&self) -> Vec<u8> {
        let vk: &VerifyingKey = self.key.verifying_key();
        vk.to_encoded_point(true).as_bytes().to_vec()
    }

    /// ECDSA-sign the 32-byte `response_hash` (already a digest → prehash sign), low-S normalized.
    /// Returns 64 bytes r‖s.
    pub fn sign_response_hash(&self, response_hash: &[u8; 32]) -> Vec<u8> {
        let sig: Signature = self
            .key
            .sign_prehash(response_hash)
            .expect("prehash sign over 32-byte hash");
        let sig = sig.normalize_s().unwrap_or(sig);
        sig.to_bytes().to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::ecdsa::signature::hazmat::PrehashVerifier;

    #[test]
    fn pubkey_is_33_byte_compressed_and_stable() {
        let a = DeviceSigner::from_demo_seed().pubkey_compressed();
        let b = DeviceSigner::from_demo_seed().pubkey_compressed();
        assert_eq!(a.len(), 33);
        assert_eq!(a, b); // deterministic derivation
        assert!(a[0] == 0x02 || a[0] == 0x03); // compressed-point prefix
    }

    #[test]
    fn signature_verifies_and_is_low_s() {
        let s = DeviceSigner::from_demo_seed();
        let pk = s.pubkey_compressed();
        let hash = [7u8; 32];
        let sigbytes = s.sign_response_hash(&hash);
        assert_eq!(sigbytes.len(), 64);

        // The gateway verifies r‖s over the raw 32-byte hash with the compressed pubkey.
        let vk = VerifyingKey::from_sec1_bytes(&pk).unwrap();
        let sig = Signature::from_slice(&sigbytes).unwrap();
        vk.verify_prehash(&hash, &sig).expect("gateway-equivalent verify must pass");

        // low-S: s must be in the lower half of the curve order (what verify.ts requires).
        assert!(sig.normalize_s().is_none(), "signature must already be low-S");
    }
}
