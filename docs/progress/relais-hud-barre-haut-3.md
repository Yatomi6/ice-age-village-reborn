# Relais — lot `hud-barre-haut-3` (le HUD de P0 au niveau 2)

Branche `agent/hud-barre-haut-3`, base `main` = `df801d0`. Travail en français.
Détail : [192](../../research/192-hud-barre-haut-3.md). Suite de
[183](../../research/183-hud-barre-haut.md),
[188](../../research/188-hud-barre-haut-2.md) et
[relais 2](relais-hud-barre-haut-2.md).

## Constat du propriétaire (essai du 30 décembre, après `d51749c`)

« Les HUD ne sont toujours pas présents quand il faut », « j'en ai vu un qui ne
ressemble à rien ». Le second est la barre peinte par le client depuis le lot
1 : le fond `24_004` 539 (bande blanche 869×57) et deux plaques **rouges**
`28_001` 35 (159×56) vides.

## Ce qui est établi

1. **`FUN_0055e500`** (l. 308514) ne peint une fiche que si son drapeau propre
   est non nul : `word[10]` pour le type 1, `word[7]` pour les types 2 et 7,
   type 4 toujours. Ni `0x954`, ni `0xa33`, ni `0x8e0` n'entrent dans la
   boucle de peinture.
2. **`FUN_004b4ba0`** ne liste pas des éléments : sous le prédicat
   `FUN_004b4e48`, il vide `UI+0x8e0` et annule des **travaux asynchrones**
   (IceAgePlayerVO, IceAgeQuestStatuses, IceAgeResource, IceAgeMap,
   IceAgeInventory, IceAgePromos, IceAgeMarketPrices…). Le masque est reposé
   par `FUN_004b4eac`.
3. **Les fiches visibles de la barre** (19_000, groupe 103, drapeaux du blob) :
   5 (93, `24_004` 3, barre pièces + glands), 6 (2, `24_004` 45, bouton +),
   7 (113, `24_004` 269, plaque gauche), 11 (3, `24_004` 45, bouton +),
   12 (92, `24_004` 1, étoile de niveau), 13 (227, `24_004` 57), 15 (229,
   `24_004` 356), 67 (210, `24_004` 159, plaque VIP), 93 (230, `24_004` 464,
   fond d'avatar), 94 (226, `42_003` 0, image d'avatar).
4. **Fiches 0..4** (fond 539 + deux plaques rouges + deux zones 149×20) :
   **masquées dans le blob**. `FUN_004c92c4` (l. 252246, niveau 1 seulement)
   ne les allume que sous fenêtre horaire `UI+0x12005`/`UI+0x12006` : c'est un
   bandeau d'événement, pas la barre (U046).
5. **Montants** : boîtes type 7 des fiches **59** (558, 18, 122×20) et **60**
   (745, 18, 110×20), centres (619, 28) et (800, 28), dans les deux champs
   blancs de la fiche 5. Valeurs `00808580(0)` et `00808580(1)` (profil neuf
   5000 / 20, `0080834c`), format `FUN_00730534` = `coin_price::amount`,
   police `0x51b` = `1_001`, palette 0, alignement 3, opacité 255
   (research/90, 98).
6. **Zones tactiles 190/192** (fiches 2 et 4) : `word[7] = 0`, aucun appel de
   `FUN_00553e64` → `FUN_005540c4` (qui ne traite de toute façon que les
   fiches 0x12, 0x15, 0x51, 0x59, 0x6a, 0x6c). Zones inertes dans le binaire
   (U044 confirmée).

## Fait

- `crates/reborn-app/src/loading/hud.rs` :
  - `BAR_ROWS` = [5, 6, 7, 11, 12, 13, 15, 67, 93, 94], racine 7 ; chargement
    `bar_plate` (atlas `24_004`, frames 3, 45, 269, 1, 57, 356, 159, 464) et
    `bar_avatar` (`42_003` 0), tous deux optionnels ; les fiches 0, 1 et 3 ne
    sont plus peintes ;
  - `bar_balance_font` (police `1_001`) + `bar_wallet` + `bar_amount_center` :
    les deux montants du portefeuille sont écrits dans les fiches 59 et 60
    quand `bar_visible(niveau)` (niveau ≥ 2) ;
  - nouveaux tests `the_top_bar_amounts_sit_on_the_two_fields`,
    `the_top_bar_amounts_come_from_the_profile_wallet` ; les deux tests de
    barre du lot 1 suivent la racine 7.
