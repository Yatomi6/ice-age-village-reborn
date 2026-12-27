"""Tests synthétiques de tools/audit_ui_lang.py (aucun cache réel requis)."""
from __future__ import annotations

import contextlib
import io
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import audit_ui_lang as al  # noqa: E402
import ui_reborn_labels as ul  # noqa: E402

SAMPLE = '''\
//! Documentation : "Texte ignoré" ne compte pas.
use std::collections::HashMap;

fn label(lang: &HashMap<String, String>, key: &str, fallback: &str) -> String {
    lang.get(key).unwrap_or(fallback).to_string()
}

fn ecran_demo(lang: &HashMap<String, String>) {
    /* commentaire "avec une chaine" */
    let titre = label(lang, "MessageHUD_Quest", "OBJECTIFS");
    let aide = local("MainHelp").unwrap_or("Aide");
    let jeton = format!("{:.0} %", 1.0);
    let commande = Node::button("Prec.", Action::Command("prev".into()));
    let son = "sfx_ui_open";
    event!(3, "shop buy: {}", "x");
    let actions = ["MessageHUD_Tools_Shop", "MainOptions"];
    let table = [("DINO_WORLD", 25u32)];
    let brut = r#"Chemin "brut" ici"#;
    let vide = "";
    match action {
        Action::Back => "MainResume",
        _ => "Retour",
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn t() {
        assert_eq!(label(&lang, "Cle_Test", "repli"), "x");
    }
}
'''


def lang_blob(entries: list[tuple[str, str]]) -> bytes:
    """Blob `.LANG` synthétique au format Gameloft (big-endian)."""
    out = bytearray()
    for key, text in entries:
        key_bytes = key.encode("latin1")
        text_bytes = text.encode("utf-8")
        out.extend(struct.pack(">H", len(key_bytes)))
        out.extend(key_bytes)
        out.extend(struct.pack(">H", len(text_bytes)))
        out.extend(text_bytes)
        out.extend(struct.pack(">I", 1))
    out.extend(ul.TERMINATOR)
    return bytes(out)


def write_tree(root: Path, files: dict[str, str]) -> None:
    """Crée `crates/reborn-app/src/<nom>` pour chaque fichier fourni."""
    directory = root / "crates" / "reborn-app" / "src"
    directory.mkdir(parents=True, exist_ok=True)
    for name, content in files.items():
        (directory / name).write_text(content, encoding="utf-8")


class ScanTests(unittest.TestCase):
    def setUp(self):
        self.raws, self.mask = al.scan_literals(SAMPLE)

    def texts(self) -> list[str]:
        return [raw.text for raw in self.raws]

    def test_comments_and_doc_are_ignored(self):
        self.assertNotIn("Texte ignoré", self.texts())
        self.assertNotIn("avec une chaine", self.texts())

    def test_escapes_and_raw_strings(self):
        self.assertIn('Chemin "brut" ici', self.texts())
        raws, _ = al.scan_literals(r'let x = "a\nb\"" ;')
        self.assertEqual(raws[0].text, 'a\nb"')

    def test_line_numbers_are_reported(self):
        raw = next(r for r in self.raws if r.text == "OBJECTIFS")
        self.assertEqual(SAMPLE.splitlines()[raw.line - 1].strip()[:40].count("label"), 1)

    def test_char_literals_and_lifetimes_do_not_break_scanning(self):
        raws, _ = al.scan_literals("fn f<'a>(x: &'a str) -> char { '\"' } let y = \"ok\";")
        self.assertEqual([r.text for r in raws], ["ok"])

    def test_mask_blanks_string_contents(self):
        start = SAMPLE.index("OBJECTIFS")
        self.assertNotIn("OBJECTIFS", self.mask[start - 1 : start + 8])


