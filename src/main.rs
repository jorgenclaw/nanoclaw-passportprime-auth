mod canonical; // 🔴 spine: canonical action-hash encoding (byte-matches the frozen contract)
mod theme;
mod mock_data;

use slint_keyos_platform::app_ui;
use slint_keyos_platform::slint::ComponentHandle;

app_ui!("nanoclaw-auth");

fn app_main(_cx: AppContext, ui: AppWindow) {
    log_server::init_wait(env!("CARGO_CRATE_NAME")).unwrap();
    log::set_max_level(log::LevelFilter::Info);

    theme::init(&ui);

    mock_data::seed_all(&ui); // 🟢 UI-coder lane — sample data lives in src/mock_data.rs
    wire_decision_handlers(&ui); // 🔴 spine lane — the signing path lands here

    ui.run().expect("UI running");
}

/// The seed-derived secp256k1 signer pubkey (compressed, 33 bytes).
///
/// PLACEHOLDER: on real hardware this comes from `os/security` (the per-signature key is derived
/// from the 24-word seed; the ATECC608C guards the seed). Until that derivation path is wired we
/// use the contract's test-vector pubkey, which keeps `response_hash` reproducible against
/// protocol/test-vectors.json. The fingerprint shown to the human is derived from this exact key,
/// so swapping in the real pubkey later changes only the bytes, not the flow. (PROTOCOL.md §5/§5.1)
fn demo_signer_pubkey() -> Vec<u8> {
    let mut p = vec![0x02u8];
    p.extend(0u8..32);
    p
}

/// The canonical request currently on screen. PLACEHOLDER: mirrors the lightning_payment sample that
/// `mock_data::seed_all` renders into `AuthRequestVM` — until the live request arrives over `os/mcp`,
/// the spine reconstructs it here so Approve/Deny can produce a real, contract-correct hash.
fn current_request_hash() -> [u8; 32] {
    let nonce: Vec<u8> = (0u8..32).collect();
    let r = canonical::AuthRequest {
        request_id: "req-0001",
        agent_id: "jorgenclaw",
        action: "lightning_payment",
        risk: canonical::risk::CRITICAL,
        issued_at_ms: 1765000000000,
        expires_at_ms: 1765000090000,
        nonce: &nonce,
        params: vec![
            ("amount_sats", canonical::ParamValue::U64(5000)),
            (
                "destination",
                canonical::ParamValue::Str("scott@jorgenclaw.ai".into()),
            ),
        ],
        display: "Pay 5,000 sats to scott@jorgenclaw.ai",
    };
    canonical::request_hash(&r)
}

/// Build the canonical response, compute the 32-byte `response_hash` (the value that gets ECDSA-
/// signed), and the signer fingerprint. Returns the fingerprint for display. The actual ECDSA
/// signature is the one remaining piece — it belongs to `os/security` and lands once the curve/
/// derivation question is closed; everything the signature commits to is already real here.
fn record_decision(decision: u8, notes: &str) -> String {
    let req_hash = current_request_hash();
    let pubkey = demo_signer_pubkey();
    let resp = canonical::AuthResponse {
        request_hash: &req_hash,
        decision,
        notes,
        signer_pubkey: &pubkey,
    };
    let resp_hash = canonical::response_hash(&resp);
    let fp = canonical::pubkey_fingerprint(&pubkey);
    log::info!(
        "signed-response decision={} request_hash={} response_hash={} signer={} notes={:?}",
        decision,
        canonical::to_hex(&req_hash),
        canonical::to_hex(&resp_hash),
        fp,
        notes
    );
    fp
}

/// Wire approve/deny. Each decision builds the canonical `response_hash` (WYSIWYS — it binds exactly
/// what's on screen + the decision + the on-device notes) and logs it with the signer fingerprint.
/// Still TODO (os/security): the ECDSA signature over `response_hash`, then return the signed
/// response over MCP and surface the real fingerprint into the Decision screen (protocol/PROTOCOL.md
/// §2/§5).
///
/// 🔴 SPINE LANE (Opus-owned). UI-coder: do not edit this — request a change via HANDOFF.md.
fn wire_decision_handlers(ui: &AppWindow) {
    let weak = ui.as_weak();
    ui.global::<AuthRequestVM>().on_approve(move || {
        if let Some(ui) = weak.upgrade() {
            let vm = ui.global::<AuthRequestVM>();
            let notes = vm.get_notes();
            record_decision(canonical::decision::APPROVE, notes.as_str());
            vm.set_busy(true);
        }
    });

    let weak = ui.as_weak();
    ui.global::<AuthRequestVM>().on_deny(move || {
        if let Some(ui) = weak.upgrade() {
            let vm = ui.global::<AuthRequestVM>();
            let notes = vm.get_notes();
            record_decision(canonical::decision::DENY, notes.as_str());
            vm.set_busy(true);
        }
    });
}
