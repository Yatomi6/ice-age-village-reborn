"""Catalogue des fonctions décompilées, sur un dump synthétique sans cache local."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from cases import Case, callers_of, load, parse_addr, scan

ROOT = Path(__file__).resolve().parent

DUMP = """===== FUN_00400000 @ 00400000 size=64

void FUN_00400000(undefined4 p1)

{
  FUN_00400010(p1, "Mainstore_category_new", 0x86);
  if (p1 == 0xff0) {
    FUN_00400020();
  }
  return;
}



===== FUN_00400010 @ 00400010 size=32

void FUN_00400010(undefined4 p1, char *s, int fiche)

{
  *(int *)(p1 + 0x1148) = fiche;
  draw(s);
  return;
}



===== FUN_00400020 @ 00400020 size=16

void FUN_00400020(void)

{
  FUN_00400010(0, "toto", 0x1);
  return;
}
"""


class DumpTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.dump = Path(cls.folder.name) / "all.txt"
        cls.dump.write_text(DUMP, encoding="utf-8")

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def run_tool(self, *args):
        out = subprocess.run(
            [sys.executable, str(ROOT / "cases.py"), "--dump", str(self.dump), *args],
            capture_output=True, text=True, check=True,
        )
        return out.stdout

    def test_scan_reads_one_case_per_function(self):
        cases = load(self.dump)
        self.assertEqual([c.key for c in cases], ["0x00400000", "0x00400010", "0x00400020"])
        first = cases[0]
        self.assertEqual(first.size, 64)
        self.assertEqual(first.line, 0)
        self.assertIn(0x86, first.consts)
        self.assertIn(0xFF0, first.consts)
        self.assertIn("Mainstore_category_new", first.strings)
        self.assertEqual(first.calls, {0x400010, 0x400020})

    def test_callers_and_card(self):
        cases = load(self.dump)
        self.assertEqual(callers_of(cases, 0x400010), [0x400000, 0x400020])
        card = json.loads(self.run_tool("--addr", "0x400010", "--json"))
        self.assertEqual(card["called_by"], ["0x00400000", "0x00400020"])
        self.assertEqual(card["calls"], [])
        self.assertEqual(card["strings"], [])  # "toto" appartient à son appelant

    def test_queries_answer_where_ghidra_was_needed(self):
        self.assertIn("0x00400000", self.run_tool("--find", "0x86"))
        self.assertIn("0x00400000", self.run_tool("--str", "Mainstore"))
        self.assertIn("0x00400020", self.run_tool("--str", "toto"))
        self.assertIn("0x00400020", self.run_tool("--called-by", "0x400010"))

    def test_show_prints_the_body(self):
        text = self.run_tool("--addr", "0x400020", "--show", "--lines", "6")
        self.assertIn("void FUN_00400020", text)

    def test_dossier_answers_one_term_in_one_call(self):
        text = self.run_tool("--dossier", "0x86")
        self.assertIn("constante 134 (0x86)", text)
        self.assertIn("0x00400000", text)
        missing = subprocess.run(
            [sys.executable, str(ROOT / "cases.py"), "--dump", str(self.dump), "--dossier", "0xdead"],
            capture_output=True, text=True,
        )
        self.assertEqual(missing.returncode, 1)
        self.assertIn("aucune fonction", missing.stdout)

    def test_tree_walks_calls_both_ways(self):
        text = self.run_tool("--tree", "0x400000", "--depth", "1")
        self.assertIn("↓ 0x00400010", text)
        self.assertIn("↓ 0x00400020", text)
        self.assertIn("↑ 0x00400000", self.run_tool("--tree", "0x400010", "--depth", "1"))

    def test_grep_lists_function_names(self):
        text = self.run_tool("--grep", "FUN_004000")
        self.assertIn("3 fonction(s)", text)

    def test_addresses_accept_hex_and_bare_hex(self):
        self.assertEqual(parse_addr("0x5faf64"), 0x5FAF64)
        self.assertEqual(parse_addr("5faf64"), 0x5FAF64)
        self.assertEqual(parse_addr("42"), 42)

    def test_missing_dump_is_reported_not_guessed(self):
        out = subprocess.run(
            [sys.executable, str(ROOT / "cases.py"), "--dump", "/nonexistent/all.txt", "--stats"],
            capture_output=True, text=True,
        )
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("dump introuvable", out.stderr)

    def test_scan_tolerates_unknown_lines(self):
        case = list(scan(iter(["pas un en-tête", "encore moins"])))
        self.assertEqual(case, [])
        self.assertEqual(Case("x", 1, 2, 0).key, "0x00000001")


if __name__ == "__main__":
    unittest.main()
