# C33 — Dossier Ghidra du panneau P=30 Collections

Branche `agent/dossier-p30`, base `726fe7f`. Travail : cette note,
[73-panneau-p30.md](../../../research/73-panneau-p30.md) et deux scripts Ghidra
ajoutés (`tools/ghidra/UiArmFlow.java`, `tools/ghidra/UiArmDecomp.java`).
Aucun fichier Rust modifié, aucune capture ni actif propriétaire dans Git.

## Résultat

- **P=30 = panneau « Collections » d'élevage** (nurserie / `MarketHatch`) :
  entrée **`561f40`** (`table 1659640[30]`), ouverte par
  `497640(UI,0x1e,0,1)` depuis le callback HUD `493fcc` → `4cc148`, fermée
  par `4bcc38(UI,0x1e,0)` (cas `default`) et `sfx_ui_close` dans `518bbc`.
- **Point dur `165eb84` résolu** : ce n'est **pas** une table (aucune
  référence, octets = chaînes ASCII). La vraie table est **`165ac04`**
  (22 entrées, `i = 21…42`) + table secondaire **`165ac5c`** (6 états de
  libellé). Le « 56 bras » de C21 est un artefact.
- **`3b80f0` = thunk `operator delete`** (destructeurs de `std::string`),
  pas une API du panneau.
- **50 fiches** extraites du bloc `P=30` de l'asset `19` (AuroraX, LZMA1
  clé `0x93`, 2384 octets, offset `0x32bf`) : 27 images, 23 textes.
- **Ordre de dessin** : indices croissants via `55e500` ; aucun clip, aucun
  glissement (fondu `UI+0x8f4 = 2`), aucune zone tactile de texte.
- **Textes** : 12 clés `.LANG` + 2 ids dynamiques (`UI+0x4d8`), polices
  `0x51a/0x51b/0x51c/0x51d/0x51f/0x520`, alignement 3 sauf 0x11 pour 37…42,
  ombre noire pour les bras `542f48` et `792cf8`.
- **Boutons** : 3 liés (fiche 3 → fermeture, fiches 18 et 22 → `4ce0c4`
  → **P=29** modes 0/1), 6 objets boutons sans délégué (5…10) ; hitbox =
  `[x−2, x+w+2] × [y−2, y+h+2]` (marges 5,5 de `6642c0`, bornes incluses,
  `663d7c`) ; états 3/4/5/6 génériques non lus par les bras.
- **Sons** : `sfx_ui_open`, `sfx_ui_close`, `sfx_ui_denied`, cues audio
  `Nursery` et `online_store`.
- **Ressources** : familles `/24`, `/28`, `/30`, `/34`, `/36` (mapping
  `66637c`) ; `24_004`, `28_000…28_002`, `30_003`, `34_000`, `36_000`,
  `36_003` présents dans le cache local.

## Commandes Ghidra exécutées (copie privée `~/tmp/ghidra_proj_c33`)

```bash
mkdir -p ~/tmp/ghidra_proj_c33 ~/tmp/c33
cp -a ~/tmp/ghidra_proj_e7/iav.{gpr,rep} ~/tmp/ghidra_proj_c33/
rungh() { bash tools/agent.sh env "$HOME/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless" \
  ~/tmp/ghidra_proj_c33 iav -process libiceage.so -noanalysis \
  -scriptPath "$PWD/tools/ghidra" -postScript "$@"; }
rungh Info.java 561f40 3b80f0 4cc148 497640 518bbc 514f14 4cce64 55e500 55e820
rungh UiTable.java ~/tmp/c33/01-table-165eb84.txt 165eb84 48
rungh UiTable.java ~/tmp/c33/03-table-165ac04.txt 165ac04 22
rungh UiTable.java ~/tmp/c33/16-table-165ac5c.txt 165ac5c 6
rungh Asm.java ~/tmp/c33/02-entry-asm.txt 561f40-562200
rungh Asm.java ~/tmp/c33/04-region.txt 561f40-562400 5c9474-5c9500
rungh Asm.java ~/tmp/c33/05-arms.txt 584540-584c90 56df28-56e080 5c9474-5c9520
rungh Asm.java ~/tmp/c33/08-cont.txt 561fbc-56201c 58ef60-58efe0 591ab0-591b40 \
      598b00-598d00 5b10e0-5b1260 5c3c00-5c3c60 5faa70-5fab40 5fa800-5fa900 \
      5786c0-578720 5aebf0-5aec60 59f900-59fb20
rungh DecompAt.java 497640 4cc148 3b80f0
rungh DecompAt.java 5e0850 55328c
rungh DecompAt.java 4cce64 493f44 4bcc38 6f7e3c 5fa804 5faa78 645318 457600 6fada8
rungh DecompAt.java 493ebc 4ce0c4 792cb4 79207c 792cf8 790168 78f378 78f350 \
      79521c 79523c 543434
rungh DecompAt.java 66637c 670304 4954b4 55e500
rungh DecompAt.java 493fcc 83bf64 641c3c 72ea74 457c9c 53f910
rungh DecompAt.java 55e1c8 6642c0 663d7c 664c70 664c94 6563b4
rungh DecompAt.java 643ad8 6430f0 642e84
rungh DecompXrefs.java -n165eb84 -n165ac04
rungh UiArmFlow.java ~/tmp/c33/09-armflow.txt 5846a0 5c9474 5846dc 584574 584a98 \
      584b90 5845dc 584744 5848e0 584c54 561fbc 56e07c 56dfc0 56df28
# décompilation des bras (copie jetable ghidra_proj_c33_s1) :
rungh_s UiArmDecomp.java ~/tmp/c33/10-arms-decomp.log 5846a0 5846dc 584574 584a98 584b90 5845dc
rungh_s UiArmDecomp.java ~/tmp/c33/11-arms-decomp2.log 584744 5848e0 584c54 561fbc
rungh_s UiArmDecomp.java ~/tmp/c33/12-arms-decomp3.log 56e07c 56dfc0 56df28 518bbc 514f14
```

Extraction des fiches (hors dépôt, Python + `lzma`) :
`/home/yatomi/tmp/c33/p30rec.py` → `/home/yatomi/tmp/c33/13-records.txt`.

## Limites

- Validation **statique** uniquement : pas d'exécution ARM64, pas de capture.
- Dimensions exactes de frames (hitboxes, sprites) non extraites : le
  rectangle de bouton est donné sous forme `x + frame.x ± 2`, largeur
  `frame.w + 4`.
- Correspondance polices `0x51a…0x520` → fichier et sprites → atlas :
  non établie.
- Ids `.LANG` dynamiques des textes 23/24 et drapeaux `UI+0x12005/0x12006`
  non localisés.
- Sémantique des états de `643ad8()` (cases de couvée) : offsets relus,
  signification métier à confirmer.

## Vérifications

- `git status -sb` : seuls `research/73-panneau-p30.md`,
  `docs/progress/dossier-p30.md` et `tools/ghidra/UiArm{Flow,Decomp}.java`.
- `bash tools/agent.sh env ./dev agent check` : voir journal de session
  (vert avant remise).
- Aucun fichier propriétaire (données brutes, PNG, `.LANG`, projet Ghidra)
  dans le dépôt ; sorties brutes dans `/home/yatomi/tmp/c33/`.

## Prochaine action

C34/implémentation P=30 : poser les 3 colonnes (28/29/30, 31→33, 34→36,
37→39, 40→42), les 2 onglets-boutons 18/22 vers P=29 et la fermeture 3 ;
relever à l'écran les points 1…8 du §11 de 73 (badges, ids dynamiques,
taille de hitbox, boutons inertes).
