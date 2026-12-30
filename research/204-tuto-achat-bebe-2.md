# 204 — Tutoriel 6 : état `+0xec`, P6 état 2, clic P6/3

Suite de [190](190-tuto-achat-bebe.md) et [98](98-compagnon-p6.md).
Adresses Ghidra (ELF + 0x100000) ; `00573104` absent du dump, relu par
`llvm-objdump` sur `libiceage.so` (ELF 0x473104).

## 1. `+0xec` lu par `00573104` (fiche 12 de P6)

| `+0xec` | Cible | Libellé |
|---|---|---|
| 1 | 0059f0b4 (ELF 0x49f0b4) | clé `MessageContextButtonBuy` (01660985) |
| 2 ou 3 | 00589bd4 (ELF 0x489bd4) | nom brut du modèle `ElementDef.name` copié depuis `0073b5fc` (`model+0`), pas une clé `.LANG` |
| 4 | 00573144 (ELF 0x473144) | clé `MessageContextButtonChangeHabitat` (0x1560a1c, 33 octets) |
| autre | 005c2630 (ELF 0x4c2630) | branche commune |

- La branche 2/3 appelle `00643ad8` (table des nids) puis `00670618`
  (`FUN_00670618`, espèce + état 4) autour du libellé. Le détail des deux
  branches d'affichage reste à relire avant de prétendre au rendu complet.
- Fiche 14 (vignette, `005733a4`, research 98) : `+0xec` 2/3 →
  `index_anim = modèle+0x12e` ; 1/4 → `modèle+0x12e + 2`. Pour `ani_sloth`
  (`v12e = 0`), l'état 2/3 affiche donc l'animation 0.
- Fiche 13 (prix, research 86) : l'offre est lue par `006ad93c` et exige
  `+0xec` de 1 à 3 : le prix reste affiché pour 2/3. Le montant ajusté par
  `0049ab18(..., +0xec, ...)` dans `004e2fc8` n'est pas encore décodé.

## 2. Valeur de `+0xec` sur le profil market

- Profil neuf : `+0xec = 1` (research 98).
- `00709b84` incrémente `+0xec` (max 4) à la fin de chaque effet d'arrivée
  (`00709fec`, branche `param_3[100] < 0` ; aussi après enregistrement de la
  pose, research 81). Sur le parcours market : une pose d'habitat puis
  l'arrivée du compagnon = deux incréments, donc **3** au tutoriel 6
  (2 si le premier effet n'a pas compté).
- Le client n'a pas de champ `+0xec` ; le lot utilise l'état 3 pour le
  profil market et accepte 2/3 dans le rendu P6.

## 3. Clic P6/3 (état 2 → suite)

- `005e0850` cas 6 appelle `006f7e3c(UI+3b8, 0, 6, 3)` ; en état 2
  `006facac` (`006fad40`) exige écran 6, fiche 3. Un autre widget est refusé.
- `004e1838` → `004e2368` : `004bcc38(6,0)` ferme P6 ; pour `+0xec` 2/3,
  compare l'espèce aux 3 nids (état 3 → `00670e74`, sinon `004cc148` ouvre
  P30 `0x1e`). Profil neuf sans nid : `004cc148` → P30, puis gardes
  `006704f8` (état 2) / `00670738` (état 4) → `004e2fc8`.
- P30, le prix ajusté (`0049ab18`), la confirmation `004e2fc8` et l'adoption
  `00670858` ne sont pas rendus par le client : aucun affichage inventé.

## 4. Implémentation de ce lot

- `companion.rs` : état de sélection P6 (1 par défaut, 2/3 pour le guide),
  libellé `action_label` (1 → `Buy`, 2/3 → nom brut du modèle), vignette
  selon `picture_animation`, `fiche_at` pour isoler la fiche 3.
- `hud.rs` : clic dans l'empreinte → `guide6 = 2` et P6 ouvert avec l'état 3 ;
  P6 dessiné en état 2 ; clic sur la fiche 3 → `guide6 = 3` (P30 demandé,
  rendu non disponible). Une fiche autre que 3 est refusée.
- Tests unitaires : table du libellé, animation par état, transition de
  `guide6` (empreinte → P6, puis P6/3 → P30).
