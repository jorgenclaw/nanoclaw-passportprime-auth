mod canonical; // 🔴 spine: canonical action-hash encoding (byte-matches the frozen contract)
mod signing; // 🔴 spine: software secp256k1 signer (sim stand-in for os/security)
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
    wire_settings(&ui); // 🔴 spine lane — real signer fingerprint + policy toggles

    ui.run().expect("UI running");
}

/// The signer's key fingerprint (PROTOCOL.md §5.1: first 8 bytes of SHA256(DOMAIN‖pubkey), 4 hex
/// groups) — the REAL value shown on the Decision + Settings screens, derived from the same key that
/// signs. Constant per device (identity, not per-signature), so it doubles as the pinning fingerprint.
fn signer_fingerprint() -> String {
    let pubkey = signing::DeviceSigner::from_demo_seed().pubkey_compressed();
    canonical::pubkey_fingerprint(&pubkey)
}

/// 🔴 SPINE LANE (Opus-owned). Surface the real signer-key fingerprint into Settings, and log policy
/// toggles. Flipping whether an action requires approval is security-relevant, so the real handler
/// (later) must persist this through the gateway — for now it logs the (now correctly-indexed) action.
fn wire_settings(ui: &AppWindow) {
    let vm = ui.global::<SettingsVM>();
    vm.set_signer_fingerprint(signer_fingerprint().into());
    vm.on_action_toggle(|idx, require_approval| {
        log::info!("settings: action[{}] require-approval={}", idx, require_approval);
    });
}

/// The canonical request currently on screen. PLACEHOLDER: mirrors the lightning_payment sample that
/// `mock_data::seed_all` renders into `AuthRequestVM` — until the live request arrives over `os/mcp`,
/// the spine reconstructs it here so Approve/Deny can produce a real, contract-correct hash.
///
/// Params (4-field contract, settled 2026-06-24):
///   amount_sats  u64   — sat amount
///   bolt11_sha256 bytes — sha256 of the raw bolt11 (WYSIWYS binding: host checks this before paying)
///   destination  str   — LN address or node pubkey shown on screen
///   summary      str   — gateway human summary (same as `display`, NOT a separate param row)
/// bolt11_sha256 here is sha256("lnbc50u1mock_bolt11_invoice_for_simulator") — matches mock_data.rs.
fn current_request_hash() -> [u8; 32] {
    let nonce: Vec<u8> = (0u8..32).collect();
    // Mock bolt11 hash — sha256("lnbc50u1mock_bolt11_invoice_for_simulator"), matches mock_data.rs seed.
    let bolt11_sha256: Vec<u8> = vec![
        195, 164, 74, 132, 26, 141, 128, 156, 167, 34, 182, 25, 32, 148, 243, 180,
        58, 208, 202, 98, 192, 176, 28, 175, 33, 117, 127, 49, 56, 214, 104, 92,
    ];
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
            ("bolt11_sha256", canonical::ParamValue::Bytes(bolt11_sha256)),
            ("destination", canonical::ParamValue::Str("scott@jorgenclaw.ai".into())),
            ("summary", canonical::ParamValue::Str("Pay 5,000 sats to scott@jorgenclaw.ai".into())),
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
    let signer = signing::DeviceSigner::from_demo_seed(); // sim stand-in for os/security
    let pubkey = signer.pubkey_compressed();
    let resp = canonical::AuthResponse {
        request_hash: &req_hash,
        decision,
        notes,
        signer_pubkey: &pubkey,
    };
    let resp_hash = canonical::response_hash(&resp);
    let signature = signer.sign_response_hash(&resp_hash); // 64-byte r‖s, low-S
    let fp = canonical::pubkey_fingerprint(&pubkey);
    log::info!(
        "signed-response decision={} request_hash={} response_hash={} signature={} signer={} notes={:?}",
        decision,
        canonical::to_hex(&req_hash),
        canonical::to_hex(&resp_hash),
        canonical::to_hex(&signature),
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
            let fp = record_decision(canonical::decision::APPROVE, notes.as_str());
            ui.global::<DecisionVM>().set_fingerprint(fp.into()); // real signer fingerprint
            vm.set_busy(true);
        }
    });

    let weak = ui.as_weak();
    ui.global::<AuthRequestVM>().on_deny(move || {
        if let Some(ui) = weak.upgrade() {
            let vm = ui.global::<AuthRequestVM>();
            let notes = vm.get_notes();
            let fp = record_decision(canonical::decision::DENY, notes.as_str());
            ui.global::<DecisionVM>().set_fingerprint(fp.into()); // real signer fingerprint
            vm.set_busy(true);
        }
    });
}
