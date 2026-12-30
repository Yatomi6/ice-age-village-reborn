# Relais `h1-emplacement-4` — H1, la case est `(4, 7)`

Écart **H1** (habitat du paresseux proposé au mauvais endroit). Quatrième
reprise, zone délimitée par le propriétaire. Détail des sources et des calculs :
[`research/142-h1-emplacement-4.md`](../../research/142-h1-emplacement-4.md).

## Résultat

Le client propose **`(4, 7)`** au lieu de `(8, 0)` :

```
Contrôle P19 depuis [4, 7] vers (4,7), sans achat.
```

`(4, 7)` est **la case de `ani_sloth` dans la sauvegarde d'origine du
propriétaire** (`~/iav-save/IceAgeMap`, 456 objets de `start.data` + 1) et elle
vérifie ses trois descriptions : écran `(-72, 132)` contre la peinture
`(24, 84)` — à gauche et en dessous —, `y = 7` **au-delà** de la rangée de
chemin `y = 6`, et à gauche de la colonne `x = 7`.

## Ce que le lot précédent avait de faux

1. **La zone ouverte ne s'arrête pas à `y = 6`.** `004bba68` libère `0x400` sur
   `7 × 7`, mais `004c743c` reprend chaque `land_lock` (`+0xe4 = 1`) et libère
   l'empreinte du modèle (99,0) : **`7 × 14`** (`0068455c`). La zone ouverte
   couvre `x ∈ [0, 13]`, `y ∈ [0, 13]`. La conclusion « `y ≥ 7` est hors
   d'atteinte » tombait avec elle ; la sauvegarde d'origine, elle, porte bien
   `ani_sloth (4, 7)`, et ses marqueurs `land_lock` `(0,0)`/`(7,0)` sont ouverts
   là où `(0,14)`, `(14,0)`, `(7,14)` sont verrouillés.
2. **Le départ est l'ancre du village, pas le cadrage du panneau.** `00552ddc`
   ne copie le cadrage `(-159, -370)` dans le centre caméra que si le compteur
   de panneaux est déjà positif. `00552ddc(UI, 0)` restitue l'ancre mémorisée
   (`UI+0x1e28`) dès que le compteur retombe à zéro. `00497504(-56, 147)` →
   case `(4, 7)`.

## Les quatre candidates de la consigne sont impossibles

`(4,4)`, `(3,5)`, `(4,5)`, `(5,5)` : l'empreinte `4 × 4` d'`ani_sloth` y
recouvre le mur `fun_stonedrawingwall` `(4..6, 3..5)` ou les routes, et pour
`y = 4/5` elle sort même des parcelles (`y = 7/8`, bit `0x400`). Balayage
exhaustif des départs : aucune n'est rendue (test
`the_four_candidates_are_never_proposed`).

## Fichiers touchés

- `crates/reborn-core/src/tutorial.rs` — parcelles `7 × 14` de `004c743c` ;
- `crates/reborn-app/src/loading/village.rs` — départ = case de l'ancre du
  village (`CENTER`), `PANEL_ANCHOR` retiré ;
- `crates/reborn-core/src/village.rs` — tests mis à jour
  (`fresh_profile_replay_proposes_4_7`,
  `fresh_profile_stays_inside_the_opened_parcels`,
  `the_four_candidates_are_never_proposed`).

## Ce qui reste ouvert

Le maillon « compteur de panneaux à zéro à l'ouverture de `0x0d` » repose sur
la sauvegarde d'origine et sur `00526870`/`00552ddc(UI, 0)` ; le chemin exact
du tutoriel reste à confirmer sur l'APK. Proposition d'entrée pour
l'intégrateur : `U038 — chemin d'ouverture du panneau 0x0d (compteur 00552ddc
à zéro)`.

## Commandes

```bash
cargo test --locked -p reborn-core
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```
