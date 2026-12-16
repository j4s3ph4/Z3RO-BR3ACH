#!/usr/bin/env python3
"""Z3RO-BR3ACH — Grayman fieldcraft & defensive cyber training game.

Offline-first, cross-platform CLI/TUI. All scenarios are fictional and focused on
personal safety, privacy hygiene, and authorized defensive security.
"""
from __future__ import annotations

import argparse
import getpass
import hashlib
import json
import os
import random
import secrets
import shutil
import sys
import tempfile
import textwrap
import time
from dataclasses import asdict, dataclass, field
from datetime import date
from pathlib import Path
from typing import Any

APP = "Z3RO-BR3ACH"
VERSION = "0.2.0"
HOME = Path.home() / ".zero-breach"
SAVE = HOME / "profile.json.enc"
BOARD = HOME / "leaderboard.json"
RANKS = [(0, "RECRUIT"), (150, "OPERATIVE"), (350, "GRAYMAN"),
         (700, "SHADOW"), (1200, "GHOST"), (2000, "LEGEND"),
         (3000, "TIER-1"), (5000, "SQUAD LEAD"), (8000, "GHOST LEGEND")]

# Fictional, non-operational scenarios. No real-world intrusion or evasion steps.
TRAINING = {
    "PRIVACY": [
        ("A public photo reveals a street sign, gym logo and timestamp. What is exposed?",
         ["Location and routine clues", "Only image quality", "Nothing"], 1,
         "Review backgrounds, metadata and routine clues before sharing."),
        ("A stranger asks for your one-time login code. Best response?",
         ["Share it if they sound official", "Never share it; verify through a known channel", "Post it publicly"], 2,
         "One-time codes are secrets. Legitimate support should not need your code."),
        ("You receive an unexpected QR code promising a prize. Best action?",
         ["Scan immediately", "Verify the source and destination first", "Forward to friends"], 2,
         "Treat unsolicited QR codes like unknown links."),
    ],
    "CYBER DEFENSE": [
        ("A login alert arrives that you did not initiate. First move?",
         ["Ignore it", "Use the service's official app/site to secure the account", "Reply with your password"], 2,
         "Use a trusted route, change the password, revoke sessions and enable MFA."),
        ("A file from an unknown sender asks you to enable macros. What now?",
         ["Enable macros", "Do not open/enable; report or delete it", "Rename it"], 2,
         "Unexpected active content is a common malware delivery vector."),
        ("Which password practice is strongest?",
         ["Reuse one complex password", "Unique long passwords in a reputable manager", "Use your birthday"], 2,
         "Unique credentials limit damage from password reuse."),
    ],
    "DIGITAL HYGIENE": [
        ("A device is missing. What reduces account exposure?",
         ["Wait a week", "Use official device/account recovery to lock it and revoke sessions", "Post the unlock PIN"], 2,
         "Use the platform's lost-device controls and change exposed credentials."),
        ("An app requests contacts, microphone and location without a clear need. Best choice?",
         ["Grant everything", "Deny unnecessary permissions and review alternatives", "Disable the screen lock"], 2,
         "Apply least privilege and periodically audit app permissions."),
        ("You must use public Wi-Fi. Which habit helps most?",
         ["Avoid sensitive activity on untrusted networks; use HTTPS and trusted services", "Disable updates", "Share files openly"], 1,
         "Prefer trusted networks; keep devices updated and use encrypted services."),
    ],
    "PERSONAL SAFETY": [
        ("You feel unsafe while travelling. Best priority?",
         ["Confront the person", "Move to a staffed public place and contact trusted help", "Enter an isolated area"], 2,
         "Prioritize distance, visibility and trusted assistance; do not escalate."),
        ("A plan changes and nobody knows where you are. Good practice?",
         ["Keep it secret", "Tell a trusted contact the revised plan", "Post sensitive details publicly"], 2,
         "Share relevant check-in information privately with someone you trust."),
        ("You notice a suspicious package in a public place. What do you do?",
         ["Touch and inspect it", "Keep distance and notify local authorities/staff", "Move it"], 2,
         "Do not touch suspicious items; move away and alert responsible authorities."),
    ],
}

