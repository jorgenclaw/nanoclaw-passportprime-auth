# Coordination — Opus (spine) ‖ Qwen (UI), parallel coding

Decisions locked 2026-06-12. How cloud **Opus** (Claude Code) and local **Qwen** (OpenCode) work the
same repo without colliding or relaying through Scott.

## Roles
- **Opus** — architect + reviewer. Owns the contract/spine, writes per-screen briefs, **reviews every
  Qwen diff** before merge.
- **Qwen** — executor. Bounded UI tasks, one screen at a time, against a frozen interface.
- **Scott** — director + decider + merge approver. Points each model at work with one-liners; **not a
  message bus.** The repo (briefs, HANDOFF.md, commits) is how Opus and Qwen communicate.

## The interface is frozen + Opus-owned — do NOT cross
- The canonical contract lives in `~/NanoClaw/groups/main/projects/keyos-authorization/protocol/`.
  Qwen treats it **read-only**.
- **Field labels/values come from the contract** (`protocol/reference/action-schemas.ts`). Qwen must
  not invent or relabel fields: *what's shown must equal what's signed* (WYSIWYS) — a mislabel is a
  security bug, not a cosmetic one. Need a field that isn't there? Note it in `HANDOFF.md`; Opus
  changes the contract.

## Lanes (so we never conflict)
| Owner | Files |
|-------|-------|
| 🟢 Qwen | `ui/**` (all `.slint`, incl. `app.slint` exports), `src/mock_data.rs`, `i18n/**` |
| 🔴 Opus | `src/main.rs`, `src/theme.rs`, signing path, `protocol/**`, `Cargo.*`, `build.rs` |

Bridge: `main.rs` calls `mock_data::seed_all(&ui)`. Qwen adds new screens' sample data **inside
`src/mock_data.rs`** — never edits `main.rs`.

## Branches
- `master` = integration. Opus works here (spine).
- `ui` = Qwen's branch (already created off `master`). Qwen commits there. Opus reviews the diff + a
  screenshot, then merges to `master`.
- **Start Qwen with:** `git checkout ui`

## The loop (Qwen)
`edit ui/ or mock_data.rs` → `./sim.sh` → `./screenshot-sim.sh` → look → adjust. Keep it compiling.

## Handoff board
`HANDOFF.md` — append-only status: done / blocked / need-from-other / contract-changed. Everyone reads
the board + commit messages. No relaying through Scott.

## Task queue
Per-screen work orders: `UI-CODER-BRIEF.md`. Queue: **Decision → History → Settings.**
