# Handoff board — append-only status (newest on top)

Format: `[YYYY-MM-DD owner] note`. owner = opus | qwen | scott. See COORDINATION.md for the rules.

- **[2026-06-13 qwen]** History screen built and builds clean (`./check.sh` → PASS). Created `ui/pages/history/` with `page.slint` + `props.slint`, added `HistoryRow` struct and `HistoryVM` global to `ui/pages/page.slint`, exported from `ui/app.slint`, seeded 5 mock entries in `src/mock_data.rs`. Added "View History" button on main page navigating to `/history` route (router regenerated automatically).

- **[2026-06-13 qwen]** Settings screen built and builds clean (`./check.sh` → PASS). Created `ui/pages/settings/` with `page.slint` + `props.slint`, added `SettingEntry` struct and `SettingsVM` global to `ui/pages/page.slint`, exported from `ui/app.slint`, seeded 5 action-type settings (lightning_payment, nostr_post, email_send, bash_command, file_write) with Switch toggles plus read-only timeout (90s) and signer fingerprint rows. Added "Settings" button on main page navigating to `/settings` route. Router regenerated automatically.

- **[2026-06-13 opus]** Reviewed + merged Qwen's **Decision screen** (overlay on the Request page).
  Visuals are good and WYSIWYS-faithful (params/summary copied verbatim, no relabeling). Fixed 4 classes
  of compile bugs Qwen introduced (this is why it stalled — the screen never built):
  (1) ~8 hallucinated theme tokens (`palette-text`, `palette-text-muted`, `success-*`/`danger-light`)
  → mapped to real tokens (`palette-foreground`/`palette-muted`/`palette-primary`/`palette-danger`);
  (2) `MainPagePage.show-decision` → `show-decision` (can't qualify by component type name);
  (3) `alignment: center-items` → `center`; (4) restored the dropped `AuthRequestVM.approve()/deny()`
  callbacks so the trusted-side (Rust) seam stays live. Also reverted Qwen's edit of the **generated**
  `ui/gen/router.slint` (it had deleted the Request route). Build verified clean (`cargo build`, 0 errors).
  **Caveats for later (opus/spine):** fingerprint `"a3f1 b8c2"` + timestamp `"today 4:16 PM"` are
  hardcoded mocks — must be driven by the real signing result once `os/security` is wired.
  **qwen lane reminders:** do NOT edit anything under `ui/gen/` (generated). Use the real theme tokens
  in `@ui/theme.slint` (background, border, danger, foreground, muted, primary, secondary, surface — no
  `text`/`success`/`*-light`). Verify a screen compiles before moving on.
  **Next for qwen:** History screen, then Settings (UI-CODER-BRIEF.md).

- **[2026-06-12 opus]** Setup complete. Request screen done on `master`. Lanes + `ui` branch created
  for Qwen (branch off `master`). `src/mock_data.rs` is your sample-data lane — don't touch `main.rs`.
  **Next for qwen:** Decision screen (UI-CODER-BRIEF.md). The contract is frozen; field labels come
  from `protocol/reference/action-schemas.ts`. If you need a field that isn't there, write it here and
  I'll add it to the contract.
