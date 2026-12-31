<p align="center"><img src="docs/images/app-icon.png" width="128" alt="Vault vlv app icon"></p>
<h1 align="center">Vault vlv</h1>
<p align="center"><strong>Your passwords, sealed on your Mac.</strong><br>A free and open source vault for macOS, for passwords, notes, cards and files.</p>
<p align="center">
  <a href="#install"><strong>Install</strong></a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#security-and-privacy">Security</a> ·
  <a href="https://github.com/VlV-515/vault-vlv/releases/latest">Download</a> ·
  <a href="https://sourceforge.net/projects/vault-vlv/">SourceForge</a>
</p>
<p align="center">
  <img src="https://img.shields.io/badge/version-0.5.0-E6B450" alt="Version 0.5.0">
  <img src="https://img.shields.io/badge/macOS-13%2B-000000?logo=apple&logoColor=white" alt="macOS 13 or later">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-DEA584?logo=rust&logoColor=white" alt="Built with Rust and Tauri 2">
  <img src="https://img.shields.io/badge/Telemetry-None-2D7FF9" alt="No telemetry">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-8A2BE2" alt="MIT License"></a>
</p>

<p align="center"><img src="docs/images/vault-dark.png" width="820" alt="The list of the vault next to a password, with its strength and an attached file"></p>

## Why

Many password managers keep the vault on a server, behind an account. Vault vlv keeps it in sealed
files on your Mac. There is nothing to sign up for, and no server to trust.

## What it does

- **Passwords, notes, cards, bank accounts, identities**, Wi-Fi, licenses, servers and documents,
  with fields of your own, files up to 50 MB and the previous passwords.
- **Quick panel** over any app with ⌃⌥V: type, press Return, and it is copied. It can also paste.
- **Generator** of random passwords, or of words that are easy to remember.
- **Report** of weak, repeated and old passwords, made on your Mac.
- **Import** from a LastPass CSV, or another one with similar columns. You see what is
  repeated, also a card that is saved as a note too, and choose which one stays.
- **Sealed backups** in one file, that restore on any Mac with the app.
- **Folders, favorites and search.** What you delete can come back for 30 days.
- **Locks by itself** when you do not use it, when the Mac sleeps and when its screen locks.

In English and Latin American Spanish, dark and light.

<p align="center"><img src="docs/images/report-light.png" width="820" alt="The report with weak, repeated and old passwords"></p>

## Install

You need macOS 13 or later and a Mac with Apple silicon.

1. Download the ZIP from [GitHub](https://github.com/VlV-515/vault-vlv/releases/latest) or
   [SourceForge](https://sourceforge.net/projects/vault-vlv/), open it and move **Vault vlv** to
   Applications.
2. Open the app. It is not notarized by Apple, so macOS stops it the first time. Go to
   **System Settings › Privacy & Security** and click **Open Anyway**.
3. Choose a master password, and keep the recovery key somewhere that is not this Mac.

When there is a new version, the app says so. It installs only when you choose it, and only if the
author signed it.

### Coming from LastPass

Export your vault as CSV, import it from **Settings › Backup and import**, and check that everything
is there. Then make a backup. That CSV has every password in plain text: the app offers to move it to
the Trash, and you should empty it after.

## Security and privacy

- The vault is sealed with XChaCha20-Poly1305. Its key opens only with your master password or your
  recovery key, through Argon2id. Neither is stored.
- **If you lose both, nobody can open the vault**, not even the author.
- What you copy is marked as private for clipboard managers, and is cleared after 30 seconds.
- No account, no cloud and no telemetry. The app only asks GitHub for new versions, and you can turn
  that off.
- It asks for one permission, Accessibility, and only if you turn on pasting from the quick panel.
- It has not been audited by a third party, and it cannot protect an open vault from malware that is
  already on your Mac.

There is no sync, browser autofill or sharing. [How it is sealed](docs/ARCHITECTURE.md#the-vault).

## Build it

```sh
git clone https://github.com/VlV-515/vault-vlv.git
cd vault-vlv
npm install
./scripts/package-app.sh
```

It needs Node.js, [Rust](https://rustup.rs) and the Xcode command line tools.

[Commands](docs/commands.md) · [Architecture](docs/ARCHITECTURE.md) · [Releases](docs/release.md) · [License](LICENSE)
