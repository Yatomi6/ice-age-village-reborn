# 124 — Boutique P19 : compteur débloqué / total de la section active

ARM64 (`libiceage.so`, base Ghidra `0x100000`, `ELF = Ghidra - 0x100000`),
tables `19_019.bin`, `21_000.bin`, `21_001.bin`, `21_002.bin` et catalogues
`.LANG` (`22.pak_000.bin` EN, `22.pak_001.bin` FR) du cache privé.

## 1. Fiche, parent et position dans P19

La table de saut relative `0165aa60` (utilisée par `00561290–005612b8`,
indexée par `row - 150`) associe aux fiches de la colonne gauche de `19_019` :

| Indice table | Fiche | Type | ID | `(x, y, l, h)` | Parent | Cible Ghidra | Rôle |
|---|---|---|---|---|---|---|---|
| 23 | **173** | 7 | 4 | `(30, 318, 188, 55)` | 95 | `0x005a1b2c` | Libellé de la catégorie sélectionnée |
| **25** | **175** | **7** | **53** | **`(30, 385, 188, 20)`** | **95** | **`0x005a141c`** | **Compteur débloqué / total** |
| 27 | 177 | 7 | 262 | `(227, 335, 26, 21)` | 95 | `0x005a1774` | Badge `%d` de nouveautés (`006ad3e4`) |
| 14–19 | 164–169 | 7 | 274–279 | `(30, 158..603, 188, 55)` | 95 | `0x005a18d4`… | Badges `%d` de nouveautés par onglet (`00609c34`) |

La fiche **175** (`f7 = 1`, visible) se trouve donc immédiatement sous le
libellé de la catégorie active (fiche **173**), avec la même largeur (`188`)
et le même parent (`95`).

## 2. Calcul exact (`FUN_00621a90` + `FUN_006ae098`)

Dans `FUN_00621a90` (lignes 336–350 du dump), juste après la construction de la
liste filtrée `UI+0xff0..+0xff8` de la section active :

```c
UI+0x1128 = 0;
UI+0x1120 = (UI+0xff8 - UI+0xff0) >> 3;          // total
for (entry in UI+0xff0..+0xff8) {
    if ((FUN_006ae098(mgr, entry) & 1) == 0) {
        UI+0x1128 += 1;                           // non débloqués
    }
}
```

`FUN_006ae098` (228 octets) vérifie pour chaque entrée :

- Si le modèle est nul ou `flag143 == 0` : `entry+0x64 (offer.category) <= profile+0x4c0+0x280` (niveau du joueur).
- Sinon (`flag143 != 0`) : `entry+0x64 <= profile+0x4c0+0x308`.
- Exceptions : déblocage anticipé (`entry+0x3c > 0 && entry+0x66 != 0`) ou drapeau global `0xa37`.

Dans le profil neuf / niveau 1 / catégorie `0` (Animaux), `FUN_006aea64` inclut
les offres jusqu'au plafond `settings[824]` (`21_000.bin`). Les offres dont
`offer.category > level` restent présentes dans le catalogue et incrémentent
`UI+0x1128` (non débloquées).

- `unlocked = UI+0x1120 - UI+0x1128`
- `total    = UI+0x1120`

## 3. Format, police, couleur et rendu (`0x005a141c` → `0x004c2cd0` → `0x004c8b48`)

À `0x005a141c` (ELF `0x4a141c`) :

- Si `UI+0x1130 == 0xb` : saute à `0x4c8b98` (pas de compteur affiché).
- Sinon, appelle `FUN_0053f910(UI, 0x51f, *(u8*)(global+0x11fe8) ? 10 : 1)` :
  - police **`0x51f`** (`UI+0x1cf8+0x28f8` → slot `5` → `1_005`, cf. `FUN_004c02d4` et [76](76-demarrage.md)) ;
  - palette **`1`** (cas nominal) → `R = 0x3e088889`, `G = 0x3f169697`, `B = 0x3f49c9ca`, soit **`[34/255, 150/255, 201/255]`**.
- Branche `UI+0x11e84 != 0xb && != 0xc` (`0x4c2cd0`, P19 standard) :
  - chaîne de format `0x15603d8` : **`"%u/%u %s"`** ;
  - clé `.LANG` `0x15603e1` : **`MarketUnlocked`** (EN : `Unlocked`, FR : `débloqué(s)`, lue par identifiant) ;
  - arguments passés à `FUN_00739bf0` (`0x4c2ce8..0x4c2d08`, `0x4c2f60..0x4c2f98`) :
    1. `x1` (`sp+0x24b60`) : `UI+0x1120 - UI+0x1128` (**débloqués**),
    2. `x2` (`sp+0x24b50`) : `UI+0x1120` (**total**),
    3. `x3` (`sp+0x24b40`) : `lang("MarketUnlocked")`.
  - Variante `UI+0x11e84 == 0xc` : format `0x15603f0` **`"%s %u/%u"`** (hors P19 tutoriel).
- Appel de rendu (`0x4c8b48` → `bl 0x691230` = `FUN_00791230`) :
  - alignement `3` (centré dans la fiche `175`),
  - ordonnée `center_y - 1` (`0x4c3044: mov w8, #1`, `0x4c8b80: sub w4, w9, w8`),
  - échelle `1.0` (`0.75` si `UI+0x11e84 == 0xf`),
  - opacité `0xff`,
  - **aucune icône** associée.

## Limites

- Le calcul côté Rust (`animal_unlock_counts`) couvre le profil neuf de la
  catégorie `0` (Animaux) sans habitant, promotion, déblocage anticipé ni
  drapeau `0xa37`. Les autres catégories et états dynamiques (démos/promotions
  et `flag143 != 0`) restent hors périmètre de ce lot.
- La fiche **177** et les fiches **164–169** (badge `%d` de nouveautés non
  consultées via `006ad3e4` / `00609c34`) sont un mécanisme distinct du
  compteur débloqué / total de la fiche **175** et ne sont pas modifiées ici.
- Aucune vérification visuelle ni capture : seul le propriétaire juge le rendu.
