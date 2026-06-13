//! Sample/mock data for the screens — 🟢 UI-CODER LANE. Edit this freely; it never touches signing.
//! Each screen's view-model is seeded here so `main.rs` (the 🔴 spine file) stays Opus-owned and you
//! never have to edit it. In production this is replaced by real data from the gateway over MCP.
//!
//! Add new screens' sample data here (extend `seed_all`) — do NOT edit `main.rs`.

use slint_keyos_platform::slint::{ComponentHandle, ModelRc, VecModel};

/// Seed every screen's view-model with sample data. `main.rs` calls this once at startup.
pub fn seed_all(ui: &crate::AppWindow) {
    seed_request(ui);
    seed_history(ui);
    seed_settings(ui);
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

fn seed_history(ui: &crate::AppWindow) {
    use crate::HistoryRow;
    let vm = ui.global::<crate::HistoryVM>();

    let entries = VecModel::from(vec![
        HistoryRow {
            timestamp: "Jun 13, 2026 4:16 PM".into(),
            action: "lightning_payment".into(),
            summary: "Pay 5,000 sats to scott@jorgenclaw.ai".into(),
            was_approved: true,
            notes: "".into(),
        },
        HistoryRow {
            timestamp: "Jun 13, 2026 3:02 PM".into(),
            action: "nostr_post".into(),
            summary: "Publish post to relay #general".into(),
            was_approved: true,
            notes: "Routine post".into(),
        },
        HistoryRow {
            timestamp: "Jun 12, 2026 11:45 PM".into(),
            action: "bash_command".into(),
            summary: "Run: rm -rf /tmp/cache".into(),
            was_approved: false,
            notes: "Too risky, denied".into(),
        },
        HistoryRow {
            timestamp: "Jun 12, 2026 9:30 PM".into(),
            action: "email_send".into(),
            summary: "Send invoice to client@example.com".into(),
            was_approved: true,
            notes: "".into(),
        },
        HistoryRow {
            timestamp: "Jun 11, 2026 6:10 PM".into(),
            action: "lightning_payment".into(),
            summary: "Pay 20,000 sats to vendor@pay.api".into(),
            was_approved: false,
            notes: "Amount exceeds limit".into(),
        },
    ]);

    vm.set_entries(ModelRc::new(entries));
}

fn seed_settings(ui: &crate::AppWindow) {
    use crate::{SettingEntry, SettingsVM};
    let vm = ui.global::<SettingsVM>();

    let entries = VecModel::from(vec![
        SettingEntry { label: "lightning_payment".into(), description: "Lightning Network payments".into(), checked: true },
        SettingEntry { label: "nostr_post".into(), description: "Publish to Nostr relays".into(), checked: true },
        SettingEntry { label: "email_send".into(), description: "Send emails on your behalf".into(), checked: true },
        SettingEntry { label: "bash_command".into(), description: "Execute shell commands".into(), checked: false },
        SettingEntry { label: "file_write".into(), description: "Write files to disk".into(), checked: false },
    ]);

    vm.set_action_settings(ModelRc::new(entries));
    vm.set_timeout_seconds(90);
    // signer fingerprint is set from the real signer key by the spine (main.rs), not mocked here.
}
