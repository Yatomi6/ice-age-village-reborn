# 181 — Les PNJ figés après le premier dialogue (`+0x310` au chargement)

Lot `marche-statique`, tranche 1. Retour du propriétaire après `e13b371` :
« les PNJ ne marchent pas juste après le premier dialogue ». Sources : dump
`~/tmp/reborn-exports/all.txt` (`006cc45c`, `006cc798`, `006cd254`), cache local
`/var/tmp/reborn-p55.qVWSpREh`.

## 1. Ce qui n'est pas en cause

- **La grille.** `walkers::load` sur le cache réel donne : acteur 0 (Sid)
  `(10,7)`, acteur 1 (Manny) `(4,13)` ; les cases `(4,12)`, `(4,11)`,
  `(3,13)`, `(2,13)`, `(5,13)`, `(6,13)`, `(10,6)`, `(10,8)`, `(10,9)`,
  `(11,7)`, `(9,7)`, `(12,7)` valent toutes `0x001`, franchissables. Une case
  hors grille rend 0 et donc « fermé » (`cell_value`, `0065ca88`), comme le
  binaire : `(4,14)`/`(4,15)` sont fermées, les autres axes restent libres.
  La passe `004c743c` (`7 × 14`) n'a donc rien bloqué.
- **La machine d'état.** Avec les deux acteurs forcés actifs, `Herd::update`
  sur la grille réelle les fait partir à `t = 4001 ms` (direction 1 pour Sid,
  4 pour Manny) puis marcher : `t = 6000` → `(7,7)` et `(4,10)`.
- **L'horloge.** `idle_since` est posé par `activate`, `stop` (00499958) ne le
  touche pas, `update` l'initialise au premier appel (`006cc798` / `0071ed8c`).

## 2. La cause

`0071ee64` saute toute la machine d'état quand `+0x310` (`param[0x62]`) est
nul ; seul `006cd254` écrit `+0x310 = 1`. Le client n'appelait cette activation
que depuis `Projection::draw`, quand la bulle de quête désigne un porteur. Or :

- `006cc45c` pose `+0x354 = 1` sur l'acteur dont le numéro `+0x340` vaut le
  `+0x104` d'une définition de quête (boucle `iVar7` de `006cc45c`, ligne
  449077 du dump). La table `21_003` du cache cite les acteurs 0 et 1 :
  `Some(0)` 192 quêtes, `Some(1)` 177, et 1320 définitions au total ;
- `006cc798` (appelée au chargement : `004c8b64` → `006cc45c` → `006c57b8`)
  saute un acteur seulement si `+0x310 != 0` **ou**
  (`+0x344 == -1` **et** `+0x354 == 0`) ; les deux marcheurs passent donc et
  `006cd254` leur écrit `+0x310 = 1` **avant** qu'une quête soit ouverte ;
- après P55, `open_quests` n'ouvre que `Breeding1`, porteur `Some(0)` : seul
  Sid recevait `+0x310`, et seulement à partir du moment où la bulle était
  dessinée. Manny (acteur 1) restait inactif à vie.

D'où les deux acteurs figés sur leur case d'arrêt (anim 6 pour Sid, 5 pour
Manny) : ce n'est pas une question de délai.

## 3. Correction

`crates/reborn-app/src/loading/walkers.rs` :

- `fn load_active(acteur) -> bool` : `SLOTS[acteur].1`, c'est-à-dire `+0x354`
  (`005328a4` cas 0 et 1 ; le cas 2 n'est pas créé) ;
- `Herd::load` : `active: load_active(acteur)` au lieu de `active: false` ;
- test `an_actor_created_at_load_walks_after_4001_ms` : acteur à l'origine,
  `update(0)` → direction 0 et position inchangée, puis `update(4002)` →
  direction non nulle et position changée. Vérifié : avec `active: false` le
  test échoue (« +0x310 vaut 1 à la création »), il passe avec le correctif.

`cargo test --locked -p reborn-app` : 128 réussis. Aucun autre fichier touché
(aucune preuve n'a demandé `village.rs` : la boucle de mise à jour y était
déjà appelée chaque image).

## 4. Limites

- Pas de vérification à l'écran : `xvfb-run` est absent de cet environnement,
  `./dev run` ne peut pas ouvrir de fenêtre. Le propriétaire juge la marche.
- `+0x354` est ici pris sur `SLOTS` (acteurs 0 et 1) ; la règle exacte de
  `006cc45c` lit les quêtes du cache. Les deux coïncident sur le cache du
  propriétaire (acteurs 0 et 1 porteurs), mais un cache où aucune quête ne
  cite l'acteur 1 le laisserait immobile.
- La branche `00533c8c(…, 5)` de `006cc45c` (qui pose `+0x354` sur l'acteur
  d'indice 5 de la liste) reste non reproduite : l'indice 5 n'existe pas dans
  les trois acteurs créés.
