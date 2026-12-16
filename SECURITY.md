# Security Policy

Z3RO-BR3ACH is an offline educational game. It does not conduct real-world intrusion, surveillance, credential attacks, physical evasion or network operations.

## Reporting

Use GitHub's private vulnerability reporting feature where available. Include the affected version, impact and reproducible steps. Never include passphrases, personal data or encrypted vault files.

## Local data protection

- Operator profile saves use Argon2id key derivation and XChaCha20-Poly1305 authenticated encryption.
- A lost passphrase cannot be recovered.
- No encryption key or default passphrase is embedded in the application.
- Panic wipe removes the local vault file where the OS permits, but cannot guarantee forensic erasure on flash media, snapshots or backups.
- The game has no telemetry or network dependency.
