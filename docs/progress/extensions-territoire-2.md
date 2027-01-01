# Lot `extensions-territoire-2` — placement de P14 et contour bleu

Retours du propriétaire après essai du lot `extensions-territoire` :

> « les éléments de l'interface ne sont pas bien positionnés, et il n'y a pas
> le contour bleu autour du territoire qu'on souhaite acheter au moment où
> l'on clique dessus. »

Note complète : [research/274-extensions-placement-contour.md](../../research/274-extensions-placement-contour.md).

## Ce qui est livré

- **Placement des fiches de `19_020`** : les règles de l'original remplacent
  l'étalement généralisé et le facteur « HD » 4/3 du lot précédent.
  `005536bc` (décalage d'alignement sous drapeau : `(largeur × x) / 960 − x`,
  bord droit `largeur − 960`) et `0054313c` (échelle sous drapeau :
  `largeur / 960`, `hauteur / 640`) sont appliqués fiche par fiche.
- **`00516210`** : variante 0 → carte glands à `fiche 24 x + w/2` = 447,
  carte pièces à `fiche 25 x + w/2` = 738 ; variante 3 (première extension
  offerte) → une seule carte à l'abscisse de la fiche 12 (595), fiches 12..17
  retirées. Les libellés et les prix sont centrés sur leur carte.
- **Montants** : formatés par `coin_price::amount` (`00730534`,
  `MainNumberSeperator10000`) : « 10 000 » en français, « 50,000 » en anglais
  comme sur la capture de l'original.
- **Contour bleu `0x28adff` à 50 %** : la parcelle verrouillée touchée est
  sélectionnée dès le tap (`00621598`, `UI + 0x1e08`), le contour est peint
  pendant les 300 ms qui précèdent P14 (`005f7218`), puis tant que P14 ou sa
  confirmation sont ouverts, et retiré à la fermeture ou à l'achat
  (`00517218`).
- **Tests** : `cargo test --locked -p reborn-app` (299 tests, 0 échec) dont
  `land_dialog::tests` (positions, cartes des deux variantes, alignement des
  textes) et `hud::tests_land` (sélection du contour, décompte de 300 ms).

## Deuxième passe : placement aligné sur l'original

Le décalage observé sur la capture de l'original (+107 unités) est l'**ancre du
panneau** : `(largeur logique × ancre) / 960 − ancre`, l'ancre étant la fiche
`28_002` (identifiant 202) — la convention déjà appliquée à P3, à la barre du
HUD et à P19. Le cadre `30_003` et le panneau `28_002` sont peints au profil HD
(`const HD = 1,33`) comme dans P3 et `companion.rs`. Superposition avec la
capture de l'original : cadre, panneau bleu, cartes, libellés, prix, croix et
personnage se recouvrent ; U089 est tranchée.

## Ce qui reste ouvert

- U088 : `MainLand_Expansion_Confirmation` citée par aucune fonction du dump ;
  son `sfx_scrat_expand` ; la remise VIP `LandExpansionPrice_Discount`.

## Commandes

```bash
cargo test --locked -p reborn-app
REBORN_P55_LANG=1 REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  REBORN_TEST_CAPTURE=/tmp/land-v6 \
  cargo test --locked -p reborn-app land_expansion_capture -- --ignored --nocapture
./dev check
```

Captures hors dépôt : `/tmp/land-v6-contour.png` (parcelle encadrée en bleu au
tap), `/tmp/land-v6-panel.png` et `/tmp/land-v6-panel-2.png` (P14, variantes 3
et 0), `/tmp/land-v6-confirmation.png` (confirmation, contour encore peint).

## Lancement propriétaire

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
