"""Exports C synthétiques, sans dépendance au cache local."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from loupe import select


SOURCE = """##### arm abc insns=10
outside();
switch (x) {
  case 17:
    draw(0x20);
    goto shared;
  default:
    switch (y)
    {
      case 2:
      case 3: /* case 8: } */
        show("} case 99: fake(32)", nested(
             32)); // skip(32)
        break;
    }
    done();
}
shared:
finish();
===== another @ 0123
goto shared;
"""


class LoupeTests(unittest.TestCase):
    def test_numeric_search_and_call(self):
        rows = list(select(SOURCE, find="0x020"))
        self.assertEqual([(r["line"], r["caller"]) for r in rows], [(5, "draw"), (13, "nested")])
        self.assertEqual(rows[1]["branches"], [(3, ("default",)), (8, ("0x2", "0x3"))])
        self.assertEqual(list(select(SOURCE, find="0x2")), [])

    def test_scope_and_aliases(self):
        for case in ["2", "0x3"]:
            self.assertEqual([r["name"] for r in select(SOURCE, case)], ["show", "nested"])
        self.assertEqual([r["name"] for r in select(SOURCE, "default")], ["done"])
        self.assertEqual(list(select(SOURCE, "17", "nested")), [])
        self.assertEqual(list(select(SOURCE, "17", "outside")), [])

    def test_jump_stays_in_section(self):
        jumps = [r for r in select(SOURCE) if r["kind"] == "goto"]
        self.assertEqual([r["target"] for r in jumps], [18, None])
        self.assertEqual(jumps[0]["target_branches"], [])

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "trace.txt"
            path.write_text(SOURCE, encoding="utf-8")
            cmd = [sys.executable, str(Path(__file__).with_name("loupe.py")), str(path),
                   "--case", "0x11", "--json", "--find"]
            hit = subprocess.run(cmd + ["draw"], capture_output=True, check=True)
            self.assertEqual(json.loads(hit.stdout)["line"], 5)
            miss = subprocess.run(cmd + ["fake"], capture_output=True)
            self.assertEqual((miss.returncode, miss.stdout), (1, b""))
