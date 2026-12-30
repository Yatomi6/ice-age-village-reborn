# Relais `marche-statique` — les PNJ figés après le premier dialogue

Sources : [181-marche-statique.md](../../research/181-marche-statique.md),
`006cc45c` / `006cc798` / `006cd254` du dump.

## Établi

1. **La grille n'est pas en cause.** Sur le cache réel, le `7 × 14` de
   `004c743c` laisse les origines `(10,7)` (Sid) et `(4,13)` (Manny) et toutes
   leurs cases voisines à `0x001` (franchissables) ; une case hors grille rend
   0, donc fermée, comme le binaire.
2. **La machine d'état n'est pas en cause** : avec `+0x310 = 1`, `Herd::update`
   sur la grille réelle fait partir les deux acteurs à `t = 4001 ms` puis les
   fait marcher.
3. **La cause est `+0x310`.** `006cc45c` pose `+0x354 = 1` sur l'acteur dont le
   numéro `+0x340` vaut le `+0x104` d'une quête (table `21_003` : acteurs 0 et
   1, 192 et 177 quêtes). `006cc798`, appelée au chargement, saute l'acteur
   seulement si `+0x344 == -1 && +0x354 == 0`, puis `006cd254` écrit
   `+0x310 = 1`. Le client ne posait `+0x310` que depuis `Projection::draw`,
   au moment où la bulle désigne un porteur : après P55 la seule quête ouverte
   est `Breeding1` (porteur 0), donc seul Sid, et seulement quand la bulle est
   dessinée. Manny restait inactif à vie → les deux acteurs figés.

## Modification

- `crates/reborn-app/src/loading/walkers.rs` :
  - `fn load_active(acteur)` = `SLOTS[acteur].1`, c'est-à-dire `+0x354` ;
  - `Herd::load` : `active: load_active(acteur)` (avant : `false`) ;
  - test `an_actor_created_at_load_walks_after_4001_ms` : acteur à l'origine,
    `update(0)` → direction 0 et position inchangée, `update(4002)` →
    direction non nulle et position changée. Échoue avec `active: false`
    (vérifié), passe avec le correctif.
- `cargo test --locked -p reborn-app` : 128 réussis.
- `village.rs` modifié en 2ᵉ passe pour le seul appel `herd.stamp` (la boucle
  `Herd::update` y était déjà appelée à chaque image, `Projection::draw`).

## 2ᵉ passe — le délai de démarrage qui restait

Retour propriétaire : « ils mettent toujours un peu de temps à démarrer ».
`0071e350` pose `+0x320 = 007298d4()` (instant absolu) au chargement ;
0071ee64 compare `now − +0x320` à `0xfa1`, donc le compte court pendant
l'intro et le panneau. Le client remettait l'horloge à zéro au premier dessin
(`Herd::update`), d'où `0xfa1` ms de plus.

- `walkers.rs` : `Herd::stamp(now)` pose `+0x320` et `+0x2c8` ; `Herd::update`
  ne les réinitialise plus ; test `the_stop_clock_starts_at_load` (échoue avec
  l'ancienne remise à zéro, vérifié).
- `village.rs` : `Projection::load` appelle
  `herd.stamp((get_time() * 1000.) as u64)` juste après `walkers::load`.
- `cargo test --locked -p reborn-app` : 129 réussis.

## Limites

- Aucune vérification à l'écran : `xvfb-run` absent ici, `./dev run` ne peut
  pas ouvrir de fenêtre. Le propriétaire juge la marche après P55.
- `+0x354` est lu dans `SLOTS` (acteurs 0 et 1) et non relu dans la table des
  quêtes : les deux coïncident sur le cache du propriétaire.
- La branche `00533c8c(…, 5)` de `006cc45c` (acteur d'indice 5) n'est pas
  reproduite : cet indice n'existe pas dans les trois acteurs créés.
- `Projection::draw` garde l'activation par la bulle : elle est désormais sans
  effet pour les acteurs 0 et 1 (`any(|w| … && !w.active)` est faux).

## UNKNOWNS à ajouter (fichier hors périmètre de ce lot)

- U041 — `006cc45c` : la branche `FUN_00533c8c(uVar3, 5) & 1` pose `+0x354 = 1`
  sur `*(actor_list + 0x28)` (acteur d'indice 5), qui n'existe pas dans les
  trois acteurs créés ; condition et rôle non décodés.
- U042 — `0071f730` et `00720934` écrivent aussi dans `+0x354` (valeurs
  flottantes) : chevauchement d'offset entre structures, non tranché.
