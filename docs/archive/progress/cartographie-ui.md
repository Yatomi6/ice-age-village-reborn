# C21 — Cartographie Ghidra des panneaux UI (transmission)

Branche `agent/cartographie-ui`. Base annoncée
`ad7cdd1669e03e79e18347db1d10de01a2c0723a`, base réelle du worktree
`fac10be4822456f78bec8f6a40fef970e03c713f` (les deux commits de prompts
C21/C22 s'intercalent).
Périmètre : [carte des panneaux](../../../research/64-ui-panneaux.md) et trois
scripts de lecture (`tools/ghidra/UiPanelMap.java`, `UiPanelFind.java`,
`UiSlice.java`). Aucun changement Rust, aucun asset, aucune capture. Toutes
les sorties brutes restent hors dépôt dans `/home/yatomi/tmp/c21/`.

## Projet Ghidra et binaire

- Copie privée neuve : `cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep}
  ~/tmp/ghidra_proj_c21/` (744 Mo). Les projets d'origine n'ont pas été
  ouverts. Traitements sérialisés.
- `Info.java` sur la copie : `imageBase=00100000`, cible `libiceage.so`,
  `55e500` et `55e820` ont une fonction, `5614fc` non (cible du switch).
- SHA-256 du binaire et métadonnée Ghidra identiques :
  `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`.

## Commandes exécutées

```bash
d=~/tmp/ghidra_proj_c21
rungh() {
  bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
    "$d" iav -process libiceage.so -noanalysis -scriptPath "$PWD/tools/ghidra" -postScript "$@"
}
rungh Info.java 55e500 55e820 5614fc -postScript HudFlow.java   # log 01
rungh UiPanelMap.java  ~/tmp/c21/panelmap.txt                   # log 02-03
rungh UiPanelFind.java ~/tmp/c21/find.txt Mainstore_category MessageBreedingMenu \
  MessageCollection VIP_ MessageIAP MessageDaily Network_WorldMap Tutorials Minigame_ Cloud_ ...
rungh UiSlice.java     ~/tmp/c21/slices-small.txt 55e9a4-55ea74 561e2c-561e4c ... (14 tranches)
rungh DecompAt.java 497640                                      # ouvreur de panneau
rungh DecompAt.java 4bcc38                                      # fermeur de panneau
rungh DecompAt.java 4945ec 493fcc 4d0708 49e3a4 4cc6d0 4e39bc 4e3858 4e3b1c 493de0
rungh DecompAt.java 4cc148 494228 4e590c
rungh DecompAt.java 61cda4 683f84 61dc74 61e5f0 6ce2e4 78b758 514d2c 514d8c \
  61cba4 619f8c 803490 645278 8182e8 7d79ac 824c48 740224
```

Logs : `01-info-hudflow`, `02-panelmap`, `03-panelmap`, `04-open`,
`05-small`, `06-slices`, `07-callbacks`, `08-open2`, `09-close`,
`10-helpers` et les extractions `panelmap*.txt`, `find.txt`, `summary*.txt`.

## Vérifications

- Dispatch : `55e9a4` `cmp w28,#0x73` / `b.hi 5cc1dc`, table i32 relative à
  `1659640`, 116 entrées, `P=0` → `5614fc`. Confirmé par la tranche
  décompilée (`DAT_01659640 + *(int*)(DAT_01659640 + P*4)`, garde `P<0x74`).
- 21 entrées pointent l'épilogue `5cc1dc` (aucun bras de dessin).
- Bras partagés `55ea78`, `55eb20`, `55eb40` (délégation hors FDE) et
  constantes spéciales limitées à P=13 et P=45 (masque `0xc0d200000002000`,
  bits 13 et 45 utiles).
- Ouvertures : `497640(ui,id,0,1)` confirmé ouvreur (switch sur `id`) ;
  callbacks HUD décompilés → panneaux 13 (Shop), 30 (Collection), 19
  (Breeding), 12 (Menu), 51 (bouton i=7).
- `bash tools/agent.sh env ./dev agent check` exécuté avant remise : voir
  résultat ci-dessous.

## Limites

- Parcours en largeur limité aux branchements directs : sous-tables de
  P=29 (`165a80c`) et P=30 (`165eb84`) non résolues ; compteurs de bras
  approximatifs pour P=12, 41, 44, 58, 90, 103 (débord possible sur la
  table voisine).
- Queues de code partagées : une chaîne attribuée à un panneau peut venir
  d'un bras commun (noté pour P=12 et P=19).
- Validation purement statique : aucune capture, aucun point d'arrêt.
  Les panneaux à confiance basse (P=3, 5, 8, 11, 35, 36, 55, 80, 102, 104,
  110, 111) et les 21 panneaux sans bras restent à identifier.

## Prochaine action recommandée

1. Résoudre les tables de sous-dispatch de P=30 (Collections) et P=29,
   puis vérifier les bornes des grosses tables.
2. Décoder P=12 (Menu/pause) après P=0 : c'est le hub de tous les écrans de
   réglage.
3. Retrouver les appelants de `497640` pour nommer les 21 panneaux sans
   bras de dessin.
4. Confronter la carte aux captures locales (C22) pour valider P=13 et P=30.

## Coordination : `./dev agent finish` bloqué

`./dev agent conflicts --mine` et `./dev agent finish` signalent un
chevauchement avec `agent/menu-pause` sur `crates/reborn-app/src/main.rs`,
et `finish` s'arrête sur « Coordinate overlapping files before handoff ».

Ce chevauchement est un **artefact de comparaison**, pas un conflit réel :
`tools/infra/agents.py` prend `git merge-base HEAD <autre branche>` comme
base commune, or `agent/menu-pause` est ancrée sur
`d29b0b097aa84c508cb8f26526f26417960fedd5`, antérieure à la base de cette
tâche. Tout le diff de `main` entre ces deux commits (dont
`crates/reborn-app/src/main.rs`) est donc attribué à C21.

Périmètre réellement modifié par C21 :
`git diff --name-only fac10be..HEAD` →
`research/64-ui-panneaux.md`, `docs/progress/cartographie-ui.md`,
`tools/ghidra/UiPanelMap.java`, `tools/ghidra/UiPanelFind.java`,
`tools/ghidra/UiSlice.java`. Aucun fichier de `crates/**`, aucun
`main.rs`. Même situation que C19 ; à traiter par l'orchestrateur
(relecture des cinq chemins, ou rebasage des branches plus anciennes).

SHA de la branche : `79f7cc1808f58137019219f7038412a09ca4ecbc`.
`bash tools/agent.sh env ./dev agent check` réussi avant remise
(142 tests Python, `cargo build/test/clippy` sans échec, avertissements
Clippy préexistants).
