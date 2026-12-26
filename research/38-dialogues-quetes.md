# 38 — Validation des dialogues et textes de quêtes

Vérifié le 26 décembre 2026 sur le cache local `~/iav-cache`, en lecture seule.
Les textes localisés restent dans le cache ou dans un export local explicitement
demandé ; aucun texte propriétaire ni asset n'est écrit dans le dépôt.

## Sources et méthode

- `tables/21_003.bin` : définitions de quêtes, champs de localisation et noms
  des tâches associées. Schéma recoupé avec `research/12-quests.md` et le
  parseur Rust `reborn-formats::quests::parse_quests`.
- `tables/21_004.bin` : tâches et clés de localisation. Schéma recoupé avec
  `research/12-quests.md` et `research/23-quest-rewards.md`.
- `lang/22.pak_000..015.bin` : entrées `.LANG` big-endian
  `u16 clé / clé / u16 texte / texte UTF-8 / u32 section`, terminées par
  `00 00 00 1c`. Provenance du format : `tools/lang_extract.py`,
  `research/16-extraction-complete.md`.

`tools/quest_dialogues.py` valide les longueurs et structures des tables,
résout les liens quête→tâche, puis vérifie toutes les clés de localisation non
vides des champs de quête et des tâches liées dans chacun des fichiers `.LANG`.
Le rapport stdout ne contient que des compteurs et identifiants de slot. Pour
extraire les valeurs sur la machine locale, utiliser `--export-dir` avec un
nouveau répertoire hors du dépôt et du cache ; l'outil refuse d'écraser un
répertoire existant.

## Résultats du cache observé

- 1 320 quêtes et 1 518 tâches ; les 1 504 liens de tâche depuis les quêtes
  sont résolus, sans lien ambigu ni nom de définition dupliqué.
- Les 16 fichiers attendus sont présents ; le slot anglais de référence est
  disponible.
- 17 définitions de tâche ne sont pas référencées par une quête.
- Deux champs de localisation de quête sont vides dans la table et ne peuvent
  donc pas être vérifiés comme références.
- 6 760 clés de localisation distinctes non vides sont référencées. Les 16
  langues les contiennent toutes ; aucune clé référencée n'est manquante.
- Les valeurs de traduction vides restent visibles dans le bilan (voir
  `vides`). Le nombre de valeurs non vides s'obtient en soustrayant ce nombre
  de 6 760.
- Aucun écart de signature de paramètre n'a été détecté sur les valeurs
  non vides comparées à l'anglais. Les correspondances exactes avec l'anglais
  sont comptées séparément ; elles ne prouvent pas à elles seules une
  traduction manquante.
- Une entrée texte de `22.pak_005.bin` contient une séquence UTF-8 invalide.
  Elle est comptée et remplacée par U+FFFD en mémoire pour permettre l'analyse ;
  le rapport n'en révèle ni la clé ni le contenu.

| Slot `.LANG` | Langue identifiée | Entrées | Clés présentes / manquantes | Valeurs vides | Identiques à EN | Écarts de paramètres | Textes UTF-8 invalides |
|---|---|---:|---:|---:|---:|---:|---:|
| 000 | EN | 13 784 | 6 760 / 0 | 1 259 | — | 0 | 0 |
| 001 | FR | 13 784 | 6 760 / 0 | 1 259 | 3 | 0 | 0 |
| 002 | slot non identifié | 13 784 | 6 760 / 0 | 1 258 | 6 | 0 | 0 |
| 003 | slot non identifié | 13 784 | 6 760 / 0 | 1 259 | 5 | 0 | 0 |
| 004 | slot non identifié | 13 784 | 6 760 / 0 | 1 259 | 3 | 0 | 0 |
| 005 | japonais | 13 783 | 6 760 / 0 | 1 259 | 0 | 0 | 1 |
| 006 | coréen | 13 783 | 6 760 / 0 | 1 259 | 0 | 0 | 0 |
| 007 | chinois simplifié | 13 783 | 6 760 / 0 | 1 259 | 0 | 0 | 0 |
| 008 | slot non identifié | 13 784 | 6 760 / 0 | 1 259 | 5 | 0 | 0 |
| 009 | slot non identifié | 13 783 | 6 760 / 0 | 1 259 | 0 | 0 | 0 |
| 010 | slot non identifié | 13 783 | 6 760 / 0 | 1 258 | 1 | 0 | 0 |
| 011 | arabe | 13 783 | 6 760 / 0 | 1 245 | 0 | 0 | 0 |
| 012 | thaï | 13 783 | 6 760 / 0 | 1 258 | 0 | 0 | 0 |
| 013 | slot non identifié | 13 783 | 6 760 / 0 | 1 257 | 14 | 0 | 0 |
| 014 | slot non identifié | 13 783 | 6 760 / 0 | 5 684 | 276 | 0 | 0 |
| 015 | chinois traditionnel | 13 783 | 6 760 / 0 | 1 257 | 0 | 0 | 0 |

Les identifications de slot sont documentées pour EN/FR dans
`research/30-interface-1to1.md` et pour les autres langues nommées dans
`research/25-glyph-mapping.md`. L'index du cache ne nomme pas les autres
langues ; elles restent volontairement identifiées par numéro, sans supposition.

## Reproduction

```bash
python3 tools/quest_dialogues.py --cache ~/iav-cache
python3 tools/quest_dialogues.py --cache ~/iav-cache \
  --export-dir ~/iav-quest-dialogues
python3 -m unittest discover -s tools -p 'test_infra_dialogues.py'
```

## Confiance et limites

- **Élevée** : décompte de clés présentes/absentes, liens aux tables et
  structures binaires pour ce cache ; parseurs et valeurs restent reproductibles
  sur les sources locales.
- **Moyenne** : détection des paramètres, limitée aux formats `printf` courants
  et aux champs d'accolades positionnels/nommés. Les syntaxes de format
  propriétaires, règles de pluriel, grammaire et qualité sémantique ne sont pas
  évaluées.
- Une valeur vide peut être volontaire dans le jeu ; le script ne l'interprète
  pas comme erreur certaine. Les égalités avec l'anglais sont des indices
  mécaniques, pas un verdict sur la qualité de traduction.
- Le nom des slots 002–004, 008–010, 013 et 014 n'est pas établi par les
  métadonnées disponibles.
