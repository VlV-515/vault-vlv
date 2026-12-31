---
name: vault-vlv-development
description: Build, fix, test and package Vault vlv, the macOS password vault made with Tauri 2, Rust and Svelte 5. Use for any change to items, encryption, locking, the clipboard, the quick panel, import, backups, attachments, the report, the generator, updates, texts, packaging or docs.
---

# Vault vlv development

## Where to change what

| Change | Start in |
| --- | --- |
| Encryption, master password, recovery key | `src-tauri/src/crypt.rs` |
| Items, folders, search, deletion, attachments | `src-tauri/src/vault.rs`, `model.rs` |
| When it locks | `src-tauri/src/watch.rs`, `macos/away.rs` |
| The fields of each kind of item | `src/lib/kinds.ts` and `Kind` in `model.rs` |
| Import | `import.rs`, `files.rs`, `ImportDialog.svelte` |
| Backups | `backup.rs`, `files.rs`, `RestoreDialog.svelte` |
| Clipboard | `macos/clipboard.rs` |
| Quick panel, menu bar, shortcut, login | `desk.rs`, `tray.rs`, `macos/`, `Quick.svelte` |
| Generator and report | `generate.rs`, `report.rs` and their components |
| Updates | `update.rs`, `Updates.svelte`, `docs/release.md` |
| A setting | `settings.rs`, `types.ts`, `Settings.svelte` |
| An action or shared state | `src/lib/app.svelte.ts` |
| Texts | `src/lib/texts.ts` |

## Verify

1. `npm run check && npm test`, `cargo test` and `cargo clippy`.
2. `npm run dev` shows the interface with a fictional vault in a browser. In its console:
   `await (await import('/tests/screens.js')).screens()`.
3. `npm run test:app` uses the real window. Add a check to `tests/app.js` for what changed.
4. If startup, permissions or packaging changed, run `./scripts/package-app.sh`.

## Finish

Update the docs that the change makes wrong, and commit locally.