MISSIONS = [
    ("SIGNAL CHECK", "Build a safer digital routine.", "PRIVACY"),
    ("CREDENTIAL RESET", "Recover account security after an alert.", "CYBER DEFENSE"),
    ("CLEAN DEVICE", "Reduce unnecessary device exposure.", "DIGITAL HYGIENE"),
    ("SAFE ROUTE", "Make a sensible personal-safety decision.", "PERSONAL SAFETY"),
    ("TRUST BOUNDARY", "Recognize social engineering and protect secrets.", "CYBER DEFENSE"),
    ("FIELD REVIEW", "Audit what your public posts reveal.", "PRIVACY"),
    ("DEVICE RECOVERY", "Respond to a lost-device scenario.", "DIGITAL HYGIENE"),
    ("CHECK-IN", "Choose a safe response when plans change.", "PERSONAL SAFETY"),
    ("LINK INSPECTION", "Handle unexpected messages safely.", "CYBER DEFENSE"),
    ("GHOST PROTOCOL", "Complete the final privacy and safety review.", "PRIVACY"),
]


def clear() -> None:
    os.system("cls" if os.name == "nt" else "clear")


def slow(text: str, delay: float = 0.003) -> None:
    for char in text:
        print(char, end="", flush=True)
        time.sleep(delay)
    print()


def banner() -> None:
    print(r"""
  ______ ____  ____   ___        ____  ____  _____ ____   ____ _   _
 |__  /|___ |  _  / _       | __ )|  _ | ____|  _  / ___| | | |
   / /   __) | |_) | | | |_____|  _ | |_) |  _| | |_) | |   | |_| |
  / /_  / __/|  _ <| |_| |_____| |_) |  _ <| |___|  __/| |___|  _  |
 /____||_____|_| _\\___/      |____/|_| _\_____|_|    ____|_| |_|
                  GRAYMAN TRAINING SIMULATOR
""")


@dataclass
class Profile:
    codename: str = "GHOST"
    xp: int = 0
    heat: int = 0
    level: int = 1
    rank: str = "RECRUIT"
    missions: int = 0
    completed: int = 0
    campaign: int = 0
    streak: int = 0
    last_daily: str = ""
    hardcore: bool = False
    achievements: list[str] = field(default_factory=list)

    def update(self) -> None:
        self.rank = next((rank for threshold, rank in reversed(RANKS) if self.xp >= threshold), "RECRUIT")
        self.level = 1 + self.xp // 300

    def add_xp(self, amount: int) -> None:
        self.xp = max(0, self.xp + amount)
        self.update()


class Vault:
    """AES-GCM encrypted save; scrypt-derived key. No hard-coded secret."""
    @staticmethod
    def _crypto():
        try:
            from cryptography.hazmat.primitives.ciphers.aead import AESGCM
            return AESGCM
        except ImportError as exc:
            raise RuntimeError("Encrypted saves need 'cryptography'. Install with: python -m pip install cryptography") from exc

    @staticmethod
    def save(profile: Profile, password: str) -> None:
        AESGCM = Vault._crypto()
        salt, nonce = secrets.token_bytes(16), secrets.token_bytes(12)
        key = hashlib.scrypt(password.encode(), salt=salt, n=2**14, r=8, p=1, dklen=32)
        payload = json.dumps(asdict(profile), separators=(",", ":")).encode()
        encrypted = AESGCM(key).encrypt(nonce, payload, APP.encode())
        HOME.mkdir(mode=0o700, parents=True, exist_ok=True)
        fd, temp_name = tempfile.mkstemp(prefix=".save-", dir=HOME)
        try:
            if hasattr(os, "fchmod"):
                try:
                    os.fchmod(fd, 0o600)
                except OSError:
                    pass
            with os.fdopen(fd, "wb") as stream:
                stream.write(b"ZB01" + salt + nonce + encrypted)
                stream.flush()
                os.fsync(stream.fileno())
            os.replace(temp_name, SAVE)
            try:
                os.chmod(SAVE, 0o600)
            except OSError:
                pass
        finally:
            if os.path.exists(temp_name):
                os.unlink(temp_name)

    @staticmethod
    def load(password: str) -> Profile | None:
        if not SAVE.exists():
            return None
        AESGCM = Vault._crypto()
        raw = SAVE.read_bytes()
        if len(raw) < 48 or raw[:4] != b"ZB01":
            raise ValueError("Save format is invalid or damaged.")
        salt, nonce, ciphertext = raw[4:20], raw[20:32], raw[32:]
        key = hashlib.scrypt(password.encode(), salt=salt, n=2**14, r=8, p=1, dklen=32)
        data = json.loads(AESGCM(key).decrypt(nonce, ciphertext, APP.encode()).decode())
        allowed = set(Profile.__dataclass_fields__)
        return Profile(**{k: v for k, v in data.items() if k in allowed})


