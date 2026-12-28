# C31 — Dossier Ghidra du panneau P=13 Boutique

Branche `agent/dossier-p13`, base `f57d8c6`. Travail : cette note et
[71-panneau-p13.md](../../../research/71-panneau-p13.md). Aucun fichier Rust,
aucun script Ghidra ajouté, aucune capture ni actif propriétaire dans Git.

## Résultat

- **P=13 = panneau boutique / inventaire** : entrée `560a84`
  (`table 1659640[13]`, relue), **60 fiches** extraites du bloc `P=13` de
  l'asset APK `19` (AuroraX, LZMA1, clé `0x93`, 2984 octets).
- **Corrections à C21** : pas de « catégories » `Mainstore_category_*` ;
  4 tables de sous-dispatch courtes (`1659fe4`, `165a00c`, `165a034`,
  `165a05c`) + clip (i=3) et retour de clip (i=47) ; `683f84` = chercheur
  d'article ; `664c70`/`664c94` = prédicats survol/maintien ; `4db290`
  = ancre de position ; `6e1844`/`6e17c8` = chargeurs `"/28"`.
- **Grille** : 12 slots (2 rangées × 6 colonnes, pas 196 en X, 227 en Y),
  carte article `61cda4` (fond `28_001` f5, image `28_000` f58/59, nom
  localisé police `0x520`, `x%i` police `0x51a`, `MessagePlace`),
  curseur de sélection `59` (`24_004` f71), onglets `53`/`54`
  (`MessageInventory_Title`, `MessageCollection_Title`, police `0x51d`).
- **Boutons** : 12 boutons slot (`646334`…`64638c` → `498d84(UI,k)`),
  fiche 48 (`513dc4` : fermeture + `sfx_ui_close`), fiche 52 (`49409c` :
  ouvre P=21 + `sfx_ui_select`) ; fiche 51 sans délégué (onglet actif
  probable). Hitboxes recentrées `(X+scroll+1, Y+89)` via
  `664760`/`664778`, marges 5,5.
- **Transitions** : fondu `UI+0x8f4 = 2` sauf depuis P=21 ; durée
  `DAT_165ba00` non résolue ; défilement horizontal `UI+0x864`.
- **Ressources** : familles `24/26/28/34` (mapping `66637c`) ; fond
  d'aperçu `28_001`, sprites `200/201/202/203` → `28_000…28_003`,
  `102` → `26_002`, `4` → `24_004`, `606` → `/34` (sous-index absent du
  cache local, à confirmer).

## Commandes Ghidra exécutées (copie privée `~/tmp/ghidra_proj_c31`)

```bash
mkdir -p ~/tmp/ghidra_proj_c31 ~/tmp/c31
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} ~/tmp/ghidra_proj_c31/
rungh() { bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
  ~/tmp/ghidra_proj_c31 iav -process libiceage.so -noanalysis \
  -scriptPath "$PWD/tools/ghidra" -postScript "$@"; }
rungh Info.java 560a84 61cda4 683f84
rungh Asm.java ~/tmp/c31/02-entry-asm.txt 560a84-561400
rungh Asm.java ~/tmp/c31/07-regions-asm.txt 5687ac-568900 57a058-57a200 565ba0-565d00 58045c-580640
rungh Asm.java ~/tmp/c31/09-frame-asm.txt 55e820-55e9c8 590000-590140
rungh Asm.java ~/tmp/c31/11-dispatch-asm.txt 55e9c0-55ea80
rungh Asm.java ~/tmp/c31/12-arms-asm.txt 5687c0-568950 57a058-57a07c 57b26c-57b700 580680-580840 565bcc-565c88
rungh Asm.java ~/tmp/c31/13-tails-asm.txt 58cfc0-58d1b0 580690-580840
rungh Asm.java ~/tmp/c31/15-tail10-asm.txt 5929b8-592c00 646328-6463a0
rungh UiTable.java ~/tmp/c31/06-table-165a00c.txt 165a00c 10
rungh UiTable.java ~/tmp/c31/08-tA.txt 1659fe4 10
rungh UiTable.java ~/tmp/c31/08-tB.txt 165a034 10
rungh UiTable.java ~/tmp/c31/08-tC.txt 165a05c 9
rungh UiTable.java ~/tmp/c31/24-table-1659640.txt 1659640 14
rungh DecompAt.java 61cda4 683f84 664c70 664c94 4db290 4945ec 6e1844 6e17c8 552ddc 73f004 5f1340 54313c 55e500
rungh DecompAt.java 4cbf70 4e3c54 664760 664778 6649bc 6647a4 6563b4 825ac8 82582c 4c135c 78baac 6642c0 663d7c 53f500 78e550 53f910
rungh DecompAt.java 4bcc38 497640
rungh DecompAt.java 55328c 5e0850 6430f0
rungh DecompAt.java 498d84 49409c 513dc4 4e62dc 4cbf70 4e3c54 6563b4 6642c0 663d7c 6647a4
rungh DecompAt.java 49b3e8 486d00 6e1844
rungh DecompAt.java 4c888c 4c92c4 4c9264 5e076c 6e1f58 78b9a0 53f6d8 543434 53f500 542f48 792d90 792da0 5e0050 543028 53f910 78e550 78bccc 665f6c 6660c8 666220
rungh DecompAt.java 4e64a8 4e6640 7a4cb4 7a4b74
rungh DecompAt.java 66637c ; rungh DecompAt.java 5e07c8
rungh DecompXrefs.java -n4e3c54 ; rungh DecompXrefs.java -n4cbf70
rungh UiSlice.java ~/tmp/c31/10-slice1.txt 55e820-55e9c0 560a84-560b20   # copie jetable ghidra_proj_c31_s1
```

Extraction des fiches (hors dépôt, Python + module `lzma` standard) :
`/home/yatomi/tmp/c31/p13.py` → `/home/yatomi/tmp/c31/13-records.txt`.
Chaînes constantes relues par `/home/yatomi/tmp/c31/readstr.py`
(`/28`, `x%i`, `MessageInventory_Title`, `MessageCollection_Title`,
`sfx_ui_*`, `Inventory`).

## Limites

- Validation **statique** uniquement : pas d'exécution ARM64, pas de capture.
- Écriture de la liste d'articles (`UI+0x1050`, `UI+0x1068`) et de
  `UI+0x864` (défilement) non localisée.
- Taille exacte des hitboxes (frame 58 du sprite 200) non extraite.
- Sprite `606` → `/34` sans sous-index dans le cache local.
- Durée du fondu (`DAT_165ba00`) non résolue.

## Vérifications

- `git status -sb` : seuls `research/71-panneau-p13.md` et cette note.
- `bash tools/agent.sh env ./dev agent check` : voir le journal de session
  (vert avant remise).
- Aucun fichier propriétaire (données brutes, PNG, `.LANG`, projet Ghidra)
  dans le dépôt.

## Prochaine action

C32 (implémentation UI) peut poser la grille 12 slots sur les tables §6,
le clip (18,109,910×742), les onglets et le curseur ; relever à l'écran les
points 1…8 du §11 de 71 (liste d'articles, prix, onglet 51, taille de
hitbox, sprite 606, défilement).
