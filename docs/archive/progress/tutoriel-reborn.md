# C15 - Tutoriel de première partie

## Etat

- Branche `agent/tutoriel-reborn`
- Module autonome `crates/reborn-app/src/ui_tutorial.rs` livrable (nom final:
  `ui_tutorial.rs`)
- Ghidra indisponible: `/tmp/ghidra_proj` absent
- Persistance `IceAgeFirstAction` non implémentée faute de format établi

## Travail réalisé

- Ajout de `crates/reborn-app/src/ui_tutorial.rs`.
- Ajout d'un état de tutoriel déterministe:
  première étape village sourcée par les clés
  `TutorialsTutorial_1_Habitat_Intro*`;
  premier écran Kung Fu Scrat via les clés `Minigame_KungFuScrat_Tuto_*`;
  premier popup Sid via `TutorialsUP13_SidDiving_Popup1`.
- Câblage minimal additif dans `main.rs`: déclaration du module, création de
  l'état après chargement `.LANG`, appel dessin/entrée en mode village.
- Documentation Ghidra/cache dans `research/55-tutoriel.md`.

## Vérifications

- `git status -sb`
- `./dev agent conflicts --mine`
- `bash tools/agent.sh env cargo test -p reborn-formats --locked` — 66 tests
  unitaires principaux, 8 tests d'intégration, 1 test doc; tous les tests
  disponibles ont passé, les captures locales restent ignorées.
- `bash tools/agent.sh env cargo test -p reborn-app --locked` — 83 tests passés.
- `rustfmt --edition 2021 crates/reborn-app/src/ui_tutorial.rs`
- `./dev agent check` à exécuter avant la remise finale

## Limites

- `/tmp/ghidra_proj` absent: aucune adresse/fonction/ordre Ghidra vérifiée.
- L'ordre des 54 étapes `TutorialsTutorial_*` reste non établi.
- Les conditions de fin et `IceAgeFirstAction` restent non établies.
- Aucun montant, aucune capture et aucune mise en page précise du tutoriel
  original n'ont été inventés.
- Le tutoriel ne rejoue pas après fin pendant la session; aucune persistance
  disque n'est ajoutée sans format preuve.