- `cargo test --locked -p reborn-app hud` : 55 réussis, 0 échec, 1 ignoré.
- `./dev check` : voir le résultat dans la réponse du lot.

## Non-régression

- P0 reste peinte sous le panneau 0xb, le dialogue de quête, la marche et la
  caméra : la porte `draws_p0_layer` et l'ordre de `draw` n'ont pas changé ;
- la barre reste absente au niveau 1 (`bar_visible(1) == false`) ;
- le bloc de la barre est peint avant `labels.font()` : tiroir, colonne
  d'actions et consignes restent au-dessus.

## Zones touchées dans `hud.rs` (fichier partagé)

- constantes `BAR_*` (l. 90–116) et `bar_wallet` / `bar_amount_center` ;
- champs `bar_plate`, `bar_avatar`, `bar_balance_font` du struct `Habitat` et
  leur chargement dans `Habitat::load` ;
- le bloc de la barre dans `Habitat::draw` ;
- tests `the_top_bar_shows_from_level_two`,
  `the_top_bar_amounts_sit_on_the_two_fields`,
  `the_top_bar_amounts_come_from_the_profile_wallet`.
- Aucun autre fichier du dépôt modifié (`quest.rs`, `market.rs`, `level_up.rs`
  intacts).

## Limites

- Aucune capture du client sous display : `xvfb-run` absent du poste et la
  session graphique appartient au propriétaire ; le rendu réel reste à l'essai
  ci-dessous. Vérifié à la place : images des frames composées depuis
  `~/iav-extracted` (barre, plaques, étoile, boutons +, avatar) et chargement
  des frames sans module refusé.
- Le lecteur P0 de `FUN_0055e820` (bras type 7 de la page 0) n'est pas
  récupérable : décompilation en échec dans le dump, table de dispatch
  illisible. Les montants sont donc écrits selon le motif prouvé de P19
  (research/98), aux centres des boîtes 59 et 60.
- Nom du joueur, chiffre de niveau, texte VIP : boîtes armées mais aucune
  valeur sourcée (U047).

## Entrées UNKNOWNS à ajouter (fichier partagé, non modifié par ce lot)

Les entrées U041 à U045 des lots précédents restent dues (voir
`relais-hud-barre-haut-2.md` et `relais-hud-barre-haut.md` : lecteurs des
fiches 1/3, `UI+0xa33`, zones 2/4, écrans empilés). Ce lot en ajoute trois :

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U046 | HUD / barre, bandeau d'événement | 19_000 fiches 0..4 (fond `24_004` 539, deux plaques rouges `28_001` 35 en (619, 35) et (802, 35), zones 190/192) : `word[10] = 0` dans le blob ; `FUN_004c92c4` (l. 252300–252345) ne les allume qu'au niveau 1 et sous `UI+0x12005`/`UI+0x12006` avec la fenêtre `UI+0x1c90`. Le client ne les peint plus. | Établir le bandeau d'événement au niveau ≥ 2 et la signification des deux compteurs. |
| U047 | HUD / barre, textes sans valeur sourcée | Fiches type 7 armées 9 (31, 9, 200×36), 10 (59, 13, 170×28), 14 (48, 40, 71×23), 16 (17, 17, 30×23, chiffre de niveau sur l'étoile 12), 69 (272, 12, 132×32) et 73 (288, 18, 102×20) : nom du joueur, niveau affiché et libellé VIP. Aucune source de valeur ni de police reliée dans le dump. | Chercher les lecteurs de ces boîtes (bras type 7 de `0055e820`, page 0). |
| U048 | HUD / barre, translation du groupe 103 | `FUN_005536bc` choisit le mot 26 (type 1) et le mot 10 (type 7) des fiches ; les dix fiches visibles du groupe 103 portent toutes `word[26] = -1`. Le client prend la fiche 7 (x = 7) pour racine du glissement `x·w/960 − x`. | Relever `005536bc` sur les fiches 5, 6, 7, 11, 12, 13, 15, 67, 93, 94. |

## Commande de lancement

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
