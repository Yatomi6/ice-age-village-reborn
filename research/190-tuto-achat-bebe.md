# 190 — Tutoriel 6 : clic sur la cible puis achat du bébé

Suite de [186](186-tuto-guidage-niveau2.md). Adresses Ghidra (ELF + 0x100000).
Fonctions absentes du dump lues dans `lib/arm64-v8a/libiceage.so` (copie privée).

## 1. Vtable 01932dd0 et machine d'états `+0x64`

- Vtable ELF `0x1832dd0` : `+0x10` 006fa474, `+0x28` 006fa7c4 (avance),
  `+0x30` 006fa79c, `+0x40` 006f86a0 (=1), `+0x48` 006f86a8 (=0),
  `+0x50` 006facac (filtre de clic), `+0x58` 006f88ec, `+0x60` 006f88f4.
- 006fa7c4 incrémente `+0x64` (0→1→2 puis 5 : le passage 2→3 est remplacé
  par 5) et saute dans la table `016731e0` indexée par `état − 1`.
- 016731e0 : état 1 → 006faa3c (pan, lot précédent) ; état 2 → 006fa8d4 ;
  état 5 → 006fac30 (retour simple) ; état 6 → 006fa978 ; état 8 → 006fa984 ;
  état 9 → 006fab60 ; état 10 → 006fa87c.
- 006fa79c (slot +0x30) rend la table `01673260` : état 1 → 4, 2 → 15,
  5 → 19, 6 → 6, 10 → 20. 006f7164 compare ce code à son argument puis
  appelle 006f7114 (slot +0x28 si l'indice `+0x70` est valide).
- 006facac(this, objet, écran, fiche) : si l'objet passe un dynamic_cast
  (taxi/caméra ?), rend 1 ; sinon lit l'état `+0x64 − 1` (table `0167320c`,
  11 entrées) : état 1 → 006fad2c exige `this+0x68 != 0` et
  `this+0x68 == objet` ; état 2 → 006fad40 exige écran 6 et fiche 3 ;
  état 5 → 006fad18 exige écran 0x1e (30) et fiche 5 ; états 3, 7 → 006fad54
  (0x13, 0x20), 006fad68 (3, 7), 006fad7c (3, 2) ; 8/9 → 006fad98.

## 2. Le clic sur la cible (état 1 → 2)

- 006faa3c (état 0 → 1) est le pan validé au lot précédent ; la cible `+0x68`
  est l'habitat accessible retenu par 006fa474 (ani_sloth, 0073dae4 faux).
- État 1 : 006fad2c compare le pointeur de l'objet cliqué à `+0x68`
  (identité, pas une case ni un bouton). Le clic sur l'habitat en monde
  passe le filtre, puis 006f7114 → 006fa7c4 avance de 1 à 2.
- Cas 2 = 006fa8d4 : `006f6830(UI+3b8, 0)` masque la bulle ;
  `004db290(UI, 6, 3, 2/3)` lit X/Y de la fiche 3 de `19_006` ;
  `006f6d24(UI+3b8, 0, direction 2, X+232, Y+36, 0, 0)` pose la flèche
  (échelle globale `DAT_019860d0`, animation 51 via 01673110[2]) ;
  `005df090(UI, 6, 3)` écrit `UI+0x964/0x968 = (6, 3)`.
- État 2 : `006fad40` attend l'écran 6, fiche 3 (P6, bouton 3). Aucune
  ouverture de panneau dans 006fa8d4 : P6 est ouvert par le clic normal sur
  l'habitat (sélection `UI+0x710`).

## 3. Parcours vers l'achat (état 2 → 5 → P30)

- 004e1838 (appelée par 005e0850 sur P6/3) filtre d'abord
  `006f7e3c(UI+3b8, 0, 6, 3)` (slot +0x40 rend 1 → slot +0x50 = 006facac) ;
  refus → `sfx_ui_denied`. Puis 004e2368 (direct ou via 006f36cc).
- 004e2368 : `004bcc38(UI, 6/0x55/0x6d, 0)` ; `UI+0x710` non nul ;
  0073b5fc nom d'espèce à `+0x30` non nul ; objet `+0xec` :
  - 1 → 004e2bd0 (achat d'un membre de famille, pas le bébé) ;
  - 2 ou 3 → compare le nom de l'espèce aux 3 nids (état 2 ou 3) ;
    correspondance → 004e250c ; sinon 004cc148 ;
  - 4 → branche 004e22e0 / 004e2bd0-suite (hors lot).
- 004cc148 : cue `Nursery`, `00497640(UI, 0x1e, 0, 1)` ouvre P30, 006fada8(0xf).
- Retour dans 004e2368 : gardes `006704f8` (espèce, état 2) et `00670738`
  (espèce, état 4) ; si la condition `uVar5` passe → 004e2fc8 (confirmation
  `MessageCashConfirmYes/Cancel`, `MessageBreedingMenu_Full`) ;
  sinon `sfx_ui_select` puis sortie.
- État 5 : 006fad18 attend P30 fiche 5 (écran 30, fiche 5). 004e2fc8 appelle
  in fine 00670858 (adoption, premier emplacement libre état 1, coût négatif
  à `+0x90`, code d'action `+0x9c` de la table d'entrée) → construction `Baby`.

## 4. État `+0xec` de l'habitat

- 00709b84 incrémente `+0xec` (max 4) à la fin de chaque effet d'arrivée ;
  00709fec l'appelle dans la branche `param_3[100] < 0` (fin d'effet).
  Le profil neuf est à 1 ; après l'arrivée du deuxième adulte (effet 7) il
  serait à 3. Le client garde aujourd'hui `FRESH_SELECTION_STATE = 1` pour le
  rendu P6 (acheté/validé au lot market) : le libellé de la fiche 12 pour
  `+0xec` 2/3 (00573104 → 0x589bd4, texte copié depuis 0073b5fc) reste à
  décoder.

## 5. Implémentation de ce lot

- `hud.rs` : état `guide6` (0 inactif, 1 cible, 2 P6/3) et polygone écran de
  l'empreinte cible ; clic dans l'empreinte (0073c548 → 007399fc, Y min
  exclu/max inclus, comme hit_animal) → passage 1 → 2 + journal.
- `village.rs` : `guide_target_polygon` projette les quatre coins de
  l'empreinte de `candidate` (même géométrie que hit_animal).
- Test déterministe `tutorial6_target_click_requires_the_habitat_footprint`.
- Non fait : ouverture/rendu de P6 à l'état 2/3, clic P6/3, 004e2368 → P30,
  prix/confirmation, `adopt` (voir U038/U010 et relais).
