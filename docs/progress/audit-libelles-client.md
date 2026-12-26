# R17 — Audit des libellés d'interface du client

Branche : `agent/audit-libelles-client`. Base : main au 26/12/2026
(`git merge-base` au moment du démarrage). Fiche de tâche
`docs/progress/tasks/r17-audit-libelles-client.md` **absente** du dépôt à
cette date : le périmètre a été pris dans la consigne de l'orchestrateur
(4 fichiers autorisés) et le tableau de bord.

## Résultat

- `tools/audit_ui_lang.py` (stdlib) : scanne `crates/reborn-app/src/*.rs`,
  extrait les littéraux de chaîne (chaînes, `r#""#`, caractères,
  commentaires ignorés) et les classe en `cle_lang` / `a_localiser` /
  `identifiant` / `jeton`, avec sous-classe `ui` / `journal` / `chemin`.
  Regroupement par fichier **et par fonction englobante** : aucune liste
  d'écrans n'est figée, un futur `ui_shop.rs` (C10) est repris tel quel.
  Options : `--root` (arborescence synthétique), `--sources`, `--lang-dir`
  (croisement facultatif avec le cache local EN/FR), `--md`, `--json`,
  `--strict`, `--list-files`.
- `docs/design/ui-reborn-audit-langues.md` : comptages, classement des
  chaînes en dur, clés `.LANG` (55 distinctes, toutes `ok` en EN et FR),
  écarts avec `docs/design/ui-reborn-libelles.md` (16 clés utilisées non
  inventoriées, 264 clés inventoriées non utilisées), recommandations C5,
  C6, C7, C11–C16, limites.
- `tools/test_infra_audit_ui.py` : 29 tests synthétiques (scanner,
  classification, arbre `--root`, blobs `.LANG` synthétiques, codes retour),
  aucun cache réel requis.

Chiffres clés de l'audit (26/12/2026, 10 fichiers) : 660 littéraux hors
tests, 87 occurrences de clés `.LANG` (55 distinctes, 0 absente/vide),
331 chaînes codées en dur (271 distinctes : 209 affichables, 61 journaux,
61 chemins), 187 identifiants, 55 jetons, 283 littéraux dans les tests.

## Décisions

- Classement par **contexte d'appel** (`label(lang, CLE, repli)`,
  `local(CLE)`, `localized(lang, CLE)`, `draw_localized`, `.unwrap_or`) puis
  par forme, plutôt que par liste de clés : reste valable quand les écrans
  arrivent (C5–C16, C10).
- Une constante en majuscules (`DINO_WORLD`) et un PascalCase hors branche
  `match`/tableau de libellés (`IceAgeBreeding`) sont classés identifiant,
  pas clé `.LANG`.
- Comparaison avec l'inventaire R13 (`tools/ui_reborn_labels.py`) importée
  par le même dossier : si le fichier disparaît, la section est simplement
  omise (`catalog.available = false`).
- Aucune valeur de gameplay ni texte `.LANG` recopié dans les documents ;
  les sorties complètes restent locales (`/tmp`).

## Commandes exécutées

```bash
bash tools/agent.sh env python3 tools/audit_ui_lang.py \
    --lang-dir ~/iav-cache/lang --md /tmp/r17-audit.md --json /tmp/r17-audit.json
bash tools/agent.sh env python3 -m unittest tools/test_infra_audit_ui.py
bash tools/agent.sh env ./dev agent check
```

## Tests

- `python3 -m unittest tools/test_infra_audit_ui.py` : 29 tests, OK.
- `./dev agent check` : voir résultat en fin de note.

## Limites

- Heuristiques de classement : une clé sans underscore et hors position
  d'appel connue échappe à la détection ; quelques fragments de chemins
  restent classés `ui`.
- Les clés composées à l'exécution (`Quest_Task_{t}`, `VIP_LEVEL_{}`,
  `MainHelp_<x>_Title`) ne sont pas vérifiées : elles dépendent des tables
  du cache local.
- L'audit porte sur le code, pas sur le rendu (tenue dans le cadre, texte
  réellement dessiné).
- Le croisement `--lang-dir` n'a été lancé que sur le cache local du poste
  (lecture seule) ; la CI ne l'utilise pas.

## Prochaine action

Compléter `docs/design/ui-reborn-libelles.md` avec les 16 clés manquantes
(§5 de l'audit) avant d'attaquer C5/C6/C7, puis brancher
`tools/audit_ui_lang.py --strict` sur les lots UI suivants.
