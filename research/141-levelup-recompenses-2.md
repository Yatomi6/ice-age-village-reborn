# 141 — Panneau 0xb : fermeture, polices, matrice 26–32 et callbacks +954

Reprise du lot `levelup-recompenses` ([138](138-levelup-recompenses.md)).
Lecture du dump `~/tmp/reborn-exports/all.txt`, de `libiceage.so`
(adresses Ghidra = offset fichier + `0x100000`) et de `19_011.bin` dans
`/var/tmp/reborn-p55.qVWSpREh`.

## 1. Fermeture du panneau (correction de bug)

- `FUN_00553e64` (ligne 302003) est la **boucle de mise à jour** par fiche :
  pour toute fiche de type 7 dont `word[7] != 0`, elle appelle
  `FUN_005540c4(UI, panneau, i)`. Elle ne teste aucun clic.
- `FUN_005540c4` cas `0xb` (ligne 303698) ne vérifie pas `param_3 == 18`.
- Le vrai callback de fermeture `FUN_004d1858` est enregistré dans
  `FUN_005e0850` cas `0xb` (ligne 310863) par `FUN_006563b4` **uniquement**
  sur la fiche `17` (`0x88`, zone `18` `0x90`, `168 × 71`, `CONTINUE`).
- Conséquence : dans `level_up.rs`, `clickable()` ne doit accepter que
  `i == ZONE` (fiche 18). Auparavant, les fiches `23` (message), `61`
  (bandeau déblocages), `49..57` (icônes) et des zones invisibles
  (`1..3`, `13`, `20`, `24`, `47`, `59`) fermaient le panneau au clic.

## 2. Correspondance des polices `+28d8` et `+28e8`

`FUN_004c02d4` (lignes 248240–248440) charge le paquet de polices `/23`
(`0x165ce21` ; `/7`, `/9`, `/11`, `/13` pour les langues `5, 0xf, 0xb, 0xc`)
et appelle `FUN_004bfba0(UI, index, 1, 0, 1, 0)` :

| Champ `UI+0x1cf8` | Indice dans `/23` | Condition |
|---|---|---|
| `+28d0` | `0` (`23_000`) | toujours |
| `+28d8` | `1` (`23_001`) si `uVar22 != 0`, sinon `+28d0` | `uVar22 = uVar24 & (DAT_019ac290 == 0)` (`uVar24 = 1` pour langues 0..4) |
| `+28e0` | `2` (`23_002`) | toujours |
| `+28e8` | `3` (`23_003`) | toujours |

Les fichiers `23_000.bin` à `23_018.bin` sont présents dans le cache local.
Le rendu texte exact de `level_up.rs` continue d'utiliser l'atlas du HUD
en attendant un chargeur de police dédié pour les indices 1 et 3 (non
exposé sans modification d'interface partagée).

## 3. Matrice complète de `FUN_005e0850` (`0x5ea404..0x5eff4c`)

`unlocks = (UI+0x1d60 - UI+0x1d58) / 8` (0 à 4), `has_feature = (UI+0xb08 != 0)`,
`count = 2 + unlocks + has_feature`, demi-pas `sVar12 = (row[49].x - row[47].x) / 2 = 62`.

| Total | `unlocks` | `+b08` | Bordures actives | Demi-pas | Libellés récompenses | Bordures `0x207` |
|---:|---:|---:|---|---:|---|---|
| 2 | 0 | 0 | 28, 29 | +62 | 52, 54 | 28, 29 |
| 3 | 1 / 0 | 0 / 1 | 28, 29, 30 | 0 | 52, 54 | 28, 29 |
| 4 | 2 / 1 | 0 / 1 | 27, 28, 29, 30 | +62 | 50, 52 | 27, 28 |
| 5 | 3 / 2 | 0 / 1 | 27, 28, 29, 30, 31 | 0 | 50, 52 | 27, 28 |
| 6 | 4 / 3 | 0 / 1 | 26, 27, 28, 29, 30, 31 | +62 | 48, 50 | 26, 27 |
| 7 | 4 | 1 | 26, 27, 28, 29, 30, 31, 32 | 0 | 48, 50 | 26, 27 |

Implémenté en fonction pure `slot_layout()` testée sur toutes les branches
dans `level_up.rs`. Le dessin reste limité au niveau 2 (5 cases, profil neuf).

`FUN_00553a9c` : quand `param_4 & 1 != 0` et `UI+0xb08 != 0`, lit les bits
0 et 1 de `+b08` via `FUN_00645fec` pour choisir la bordure via `FUN_00553c5c`.

## 4. Callbacks `+954` au-delà du niveau 2

Dans toutes les branches de `FUN_005e0850` ci-dessus, la garde est :
`player+0x280 > 2 && *(int*)(FUN_006430a0() + 0x954) < 1`.
Les callbacks enregistrés sur les cases de déblocage sont `0x4d088c`,
`0x4d0e18`, `0x4d0e20`, `0x4d0e28` (aperçu de déblocage) et
`FUN_004d0e58` (pour la case `+b08`, dialogue avec
`MessageCashConfirmYes` / `MessageCashConfirmCancel`). Aucun n'appelle
`FUN_004d1858`.

## 5. `FUN_006aea64` hors profil neuf (non implémenté)

Relevé dans `all.txt` lignes 427130–427700 :
- `FUN_006ae7b0` fixe le plafond de niveau `iVar5`, `0x337` est lu via
  `FUN_004929b8`.
- Branche `param_3 == 0x115c` : exclut les modèles présents dans le set
  `local_b8` sauf si `FUN_00690444 > 0`, `FUN_0069d9d0 != 0` ou
  `FUN_006904b4 > 0`.
- Hors `0x115c` : filtre `local_c0+0x67 == 0`, seuil `short *(local_c0 + 100)`,
  drapeau dino `UI+0x11fe8`, `param_8` et `param_11`, puis promotion
  `local_c0+0x6b` / `local_c0+0x6c`.
- Non étendu dans `Rewards::load` faute d'état de sauvegarde/promotions
  branché (U038).

## 6. Vérification géométrique de `19_011.bin`

- Fond `0` (id 24) : `(480, 319)`, drapeaux `5`, proportionnel `3`.
- Titre `4` (id 40) : `y=110`, chiffres `5–7` : `y=110`.
- Message `23` (id 15) : `(83, 248)`, `795 × 103`, centre `(480,5 ; 299,5)`.
- Fiche `25` (id 2) : `(-722, -410)`, `508 × 90` — hors écran dans la table,
  jamais déplacée par `005e0850`.
- Bandeau `61` (id 21) : `(83, 364)`, `795 × 28`, centre `(480,5 ; 378)`.
- Cases `27–31` : `x = 232, 356, 480, 604, 728` (pas `124`), `y = 445/446`.
- Icônes `49, 51, 53, 55, 57` : `x = 185, 309, 433, 557, 681`, `y = 397`,
  `95 × 95` (centres alignés sur `27–31`).
- Libellés `50, 52` : `(169, 500)` et `(291, 500)`, `120 × 28`.
- Bouton `17` (id 57) : `(483, 573)` ; zone `18` (id 58) : `(400, 534)`,
  `168 × 71`, centre `(484 ; 569,5)`.
