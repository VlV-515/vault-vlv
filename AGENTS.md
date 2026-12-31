# Vault vlv agent guide

- Always use the local `caveman` skill in `ultra` mode for this project.

Vault vlv is a personal, open source, macOS-only vault for passwords, notes, cards and files. It
lives only on the Mac. Losing what is inside is the worst bug it can have, and showing it the second.

## Start here

- `docs/ARCHITECTURE.md`: where each thing lives, and how the vault is sealed.
- `docs/commands.md`: run, check and package. `docs/release.md`: publish.
- `.claude/rules/`: what keeps the vault safe, and the interface consistent.

## Rules

- Never log, print or send what the vault says, and never open the real one: tests and development
  use `VAULT_DATA_DIR`. Development builds do not start without it.
- Rust decides and validates. The interface sends ids, never paths, and gets a secret only when the
  user asks for that one.
- No network, accounts or telemetry. Updates are the only exception.
- Out on purpose: Touch ID, sync, sharing, browser autofill, passkeys, 2FA codes and leak lookups.
- Deleting goes to Deleted for 30 days. Deleting forever always asks.
- Every visible text goes through `t()` and exists in English and Latin American Spanish.
- Colors come from the variables of `src/app.css`. As text, use `accent-ink`, never `accent`.
- Check both themes, both languages and the smallest window (760 × 520).
- No company or workplace references. Examples and screenshots are fictional.

## Before a commit

```sh
npm run check && npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run test:app
```

Commit locally in focused steps, with `feat:`, `fix:`, `docs:` or `chore:`. Do not push, tag or
publish unless the user asks.
