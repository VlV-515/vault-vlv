# Releases

GitHub Releases is the main source, and SourceForge has a copy of the ZIP.

## Prepare

1. Set the version in `package.json` and `src-tauri/Cargo.toml`, and in the badge of `README.md`.
   Run `npm install --package-lock-only` and `cargo check` so that both lock files have it too.
2. Write `.github/release-notes/vX.Y.Z.md`. The app shows what is before `## Install`.
3. Run the checks in [commands.md](commands.md), then:

   ```sh
   ./scripts/package-release.sh
   ```

4. Sign the update for the apps already installed. It asks for the password of the
   [key](#key-for-updates), and refuses an app without a certificate:

   ```sh
   ./scripts/package-update.sh
   ```

Both leave in `dist/`:

```text
Vault vlv.app
Vault-vlv-0.5.0-apple-silicon.zip
SHA256SUMS.txt
Vault-vlv-0.5.0-apple-silicon.app.tar.gz
latest.json
```

## Publish

```sh
git tag -a v0.5.0 -m "v0.5.0"
git push origin master v0.5.0
gh release create v0.5.0 \
  dist/Vault-vlv-0.5.0-apple-silicon.zip dist/SHA256SUMS.txt \
  dist/Vault-vlv-0.5.0-apple-silicon.app.tar.gz dist/latest.json \
  --title "Vault vlv 0.5.0" \
  --notes-file .github/release-notes/v0.5.0.md
```

Installed apps read `latest.json` from the release marked as latest, so a release without
it leaves them without updates. Drafts and prereleases are not offered.

## Key for updates

Create it once, outside the repository, with a password:

```sh
mkdir -p ~/.tauri
npx tauri signer generate -w ~/.tauri/vault-vlv.key
```

Copy the content of `~/.tauri/vault-vlv.key.pub` to `plugins.updater.pubkey` in
`src-tauri/tauri.conf.json`. That half is public. While it is empty, the app does not
look for updates.

**Keep a copy of `vault-vlv.key` and its password outside this Mac, and never publish them.**
Without them no installed app can be updated again, and anyone who has them can sign updates.
The first version with a key is installed by hand; the next ones arrive on their own.

To use another file, set `TAURI_SIGNING_PRIVATE_KEY_PATH`.

## Signing

macOS ties the permissions and the login item of an app to its signature. `./scripts/local-certificate.sh` creates a
certificate once, only for this Mac, and `package-app.sh` uses it from then on. To check a
build, compare this line with the one of the installed app. It must be the same:

```sh
codesign -d -r- "dist/Vault vlv.app"
```

**Do not delete `Vault vlv local` from Keychain Access.** A new certificate is another
signature, and macOS would take the app for another one. Releases always come from the Mac
that has it.

macOS still warns the first time the app is opened. Avoiding that needs the paid Apple
Developer Program: set `CODESIGN_IDENTITY` to a Developer ID, then notarize with
`xcrun notarytool` and staple with `xcrun stapler`.
