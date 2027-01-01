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

`cargo test --locked -p reborn-app` : 230 réussites, 15 ignorés. Les sept
essais ajoutés sont déterministes, sans cache :
`enlever_libere_la_grille_et_remplit_l_inventaire`,
`enlever_un_decor_rend_une_entree_et_garde_les_autres_objets`,
`la_quantite_rendue_suit_le_type_de_l_element`,
`enlever_une_route_relance_les_raccords`,
`la_fiche_du_rangement_suit_le_panneau` (fiches 7/4 de P6 et 5/2 de P7),
`la_quantite_n_apparait_qu_au_dela_d_un_objet_hors_habitat` et
`les_douze_slots_de_l_inventaire_suivent_la_table`.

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

## L'inventaire affiché (onglet Inventaire de P13)

`00494a90` remplit 12 clés et 12 compteurs depuis le gestionnaire ; le client
les lit dans `Projection::inventory()` et `book.rs` dessine les 12 cartes de
`19_013` comme `61cda4` : carte vide (`28_001` frame 8) ou carte pleine
(fond frame 5, plateau `28_000` frame 58, image de l'objet dans la boîte
159 × 88 de la fiche 8, nom localisé `1_000` palette 1, `x%i` quand le
compteur dépasse 1 hors habitat, `MessagePlace` centré sous l'image). Le
premier objet occupe le slot 2 : sans objet sélectionné dans le monde, les
slots 0 et 1 restent vides.

Essais ajoutés : `la_quantite_n_apparait_qu_au_dela_d_un_objet_hors_habitat`
et `les_douze_slots_de_l_inventaire_suivent_la_table` (déterministes), plus le
parcours `inventaire_journey` sous Xvnc : deux décors `env_road` retirés du
village, ouverture du tiroir 83, capture `/tmp/inventaire.png` montrant la
carte « Piste » avec son image, « x2 » et « Placer », les onze autres slots
restant vides.

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_SAVE_ON=0 REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp cargo test --locked -p reborn-app inventaire_journey \
  -- --ignored --nocapture
```

Reste à faire (U073) : le clic sur une carte (`498d84`) qui pose l'objet au
centre de l'écran, le défilement horizontal `UI+0x864`, la sélection venue de
l'objet du monde et les variantes HD des images.

## Bouton « Placer » et onglet Collections

Le clic sur une carte de l'inventaire est relié : `book::BookAction::Place`
nomme la clé de l'objet, `hud` pose un ordre à coût nul marqué
`from_inventory`, `loading.rs` appelle `begin_purchase` (aperçu de pose,
`00497fc8`) et `finish_placement` débite l'inventaire
(`Projection::take_inventory`). Une annulation laisse l'objet dans
l'inventaire (le binaire l'a déjà planté).

Onglet Collections : les ancrages sont revérifiés sur `005436e0` et
`0053fd04`. Le centre de la fiche porte-porte reste l'ancre ; la découpe de la
grille prend les coordonnées brutes de la fiche 42 `(19, 131, 910, 312)` comme
le binaire, et les textes partent du bord supérieur de leur fiche
(`top_center`) au lieu de son centre.

Essai : `inventaire_journey` clique la carte du slot 2, vérifie l'aperçu de
pose, confirme, et contrôle que l'objet revient au village et que l'inventaire
passe de 2 à 1 (`/tmp/inventaire-pose.png`). Capture de l'onglet Collections :
`/tmp/collections.png` (`collections_journey`).

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
REBORN_SAVE_ON=0 REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp cargo test --locked -p reborn-app collections_journey \
  -- --ignored --nocapture
```

## Famille de l'habitat reposé

`004de6e0` écrit la quantité `*(short *)(objet + 0xec)` : pour un habitat,
c'est son nombre d'occupants. `498d84` le repose donc avec sa famille. Le
client garde `Projection::residents` pendant le rangement, marque l'habitat
dans `preview_order`, et `take_inventory(name, now)` rend l'effet d'arrivée 7
(deux membres) ou 1 à la pose ; la quantité entière d'un habitat quitte
l'inventaire.

Parcours `enlever_habitat_journey` : habitat à deux occupants retiré
(inventaire = 2), carte cliquée, pose confirmée → l'habitat revient avec ses
deux paresseux (`/tmp/habitat-repose.png`) et l'inventaire est vide.

## Alignement du panneau P13

La première capture du propriétaire (carte à 54..228) n'était pas la cible.
La bonne référence, en anglais sur 1920 x 1080, donne le bouton « Place » de
la première carte centré en 230,8 unités logiques, soit `145 + 88`, la
première case vide à 341, et la sixième colonne coupée à 1015 : **la grille
suit le décalage du panneau** (`x·W/960 − x` de `005536bc`, x = 482 de la
fiche 0, soit 88 à 1280 x 720 et 1920 x 1080) **et se découpe au cadre**
(fiche 3 de `19_013`, 106..1016). Vérifié après correction : bords 319,1 /
342,2 / 515,6 / 538,7 / 711,1 / 734,2 / 907,6 / 930,7 contre 318,2 / 340,7 /
515,0 / 536,9 / 710,5 / 733,0 / 906,7 / 928,6, bouton 143,1..320,0 contre
142,8..318,8. La découpe de l'onglet Collections reprend elle aussi le
décalage du panneau.

Reste un débordement à gauche : la colonne hors écran (slot 1) dépasse de
~23 unités sous la baguette du panneau. `55e500` parcourt les fiches par
indice croissant, donc les baguettes 56 à 58 de `19_013` sont peintes **après**
la grille : `book.rs` dessine désormais les fonds (1, 2), puis la grille, puis
les onglets 48…52, les titres 53/54 et enfin les baguettes 56…58. L'onglet
Collections garde son ordre (ses baguettes 45/46/57 passent sous la ligne
« Récompense »).

## Lancer depuis le worktree

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