def choose(prompt: str, options: list[str]) -> int:
    print("\n" + prompt)
    for i, option in enumerate(options, 1):
        print(f"  [{i}] {option}")
    while True:
        try:
            answer = input("\n  » ").strip()
            if answer.lower() in {"q", "quit", "back"}:
                return 0
            value = int(answer)
            if 1 <= value <= len(options):
                return value
        except (ValueError, EOFError, KeyboardInterrupt):
            return 0
        print("Choose a listed number, or q to go back.")


def question(category: str) -> bool:
    prompt, options, correct, lesson = random.choice(TRAINING[category])
    print("\n" + textwrap.fill(prompt, 76))
    answer = choose("Select the safest response", options)
    if answer == correct:
        slow("  [ CLEAN ] Correct decision. +25 XP")
        print("  Lesson: " + lesson)
        return True
    slow("  [ REVIEW ] Not quite. +5 XP for the attempt.")
    print("  Best answer: " + options[correct - 1])
    print("  Lesson: " + lesson)
    return False


def run_mission(p: Profile, title: str, brief: str, category: str, reward: int = 60) -> bool:
    clear()
    banner()
    print(f"  MISSION // {title}\n")
    print(textwrap.fill(brief, 76))
    print("\n  This is a fictional decision exercise. No real systems are contacted.")
    wins = sum(question(category) for _ in range(2))
    p.missions += 1
    if wins == 2:
        p.add_xp(reward)
        p.completed += 1
        p.streak += 1
        slow(f"\n  MISSION COMPLETE  +{reward} XP")
        return True
    p.add_xp(5)
    p.streak = 0
    p.heat = min(10, p.heat + 1)
    slow("\n  MISSION NEEDS REVIEW  +5 XP | HEAT +1")
    return False


def campaign(p: Profile) -> None:
    if p.campaign >= len(MISSIONS):
        print("Campaign complete. Replay it? [y/N]")
        if input("> ").strip().lower() != "y":
            return
        p.campaign = 0
    title, brief, category = MISSIONS[p.campaign]
    if run_mission(p, title, brief, category, 75):
        p.campaign += 1
        if p.campaign == len(MISSIONS):
            p.add_xp(500)
            p.achievements.append("GHOST PROTOCOL")
            slow("\n  ★ GHOST PROTOCOL COMPLETE  +500 BONUS XP")


def daily(p: Profile) -> None:
    today = date.today().isoformat()
    if p.last_daily == today:
        print(f"Daily challenge already completed: {today}")
        return
    title, brief, category = random.choice(MISSIONS)
    if run_mission(p, "DAILY // " + title, brief, category, 120):
        p.last_daily = today
    else:
        p.last_daily = today


def profile_screen(p: Profile) -> None:
    p.update()
    print(f"""
  OPERATOR   {p.codename}
  RANK       {p.rank}       LEVEL {p.level}
  XP         {p.xp}
  HEAT       {p.heat}/10
  CAMPAIGN   {p.campaign}/{len(MISSIONS)}
  MISSIONS   {p.completed}/{p.missions}
  STREAK     {p.streak}
  MODE       {"HARDCORE" if p.hardcore else "STANDARD"}
  AWARDS     {", ".join(p.achievements) if p.achievements else "None yet"}
""")


