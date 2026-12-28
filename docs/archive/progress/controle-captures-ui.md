# R20 — Matrice de contrôle visuel captures ↔ écrans UI Reborn

- **Branche / base** : `agent/controle-captures-ui`, base `14e698f`
  (« Prépare la vague C17, C15, Q4 et R20 »).
- **Périmètre** (docs/tools uniquement, aucun Rust, aucun lancement du jeu) :
  - `tools/ui_capture_matrix.py` — matrice captures ↔ écrans, Python 3
    standard uniquement ;
  - `tools/test_infra_capture_matrix.py` — tests synthétiques (dossier
    temporaire privé, jamais le dossier réel) ;
  - `docs/design/ui-reborn-controle-captures.md` — tableau lisible, légende,
    checklists C17 et V13, limites et points à confirmer ;
  - `docs/progress/controle-captures-ui.md` — cette note.

## Résultat

- **Outil** : `tools/ui_capture_matrix.py` accepte le dossier des captures en
  argument (défaut :
  `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`), vérifie la
  présence et le compte des 28 PNG attendus (liste stable dérivée de
  `docs/design/inventaire-captures.md`), signale les captures manquantes, en
  trop et les noms inattendus, puis produit la matrice : capture ↔
  écran/famille ↔ module Reborn actuel ↔ raccourcis (`docs/joueur.md`) ↔
  états/variantes ↔ familles de clés `.LANG` ↔ statut (`couvert`, `partiel`,
  `non couvert`, `à confirmer`). Aucune image n'est lue, décodée ni copiée ;
  les sorties Markdown/JSON sont reproductibles et sans horodatage.
- **Vérification sur le dossier local hors dépôt** : 28/28 captures
  appariées, 0 manquante, 0 en trop, 0 nom inattendu.
- **Couverture constatée** (code au 27 déc. 2026, avant C17/C15) : 9 captures
  `couvert`, 12 `partiel`, 7 `non couvert`, 0 `à confirmer` parmi les 28 PNG ;
  11 entrées hors captures (3 `non couvert`, 8 `à confirmer`).
  Écrans non couverts marqués : popups de contexte (#2, #26), tiroir latéral
  (#3), mini-jeu d'éclosion (#14), boutique IAP (#18, #19), carte du monde
  (#28), nom du village, social complet, tutoriel ; hors captures : options,
  succès, déblocages, statut, événements, détail/achat boutique,
  résultat/pause de mini-jeu, survol/appui/focus.
- **Notes de couverture** consignées dans le rapport (`partiel`) : pastilles
  de collecte absentes (#1/#5/#21), prix en cœur non géré (#8), compteur
  « Families Completed » à `-` (#10/#11), page VIP texte simple (#17), tip et
  barre de progression absents au chargement (#20/#25), bouton Skip masqué
  (#4/#23), bouton Play inactif (#27).
- **Document** : `docs/design/ui-reborn-controle-captures.md` ; les tableaux
  de la matrice y sont la copie exacte de la sortie de l'outil (comparée ligne
  à ligne).

## Commandes et tests exécutés

```sh
python3 tools/ui_capture_matrix.py --list-captures        # 28 lignes
python3 tools/ui_capture_matrix.py                        # 28/28 appariées
python3 tools/ui_capture_matrix.py --md /tmp/r20-matrix.md
python3 -m unittest discover -s tools -p 'test_infra_capture_matrix.py'
python3 tools/infra/guard.py
python3 -m unittest discover -s tools -p 'test_infra*.py'
bash tools/agent.sh env ./dev agent check
```

- Tests synthétiques `test_infra_capture_matrix.py` : 24 tests verts (compte
  conforme, capture manquante, capture en trop, noms inattendus, dossier
  absent, stabilité de sortie, ordre de création indifférent, absence de
  dépendance au cache ou à `HOME`, codes retour 0/1/2, sorties Markdown/JSON).
- `bash tools/agent.sh env ./dev agent check` : code de sortie 0 (guard,
  liens, formatage, build workspace, tests workspace, clippy, 142 tests
  infra `test_infra*.py` OK).

## Limites

- Une seule résolution de référence (1168 × 730) et aucun état interactif
  observable (survol, appui, focus, transitions) : ces points restent
  `à confirmer`.
- Couverture évaluée avant l'intégration de C17/C15 et alors que C5, C6, C7
  et C12 sont encore bloquées : les statuts correspondants sont à réactualiser
  après leur intégration.
- Les statuts reposent sur la lecture du code `crates/reborn-app/src/*.rs` au
  27 déc. 2026 ; R20 n'a modifié aucun fichier Rust.
- Les familles `.LANG` viennent du catalogue `tools/ui_reborn_labels.py`
  (R13/R18) ; leur présence dans les blobs reste vérifiée par cet outil, pas
  par R20.
- Aucun raccourci non documenté dans `docs/joueur.md` n'a été inventé
  (`—` pour les écrans non livrés).

## Prochaine vérification

- Après C17 et C15 : relancer `python3 tools/ui_capture_matrix.py --strict`
  puis reporter les statuts modifiés dans
  `docs/design/ui-reborn-controle-captures.md` (tableau et synthèse).
- Pour V13 : produire les preuves locales 1280×720 et 938×522 hors dépôt dans
  `~/iav-validation/ui-reborn/` et suivre la checklist §5 du rapport.
