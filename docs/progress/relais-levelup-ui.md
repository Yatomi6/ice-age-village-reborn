# Relais `levelup-ui` — le panneau `0xb` affichait « LEVEL 000 »

**Résultat : le panneau affichait trois zéros parce que les frames des chiffres
du niveau ne sont pas dans la table `19_011` — `005e0850` cas `0xb` les pose à
l'ouverture.** Le reste de la revue (ancrages, échelle, centrage, ordre de
dessin, `DISABLED`, clé `MessageLevel_<niveau>`, règle de `hit()`) est conforme
à la source : aucun autre défaut trouvé. Aucune capture de l'original : le
propriétaire juge l'écran.

Détail et sources : [129-levelup-ui.md](../../research/129-levelup-ui.md).

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/level_up.rs` | Nouvelle variante `Piece::Digit { row, slot, place }` pour les fiches 5, 6 et 7 (sprite `36_004`) : leur frame n'est pas lue dans la table mais recalculée à chaque dessin par `digit_frames(level)`, transposition des trois branches du cas `0xb` (`niveau < 10` → place 1 seule ; `< 100` → places 0 et 1 ; sinon les trois). Les places sans chiffre restent éteintes (`word[10] = 0` dans la source). Le sprite du chiffre charge les dix frames 0 à 9. Deux tests ajoutés : `level_up_digits_follow_the_level`, `level_up_composition_keeps_the_digit_places` ; le test de composition existant couvre maintenant les fiches 4 à 7. |
| `research/129-levelup-ui.md` | Nouvelle note : les trois branches, le tableau de conformité de la revue, ce qui reste ouvert. |

Aucun autre fichier du dépôt n'est modifié.

## Les questions de la consigne, tranchées

1. **Positions** : `005536bc` calcule bien `(W × x) / 0x3c0 − x` et
   `(H × y) / 0x280 − y` ; type 1 lit `word[28]`, type 7 `word[10]` — conforme.
2. **Échelle** : `0053f500` ne rétrécit que si l'échelle vaut 0 ; le panneau
   passe `0x3f800000` — conforme (aucun rétrécissement).
3. **Centrage** : alignement `3` de `00791230` = `(x − l/2, y − h/2)`, soit le
   centre de la fiche — conforme.
4. **Ordre de dessin** : ordre de la table ; `0xb` reste au-dessus de P0.
5. **`DISABLED`** : `[8, 10, 11, 12, 15, 16, 19, 21]` = exactement les `case`
   du cas `0xb`.
6. **`MessageLevel_2`** : la clé existe (« T'es vraiment doué pour ça ! »),
   aucun repli n'est ajouté si elle manque (U017).
7. **`hit()`** : toutes les fiches de type 7 dont `word[7] != 0` — conforme à
   `00553e64`.
8. **Le défaut visible** : les chiffres du niveau, cf. ci-dessus.

## Commandes exactes

```bash
cargo test --locked -p reborn-app level_up
# parcours réel sur un affichage privé, sans capture
Xvnc :123 -geometry 1280x720 -depth 24 -SecurityTypes None -AlwaysShared &
DISPLAY=:123 REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
./dev check
```

## Non vérifié et limites

- **Position des chiffres** : `005e0850` réécrit aussi le x des fiches 4 à 7 à
  partir de largeurs rendues par `FUN_0078b830` sur un objet
  `FUN_006e1844(…, nom à 0x165ceb4)`. Ce nom et la table `0x165b840` sont dans
  la zone chiffrée du `.so`, illisibles hors exécution : le client **garde les
  x de la table** (à verser en `UNKNOWNS.md`, fichier de l'intégrateur). Écart
  possible de centrage sur les grands écrans.
- Un niveau à quatre chiffres éteint la place des centaines au lieu de sortir
  de l'atlas.
- Toujours ouverts (U038) : déblocages 47 à 60, bandeau 61,
  `MessageLevelUpUnlock`, `MessageLevel_Generic_%i`, `MessageLevel_Number`
  (fiche 25), `UI+0xb34`, `UI+0xb18`, `UI+0x11fff`, `UI+0x17f2`.

## Commande de lancement pour le propriétaire

```bash
./dev run ~/iav-cache
```

Depuis le logo : six répliques P55 → zoom → tiroir → boutique → carte →
pose → animal → P6 (second achat) → le panneau de niveau s'affiche avec
**LEVEL 2** (et non plus LEVEL 000), le message bleu « T'es vraiment doué pour
ça ! », le bouton CONTINUER ; un clic dessus ferme le panneau.
