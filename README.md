# Z3RO-BR3ACH — Grayman Ultimate

**A professional, offline-first Rust terminal training game** by f4lkN Studios for privacy awareness, defensive cybersecurity, digital hygiene and everyday personal safety.

> Fictional educational scenarios only. This project does not perform real-world intrusion, credential attacks, surveillance, physical evasion, network operations or unauthorized testing.

## Story: The Quiet Signal

The full campaign narrative is in [STORYLINE.md](STORYLINE.md). You are a new analyst recruited by the fictional **Civic Signal Bureau**, a small public-interest team helping communities withstand a wave of digital manipulation called **The Quiet Signal**. The threat is not a supervillain or a single exploit: it is the accumulation of overshared personal details, reused credentials, unsafe devices, deceptive messages and poor safety habits.

Across ten linked chapters, you earn trust by protecting people, verifying claims, reducing unnecessary exposure and helping the Bureau restore confidence. The central rule is simple: **observe carefully, disclose less, verify independently, and protect people first.** There are no real targets, intrusion mechanics or offensive operations.

## Rust edition

The primary game engine is Rust 2021 with a full-screen Ratatui interface and Crossterm keyboard handling.

### Features

- Interactive terminal UI with keyboard navigation and mission debriefs.
- Ten-stage campaign built around the *Quiet Signal* storyline and four training tracks.
- Privacy, defensive cyber, digital hygiene and personal safety scenarios.
- XP, ranks, levels, streaks and campaign awards.
- Daily challenge with one attempt per local day.
- Offline-first operation: no account, telemetry, network connection or background service.
- Local operator vault encrypted with XChaCha20-Poly1305.
- Argon2id-derived encryption key, random salt and nonce, authenticated tamper detection.
- Previous Python prototype retained as a legacy edition during the Rust transition.

## Requirements

- Rust 1.75+ (stable recommended).
- A terminal supporting alternate screen and keyboard input.
- Android/Termux support depends on the target toolchain and availability of Rust dependencies.

## Build and run

```sh
git clone https://github.com/j4s3ph4/Z3RO-BR3ACH.git
cd Z3RO-BR3ACH
cargo run --release
```

### Void Linux

```sh
sudo xbps-install -S rust cargo pkg-config
cargo build --release
./target/release/z3ro-breach
```

### Android / Termux

```sh
pkg update
pkg install rust git
git clone https://github.com/j4s3ph4/Z3RO-BR3ACH.git
cd Z3RO-BR3ACH
cargo build --release
./target/release/z3ro-breach
```

### Windows PowerShell

```powershell
git clone https://github.com/j4s3ph4/Z3RO-BR3ACH.git
cd Z3RO-BR3ACH
cargo run --release
```

## Controls

- Up / Down: navigate menus.
- Enter: select.
- 1 / 2 / 3: answer a scenario.
- Esc: return.
- Q: quit from headquarters.

## Profile vault

The app stores the encrypted operator profile in the OS-specific per-user application data directory. The vault uses Argon2id to derive a key from your passphrase and XChaCha20-Poly1305 for authenticated encryption. Use a unique passphrase of at least 12 characters. A lost passphrase cannot be recovered.

Choose **Save & exit** to save. **Quit without saving** deliberately skips the save operation. Panic wipe removes the local vault file where the operating system permits; it is not guaranteed forensic erasure from flash storage, snapshots or backups.

## Development

```sh
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

## License

This project is licensed under **GNU GPL-3.0-only**. See [LICENSE](LICENSE) and the official [GPL version 3 text](https://www.gnu.org/licenses/gpl-3.0.html).
