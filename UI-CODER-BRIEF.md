# UI Coder Brief — nanoclaw-auth screens (🟢 local-coder tier)

You are building the **3 remaining UI screens** for the nanoclaw-auth KeyOS app: **Decision, History,
Settings**. The **Request screen is already done** — copy its pattern exactly. This is forgiving,
visual work: iterate against simulator screenshots.

> **First:** read `COORDINATION.md` (roles, lanes, branch). Work on the **`ui` branch**
> (`git checkout ui`). Your lane is `ui/**`, `src/mock_data.rs`, `i18n/**` — **never edit `main.rs`**
> or anything under `protocol/`. Use `HANDOFF.md` to flag anything you need from Opus.

## Hard rules (do NOT cross into the 🔴 security spine)

- **UI only.** Do **not** edit the signing/protocol logic, the canonical hashing, or anything under
  `~/NanoClaw/groups/main/projects/keyos-authorization/protocol/`. Do not change how `src/main.rs`
  builds or signs anything — only add UI view-model wiring (set properties, handle button taps).
- **Mock data is fine** for History/Settings — add it in `src/mock_data.rs` (extend `seed_all`); do
  **not** edit `main.rs`. Real data wiring comes later.
- **Keep it compiling.** Run `./sim.sh` after each change; if it doesn't render, fix before moving on.
- Use only `@ui/*` components and `Theme.palette-*` tokens. No hardcoded hex colors.

## The loop

```bash
./sim.sh             # builds + opens the simulator window (auto-kills any old sim)
./screenshot-sim.sh  # in another shell: saves a PNG to screenshots/, prints the path — LOOK at it
```

## The pattern (copy this — it's how the Request screen works)

1. **A `global` view-model** holds the screen's data + callbacks. See `AuthRequestVM` in
   `ui/pages/page.slint`.
2. **The page reads from the global** and renders `@ui` components. See `MainPagePage` same file.
3. **Rust sets properties + wires callbacks.** See `seed_sample_request` / `wire_decision_handlers`
   in `src/main.rs` (`ui.global::<VM>().set_x(...)`, `.on_y(...)`).
4. **Export the global** from `ui/app.slint` so Rust can reach it (see the `export { AuthRequestVM,
   ParamRow }` line).

## Components available (`@ui/...`, source at `~/.foundation/sdk/foundation-sdk-0.4.0-*/ui/ui/`)

`Button` (text, variant: ButtonVariant.primary|secondary|danger|ghost, size, full-width, disabled,
clicked), `Card` (eyebrow/title/subtitle/body/footer, accent-color), `Chip` (text, color:
ChipColor.danger|warning|primary|secondary|success), `TextArea`, `Input`, `Switch` /
`SwitchControlled` (for Settings toggles), `Divider`, `Icon`, `Toast`, `Dialog`, `Sheet`,
`SegmentedControl`. Read the `.slint` source for exact props.

## Routing (how to add a screen)

The router (`ui/gen/router.slint`) is **generated** from `props.slint` files. To add a screen, mirror
the existing second page:
- `ui/pages/<name>/page.slint` — `export component <Name>Page inherits Rectangle { … }`
- `ui/pages/<name>/props.slint` — `@rust-attr(route(path = "/<name>")) export struct <Name>Props {}`
- Navigate with `Navigate.<name>({ })` from a button (see the scaffold's `Navigate.second-page({})`).
The build regenerates the router automatically.

## The three screens

### 1. Decision (confirmation after a tap)
Shown after Approve/Deny. Reads the same request summary, shows the chosen decision big and clear
(green ✓ Approved / red ✗ Denied), the action summary, optionally a short **signature fingerprint**
(8-hex-group, gateway supplies later — mock for now), and a **Done** button. Keep WYSIWYS: show the
exact action that was decided.

### 2. History (scrollable list of past decisions)
A scrollable list (use a `Flickable` + `VerticalLayout`, or a `for entry in HistoryVM.entries`).
Each row: timestamp · action · ✓/✗ decision · notes (truncated). Mock 4-5 entries in Rust via a
`global HistoryVM { in property <[HistoryRow]> entries; }` and a `struct HistoryRow`.

### 3. Settings (which actions require approval)
A list of action types (lightning_payment, nostr_post, email_send, bash_command, …) each with a
`Switch` for "require approval". Plus read-only rows: **timeout = 90 s**, and the **signer key
fingerprint**. Use a `global SettingsVM`. Toggles can just log for now.

## Source of truth for fields

What each request actually contains (so labels/values are honest) is the canonical contract at
`~/NanoClaw/groups/main/projects/keyos-authorization/protocol/PROTOCOL.md`, and the per-action
parameter list is `protocol/reference/action-schemas.ts`. The Request screen already renders these
as `ParamRow`s — reuse that idea for the Decision screen's summary.

## Definition of done

All 3 screens render in the simulator without panics, reachable by navigation, styled with theme
tokens, screenshots captured into `screenshots/`. Don't wire real signing — that's the spine team.
