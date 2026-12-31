# Safety of the vault

- Every change is made on a copy, written whole, and only then kept. See the top of `vault.rs`.
- A value reaches the interface only through `secret`, `copy` or `edit_item`, and those check whether
  the item is guarded. Lists and `show_item` say that a value exists, never what it is.
- Passwords, keys and values never go to a log, an error or the terminal. The types of `model.rs`
  have no `Debug` on purpose.
- Files from outside (backups, CSV) are limited in size and checked before anything is stored.
- A change to the format of `vault.json` needs a new `format` and a test that opens the previous one.
- When the vault closes, the interface forgets everything, also what was being written.
- The only network use is `update.rs`. An update is installed only with a valid signature. Never
  weaken that, and never put the private key in the repository or in a log.
- Never test over the real vault or the real clipboard.
