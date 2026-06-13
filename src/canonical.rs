//! 🔴 SPINE LANE (Opus-owned) — canonical action-hash encoding for the Passport (KeyOS) side.
//!
//! This is a byte-for-byte port of the frozen reference contract:
//!   ~/NanoClaw/groups/main/projects/keyos-authorization/protocol/reference/canonical.ts (gateway)
//!   ~/NanoClaw/groups/main/projects/keyos-authorization/protocol/reference/rust/src/lib.rs
//! and is pinned to the golden vectors in .../protocol/test-vectors.json. The tests at the bottom
//! assert this module reproduces those hashes exactly — if the gateway and the Passport ever
//! disagree on a single byte, the signature is worthless, so this is the one thing that must not
//! drift. WYSIWYS: what the human approves on-screen is exactly what these bytes commit to.
//!
//! Pure encoding + sha2 + NFC — no KeyOS deps, no_std-capable (works on the armv7 device too).
#![allow(dead_code)] // request_hash / helpers are part of the public contract surface; not all are
                     // exercised by the current mock wiring yet.

use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

/// Exact 17-byte domain separator: "nanoclaw-auth/v1" + NUL.
pub const DOMAIN: &[u8] = b"nanoclaw-auth/v1\0";
pub const MSG_REQUEST: u8 = 0x01;
pub const MSG_RESPONSE: u8 = 0x02;

pub mod risk {
    pub const LOW: u8 = 0x00;
    pub const MEDIUM: u8 = 0x01;
    pub const HIGH: u8 = 0x02;
    pub const CRITICAL: u8 = 0x03;
}
pub mod decision {
    pub const DENY: u8 = 0x00;
    pub const APPROVE: u8 = 0x01;
}

const T_U64: u8 = 0x01;
const T_STR: u8 = 0x02;
const T_BYTES: u8 = 0x03;
const T_BOOL: u8 = 0x04;

fn nfc(s: &str) -> String {
    s.nfc().collect()
}
fn put_u32(out: &mut Vec<u8>, n: u32) {
    out.extend_from_slice(&n.to_be_bytes());
}
fn put_u64(out: &mut Vec<u8>, n: u64) {
    out.extend_from_slice(&n.to_be_bytes());
}
fn put_len_bytes(out: &mut Vec<u8>, b: &[u8]) {
    put_u32(out, b.len() as u32);
    out.extend_from_slice(b);
}
fn put_len_str(out: &mut Vec<u8>, s: &str) {
    put_len_bytes(out, nfc(s).as_bytes());
}

/// Typed binding-parameter value.
pub enum ParamValue {
    U64(u64),
    Str(String),
    Bytes(Vec<u8>),
    Bool(bool),
}

fn encode_value(out: &mut Vec<u8>, v: &ParamValue) {
    match v {
        ParamValue::U64(n) => {
            out.push(T_U64);
            put_u64(out, *n);
        }
        ParamValue::Str(s) => {
            out.push(T_STR);
            put_len_str(out, s);
        }
        ParamValue::Bytes(b) => {
            out.push(T_BYTES);
            put_len_bytes(out, b);
        }
        ParamValue::Bool(b) => {
            out.push(T_BOOL);
            out.push(if *b { 1 } else { 0 });
        }
    }
}

/// Canonical typed map: entries sorted byte-lexicographically by NFC-UTF8 key, dup keys rejected.
pub fn encode_map(out: &mut Vec<u8>, params: &[(&str, ParamValue)]) {
    let mut entries: Vec<(Vec<u8>, &ParamValue)> =
        params.iter().map(|(k, v)| (nfc(k).into_bytes(), v)).collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for w in entries.windows(2) {
        assert_ne!(w[0].0, w[1].0, "duplicate param key after NFC");
    }
    put_u32(out, entries.len() as u32);
    for (k, v) in &entries {
        put_len_bytes(out, k);
        encode_value(out, v);
    }
}

pub struct AuthRequest<'a> {
    pub request_id: &'a str,
    pub agent_id: &'a str,
    pub action: &'a str,
    pub risk: u8,
    pub issued_at_ms: u64,
    pub expires_at_ms: u64,
    pub nonce: &'a [u8],
    pub params: Vec<(&'a str, ParamValue)>,
    pub display: &'a str,
}