class ClassifyTests(unittest.TestCase):
    def check(self, text, call, index, opener="", arm_value=False):
        return al.classify(text, call, index, opener, arm_value)

    def test_label_key_and_fallback(self):
        self.assertEqual(self.check("MessageHUD_Quest", "label", 1), al.CAT_KEY)
        self.assertEqual(self.check("OBJECTIFS", "label", 2), al.CAT_TEXT)

    def test_key_call_positions(self):
        self.assertEqual(self.check("MainHelp", "local", 0), al.CAT_KEY)
        self.assertEqual(self.check("MainOptions", "localized", 1), al.CAT_KEY)
        self.assertEqual(self.check("MainOptions", "draw_localized", 4), al.CAT_KEY)

    def test_unwrap_or_is_a_fallback(self):
        self.assertEqual(self.check("Aide", "unwrap_or", 0), al.CAT_TEXT)

    def test_shape_rules(self):
        self.assertEqual(self.check("MessageBreedingMenu_Title", "", -1), al.CAT_KEY)
        self.assertEqual(self.check("DINO_WORLD", "", -1), al.CAT_IDENT)
        self.assertEqual(self.check("sfx_ui_open", "", -1), al.CAT_IDENT)
        self.assertEqual(self.check("prev", "", -1), al.CAT_IDENT)
        self.assertEqual(self.check("?", "", -1), al.CAT_TOKEN)
        self.assertEqual(self.check("—", "", -1), al.CAT_TOKEN)
        self.assertEqual(self.check("{:.0} %", "", -1), al.CAT_TOKEN)
        self.assertEqual(self.check("Retour", "", -1), al.CAT_TEXT)

    def test_pascal_case_depends_on_position(self):
        self.assertEqual(self.check("MainResume", "", -1, arm_value=True), al.CAT_KEY)
        self.assertEqual(self.check("MainOptions", "", -1, opener="["), al.CAT_KEY)
        self.assertEqual(self.check("IceAgeBreeding", "", -1, opener="("), al.CAT_IDENT)

    def test_detail_classes(self):
        self.assertEqual(al.detail_of("shop buy: {}", "event"), "journal")
        self.assertEqual(al.detail_of("tables/21_018.bin", "path"), "chemin")
        self.assertEqual(al.detail_of("Acheter", "label"), "ui")


class ExtractTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write_tree(self.root, {"demo.rs": SAMPLE})
        self.literals = al.extract_file(
            self.root / "crates" / "reborn-app" / "src" / "demo.rs",
            "crates/reborn-app/src/demo.rs",
        )

    def tearDown(self):
        self.tmp.cleanup()

    def test_functions_are_used_as_screens(self):
        functions = {lit.function for lit in self.literals}
        self.assertIn("ecran_demo", functions)
        self.assertIn("t", functions)

    def test_test_module_is_flagged(self):
        in_tests = [lit for lit in self.literals if lit.in_tests]
        self.assertTrue(in_tests)
        self.assertTrue(all(lit.function == "t" for lit in in_tests))

    def test_empty_literals_are_skipped(self):
        self.assertNotIn("", [lit.text for lit in self.literals])

    def test_expected_classes_in_sample(self):
        by_text = {lit.text: lit for lit in self.literals if not lit.in_tests}
        self.assertEqual(by_text["MessageHUD_Quest"].category, al.CAT_KEY)
        self.assertEqual(by_text["OBJECTIFS"].category, al.CAT_TEXT)
        self.assertEqual(by_text["MainHelp"].category, al.CAT_KEY)
        self.assertEqual(by_text["MainOptions"].category, al.CAT_KEY)
        self.assertEqual(by_text["MainResume"].category, al.CAT_KEY)
        self.assertEqual(by_text["DINO_WORLD"].category, al.CAT_IDENT)
        self.assertEqual(by_text["shop buy: {}"].detail, "journal")


class ReportTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        write_tree(
            self.root,
            {
                "demo.rs": SAMPLE,
                "ui_shop.rs": 'fn draw_shop(lang: &Lang) { label(lang, "MainMiscLoading", "Chargement..."); }\n',
            },
        )
        self.paths = al.collect_sources(self.root)
        self.literals: list[al.Literal] = []
        for path in self.paths:
            self.literals.extend(al.extract_file(path, str(path.relative_to(self.root))))

    def tearDown(self):
        self.tmp.cleanup()

    def test_new_file_is_picked_up_without_screen_list(self):
        names = [p.name for p in self.paths]
        self.assertEqual(names, ["demo.rs", "ui_shop.rs"])
        report = al.build_report(self.literals, self.root)
        self.assertEqual(
            [f["path"] for f in report["files"]],
            ["crates/reborn-app/src/demo.rs", "crates/reborn-app/src/ui_shop.rs"],
        )
        shop = next(f for f in report["files"] if f["path"].endswith("ui_shop.rs"))
        self.assertEqual(shop["screens"][0]["id"], "draw_shop")
        self.assertEqual(shop["counts"][al.CAT_KEY], 1)

    def test_counts_exclude_tests(self):
        report = al.build_report(self.literals, self.root)
        summary = report["summary"]
        self.assertEqual(summary["files"], 2)
        self.assertEqual(summary["keys_unique"], 6)
        self.assertGreater(summary["test_literals"], 0)
        self.assertEqual(
            summary["literals"],
            sum(sum(f["counts"][c] for c in al.CATEGORIES) for f in report["files"]),
        )

    def test_keys_without_cache_are_unresolved(self):
        report = al.build_report(self.literals, self.root)
        self.assertTrue(all(row["status"] is None for row in report["keys"]))
        self.assertEqual(report["summary"]["keys_unresolved"], report["summary"]["keys_unique"])

    def test_catalog_comparison_uses_r13_inventory(self):
        report = al.build_report(self.literals, self.root)
        catalog = report["catalog"]
        self.assertTrue(catalog["available"])
        # R18 : l'inventaire liste les clés réellement utilisées par le code.
        self.assertNotIn("MainMiscLoading", catalog["used_not_listed"])
        self.assertNotIn("MainMiscLoading", catalog["listed_not_used"])
        # Les clés de R13 qu'aucun code n'utilise encore restent listées.
        self.assertIn("MainAbout", catalog["listed_not_used"])

    def test_markdown_and_json_render(self):
        report = al.build_report(self.literals, self.root)
        markdown = al.render_markdown(report)
        self.assertIn("## Synthèse", markdown)
        self.assertIn("`draw_shop`", markdown)
        self.assertIn("Chaînes codées en dur à localiser", markdown)
        payload = al.render_json(report)
        self.assertEqual(json.loads(payload), report)

    def test_has_hardcoded_detects_fallbacks(self):
        report = al.build_report(self.literals, self.root)
        self.assertTrue(al.has_hardcoded(report))


class MainTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name) / "repo"
        write_tree(
            self.root,
            {
                "demo.rs": 'fn ecran(lang: &Lang) { label(lang, "Demo_Key", "Repli"); '
                'label(lang, "Demo_Missing", "Repli"); label(lang, "Demo_Empty", "Repli"); }\n'
            },
        )
        self.lang = Path(self.tmp.name) / "lang"
        self.lang.mkdir()
        (self.lang / "22.pak_000.bin").write_bytes(
            lang_blob([("Demo_Key", "Texte"), ("Demo_Empty", " ")])
        )
        (self.lang / "22.pak_001.bin").write_bytes(
            lang_blob([("Demo_Key", "Texte FR"), ("Demo_Empty", "Vide")])
        )

    def tearDown(self):
        self.tmp.cleanup()

    def run_main(self, argv: list[str]) -> tuple[int, str]:
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = al.main(argv)
        return code, out.getvalue()

    def test_writes_markdown_and_json(self):
        md = Path(self.tmp.name) / "out.md"
        js = Path(self.tmp.name) / "out.json"
        code, _ = self.run_main(
            ["--root", str(self.root), "--lang-dir", str(self.lang), "--md", str(md), "--json", str(js)]
        )
        self.assertEqual(code, 0)
        self.assertIn("`Demo_Key`", md.read_text(encoding="utf-8"))
        report = json.loads(js.read_text(encoding="utf-8"))
        statuses = {row["key"]: row["status"] for row in report["keys"]}
        self.assertEqual(statuses["Demo_Key"], "ok")
        self.assertEqual(statuses["Demo_Missing"], "missing_both")
        self.assertEqual(statuses["Demo_Empty"], "empty_en")

    def test_missing_cache_keeps_working(self):
        code, out = self.run_main(["--root", str(self.root)])
        self.assertEqual(code, 0)
        self.assertIn("non vérifié", out)

    def test_strict_returns_one_on_missing_keys(self):
        code, _ = self.run_main(["--root", str(self.root), "--lang-dir", str(self.lang), "--strict"])
        self.assertEqual(code, 1)

    def test_strict_returns_zero_when_only_keys_are_used(self):
        clean = Path(self.tmp.name) / "clean"
        write_tree(clean, {"ui.rs": 'fn e(lang: &Lang) { label(lang, "Demo_Key", ""); }\n'})
        code, _ = self.run_main(["--root", str(clean), "--lang-dir", str(self.lang), "--strict"])
        self.assertEqual(code, 0)

    def test_strict_returns_one_on_hardcoded_strings(self):
        dirty = Path(self.tmp.name) / "dirty"
        write_tree(dirty, {"ui.rs": 'fn e(lang: &Lang) { label(lang, "Demo_Key", "Acheter"); }\n'})
        code, _ = self.run_main(["--root", str(dirty), "--lang-dir", str(self.lang), "--strict"])
        self.assertEqual(code, 1)

    def test_unknown_lang_dir_returns_two(self):
        code, _ = self.run_main(["--root", str(self.root), "--lang-dir", str(self.lang / "vide")])
        self.assertEqual(code, 2)

    def test_missing_sources_return_two(self):
        empty = Path(self.tmp.name) / "vide"
        empty.mkdir()
        code, _ = self.run_main(["--root", str(empty)])
        self.assertEqual(code, 2)

    def test_list_files(self):
        code, out = self.run_main(["--root", str(self.root), "--list-files"])
        self.assertEqual(code, 0)
        self.assertEqual(out.strip(), "crates/reborn-app/src/demo.rs")


if __name__ == "__main__":
    unittest.main()
