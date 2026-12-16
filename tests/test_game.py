import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import zero_breach as game


class ProfileTests(unittest.TestCase):
    def test_rank_and_level_progression(self):
        profile = game.Profile()
        profile.add_xp(350)
        self.assertEqual(profile.rank, "GRAYMAN")
        self.assertEqual(profile.level, 2)

    def test_xp_never_becomes_negative(self):
        profile = game.Profile(xp=10)
        profile.add_xp(-100)
        self.assertEqual(profile.xp, 0)

    def test_campaign_has_ten_missions(self):
        self.assertEqual(len(game.MISSIONS), 10)

    def test_training_categories_are_populated(self):
        self.assertEqual(set(game.TRAINING), {
            "PRIVACY", "CYBER DEFENSE", "DIGITAL HYGIENE", "PERSONAL SAFETY"
        })
        self.assertTrue(all(len(items) >= 3 for items in game.TRAINING.values()))


class VaultTests(unittest.TestCase):
    def test_encrypted_round_trip_and_wrong_password_rejected(self):
        try:
            game.Vault._crypto()
        except RuntimeError:
            self.skipTest("cryptography is not installed")
        with tempfile.TemporaryDirectory() as directory:
            home, save, board = game.HOME, game.SAVE, game.BOARD
            try:
                game.HOME = Path(directory)
                game.SAVE = game.HOME / "profile.json.enc"
                game.BOARD = game.HOME / "leaderboard.json"
                original = game.Profile(codename="TESTER", xp=825, campaign=4)
                game.Vault.save(original, "a sufficiently long test passphrase")
                restored = game.Vault.load("a sufficiently long test passphrase")
                self.assertEqual(restored.codename, "TESTER")
                self.assertEqual(restored.xp, 825)
                with self.assertRaises(Exception):
                    game.Vault.load("incorrect passphrase")
            finally:
                game.HOME, game.SAVE, game.BOARD = home, save, board

    def test_tampered_save_is_rejected(self):
        try:
            game.Vault._crypto()
        except RuntimeError:
            self.skipTest("cryptography is not installed")
        with tempfile.TemporaryDirectory() as directory:
            home, save, board = game.HOME, game.SAVE, game.BOARD
            try:
                game.HOME = Path(directory)
                game.SAVE = game.HOME / "profile.json.enc"
                game.BOARD = game.HOME / "leaderboard.json"
                game.Vault.save(game.Profile(), "another sufficiently long passphrase")
                raw = bytearray(game.SAVE.read_bytes())
                raw[-1] ^= 0x01
                game.SAVE.write_bytes(raw)
                with self.assertRaises(Exception):
                    game.Vault.load("another sufficiently long passphrase")
            finally:
                game.HOME, game.SAVE, game.BOARD = home, save, board


if __name__ == "__main__":
    unittest.main()
