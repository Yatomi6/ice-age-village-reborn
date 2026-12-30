# Relais `h1-emplacement-2` — écart H1, reprise

**Corrigé : la case proposée passe de `(10, 3)` à `(8, 0)`.** Les deux valeurs
précédentes venaient de la même erreur : croire que le centre caméra
`DAT_019ac348` (lu par `00497504`) restait la projection de `(49, 49)` écrite
par l'initialiseur statique. `00552ddc` l'écrase à **chaque** ouverture de
panneau de la famille boutique, et l'habitat (`0x0d`) s'ouvre après la boutique
(`0x13`) dans le tutoriel : le départ de la pose est le cadrage du panneau,
`(-159, -370)`.

Sources : [136-h1-emplacement-2.md](../../research/136-h1-emplacement-2.md).

## Commandes exactes

```bash
cargo test --locked -p reborn-core placement_tests
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Sortie du diagnostic : `Contrôle P19 depuis [-18, -12] vers (8,0), sans achat.`

## Ce qui a été fait

1. **Relecture de `00552ddc`** (branche ouverture `param_2 & 1`) : compteur
   `UI+0x11fe0`, puis `008699d4(&DAT_019ac348, ancre)` — le centre caméra
   reçoit l'ancre du moment —, puis l'ancre part sur le cadrage
   `DAT_019acfa4`/`DAT_019acfb0` = `DAT_019860d0 * -159` / `* -370`
   (`DAT_019860d0 = 1.0`), zoom `0.7`. La fermeture ne restaure l'ancre que
   quand le compteur retombe à zéro.
2. **Ordre des panneaux** : `005e0850` cas `0x13` (boutique) puis cas `0x0d`
   (habitat) appellent `00552ddc(param_1, 1)` en **première** instruction.
   `00497640` n'ouvre que si `UI+0x17a0 + id` est nul et ne referme rien ;
   `004945ec` (appui sur l'offre `ani_sloth`) ouvre `0x0d` sans `004bcc38`,
   donc le panneau `0x13` reste ouvert : compteur 2, centre caméra
   `(-159, -370)`. La confirmation `00498d84` referme `0x0d` sans restaurer
   (compteur 2 → 1), donc aperçu et pose partagent le même départ.
3. **Départ** : `00497504` avec le pixel du centre de l'écran →
   `(-159, -370)` → `0065bf68`/`0265bf9c` → case `(-18, -12)` → `004da8c4`
   borne les négatifs à `0` → `(0, 0)`.
4. **Recherche** : `00531dc4` retient `(0, 0)` (distance 0, empreinte sans
   bit `0x400`) ; `0065d4f0` limite 5 échoue (mur `(4..6,3..5)`, routes
   `x = 7` et `y = 6`, `env_tree_m` `(0,0)`, `env_tree_balls` `(1,2)`) ; le
   second `0065d4f0` (limite 100, `param_8 = -1`) retient **`(8, 0)`**.
5. **Correctif** : `loading/village.rs` remplace `CAMERA_CELL`
   (`[49, 49]`) par `PANEL_ANCHOR = [-159., -370.]` ; `CENTER` (ancre de
   rendu) est inchangé. `village.rs`, test
   `placement_tests::fresh_profile_replay_proposes_8_0` : départ
   `(-18, -12)`, deux arbres du voisinage ajoutés (présents dans
   `start.data`), résultat `(8, 0)`.

## Rejeu mesuré (cache `/var/tmp/reborn-p55.qVWSpREh`)

| Départ | Origine du départ | Proposition |
|---|---|---|
| `(-56, 147)` | ancre du village (lot 97) | `(8, 3)` |
| `(49, 49)` | initialiseur statique (lot 127) | `(10, 3)` |
| `(-18, -12)` | cadrage du panneau boutique (ce lot) | **`(8, 0)`** |

Branche filtrée de `004bba68` (`param_3 = 1`, seuils 41/55/69/97) depuis
`(0, 0)` : `(0, 0)` — c'est `U037`.

## Ce qui reste ouvert

- **U036** — la case attendue par l'original : seul l'essai du propriétaire
  tranche, aucune capture n'est exploitable ici.
- **U037** — présence d'un `IceAgeMap` au tout premier chargement : avec
  fichier, `004bba68` filtre et la proposition deviendrait `(0, 0)`. Le client
  suit la branche sans fichier (`004c4628`, `param_3 = 0`) ; `004b5114` écrit
  le fichier à la fin de la même étape.
- Le rendu reste piloté par `CENTER` (`(-56, 147)`), inchangé par ce lot.

## Jalon pour le propriétaire

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Depuis le logo : six répliques, attendre le zoom, Menu, Boutique, clic sur la
bande verte de la carte. La caméra se recentre sur la proposition
(`008699d4(&DAT_019ac2e8, projection)` en `004d69c4`) : l'aperçu doit se poser
trois cases plus haut que le `(8, 3)` du lot `pose-habitat`, même colonne, sur
la parcelle `(7, 0)` (`x ∈ [8, 11]`, `y ∈ [0, 3]`), et le journal affiche :

```
Contrôle P19 depuis [-18, -12] vers (8,0), sans achat.
```

Aucun résultat n'est déclaré validé : seul le propriétaire tranche.
