# 212 — Tutoriel 6 : P30, prix ajusté, confirmation, adoption (lot -3)

Suite de [204](204-tuto-achat-bebe-2.md). Sources : `all.txt` (adresses Ghidra).

- `004cc148` ouvre **P30** (`0x1e`) par `00497640(UI, 0x1e, 0, 1)`, applique
  `006fada8(0xf)`, remet `+0x1dc`/`+0x1200c` à 0 si `0x1200b` nul, puis
  `00457600()+0x294 = 3`. Table `19_030` : 2 384 octets dans le cache local,
  première fiche `type 1`, `n = 25` (format `records`, 5 mots + 25).
- **Prix ajusté** `0049ab18(ui, +0xec, &prix)` : état 1 → clé `0x31e` (798),
  2 → 799, 3 → 800 lues par `0067cd78(00643000(), clé)` ; `percent*0.01`,
  puis `prix -= (int)(facteur * prix)` (troncature). Autre état : aucun
  changement. Les valeurs de réglage 798/799/800 ne sont pas décodées (U039).
  Implémenté : `companion::discount_key` + `price_after_discount` (pur, testé).
- **Confirmation** `004e2fc8` (appelée par `004e2368`, taille 1664) : chaînes
  `MessageCashConfirmYes/Cancel`, `MessageBreedingMenu_Full/Full2`, sons
  `sfx_ui_select` / `sfx_ui_denied`, appelle `0049ab18`, `00643ad8` (nids) ;
  le détail oui/non n'est pas encore relu (U039).
- **Adoption** `00670858(ui, index, nom, cout, action)` : prend le premier
  emplacement libre des 3 (`+0xc0 + i*4 == 1`, sinon 0), écrit `+0x90 = cout`,
  `+0x9c = action`, copie `lVar7+0xec/0xf0` (nid), décrémente `+0xb4` et
  journalise l'événement `006c6428(..., 10, 1, 1, nom, ...)`. Non branchée.
- Fichiers touchés : `companion.rs` seulement (helpers de remise + test).
  `reborn-core/**` non modifié.
