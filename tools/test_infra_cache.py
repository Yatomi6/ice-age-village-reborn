import tempfile
import unittest
from pathlib import Path
from cachectl import run


class CacheTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.cache = self.root / "cache"
        self.snap = self.root / "snapshot"
        self.cache.mkdir()
        (self.cache / "a").write_bytes(b"one")
        (self.cache / "b").write_bytes(b"two")
        run("snapshot", self.cache, self.snap, "v1")

    def test_roundtrip(self):
        (self.cache / "a").write_bytes(b"bad")
        (self.cache / "b").unlink()
        (self.cache / "c").touch()
        with self.assertRaisesRegex(ValueError, 'missing.*b.*extra.*c.*changed.*a'):
            run("verify", self.cache, self.snap)
        new = self.root / "restored"
        run("restore", new, self.snap)
        self.assertEqual(run("verify", new, self.snap, "v1")["bytes"], 6)
        with self.assertRaises(ValueError):
            run("verify", new, self.snap, "v2")

    def test_no_overwrite_or_links(self):
        with self.assertRaises(ValueError):
            run("restore", self.cache, self.snap)
        (self.cache / "link").symlink_to(self.snap)
        with self.assertRaises(ValueError):
            run("snapshot", self.cache, self.root / "other", "v2")

    def test_damaged_backup(self):
        (self.snap / "data/a").write_bytes(b"corrupt")
        new = self.root / "restored"
        with self.assertRaises(ValueError):
            run("restore", new, self.snap)
        self.assertFalse(new.exists())
