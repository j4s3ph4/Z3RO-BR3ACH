# Z3RO-BR3ACH — Grayman Ultimate

**An offline-first, cross-platform Rust terminal game by f4lkN Studios**, combining a fictional command-and-support campaign with civilian resilience, privacy education and defensive cybersecurity training.

Z3RO-BR3ACH places players in the role of GHOST, a member of the fictional GRAYMAN Group. Through an explorable campaign and a simulated Security Operations Center, players practise verifying information, safeguarding identities, coordinating civilian support, documenting incidents and preserving evidence.

**Core features**
- Five-stage top-down civilian-resilience campaign with exploration, supplies, support objectives and progression.
- Six learning tracks covering privacy, defensive cyber, digital hygiene, personal safety, authorized security labs, and command and logistics.
- Offline SOC simulation with three fictional incidents, severity ratings, analyst roles, ordered response stages and scoring.
- Encrypted local operator profile, XP, ranks, daily challenges and campaign awards.
- Defensive learning labs using synthetic or explicitly authorized material; no live scans or external connections.
- Keyboard-driven Ratatui interface for Linux, Android/Termux and other supported Rust platforms.

**Privacy and safety:** no telemetry, accounts, background services or live network operations. All SOC alerts and endpoint actions are simulated. The game emphasizes civilian protection, lawful reporting, responsible security learning and accountable support.

**License:** GNU General Public License v3.0 only (**GPL-3.0-only**). Created by **f4lkN Studios**.

## Story: The Black Veil Trilogy

The full three-season narrative is in [STORYLINE.md](STORYLINE.md). You are **GHOST**, an elite operator in the fictional international **GRAYMAN Group**, a special-operations task force with a strict civilian-protection mandate. Across three seasons, the unit confronts a fictional fascist dictatorship, a Stalinist-style police state and a modern expansionist autocracy. Each regime is an invented antagonist archetype—not a portrayal of a real individual.

The campaign is a military techno-thriller about resisting authoritarianism, protecting civilians, preserving evidence, countering propaganda and supporting lawful transitions. It does not glorify fascism or dictatorship. The player is never asked to carry out real-world attacks or operational violence.

## Rust edition

The primary game engine is Rust 2021 with a full-screen Ratatui interface and Crossterm keyboard handling.

### Features

- Playable top-down exploration campaign with a tile map, collision, world objects, inventory, NPC rescue objective and mission completion.
- WASD / arrow-key movement and contextual interaction; progress and world state are stored in the encrypted operator profile.
- Interactive terminal UI with keyboard navigation and mission debriefs.
- Three-season campaign framework, with six story chapters per season planned, alongside six training tracks.
- Privacy, defensive cyber, digital hygiene and personal safety scenarios.
- Defensive tool labs: Nmap, Ghidra, Wireshark, tcpdump, Semgrep, Trivy, OpenSSL, OWASP ZAP, SHA-256 utilities and YARA.
- Military-inspired command-and-support curriculum: incident reporting, logistics accountability, safe medical handover, duty of care and after-action review.
- Playable offline SOC campaign with a three-incident queue, severity labels, analyst role selection, simulated endpoint containment, encrypted-profile incident history (last 20), per-incident scoring and after-action review; no live network actions.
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

- Headquarters: select **SOC // simulated incident response** to start the local incident exercise.
- SOC: 1 validate alert, 2 contain simulated endpoint, 3 preserve evidence, 4 review/advance incident; 5 analyst, 6 response coordinator, 7 evidence custodian; after all three incidents, E exports a local JSON after-action report and R restarts the exercise. Incident history is retained across restarts (last 20 records).

- Up / Down: navigate menus.
- Enter: select.
- WASD / Arrow keys: move around the campaign map.
- E / Enter: interact with radios, supplies, civilians and exits.
- 1 / 2 / 3: answer optional training scenarios.
- Esc: return.
- Q: quit from headquarters.

## Learning and safety scope\n\nZ3RO-BR3ACH teaches civilian preparedness and resilience through fictional interactive scenarios: emergency communication, evacuation information verification, go-bag planning, flood and wildfire awareness, assisting vulnerable neighbours within your ability, privacy, misinformation resistance and lawful evidence preservation. It is not military training, combat instruction, weapons training, tactical movement instruction or a substitute for certified first-aid, emergency-management or local-authority guidance. In real emergencies, follow local emergency services and qualified responders.\n\n## Command and support curriculum

The **Command & logistics** track uses a military-style organizational setting without teaching combat or violence. It covers situation reporting, accountable supply management, coordination with qualified medical responders, lawful escalation, civilian safeguarding and after-action learning. It does not teach weapons use, targeting, raids, ambushes, combat tactics or operational violence.

## Authorized security-tool missions

The optional **Authorized security labs** track introduces tools as defensive learning exercises:

- **Wireshark / tcpdump:** analyze supplied PCAPs or narrowly scoped loopback traffic; treat captures as sensitive data.
- **Semgrep:** review toy projects or authorized source code with static analysis and validate findings.
- **Trivy:** scan owned toy projects and container images for dependency and configuration risks.
- **OpenSSL:** inspect training certificates and understand certificate chains; never share private keys.
- **OWASP ZAP:** use passive or baseline checks against a deliberately vulnerable local app you control.
- **SHA-256 utilities:** compare file digests for integrity; a matching hash does not prove a file is safe.
- **YARA:** test simple detection rules against benign offline samples; matches are leads, not verdicts.

- **Nmap:** practice service inventory against `127.0.0.1` (your own loopback interface). Keep scans limited to systems you own or have explicit written authorization to assess. Do not scan public ranges or third-party networks as part of the game.
- **Ghidra:** import a supplied benign training binary into an isolated project and perform static inspection. Record hashes, strings, functions, tool version and uncertainty. Do not execute unknown samples on your everyday device.

The game does not execute these tools, capture traffic or launch scans itself. The SOC exercise is a deterministic local simulation and does not connect to a SIEM, endpoint, network or external service. It teaches concepts and safe lab boundaries; install tools separately from their official project sources and follow their documentation. Keep all testing within systems and data you own or are explicitly authorized to assess.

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
