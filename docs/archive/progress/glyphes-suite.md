# F2 — Suite du mapping des glyphes

Branche `agent/glyphes-suite`, base `265932e36a475cbcead6058d767a1fde817f01ce`.

- `crates/reborn-formats/src/bsprite.rs` corrige la composition des polices
  séquentielles, avec test synthétique des deux bouclages et du cas non aligné.
- `tools/glyph_mapping.py`, `tools/glyph_corrections.json` et
  `tools/test_infra_glyph_mapping.py` complètent le latin et rétablissent
  les répertoires des atlas 5, 7, 9 et 11. La lecture des pixels situe les
  kana dans le 7 et les formes arabes dans le 11. Le schéma exporté reste à 1.
- `research/09-fonts.md` et [la méthode détaillée](../../../research/25-glyph-mapping.md)
  consignent les sources, les réserves et les 48 frames restantes.
  L’export temporaire couvre 9 813 / 9 861 frames, soit 327 de plus que F1.
  Aucun fichier du cache partagé modifié.

## Vérifications exécutées

- `python3 -m unittest discover -s tools -p 'test_infra_glyph_mapping.py'` sous
  `bash tools/agent.sh env`, 7 tests réussis.
- `bash tools/agent.sh env cargo test --locked -p reborn-formats`, 35 tests
  unitaires et 2 tests d’intégration réussis, 1 ignoré.
- `./dev agent check` réussi, y compris les 24 tests Python d’infrastructure.
  Avertissements Cargo et Clippy sans échec.
- Export stdlib hors dépôt et retour du point de code au module sur 14 cas
  des atlas 5/7/9/11. Contrôle des formes par les pixels, sans lancer le jeu.

## Suite pour l’intégration

Régénérer la table locale avec la commande de la note de recherche pour
évaluer le nouveau mapping. Contrôler en priorité les caractères CJK ajoutés
hors traduction et les deux carrés du 7 sur une autre taille de police.
Les associations de formes identiques ne prouvent pas le code d’entrée
d’origine. La composition des paires latines et le choix contextuel des
formes arabes restent à traiter côté rendu du texte.
