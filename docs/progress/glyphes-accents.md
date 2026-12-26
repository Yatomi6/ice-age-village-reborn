# C3 — Accents et glyphes manquants

- **Base** : `aef3a871968148699d6778158fca9a3c48b688ea`
- **Branche** : `agent/glyphes-accents`
- **Résultat** : l’atlas latin `1_000.bin` possède les sept accents requis.
  `tools/glyph_mapping.py` exporte maintenant pour chacun le blob source, la
  frame et la confiance élevée ; l’apostrophe droite est mappée directement
  sur la frame 9. Les tests vérifient les frames et les métadonnées.
- **Recherche** : `research/25-glyph-mapping.md` liste les codepoints et frames,
  remplace l’affirmation antérieure d’absence et explique le repli existant
  (`fold_char` puis glyphe ASCII) uniquement quand la correspondance manque.
- **Cache local** : régénéré hors dépôt dans
  `~/iav-cache/fonts/glyph-map.json`. L’atlas `1_000` contient 278 frames
  mappées et 34 frames sans codepoint ; aucune des frames de glyphes requises
  n’est absente.
- **Chemins Git** : `tools/glyph_mapping.py`,
  `tools/test_infra_glyph_mapping.py`, `research/25-glyph-mapping.md`,
  `docs/progress/glyphes-accents.md`.
- **Tests** : `bash tools/agent.sh env python3 -m unittest
  tools/test_infra_glyph_mapping.py` (7 tests, OK) ;
  `bash tools/agent.sh env ./dev agent check` (code retour 0, build/Clippy
  achevés, 53 tests OK ; avertissements workspace et Clippy dans `main.rs`,
  hors périmètre).
- **Limites** : aucun code Rust modifié ; le cache local n’est pas versionné.
