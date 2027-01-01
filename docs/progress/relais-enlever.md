# Bouton « Enlever » et inventaire

Branche `agent/enlever-objet`, 1er janvier 2027. Problème **A** de
[`problemes-2027-01-01.md`](problemes-2027-01-01.md).
[Sources et décodage](../../research/262-enlever-objet.md).

## Ce qui est établi

- La fiche bouton existe déjà à l'écran : `19_007` fiche 2 (bouton de droite,
  sous la légende 13) et `19_006` fiche 4, avec la clé
  `MessageContextButtonPutAway` (langue 1 : « Enlever »). Le panneau P7/Legende
  12 porte `MessageContextButtonMove` (« Déplacer »), fiche 5.
- `005e0850` lie la fiche 2 de P7 (et 4 de P6) au rappel `004de6e0`, la fiche 5
  (et 7 de P6) à `004ddc94` (déplacement) et la croix 0 à `0049e844`.
  Le client ne testait que la fiche « Déplacer » et la croix : le bouton
  « Enlever » n'avait donc aucune action.
- `004de6e0` libère l'empreinte dans la grille (`0073cff8` → `0065cf68`),
  ajoute une entrée à l'inventaire (`0069dd68` : nom du modèle et quantité,
  `count += n` sur une entrée existante), retire l'objet de la liste, remet la
  sélection à zéro, annule les bonus de décoration puis les recalcule
  (`00499c54`) et relance les raccords des routes (`004dee10`).
- La quantité rendue est le nombre d'occupants `+0xec` pour un habitat et 1
  pour un décor, une attraction ou une route.

## Ce qui est implémenté

- `companion::ObjectAction` (déplacer, enlever, fermer) et les tables de
  fiches `P6_BUTTONS` / `P7_BUTTONS` ; `hud::selection_action` et
  `loading.rs` acheminent les trois actions.
- `Projection::put_away` (`movement.rs`) et ses fonctions libres
  `put_away_count`, `put_away_object`, `relink_roads`.
- Inventaire en mémoire dans `Projection::inventory` (nom → quantité) et
  journal `Enlever <nom> ×n : grille libérée, village N placements, inventaire
  M entrées.`
- Le bonus de décoration n'a pas d'état à remettre à zéro : `bonus_for` le
  recalcule à la demande, comme le fait `00499c54` après la remise à zéro.

## Essais

`cargo test --locked -p reborn-app` : 228 réussites, 13 ignorés. Les cinq
essais ajoutés sont déterministes, sans cache :
`enlever_libere_la_grille_et_remplit_l_inventaire`,
`enlever_un_decor_rend_une_entree_et_garde_les_autres_objets`,
`la_quantite_rendue_suit_le_type_de_l_element`,
`enlever_une_route_relance_les_raccords`, plus
`la_fiche_du_rangement_suit_le_panneau` (fiches 7/4 de P6 et 5/2 de P7).

Parcours hors écran sur Xvnc 1280 × 720, cache privé, langue 1, sans écriture
de profil (commande ci-dessous, captures privées sous `/tmp`) :
`put_away_journey` sélectionne une piste du village libre, capture
`/tmp/enlever-avant.png` (P7 avec « Piste », « Déplacer » et « Enlever » et le
contour bleu sur la piste), appelle `put_away`, capture
`/tmp/enlever-apres.png` (piste retirée, panneau fermé, barre du haut
visible), puis vérifie que la case est libre et que l'inventaire porte le nom
du modèle. L'habitat `ani_sloth` est ensuite retiré : plus aucun occupant,
empreinte libérée, entrée à l'inventaire.

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_SAVE_ON=0 REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp cargo test --locked -p reborn-app put_away_journey \
  -- --ignored --nocapture
```

## Limites

- Le garde `IceAgePlayerVO +0x2b0` (octet négatif exigé) et les filtres du
  tutoriel `006f7e3c` ne sont pas reproduits : U071.
- L'inventaire reste en mémoire ; P13 n'affiche pas encore son contenu (U067,
  U072) et `IceAgeInventory` n'est pas écrit (DEP-SAVE).
- Aucun son n'est joué : le client n'a pas de sortie audio branchée pour
  `sfx_put_away`.

## Lancer depuis le worktree

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
