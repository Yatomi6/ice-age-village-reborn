# Lot `animaux-2015` — les 36 animaux d'événement 2015 dans les tables

> Branche `agent/animaux-2015`, 1er janvier 2027. Travail en français.
> Données propriétaires **hors dépôt** : packs dans `~/iav-cache-cdn/`, cache
> dans `/var/tmp/reborn-p55.qVWSpREh`. Note de format et tableaux :
> [`research/267-animaux-2015.md`](../../research/267-animaux-2015.md).

## 1. Ce qui a été fait

| Étape | Résultat |
|---|---|
| Schéma 2015 comparé à 3.6.9a | `21_001` et `21_002` : **même parseur** (875 / 748 enregistrements contre 768 / 621). `21_003` et `21_009` : **identiques octet pour octet** |
| Prix, monnaie, catégorie des 36 | `21_002` 2015 : **25 à 240 glands** (`flags = 1`), seuil `0`, section **Animaux** (`type 0`) — tableau complet dans la note |
| Offres 2015 en plus | **127** de plus que nous, dont les 36 animaux ; les 91 autres sont des objets d'événement, non injectés |
| Sprites | les anims 8, 19, 21, 32, 33, 36, 37, 38 sont **toutes** dans le `46_008.bin` de 3.6.9a (39 animations) : aucun blob DLC nécessaire |
| Fusion | `reborn-import --animaux-2015` : **36 ajoutés**, `21_001` = 804 éléments, **253 animaux** (maximum de la liste serveur), `21_002` = 657 offres |
| État en boutique | **inchangé** : les 36 sont masqués par le filtre d'événement, comme 101 animaux de 3.6.9a → U085 |

## 2. Ce que le propriétaire voit

- La boutique P19 s'ouvre comme avant : onglet *Animaux*, `15/33 Unlocked`,
  cartes Sloth (1 000 pièces), Red Sloth (10 glands), Raccoon (15 glands)…
- **Aucun animal d'événement n'y apparaît**, et c'est conforme au jeu : le
  filtre `006aea64` n'affiche un animal saisonnier (`+0x61`) que pendant son
  événement (thème `holiday` = saison active `FUN_007b5828()`), et un animal
  promotionnel (`+0x63`) que pendant sa promotion. La saison active et ses
  dates ne sont pas décodées (U085) : le client reste dans l'état « aucun
  événement ».
- Les compteurs de cartes sont **identiques** avant et après fusion
  (33 / 17 / 46 / 7 / 13 pour Animaux / Attractions / Décorations / Spécial /
  Amis), mesurés par `market_tabs_capture` sur le cache fusionné puis remis
  dans son état d'origine.

## 3. Commandes du lot

```bash
# fusion (hors dépôt pour les données)
cargo run --locked -p reborn-import -- \
    --animaux-2015 ~/iav-cache-cdn/packs/352p.amz /var/tmp/reborn-p55.qVWSpREh
# -> animaux d'événement 2015 : 36 ajouté(s) [...], 36 offre(s), 804 éléments

# contrôle des tables fusionnées (cache privé requis)
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  cargo test --locked -p reborn-app animaux_2015_fusion -- --ignored --nocapture

# liste des animations d'une planche
cargo run --locked -p reborn-formats --example anims_list -- \
  /var/tmp/reborn-p55.qVWSpREh/meta/46_008.bin

# capture de la boutique (écran virtuel)
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
mkdir -p /tmp/capt && REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp/capt \
  cargo test --locked -p reborn-app market_tabs_capture -- --ignored --nocapture
```

## 4. Limites et points ouverts

- **U085** : la boutique d'événement (`FUN_007b5828`, thème actif, dates) n'est
  pas implémentée ; sans elle les 36 animaux (et 101 animaux de 3.6.9a) restent
  hors P19. C'est le seul point qui empêche de les **acheter**, donc de les
  élever.
- **U077/U078** (antérieurs) : vignette et prix de la fiche P6 pour les animaux
  dont le lecteur bsprite / l'offre reste incomplet ; les 36 ont désormais une
  offre, donc un prix.
- `12` des 36 ne vivent que dans le monde des dinosaures (`list_a = [1]`) et
  deux habitats cités (`hab_dino_up25circus`, `hab_ice_up25circus`) n'existent
  pas dans nos tables : non injectés (hors périmètre, sprites non vérifiées).
- Le test ignoré `market_tabs_capture` échoue **avant et après** fusion sur
  `scene.has_family()` après l'achat simulé : ce n'est pas une régression de ce
  lot (même échec avec les tables d'origine).
- Aucun écran ni comportement de jeu n'a été modifié : seuls la lecture des
  packs (`crates/reborn-formats/src/pack.rs`), la fusion
  (`crates/reborn-import/src/animaux2015.rs` + `main.rs`), un exemple
  (`anims_list`) et un test ignoré ont été ajoutés.
