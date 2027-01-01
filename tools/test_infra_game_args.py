import unittest

from infra.project import CACHE, game_args


class GameArgs(unittest.TestCase):
    def test_normal_run_is_unchanged(self):
        for args in ([], ["cache"]):
            self.assertEqual(game_args(args), args)

    def test_multiplier_keeps_cache_first(self):
        self.assertEqual(game_args(["--xp", "5"]), [str(CACHE), "--xp", "5"])
        for args in (["--xp", "10", "cache"], ["cache", "--xp", "10"], ["cache", "--xp=10"]):
            self.assertEqual(game_args(args), ["cache", "--xp", "10"])

    def test_invalid_multiplier_is_rejected_before_launch(self):
        for args in (["--xp"], ["--xp", "0"], ["--xp", "-1"], ["--xp", "1.5"],
                     ["--xp", "2", "--xp", "3"], ["--xp", str(2**64)]):
            with self.subTest(args=args), self.assertRaises(SystemExit):
                game_args(args)
