# Commands

```sh
npm install
npm run dev        # the interface in a browser, with a fictional vault
npm run app        # the real app, with a fictional vault in a temporary folder
```

The password of the fictional vault is `fictional vault`. In the browser, `?lang=es`,
`?theme=light`, `?new`, `?locked`, `?empty` and `?quick` change what it shows.

## Checks

```sh
npm run check && npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
npm run test:app   # opens the real window and uses it. -- --quick skips the minute of the auto-lock
```

If `cargo` is not found, run `source "$HOME/.cargo/env"`.

## Development builds

| Variable | What it does |
| --- | --- |
| `VAULT_DATA_DIR` | Where the vault lives. Needed. The shortcut, the login item and updates stay off, and the clipboard is a private one |
| `VAULT_DEMO` | Starts with a fictional vault |
| `VAULT_FILES` | A folder with the files to import, attach and restore, instead of asking |
| `VAULT_SCRIPT` | A script that runs in the window |

## Package and install

```sh
./scripts/local-certificate.sh    # once on each Mac
./scripts/package-app.sh
```

Quit Vault vlv, and then:

```sh
ditto "dist/Vault vlv.app" "/Applications/Vault vlv.app" && open "/Applications/Vault vlv.app"
```

The vault lives in `~/Library/Application Support/dev.vlv.vaultvlv/`. Installing again does not
touch it.

`./scripts/generate-icons.sh` creates every size from `src-tauri/icons/icon.svg`.
To publish a version, see [release.md](release.md).
