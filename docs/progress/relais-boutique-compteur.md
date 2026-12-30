# Relais `boutique-compteur` — compteur débloqué / total de P19

Branche `agent/boutique-compteur`. Tranche 1 ouverte. **Un seul point.**
Détail complet et preuves : [research/124-boutique-compteur.md](../../research/124-boutique-compteur.md).

## Établi (source APK / Ghidra)

1. **Fiche et position** : fiche **175** de `19_019.bin` (`type 7`, `id 53`,
   `x=30`, `y=385`, `w=188`, `h=20`, `parent=95`), juste sous la fiche **173**
   (libellé de la catégorie active). Table de saut `0165aa60` entrée
   `175 - 150 = 25` → `0x005a141c` → branche standard `0x004c2cd0`.
2. **Calcul** (`FUN_00621a90` + `FUN_006ae098`) :
   - `UI+0x1120` = nombre total d'entrées dans la liste filtrée `UI+0xff0..+0xff8`
     (plafond `settings[824]` de `21_000.bin`).
   - `UI+0x1128` = nombre d'entrées où `FUN_006ae098` renvoie faux
     (`offer.category as i16 > level as i16` sur le profil neuf sans
     déblocage anticipé ni drapeau `0xa37`).
   - `unlocked = total - locked`.
3. **Format et rendu** (`0x004c2cd0` → `0x004c8b48`) :
   - Format `0x15603d8` : `"%u/%u %s"` avec la clé `.LANG` **`MarketUnlocked`**
     (`0x15603e1`), soit `{unlocked}/{total} {lang("MarketUnlocked")}`.
   - Police `0x51f` (`1_005`), couleur palette 1 (`[34/255, 150/255, 201/255]`),
     alignement 3 (centré), `center_y - 1`, échelle `1.0`, sans icône.

## Modifications

- `crates/reborn-core/src/shop.rs` :
  - factorisation de `filtered_animals(..., unlocked_only: bool)` ;
  - ajout de `animal_unlock_counts` et `format_unlocked_counter` ;
  - test unitaire `unlock_counts_split_unlocked_and_locked_up_to_ceiling`.
- `crates/reborn-app/src/loading/market.rs` :
  - validation de la fiche `175` et chargement de la police `1_005` ;
  - validation des glyphes et rendu centré du compteur `MarketUnlocked` à
    l'ordonnée `center_y - 1` en `[34/255, 150/255, 201/255]`.
- `research/124-boutique-compteur.md` : fiche de preuve.

## Distinction notée

Les fiches `164–169` (`0x00609c34`) et `177` (`0x005a1774`) affichent le badge
`%d` de nouveaux éléments non consultés (`FUN_006ad3e4`), distinct du compteur
`%u/%u %s` (`MarketUnlocked`) de la fiche `175`.

## Limites

- Portée : profil neuf / niveau 1 / catégorie `0` (Animaux), sans habitant,
  promotion, déblocage anticipé ni `flag143 != 0`.
- Aucune vérification visuelle ni capture. Seul le propriétaire juge le rendu.
