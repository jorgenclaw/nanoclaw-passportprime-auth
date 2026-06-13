mod theme;

use slint_keyos_platform::app_ui;
use slint_keyos_platform::slint::{ComponentHandle, ModelRc, VecModel};

app_ui!("nanoclaw-auth");

fn app_main(_cx: AppContext, ui: AppWindow) {
    log_server::init_wait(env!("CARGO_CRATE_NAME")).unwrap();
    log::set_max_level(log::LevelFilter::Info);

    theme::init(&ui);

    seed_sample_request(&ui);
    wire_decision_handlers(&ui);

    ui.run().expect("UI running");
}

/// Seed a sample authorization request so the Request screen is reviewable in the simulator.
/// In production the gateway sends a canonical AuthRequest over MCP and the host maps it here
/// (the labels/values below are the binding params from protocol/PROTOCOL.md, rendered verbatim).
fn seed_sample_request(ui: &AppWindow) {
    let vm = ui.global::<AuthRequestVM>();
    vm.set_action_title("Authorization Request".into());
    vm.set_risk_label("CRITICAL".into());
    vm.set_risk_level(3);
    vm.set_summary("Pay 5,000 sats to scott@jorgenclaw.ai".into());
    vm.set_agent("jorgenclaw".into());
    vm.set_requested_at("today 4:15 PM".into());

    let params = VecModel::from(vec![
        ParamRow { label: "Action".into(), value: "lightning_payment".into() },
        ParamRow { label: "Amount".into(), value: "5,000 sats".into() },
        ParamRow { label: "Destination".into(), value: "scott@jorgenclaw.ai".into() },
    ]);
    vm.set_params(ModelRc::new(params));
}

/// Wire approve/deny. For now they log + disable the buttons (one decision per request). The real
/// handler will build the canonical response_hash, sign it with the seed-derived secp256k1 key on
/// the trusted display, and return the signed response over MCP (PROTOCOL.md §2/§5).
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
