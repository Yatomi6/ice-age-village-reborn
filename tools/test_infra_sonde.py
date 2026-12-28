"""Petits exports inventés pour les outils de lecture du C."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from appels import Graph
from champs import accesses, matches_value
from ghidra_c import Body, corpus

SAMPLE = """===== entry @ 00001000 (GhidraScript)
void entry(void)
{
  /* FUN_00003000(a, 99); } */
  switch(mode) {
  case 2:
    fn_2000(
      number(1,2), 0x11U);
    break;
  default:
    log("} , fake(4)", 3);
  }
}
===== fn_2000 @ 00002000
void fn_2000(int param_1, int param_2) {
  FUN_00003000(param_2);
  if (param_1) entry();
}
===== FUN_00003000 @ 00003000
void FUN_00003000(int param_1)
{
  *(int *)(obj + 0x20) = param_1;
  if (*(int *)(obj + 32) == 1) show();
  *(int *)(obj + 0x20) += other(1, 2);
  take(obj + 32);
  obj[32] = 4;
  *(int *)(obj + 0x200) = 5;
}
===== failed @ 00004000
  (decompile failed)
##### arm 1000 insns=1
void arm_1000() { other(); }
========== slice 1000-1020
void frag() { indirect(); }
========== asm 0x1000-0x1020
void ignored() { fake(); }
===== broken @ 00006000
void broken() { fake();
"""


class SondeTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        for file in ("a.log", "b.txt"):
            (self.root / file).write_text(SAMPLE, encoding="utf-8")
        self.bodies = list(corpus([self.root]))
        self.g = Graph(self.bodies)

    def test_graph(self):
        self.assertEqual(len(self.bodies), 5)
        self.assertNotIn("fake", self.g.into)
        self.assertEqual(len(self.g.into["0x00003000"]), 1)
        chain = self.g.route(self.g.resolve("entry"), self.g.resolve("0x3000"))
        self.assertEqual([x.args for x in chain], [["number(1,2)", "0x11U"], ["param_2"]])
        row = chain[0].record(self.g.known)
        self.assertEqual((row["line"], row["branch"]), (7, "L5[0x2]"))
        self.assertIsNone(self.g.route("0x00001000", "arm_1000"))
        self.assertEqual(self.g.into["log"][0].args[1], "3")
        self.assertNotIn("fake", self.g.into["log"][0].args[0])

    def test_fields(self):
        found = list(accesses(self.bodies[2], 32))
        self.assertEqual([r["kind"] for r in found], ["écriture", "comparaison", "écriture", "adresse"])
        self.assertEqual([r["value"] for r in found], ["param_1", "1", "other(1, 2)", ""])
        self.assertEqual(found[0]["line"], 22)
        row = found[0]
        row["origins"] = self.g.origins(row["function"], row["value"], 2)
        self.assertTrue(matches_value(row, 17))
        self.assertEqual(row["origins"][0]["origins"][0]["line"], 7)
        self.assertFalse(matches_value(row, 18))

    def test_local_candidates(self):
        code = """{
  a = 1;
  if (ok) a = 2;
  if (a == 0) skip();
  b = a;
  *(int *)(obj + 32) = b;
  a = 3;
}"""
        body = Body("sample", "sample", Path("sample.c"), 1, code)
        row, = accesses(body, 32, 2)
        candidates = row["origins"][0]["origins"]
        self.assertEqual([(r["line"], r["value"]) for r in candidates], [(2, "1"), (3, "2")])
        self.assertTrue(matches_value(row, 2))
        self.assertFalse(matches_value(row, 3))

    def test_cli(self):
        def run(script, *args):
            return subprocess.run([sys.executable, str(Path(__file__).with_name(script)),
                                   str(self.root), *args, "--json"], capture_output=True)
        hit = run("champs.py", "0x20", "--origines", "2", "--valeur", "17")
        self.assertEqual(hit.returncode, 0, hit.stderr)
        self.assertEqual(len(json.loads(hit.stdout)), 1)
        miss = run("appels.py", "fake", "--depuis", "entry")
        self.assertEqual((miss.returncode, json.loads(miss.stdout)), (1, []))
        path = run("appels.py", "FUN_00003000", "--depuis", "entry", "--arg", "2")
        self.assertEqual([r["value"] for r in json.loads(path.stdout)], ["0x11U", None])
