//! Sample/mock data for the screens — 🟢 UI-CODER LANE. Edit this freely; it never touches signing.
//! Each screen's view-model is seeded here so `main.rs` (the 🔴 spine file) stays Opus-owned and you
//! never have to edit it. In production this is replaced by real data from the gateway over MCP.
//!
//! Add new screens' sample data here (extend `seed_all`) — do NOT edit `main.rs`.

use slint_keyos_platform::slint::{ComponentHandle, ModelRc, VecModel};

/// Seed every screen's view-model with sample data. `main.rs` calls this once at startup.
pub fn seed_all(ui: &crate::AppWindow) {
    seed_request(ui);
    // TODO(ui-coder): add seed_history(ui) and seed_settings(ui) as you build those screens.
}

fn seed_request(ui: &crate::AppWindow) {
    use crate::{AuthRequestVM, ParamRow};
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
