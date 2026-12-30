# 212 — Tutoriel 6 : P30, prix ajusté, confirmation, adoption (lot -3)

Suite de [204](204-tuto-achat-bebe-2.md). Sources : `all.txt` (adresses Ghidra)
et `llvm-objdump` sur `libiceage.so` (ELF = Ghidra − 0x100000).

## 1. P30 (`0x1e`) et le clic P6 fiche 3

- `004cc148` ouvre **P30** (`0x1e`) par `00497640(UI, 0x1e, 0, 1)`, applique
  `006fada8(0xf)`, remet `+0x1dc`/`+0x1200c` à 0 si `0x1200b` est nul, puis
  `00457600()+0x294 = 3`.
- Table `19_030` : **50 fiches** (28 type 1 images, 22 type 7 zones de texte).
  Type 1 : image `row[5]` (archives 24_004, 28_000/001/002, 30_003, 34_000,
  36_000/003), frame `row[6]`, position `005536bc` (`row[2..3]`, masque
  d'ancrage `row[26]`, échelle `row[28]`), colonne 9 = 1 pour les 9 fiches
  cliquables (3, 5, 6, 7, 8, 9, 10, 18, 22). `0055e500` peint par indice
  croissant. Les 22 fiches type 7 (textes dynamiques/noms/prix) ne sont pas
  peintes : U039.
- `005e0850` cas `0x1e` attache trois widgets : `LAB_00518bbc` (filtre
  `006f7e3c(UI+3b8, 0, 0x1e, 3)`, joue `sfx_ui_select`, ferme P30 puis
  `00645318/006436fc` et cue `Nursery`), `LAB_00514f14` et `FUN_004cce64`
  (`+0x294` 0/1, `0083bf64` 0x4ff7/0x4ff8, `00493f44`/`00493ebc`) : onglets /
  retour, pas l'achat.
- Fiche 5 = ligne 5 (`row[1] = 3`), `28_001` frame 9, position `005536bc`
  (372, 377) : `006fad18` (état 5) accepte `(0x1e, 5)`.

## 2. Prix ajusté et adoption (`004e2fc8`)

- `004e2fc8(ui)` (appelée par `004e2368` quand `006704f8`/`00670738` passent
  pour l'espèce) : `0073b5fc` nom d'espèce, `006ad93c` entrée de boutique,
  `00668864` prix, `0049ab18(prix, +0xec, &prix)` (état 1 → clé `0x31e`=798,
  2 → 799, 3 → 800 lues dans `21_000`, `prix -= (int)((v*0.01)*prix)`), puis
  `0049ac34` (remise membres de famille). Le prix final est **le même que P6**
  (`FirstFamily::prices()[1]`, clé 800 état 3).
- Paiement `008087d0(joueur, *(char*)(entrée+0x6c)=0 pièces, -prix)` : échec
  → `sfx_ui_denied`, ferme P30 si `UI+0x17be`, puis `004da2e0` (espèces 0)
  ou `004cdb20` (3) / `004d5518` (1). Succès → parcourt les 3 emplacements
  `+0xc0` ; au moins un `state == 1` → `008085cc(joueur, 0, -prix, 1)` puis
  `00670858(nids, -1, nom, -prix, 0)` ; sinon dialogue
  `MessageBreedingMenu_Full/Full2` + `MessageCashConfirmCancel/Yes`
  (`006f36cc`). **`004e2fc8` n'est pas une confirmation avant achat** : la
  chaîne Yes/Cancel est le dialogue d'échec (solde/nurserie pleine).
- `00670858(ui, index, nom, cout, action)` : premier emplacement libre
  (`state == 1`), `+0x90 = cout` (négatif), `+0x9c = action`, copie nid
  `+0xec/+0xf0`, décrémente `+0xb4`, appelle `006c6428(..., 10, 1, 1, nom)`
  (événement 10 de quête). `baby_id` vient de `00825060`.

## 3. Implementation de ce lot

- `companion.rs` : `NurseryPanel::load` (19_030), `pos` (`005536bc`),
  `draw` (type 1 par indice croissant), `fiche_at` (fiches `row[9] == 1`) ;
  helpers `discount_key` / `price_after_discount` (déjà commités).
- `hud.rs` : `nursery_panel`, `nursery` (emplacement 0 libre, recherche 22),
  `nursery_spent` ; `guide6 = GUIDE6_P30` dessine P30 ; clic fiche 5 →
  `adopt_baby` (vérifie le solde, `QuestLog::adopt` → `Nursery::adopt` +
  événement 10) ; solde de la barre diminué du prix ; journal stderr.
  Après adoption `guide6 = 0` (états 6–10 du guidage non décodés, U039).
- Non fait / U039 : fiches type 7, dialogue d'échec `004e2fc8`, `baby_id`
  et valeurs de nid `+0xec/+0xf0` (mise à -1/0), libellé `00589bd4` (U040),
  croix P6 en guide.
