# 176 — Objectifs de quête : panneau P8 et tiroir GOALS de P0

Adresses Ghidra = ELF + 0x100000. Tables lues dans le cache local
(`/var/tmp/reborn-p55.qVWSpREh/blobs/19_000.bin`, `19_008.bin`, `19_024.bin`).

## Quelle interface le propriétaire appelle « objectifs de quête »

- Les objectifs (lignes de tâches) sont le panneau **P8** (`19_008`, 23 fiches),
  ouvert par `006c89b0` quand `+0x52` est nul : `00497640(UI, 8, 1, 1)`.
  Rendu : `0055e500` (fiche par fiche), titre fiche 10 par `00561d64` →
  `006ce050`, liste par `00569a10` → `006ce6b0` → `006ce860`.
  Dans le client : `crates/reborn-app/src/loading/quest.rs` (`Panel`,
  `TaskList`), **interdit à ce lot** → aucune modification appliquée ici.
- P24 (`19_024`, 5 fiches) est l'introduction (titre, corps, acceptation),
  pas la liste d'objectifs.
- La couche **P0** (`19_000`, 137 fiches) porte le tiroir de quêtes **GOALS** :
  fiches 40, 42, 44, 46, 48, 50 (icônes type 1, sprite 4 frame 358, x = −248,
  y = 135, 238, 336, 450, 553, 653 ; `word[7]` = −1) et fiches 41, 43, 45, 47,
  49, 51 (zones type 7, 62 × 64, x = −278, y = 104, 204, 304, 420, 522, 623 ;
  `word[7]` = 1). Bascule `UI+0xa28` par `004cfbf8` (`sfx_ui_expand` /
  `sfx_ui_retract`) ; clics 40/42/44/46/48/50 → `4e501c`, `4e5028`, `4e5034`,
  `4e5040`, `4e504c`, `4e5058` (`4d0208` puis `6c89b0` rang 0…5, research 63).
  Le client ne dessine pas ces fiches.

## Ancres (005536bc)

- Drapeaux d'ancre : type 1 → `word[26]`, type 7 → `word[10]`. Fiches 39 à 51 :
  drapeau 0 → `dx = 0` (x de table conservé, pas de mise à l'échelle).
- `position()` de `hud.rs` appliquait la branche par défaut `x*width/960 − x`
  à ces fiches : **écart corrigé dans `hud.rs`** (bras `39..=51 => 0`).

## Géométrie de P8 (19_008)

- Titre fiche 10 : T7 (298, 147, 600 × 70), parent id 102 (fiche 8), drapeau 1.
- Coin de liste fiche 11 : T7 (287, 234, 620 × 140), parent id 102 ; pas
  vertical = `y12 − y11` = 390 − 234 = **156**.
- Modèle de ligne fiche 13 : sprite 202 frame 44 (`28_002` frame 44, bornes
  −232, −38, 464 × 77 ; demi-taille 232, 38), position de table (1313, 258).
  `pivot = coin + demi-taille` ; `relative = pivot − (1313, 258)`.
- Icône fiche 18 : T7 (1016, 222, 66 × 68), milieu (1049, 256) →
  centre = `relative + (1049, 256)`. Frames `/34` entrée 1, animation `task.a`.
- Zone de texte : milieu de la fiche 17 (1087, 212, 527 × 86) = (1350, 255)
  pour une tâche en cours non sautable ; fiche 16 (423 × 86) si compteur ≥
  cible ; fiche 15 (350 × 86) si sautable (`006ce860`, `uVar25` = 0x11 / 0x10 /
  0xf). Compteur `« %s / %s »` (`00730534`, conversion chaîne) puis libellé
  localisé, espacement 9 (14 ou 16 si `UI+11e84 == 0xb`), alignement 0x11.
- Coche fiche 14 : sprite 4 frame 285 (`24_004` bornes −40, −35, 83 × 66),
  table (1567, 262) → `relative + (1567, 262)`, dessinée si `cible ≤ compteur`
  (`006ce860`). **Absente du client** (profil neuf : 0/1, donc inatteignable).
- Bouton GoTo fiche 19 : sprite 200 frame 23 (`28_000` bornes −94, −26,
  190 × 53), libellé fiche 20 (1013, 308, 171 × 25), clé `Quest_GoToBTN`,
  police 51b ; si `compteur < cible` et `006cddc0`. **Absent du client** :
  résolution de l'animal par `0050d0e4` non établie (U038).
- Bouton Skip fiches 21/22 : sprite 200 frame 21 (188 × 108), libellé fiche 22
  (1456, 211, 150 × 91), clés `MainSkip` / `Quest_SkipBTN` ; condition `bVar5`
  (non accomplie et `task+0x80 > 0` ou `UI+12010 ≠ 0`), au-delà `006d03fc`.
  Faux pour le profil neuf testé.

## Contenu textuel (21_003 / 21_004)

- Breeding1 : tâches `Breeding1_Task1` (kind 10, `a` = 36, `c` = 1, clé
  `Quest_Task_Breeding1_Task1`) puis `Breeding1_Task2` (kind 11, `a` = 42,
  `c` = 1, clé `Quest_Task_Breeding1_Task2`). Titre `Quest_Title_Breeding1`,
  intro `Quest_Intro_Breeding1`, bouton `Quest_AcceptBTN`.

## Écarts client (quest.rs, non modifié dans ce lot)

1. Compteur et libellé toujours sur la fiche 17 : variantes 15/16 ignorées.
   Profil neuf inchangé (deux tâches non accomplies, non sautables).
2. Coche fiche 14 non dessinée quand compteur ≥ cible.
3. Bouton GoTo 19/20 non dessiné (bloqué par `0050d0e4`, U038).
4. Bouton Skip 21/22 non dessiné (condition et `006d03fc` non couverts, U038).
