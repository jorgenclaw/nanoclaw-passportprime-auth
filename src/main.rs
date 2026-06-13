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

/// Wire approve/deny. For now they log + disable the buttons (one decision per request). The real
/// handler will build the canonical response_hash, sign it with the seed-derived secp256k1 key on
/// the trusted display, and return the signed response over MCP (protocol/PROTOCOL.md §2/§5).
///
/// 🔴 SPINE LANE (Opus-owned). UI-coder: do not edit this — request a change via HANDOFF.md.
fn wire_decision_handlers(ui: &AppWindow) {
    let weak = ui.as_weak();
    ui.global::<AuthRequestVM>().on_approve(move || {
        if let Some(ui) = weak.upgrade() {
            let vm = ui.global::<AuthRequestVM>();
            log::info!("decision=APPROVE notes={:?}", vm.get_notes());
            vm.set_busy(true);
        }
    });

    let weak = ui.as_weak();
    ui.global::<AuthRequestVM>().on_deny(move || {
        if let Some(ui) = weak.upgrade() {
            let vm = ui.global::<AuthRequestVM>();
            log::info!("decision=DENY notes={:?}", vm.get_notes());
            vm.set_busy(true);
        }
    });
}
