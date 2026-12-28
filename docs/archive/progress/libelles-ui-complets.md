# R18 — Inventaire des libellés UI complété (suite R17)

- **Tâche** : R18 `libelles-ui-complets`
- **Branche** : `agent/libelles-ui-complets`
- **Base** : `28fa15c` (Intègre agent/audit-libelles-client)
- **Date** : 26 décembre 2026
- **Périmètre** : `docs/design/ui-reborn-libelles.md`, `tools/ui_reborn_labels.py`,
  `tools/test_infra_ui_labels.py`, `tools/test_infra_audit_ui.py`,
  `docs/progress/libelles-ui-complets.md`.
- **Note** : la fiche `docs/progress/tasks/r18-libelles-ui-complets.md` n'existe
  pas sur cette base (le board de la base s'arrête à R17) ; le cadrage fourni
  par l'orchestrateur tient lieu de fiche.

## Résultat

### 1. Inventaire complété (17 clés)

Les 16 clés signalées par l'audit R17 (§5) plus `MessageOpenNest` (apparue
avec C11 `ui_nurserie.rs`, intégré après l'audit) sont ajoutées à
`docs/design/ui-reborn-libelles.md` **et** au catalogue `SCREENS` de
`tools/ui_reborn_labels.py`. Toutes existent et sont non vides en EN et FR
dans le cache local (`ok`, 0 `missing`, 0 `empty`). **Aucun texte `.LANG`
n'est recopié** : les nouvelles lignes portent `—` en EN/FR et la provenance
`22.pak_000 / 001` + fonction Rust.

| Clé | Écran (code) |
|---|---|
| `Achievement_Popup_Complete` | `hud_village` (`ui_reborn::draw_hud`, `main::draw_completion`) |
| `MainButtonPrevious` | `navigation` (`scene_ui::caption`) |
| `MainContinue` | `titre_chargement` (`scene_ui::intro`) |
| `MainHelp_Button_Back` | `navigation` (`scene_ui::caption`) |
| `MainHelp_Resources_Coins_Title` | `boutique` (`main::lang_icon_key`, `main::quest_detail`) |
| `MainHelp_Resources_Cash_Title` | `boutique` (`main::lang_icon_key`, `main::draw_completion`) |
| `MainHelp_Resources_Reputation_Title` | `boutique` (`main::lang_icon_key`) |
| `MainMiscLoading` | `titre_chargement` (`main::main`) |
| `MainMiscTapToCont` | `titre_chargement` (`scene_ui::intro`, `main::main`) |
| `MainSounds` | `pause_options` (`scene_ui::caption`, `scene_ui::draw_page`) |
| `MessageCollectionItemLocked` | `collections` (`main::main`, `ui_shop::draw_shop`) |
| `MessageCollection_Title` | `collections` (`scene_ui::caption`, `ui_reborn::draw_hud`, `ui_shop::draw_store_tabs`) |
| `MessageCoppa_Confirm` | `boutique` (`main::confirm_shop_purchase`, `ui_shop::draw_shop`) |
| `MessageOpenNest` | `nurserie` (`ui_nursery::stage_key`) |
| `MessageQuestionMark` | `navigation` (`main::missing_name_label`, `ui_shop::collection_label`) |
| `Quest_Reward` | `statut_dialogue` (`main::quest_detail`) |
| `SNS_Game_Title` | `titre_chargement` (`main::main`) |

Deux écrans transverses sont créés pour ne pas forcer un rattachement faux :
`titre_chargement` (écran titre + chargement, 4 clés) et `navigation`
(commandes `prev`/`back` partagées et repli générique, 3 clés).

### 2. Rattachements d'écran corrigés (le code montre un autre écran)

| Clé | R13 | R18 | Preuve |
|---|---|---|---|
| `MainHelp_Resources_Coins_Title` | `pause_options` (préfixe `MainHelp_`) | `boutique` | `main::lang_icon_key` / `quest_detail` |
| `MainHelp_Resources_Cash_Title` | `pause_options` | `boutique` | `main::lang_icon_key` / `draw_completion` |
| `MainHelp_Resources_Reputation_Title` | `pause_options` | `boutique` | `main::lang_icon_key` |
| `MessageContextButtonBabyReady` | `hud_village` | `nurserie` | `ui_nursery::stage_key` |
| `MessageContextButtonBabyBreedInProg` | `hud_village` | `nurserie` | `ui_nursery::stage_key` |

Notes conservées sans déplacement : `MainItem_World` (classé `inventaire`,
aussi utilisé par `ui_shop::item_description` en boutique) et
`MarketCollectionReward_Reward` (classé `collections`, aussi utilisé par
`ui_nursery::draw_detail`).

### 3. Clés encore inutilisées signalées, non supprimées (256)

Les clés de l'inventaire qu'aucun code n'utilise encore restent dans
`SCREENS` et dans le document (nouvelle section §4 « Clés présentes mais
encore inutilisées par le code »), avec un décompte par écran et les tâches
de destination (C5–C7, C10–C12, C13–C16). Elles ne sont ni supprimées ni
déplacées.

Comptage avant/après (audit croisé sur le cache local, lecture seule) :

| Étape | Clés listées | Utilisées par le code | Utilisées non listées | Listées non utilisées |
|---|---|---|---|---|
| R17 (audit précédent) | 303 | 55 | 16 | 264 |
| R18 avant synchro (base `28fa15c`, C10/C11 intégrés) | 303 | 64 | 17 | 256 |
| R18 après synchro (catalogue complété) | 320 | 64 | **0** | 256 |

L'écart 264 → 256 vient de C10 (`ui_shop.rs`) et C11 (`ui_nurserie.rs`)
intégrés entre-temps (8 clés de R13 désormais utilisées), pas d'une
suppression. L'écart 303 → 320 correspond aux 17 clés ajoutées.

### 4. Outil synchronisé

`tools/ui_reborn_labels.py` : catalogue `SCREENS` complété (17 clés, 2 écrans),
`MessageContextButtonBabyReady/BabyBreedInProg` déplacés vers `nurserie`.
`tools/test_infra_ui_labels.py` : 12 écrans attendus + test de non-régression
`test_code_used_keys_are_listed` (les 17 clés du code restent listées).
`tools/test_infra_audit_ui.py` : `test_catalog_comparison_uses_r13_inventory`
adapté (l'écart R17 `used_not_listed` est refermé, une clé R13 non utilisée
comme `MainAbout` reste bien dans `listed_not_used`).

## Commandes exécutées

```bash
git status -sb                                        # branche propre agent/libelles-ui-complets
./dev agent conflicts --mine                          # 0 shared path(s)
bash tools/agent.sh env python3 tools/audit_ui_lang.py \
    --lang-dir ~/iav-cache/lang --md /tmp/r18-audit-before.md --json /tmp/r18-audit-before.json
bash tools/agent.sh env python3 tools/audit_ui_lang.py \
    --lang-dir ~/iav-cache/lang --md /tmp/r18-audit.md --json /tmp/r18-audit.json
bash tools/agent.sh env python3 tools/ui_reborn_labels.py \
    --lang-dir ~/iav-cache/lang --keys-only --strict --md /tmp/r18-labels.md
bash tools/agent.sh env python3 -m unittest discover -s tools -p 'test_infra*.py'
./dev agent check
```

## Tests réellement exécutés

- `tools.ui_reborn_labels` : 25 tests OK.
- `python3 -m unittest discover -s tools -p 'test_infra*.py'` : **118 tests OK**.
- `python3 tools/ui_reborn_labels.py --strict` sur le cache local :
  `12 écran(s), 320 clé(s), 320 OK, 0 problème(s)`, code retour 0.
- `python3 tools/audit_ui_lang.py --lang-dir ~/iav-cache/lang` :
  12 fichiers, 64 clés distinctes, `used_not_listed = 0`, `listed_not_used = 256`.
- `./dev agent check` : code retour 0 (guard, build, Clippy, 118 tests OK ;
  seuls warnings clippy préexistants hors périmètre R18).

## Limites

- Les sorties d'audit (`/tmp/r18-audit*.md/json`) contiennent des libellés du
  client et des `.LANG` réels : restées hors dépôt, non committées.
- Les textes EN/FR **préexistants** (R13, intégrés avant R18) restent dans
  `docs/design/ui-reborn-libelles.md` ; R18 n'a ajouté aucun texte `.LANG`.
- Le rattachement des 256 clés encore inutilisées reste une déduction R13
  (confiance moyenne) : le bloc UI de `libiceage.so` n'est pas décompilé.
- Les clés composées à l'exécution (`Quest_Task_{t}`, `VIP_LEVEL_{level}`,
  `MainHelp_<suffixe>_Title`) ne sont pas vérifiables statiquement par
  l'audit (limite R17 inchangée).
- Aucun accès jeu (adb/Waydroid), aucun code Rust modifié.

## Prochaine action

Câbler C5 (pause/options) et C12 (carte/social) en remplaçant les replis
français de `scene_ui::layout` par les clés déjà listées
(`pause_options` : 32 clés à venir ; `carte_social` : 28).
