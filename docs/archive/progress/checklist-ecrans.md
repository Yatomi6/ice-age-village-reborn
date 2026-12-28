# V4 — Référentiel de conformité des écrans et checklist de validation

Branche `agent/checklist-ecrans`, base `63cb4d9` (Intègre R4/E5, attribue
V4/P3). Date : 26 décembre 2026.

## Périmètre et fichiers livrés

- `docs/validation/README.md` : statut des écrans (base `63cb4d9`, avant R3),
  méthode H2, conventions de nommage local, actions client connues, règles
  de conformité.
- `docs/validation/01-titre-chargement.md` à
  `docs/validation/11-mini-jeux.md` : onze checklists par écran (écrans
  attendus, éléments, clés `.LANG`, tables, sons, transitions, actions de
  test, scénario H2, critères, limites).
- `research/44-checklist-ecrans.md` : synthèse sourcée du référentiel,
  inventaire des écrans attendus et écarts V3.
- `docs/progress/checklist-ecrans.md` : cette note.

Aucun fichier de code, asset, sauvegarde ni fichier partagé modifié.

## Décisions et provenance

- Regroupement par familles de clés `.LANG` (confiance élevée sur
  l'existence) et non par ID de panneau, car la correspondance ID ↔ écran
  reste non établie (recherche/30 §9.2).
- Clés, sons (xréfs Ghidra), tables et mesures HUD repris tels quels de
  recherche/30, 35, 36 et 41, sans nouvelle analyse binaire ni nouvelle
  capture.
- Les scénarios H2 sont donnés comme extraits JSON à copier dans
  `~/iav-validation/suite.json` ; seuls des chemins locaux génériques
  apparaissent, aucun asset propriétaire.
- Statuts client marqués « partiel » (boutique, quêtes, HUD) ou « absent »
  (nurserie, VIP/IAP, statut village, Dino World/loterie) d'après
  recherche/36 §2 et les touches de `crates/reborn-app/src/main.rs` à la base
  `63cb4d9` ; R3 n'est pas intégrée.

## Commandes exécutées

```bash
git status -sb
bash tools/agent.sh env ./dev agent check
```

## Vérifications

- `bash tools/agent.sh env ./dev agent check` : réussi (garde-fou Git,
  liens Markdown, build verrouillé, tests Rust, Clippy, 44 tests Python).
- Aucune capture ni comparaison exécutée dans ce lot (pas de paire
  original/Reborn à résolution égale, limite déjà connue de V3) : les
  seuils et scores restent à mesurer après R3.

## Limites

- Positions/tailles HUD = mesures de capture 938×522 (±2 px, confiance
  moyenne) ; durées de transition provisoires (0,22 s, confiance basse).
- Déclencheurs de sons interprétés (bloc UI non décompilé) ; quelques sons
  sans xréf (`sfx_ui_gold_vip_cue`, `sfx_ui_snow_clear_*`).
- Les checklists des écrans absents sont des plans de test à exécuter après
  R3 ; aucune conformité n'est constatée pour ces écrans.

## Prochaine vérification

- Après intégration de R3 : capturer l'original et le client à une même
  résolution de référence, remplir `~/iav-validation/suite.json` avec les
  scénarios des checklists, exécuter le harnais H2 et consigner les seuils
  mesurés dans les notes de campagne hors dépôt.