def leaderboard(p: Profile) -> None:
    HOME.mkdir(mode=0o700, parents=True, exist_ok=True)
    try:
        entries = json.loads(BOARD.read_text()) if BOARD.exists() else []
    except (OSError, json.JSONDecodeError):
        entries = []
    entries = [e for e in entries if e.get("codename") != p.codename]
    entries.append({"codename": p.codename, "xp": p.xp, "rank": p.rank,
                    "completed": p.completed, "campaign": p.campaign})
    entries.sort(key=lambda item: int(item.get("xp", 0)), reverse=True)
    entries = entries[:10]
    temp = BOARD.with_suffix(".tmp")
    temp.write_text(json.dumps(entries, indent=2))
    try:
        os.chmod(temp, 0o600)
    except OSError:
        pass
    os.replace(temp, BOARD)
    print("\n  LOCAL LEADERBOARD — this device only")
    for i, entry in enumerate(entries, 1):
        print(f"  {i:>2}. {entry['codename']:<14} {entry['rank']:<14} {entry['xp']:>6} XP")


def panic_wipe() -> None:
    print("\n  WIPE LOCAL PROFILE AND LEADERBOARD? This cannot be undone.")
    if input("  Type DELETE to confirm: ").strip() != "DELETE":
        print("  Cancelled.")
        return
    for path in (SAVE, BOARD):
        try:
            path.unlink(missing_ok=True)
        except OSError as exc:
            print(f"  Could not remove {path.name}: {exc}")
    print("  Local files removed where the operating system allowed.")
    print("  Note: deletion is not guaranteed forensic erasure on flash storage.")


def main() -> int:
    parser = argparse.ArgumentParser(description=f"{APP} — offline fieldcraft training game")
    parser.add_argument("--version", action="version", version=f"%(prog)s {VERSION}")
    parser.add_argument("--data-dir", type=Path, help="Override local data directory")
    args = parser.parse_args()
    global HOME, SAVE, BOARD
    if args.data_dir:
        HOME = args.data_dir.expanduser()
        SAVE, BOARD = HOME / "profile.json.enc", HOME / "leaderboard.json"
    clear()
    banner()
    print(f"  VERSION {VERSION}  //  OFFLINE-FIRST  //  NO TELEMETRY")
    print("  Fictional training for privacy, digital hygiene and personal safety.\n")
    p = Profile()
    if SAVE.exists():
        try:
            password = getpass.getpass("  Vault passphrase (blank to start fresh): ")
            if password:
                p = Vault.load(password) or p
        except (ValueError, RuntimeError, OSError) as exc:
            print(f"  Save not loaded: {exc}")
            if input("  Continue with a new profile? [y/N] ").lower() != "y":
                return 1
    else:
        p.codename = input("  Choose codename: ").strip().upper()[:20] or "GHOST"
        p.hardcore = choose("Select difficulty", ["STANDARD", "HARDCORE — limited recovery"]) == 2
    while True:
        clear()
        banner()
        profile_screen(p)
        if p.heat >= 10:
            print("  BURNOUT: take a recovery break. Heat reset; no real-world consequence.")
            p.heat, p.streak = 0, 0
        action = choose("HEADQUARTERS", [
            "Training modules", "Campaign (10 missions)", "Daily challenge",
            "Operator profile", "Local leaderboard", "Save & exit",
            "Panic wipe local data", "Quit without saving",
        ])
        if action == 1:
            category = choose("TRAINING MODULES", list(TRAINING))
            if category:
                run_mission(p, list(TRAINING)[category - 1], "Practice sound decisions in a fictional scenario.",
                            list(TRAINING)[category - 1], 40)
                input("\n  Press ENTER to continue...")
        elif action == 2:
            campaign(p)
            input("\n  Press ENTER to continue...")
        elif action == 3:
            daily(p)
            input("\n  Press ENTER to continue...")
        elif action == 4:
            profile_screen(p)
            input("  Press ENTER...")
        elif action == 5:
            leaderboard(p)
            input("\n  Press ENTER...")
        elif action == 6:
            try:
                password = getpass.getpass("  Set vault passphrase (12+ characters): ")
                if len(password) < 12:
                    print("  Passphrase too short; save cancelled.")
                else:
                    Vault.save(p, password)
                    print(f"  Encrypted profile saved to {SAVE}")
            except (RuntimeError, OSError) as exc:
                print(f"  Save failed: {exc}")
            return 0
        elif action == 7:
            panic_wipe()
            return 0
        else:
            return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (KeyboardInterrupt, EOFError):
        print("\n  Session closed.")
        raise SystemExit(130)