pub fn request_preimage(r: &AuthRequest) -> Vec<u8> {
    let mut o = Vec::new();
    o.extend_from_slice(DOMAIN);
    o.push(MSG_REQUEST);
    put_len_str(&mut o, r.request_id);
    put_len_str(&mut o, r.agent_id);
    put_len_str(&mut o, r.action);
    o.push(r.risk);
    put_u64(&mut o, r.issued_at_ms);
    put_u64(&mut o, r.expires_at_ms);
    put_len_bytes(&mut o, r.nonce);
    encode_map(&mut o, &r.params);
    put_len_str(&mut o, r.display);
    o
}

pub struct AuthResponse<'a> {
    pub request_hash: &'a [u8], // 32 bytes
    pub decision: u8,           // decision::*
    pub notes: &'a str,
    pub signer_pubkey: &'a [u8], // 33 bytes compressed secp256k1
}

pub fn response_preimage(r: &AuthResponse) -> Vec<u8> {
    assert_eq!(r.request_hash.len(), 32, "request_hash must be 32 bytes");
    assert!(
        r.decision == decision::APPROVE || r.decision == decision::DENY,
        "bad decision"
    );
    assert_eq!(r.signer_pubkey.len(), 33, "signer_pubkey must be 33 bytes");
    let mut o = Vec::new();
    o.extend_from_slice(DOMAIN);
    o.push(MSG_RESPONSE);
    put_len_bytes(&mut o, r.request_hash);
    o.push(r.decision);
    put_len_str(&mut o, r.notes);
    put_len_bytes(&mut o, r.signer_pubkey);
    o
}

/// Lowercase hex of a byte slice (for logging / display; the `hex` crate is test-only).
pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn sha256(b: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b);
    h.finalize().into()
}
pub fn request_hash(r: &AuthRequest) -> [u8; 32] {
    sha256(&request_preimage(r))
}
/// The 32-byte value the Passport ECDSA-signs.
pub fn response_hash(r: &AuthResponse) -> [u8; 32] {
    sha256(&response_preimage(r))
}

