# Z3RO-BR3ACH — Grayman Ultimate CLI/TUI

**An offline-first, cross-platform decision-training game** for privacy hygiene, defensive cybersecurity awareness, digital safety and everyday personal safety.

> Fictional training simulator. It does not perform real-world intrusion, surveillance, credential attacks, physical evasion, or network operations.

## Features

- Keyboard-driven terminal interface with readable menus; works in standard terminals on Linux, macOS, Windows and Android/Termux.
- Ten-mission campaign, daily challenge, training modules, XP, ranks, levels, streaks and achievements.
- Local-only leaderboard and operator profile.
- Optional encrypted profile vault using AES-256-GCM with a key derived by scrypt. No embedded encryption key.
- Atomic save replacement and restrictive file permissions where supported.
- No telemetry, accounts, network calls or background services.
- Optional data-directory override for portable/test installations.

## Requirements

- Python 3.10+
- `cryptography` for encrypted save/load (required only when saving or loading a vault).

## Install

### Linux / macOS / Void Linux

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install --upgrade pip
python -m pip install -r requirements.txt
python zero_breach.py
```

### Windows PowerShell

```powershell
py -3 -m venv .venv
.venv\Scripts\Activate.ps1
python -m pip install -r requirements.txt
python zero_breach.py
```

### Android / Termux

```sh
pkg update
pkg install python
python -m pip install --user cryptography
python ~/Z3RO-BR3ACH/zero_breach.py
```

If you are running the single file from another directory, replace the last path with its actual location.

## Run options

```sh
python zero_breach.py --version
python zero_breach.py --data-dir ./local-profile
```

The default data directory is `~/.zero-breach`. The encrypted profile is `profile.json.enc`; the leaderboard is a local, non-secret score file. Choose a unique, memorable vault passphrase of at least 12 characters. If it is lost, the encrypted profile cannot be recovered.

## Controls and data safety

- Use the numbered menu choices; enter `q` to return from a menu.
- “Panic wipe” asks for the exact word `DELETE` before removing the local save and leaderboard.
- File deletion is not guaranteed forensic erasure on SSDs, flash storage, backups or synced folders.
- The local leaderboard stores codenames and scores in plaintext. Do not use identifying or sensitive names.
- Keep backups of important saves. There is no cloud sync or recovery service.

## Gameplay

Train in four tracks: Privacy, Cyber Defense, Digital Hygiene and Personal Safety. Complete two decisions per mission, learn from the explanation, earn XP and progress through the ten-stage campaign. Hardcore is a challenge setting only; it does not delete a profile or impose real-world consequences.

## Security

Please report vulnerabilities privately to the repository maintainer. Do not commit passphrases, personal data, save files or secrets. See [SECURITY.md](SECURITY.md).

## License

GNU GPL version 3 only (GPL-3.0-only). See [LICENSE](LICENSE) and the official [GPLv3 text](https://www.gnu.org/licenses/gpl-3.0.html).
