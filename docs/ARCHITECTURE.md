# Architecture

Rust keeps the vault and checks every change. Svelte shows it. After each change the interface asks
for a `View` (folders, counts and the ordered list) that has titles and no secrets.

## The vault

The folder of the app has:

| File | What it is |
| --- | --- |
| `vault.json` | The sealed key, twice, and the sealed vault |
| `files/<id>` | One attachment each, sealed with a key of its own that lives inside the vault |
| `settings.json` | Theme, language and times. Not sealed, because it is needed while the vault is closed |

- One random key of 256 bits seals everything with XChaCha20-Poly1305. Each thing says what it is as
  additional data, so one cannot take the place of another.
- That key is stored sealed twice: with the master password and with the recovery key (160 random
  bits). Both go through Argon2id with 64 MB and 3 passes.
- Changing the master password makes another key and another recovery key.
- Outside the seal you can see the size of the vault, how many files it has and when it changed.
- A change is made on a copy and written beside the vault, then moved into its place. If something
  fails, what was there stays.
- A value goes to the interface only when the user asks for that one. An item can also ask for the
  master password again, and that is decided in Rust.
- What is being written is kept in memory, sealed, so that locking does not lose it.
- Memory is erased when the vault closes, as far as the libraries allow. The web view can keep copies
  of what it showed until macOS reuses that memory.

A `.vaultvlv` backup is a ZIP with the same sealed files. It opens with the master password or the
recovery key of the day when it was made. Restoring over a vault brings what is missing or newer, and
what a newer item replaces stays in its history. A damaged attachment is left out and named; it does
not stop the rest.

## Rust, `src-tauri/src`

| File | What it does |
| --- | --- |
| `crypt.rs` | Keys, sealing and the recovery key |
| `vault.rs`, `model.rs` | Items, folders, search, deletion, history and attachments |
| `commands.rs`, `files.rs`, `desk.rs` | What the interface can call |
| `watch.rs` | Locks after a while, or when the Mac sleeps or its screen locks |
| `import.rs`, `backup.rs` | CSV files and backups |
| `repeated.rs` | What an import would bring twice, and which one to keep |
| `generate.rs`, `report.rs` | New passwords, and which ones need attention |
| `settings.rs` | What is not secret |
| `update.rs` | Updates, the only use of the network |
| `menu.rs`, `tray.rs` | The menu bar of the app, and its icon at the right |
| `macos/` | Clipboard, quick panel, pasting, sleep and login item. The only place with `unsafe` |
| `demo.rs` | A fictional vault, only in development builds |

## Interface, `src`

| File | What it does |
| --- | --- |
| `App.svelte` | The three columns, or the door while it is closed |
| `lib/app.svelte.ts` | State and actions |
| `lib/api.ts`, `lib/demo.ts` | The calls to Rust, and their fictional answers in a browser |
| `lib/kinds.ts` | Icon, color and fields of each kind of item |
| `lib/texts.ts` | Every text, in both languages |
| `components/` | One file for each part of the window. `Quick.svelte` is the quick panel |

## macOS

- The copy is marked as concealed and only for this Mac, also with ⌘C on a selection. It is cleared later only if nothing else
  was copied since.
- The quick panel takes the keyboard without activating the app, so the one in front stays there.
  Pasting sends Command-V to it, and needs Accessibility.
- The first time, the panel waits until it is drawn before showing.
