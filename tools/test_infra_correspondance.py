"""Table de correspondance adresse ↔ code Rust, sur un dépôt synthétique."""
from pathlib import Path
import tempfile
import unittest

from correspondance import scan_rust, scan_notes

RUST = """//! Module de test.
pub(super) struct Market;

impl Market {
    // 004cff30 construit la liste, voir research/95.
    pub(super) fn load() -> bool {
        let a = 0x1234abcd;
        let b = 0xfeedface;
        true
    }

    fn drawn() {
        // 005a1b2c : lecteur de la fiche 173
    }
}
"""

NOTE = "Le lecteur `00561270` mène à 005a1b2c.\n"


class TableTest(unittest.TestCase):
    def test_scan_rust_attributes_addresses_to_the_enclosing_function(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "crates").mkdir()
            path = root / "crates" / "market.rs"
            path.write_text(RUST, encoding="utf-8")
            entries = scan_rust(path, root)
            addresses = {e["addr"]: e for e in entries}
            self.assertIn("0x1234abcd", addresses)
            self.assertTrue(addresses["0x004cff30"]["rust"].endswith("::load"))
            self.assertEqual(addresses["0x004cff30"]["note"], "research/95")
            self.assertTrue(addresses["0x005a1b2c"]["rust"].endswith("::drawn"))
            self.assertNotIn("0xfeeefeee", addresses)  # marqueurs de mémoire non initialisée

    def test_scan_notes_collects_research_references(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "research").mkdir()
            (root / "research" / "92-boutique.md").write_text(NOTE, encoding="utf-8")
            entries = scan_notes(root)
            self.assertEqual({e["addr"] for e in entries}, {"0x00561270", "0x005a1b2c"})
            self.assertEqual({e["note"] for e in entries}, {"research/92"})


if __name__ == "__main__":
    unittest.main()