/// Pairing fingerprint (PROTOCOL.md §5.1): first 8 bytes of SHA256(DOMAIN ‖ pubkey), shown to the
/// human as 4 space-separated hex groups so it can be compared out-of-band against the gateway.
/// This is what pins the signer — a swapped key shows a different fingerprint.
pub fn pubkey_fingerprint(pubkey: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(DOMAIN);
    h.update(pubkey);
    let d = h.finalize();
    let b = &d[..8];
    format!(
        "{:02x}{:02x} {:02x}{:02x} {:02x}{:02x} {:02x}{:02x}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Golden values from protocol/test-vectors.json (the frozen cross-language contract).
    // If this module and the gateway ever diverge, these fail — which is the whole point.
    fn demo_pubkey() -> Vec<u8> {
        let mut p = vec![0x02u8];
        p.extend(0u8..32);
        p
    }

    #[test]
    fn vector1_lightning_payment_matches_contract() {
        let nonce: Vec<u8> = (0u8..32).collect();
        let r = AuthRequest {
            request_id: "req-0001",
            agent_id: "jorgenclaw",
            action: "lightning_payment",
            risk: risk::CRITICAL,
            issued_at_ms: 1765000000000,
            expires_at_ms: 1765000090000,
            nonce: &nonce,
            params: vec![
                ("amount_sats", ParamValue::U64(5000)),
                ("destination", ParamValue::Str("scott@jorgenclaw.ai".into())),
            ],
            display: "Pay 5,000 sats to scott@jorgenclaw.ai",
        };
        assert_eq!(
            hex::encode(request_hash(&r)),
            "4b96f31a6d151cdcde4ff38c432daf62613f48cd6c6b07f4444f3cdab3c9d7ff"
        );
        let resp = AuthResponse {
            request_hash: &request_hash(&r),
            decision: decision::APPROVE,
            notes: "Looks good",
            signer_pubkey: &demo_pubkey(),
        };
        assert_eq!(
            hex::encode(response_hash(&resp)),
            "27b2408ced3e434de2c674ed1fe605a17806654134e947413ac6fc5736f64ad9"
        );
    }

    #[test]
    fn vector2_nostr_post_deny_unicode_matches_contract() {
        let nonce: Vec<u8> = (0u8..32).collect();
        let r = AuthRequest {
            request_id: "req-0002",
            agent_id: "jorgenclaw",
            action: "nostr_post",
            risk: risk::CRITICAL,
            issued_at_ms: 1765000200000,
            expires_at_ms: 1765000290000,
            nonce: &nonce,
            params: vec![
                ("subclaw", ParamValue::Str("sovereignty".into())),
                ("body", ParamValue::Str("café ☕ — good morning".into())),
            ],
            display: "Post to /sovereignty: “café ☕ — good morning”",
        };
        assert_eq!(
            hex::encode(request_hash(&r)),
            "9c47dba0584457ebb988c7b8ee5085b0a908ce972881eed5183a0a0ca5b8520b"
        );
        let resp = AuthResponse {
            request_hash: &request_hash(&r),
            decision: decision::DENY,
            notes: "",
            signer_pubkey: &demo_pubkey(),
        };
        assert_eq!(
            hex::encode(response_hash(&resp)),
            "f017a01ae68fc575e3c563ff2d86b1e3e4477a4b63129f575724c576fed97b68"
        );
    }

    #[test]
    fn vector3_bash_command_mixed_params_matches_contract() {
        let nonce: Vec<u8> = (0u8..32).collect();
        let r = AuthRequest {
            request_id: "req-0003",
            agent_id: "jorgenclaw",
            action: "bash_command",
            risk: risk::HIGH,
            issued_at_ms: 1765000300000,
            expires_at_ms: 1765000390000,
            nonce: &nonce,
            params: vec![
                ("command", ParamValue::Str("rm -rf /tmp/scratch".into())),
                ("cwd", ParamValue::Str("/home/jorgenclaw".into())),
                ("sha256_of_script", ParamValue::Bytes(vec![0xab; 32])),
                ("confirm_destructive", ParamValue::Bool(true)),
            ],
            display: "Run: rm -rf /tmp/scratch (in /home/jorgenclaw)",
        };
        assert_eq!(
            hex::encode(request_hash(&r)),
            "7ae3f42e6b4866d92bac27ec3f611a4ef33cd31ec51b055bfd178fca745e7941"
        );
        let resp = AuthResponse {
            request_hash: &request_hash(&r),
            decision: decision::APPROVE,
            notes: "scratch dir only",
            signer_pubkey: &demo_pubkey(),
        };
        assert_eq!(
            hex::encode(response_hash(&resp)),
            "3db81aeb5546e1e7b8891afb54137977ec4eced64aad6319c5f89f70c03d2e53"
        );
    }

    #[test]
    fn param_order_does_not_change_the_hash() {
        let nonce = vec![0u8; 32];
        let mk = |params| AuthRequest {
            request_id: "x",
            agent_id: "x",
            action: "x",
            risk: 0,
            issued_at_ms: 1,
            expires_at_ms: 2,
            nonce: &nonce,
            params,
            display: "x",
        };
        let a = request_hash(&mk(vec![
            ("amount_sats", ParamValue::U64(5000)),
            ("destination", ParamValue::Str("x".into())),
        ]));
        let b = request_hash(&mk(vec![
            ("destination", ParamValue::Str("x".into())),
            ("amount_sats", ParamValue::U64(5000)),
        ]));
        assert_eq!(a, b);
    }

    #[test]
    fn fingerprint_is_deterministic_and_grouped() {
        let fp = pubkey_fingerprint(&demo_pubkey());
        assert_eq!(fp, pubkey_fingerprint(&demo_pubkey()));
        // 4 groups of 4 hex chars => "xxxx xxxx xxxx xxxx"
        assert_eq!(fp.len(), 19);
        assert_eq!(fp.split(' ').count(), 4);
    }
}
