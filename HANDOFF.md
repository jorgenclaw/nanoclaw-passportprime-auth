# Handoff board — append-only status (newest on top)

Format: `[YYYY-MM-DD owner] note`. owner = opus | qwen | scott. See COORDINATION.md for the rules.

- **[2026-06-12 opus]** Setup complete. Request screen done on `master`. Lanes + `ui` branch created
  for Qwen (branch off `master`). `src/mock_data.rs` is your sample-data lane — don't touch `main.rs`.
  **Next for qwen:** Decision screen (UI-CODER-BRIEF.md). The contract is frozen; field labels come
  from `protocol/reference/action-schemas.ts`. If you need a field that isn't there, write it here and
  I'll add it to the contract.
