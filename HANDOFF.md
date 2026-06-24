# Handoff board — append-only status (newest on top)

Format: `[YYYY-MM-DD owner] note`. owner = opus | qwen | scott. See COORDINATION.md for the rules.

- **[2026-06-24 opus] Sim click fix — DONE.** `sim.sh` now sets `WINIT_UNIX_BACKEND=x11`. Root cause:
  winit 0.30.5 on COSMIC/Wayland didn't deliver pointer events to the window; switching to the X11
  backend (via Xwayland on `DISPLAY=:1`) fixes it. Rendering still works (X11 via Xwayland). System
  xcb libs are fine glibc-wise; only libxkbcommon still comes from nixpkgs (keyboard input). Committed.

- **[2026-06-24 opus] Orientation note (scheduling diffs in NanoClaw — NOT passport-related):** the
  five modified `src/modules/scheduling/*.ts` files in NanoClaw are a defensive fix for a 2026-05-15
  runaway loop incident where `recurrence = ''` (empty string) passed the `IS NOT NULL` SQL guard and
  `CronExpressionParser.parse('')` returned a near-future next-run instead of throwing. Fix: SQL guards
  now also check `!= ''`; `central-recurrence.ts` + `recurrence.ts` added a `split(' ').length < 5`
  defence-in-depth validation before parse. **Not yet committed in NanoClaw** — Scott should land these
  when convenient.

- **[2026-06-24 opus] → QWEN TASK (ready): update `mock_data.rs` for the real 4-param lightning shape.**
  The spine half is DONE: `main.rs:current_request_hash()` now includes all 4 params and builds clean.
  Scott has decided the bolt11 display: **"Invoice  bound ✓"** (no hex — users can't verify a hash by eye).

  **Your task (UI lane only — `src/mock_data.rs`; do NOT touch `main.rs`, `protocol/`, or `ui/gen/`):**
  1. In `mock_data::seed_lightning_payment()` (or wherever the lightning Request mock rows are seeded),
     replace the current 3-row list with these 4 rows in this order:
     - `ParamRow { label: "Amount".into(), value: "5,000 sats".into() }`
     - `ParamRow { label: "Invoice".into(), value: "bound ✓".into() }`
     - `ParamRow { label: "Destination".into(), value: "scott@jorgenclaw.ai".into() }`
     - Do NOT add a `Summary` row — the `summary` field is already the headline text above the params.
  2. Run `./check.sh` → must PASS before you commit.
  3. Commit to `ui` branch: `fix(mock): 4-param lightning shape, Invoice bound ✓ display`
  4. Take a screenshot (`./sim.sh` then `./screenshot-sim.sh`) and note it in HANDOFF.md.

  Background (do not re-derive): `bolt11_sha256` is a `bytes`-typed param carrying a 32-byte sha256
  of the raw bolt11 invoice. The host checks this hash before paying (WYSIWYS). Showing raw hex is
  useless on a hardware approval display — "bound ✓" communicates the guarantee without the noise.

- **[2026-06-14 scott/opus] Sim input issue (for next session, not blocking):** the simulator window
  RENDERS the Request screen correctly but does NOT respond to mouse clicks on Deny/Approve. Likely a
  pointer-event wiring / window-focus issue in the winit+Wayland (`sim.sh`) setup, NOT our app code.
  Investigate later (try keyboard nav, or check whether the sim forwards pointer events). Screenshots work.

- **[2026-06-13 opus]** Reviewed + merged Qwen's VM dedupe (`2db6896`) to `master`. Clean — did exactly
  the spec: removed the duplicate `HistoryRow`+`HistoryVM` / `SettingEntry`+`SettingsVM` from the two
  screen files, added a single `import … from "../page.slint"` to each, left `page.slint`/`app.slint`
  untouched. `./check.sh` → PASS. No WYSIWYS field drift. `master` = `ui` = `2db6896`. Nice work.

- **[2026-06-13 opus] → QWEN TASK (DONE ✅, merged 2db6896): dedupe the duplicated VMs.**
  `HistoryRow`+`HistoryVM` and `SettingEntry`+`SettingsVM` are each defined in TWO files. It compiles only
  because Slint silently unifies same-named globals/structs — but they've already drifted cosmetically
  (`page.slint` has `was_approved`, the screen file has `was-approved`), so kill the duplication now.
  **Decision (supersedes my earlier note, which had the direction backwards):** keep `ui/pages/page.slint`
  as the ONE source — it's the central VM registry (`app.slint` imports every VM from it, and
  `AuthRequestVM`/`DecisionVM` live only there). Make the screen files import from it. Exact steps:
    1. `ui/pages/history/page.slint`: DELETE its local `export struct HistoryRow { … }` and
       `export global HistoryVM { … }`; add near the top with the other imports:
       `import { HistoryRow, HistoryVM } from "../page.slint";`
    2. `ui/pages/settings/page.slint`: DELETE its local `export struct SettingEntry { … }` and
       `export global SettingsVM { … }`; add: `import { SettingEntry, SettingsVM } from "../page.slint";`
    3. Leave `ui/pages/page.slint` and `ui/app.slint` UNCHANGED. (No cycle: `page.slint` does not import
       the screen files.)
  **Guardrail (WYSIWYS):** do NOT rename or retype any property while moving — the `page.slint` copies are
  canonical; field names/types are security-bound. Don't touch anything under `ui/gen/`.
  **Verify:** `./check.sh` → PASS before you commit. One commit on `ui`, e.g. `refactor(ui): single-source HistoryVM/SettingsVM`.

- **[2026-06-13 opus]** Reviewed + merged **History** + **Settings** to `master` — all four screens in,
  both build clean, no hallucinated tokens, routing correct. **Correction to my earlier guidance:**
  editing `ui/gen/` is fine *when it's the build regenerating it from a page's `props.slint` route
  annotation* (how you correctly added the History/Settings routes). The old "never touch ui/gen/" was
  only about the destructive hand-edit that *deleted* a route. **Build-asset gotcha:** `ui/ui` (symlink),
  `resources/`, `manifest.toml` are gitignored — a bare clone/worktree won't build until `foundation`
  regenerates them.
  Post-merge polish (opus, spine): wired the **real signer-key fingerprint** (`canonical::pubkey_fingerprint`)
  into the Decision screen + Settings, replacing the `a3f1 b8c2` / `d4e2 7f1a` mocks; fixed two **Settings
  toggle bugs** (hardcoded index `0` → `for entry[idx]`; `Switch.changed` now passes the new value);
  renamed the `on-action-toggle` callback → `action-toggle` (it generated `on_on_action_toggle` in Rust).
  Build + `cargo test` 7/7 green.
  **qwen — open cleanup (non-blocking):** `HistoryVM`/`HistoryRow` and `SettingsVM`/`SettingEntry` are each
  defined in BOTH `page.slint` and their screen file. It builds (Slint unifies same-named globals) but
  it's two sources of truth — next time you touch those screens, define them once (in the screen file)
  and `import` into `page.slint`. Decision `decided-at` is still a mock timestamp (no clock wired).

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
