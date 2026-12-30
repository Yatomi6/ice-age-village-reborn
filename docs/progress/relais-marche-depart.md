# Relais `marche-depart` — les marcheurs tardent à partir

Sources : [174-marche-depart.md](../../research/174-marche-depart.md),
[108-v1-marche.md](../../research/108-v1-marche.md) (ligne 56).

## Établi

1. `0071e1f8` écrit `+0x320 = 007298d4()` = `gettimeofday` en ms, `+0x330 =
   rand % 4000 + 8000`, `+0x344 = -1`, `+0x354 = 0`. L'horloge d'arrêt ne part
   pas à zéro : `idle_since = 0` puis `now` au premier `update` est fidèle.
2. `0071ee64` (research/108, ligne 56) : la condition
   `now − +0x320 < 0xfa1` s'applique **à tout arrêt**, y compris le premier ;
   le départ pose `+0x320 = now`. Le drapeau `*PTR_DAT_01984190` n'est pas
   reproduit.
3. Au chargement, `004c8b64` enchaîne `006cc45c` puis `006c57b8` → `006cc798`
   → `006cd254` : `0071e350` et `0071ed8c` posent `+0x320 = now`, `0071b45c`
   remet `+0x2b8 = 0`. L'acteur activé attend donc bien 4001 ms.
4. `0071ed54` et `0071b7fc` (`00499958`) **ne touchent pas `+0x320`**.

## Modification

- `crates/reborn-app/src/loading/walkers.rs` : `Herd::stop` n'écrit plus
  `idle_since = now` (elle gardait `+0x2b8 = 0` et le tirage `+0x330`). Chaque
  arrêt par `00499958` ajoutait 4001 ms d'immobilité que le binaire n'a pas :
  `now − +0x320` repartait de zéro.
- Test `a_stop_keeps_the_idle_clock` : acteur créé à `t = 0`, départ à
  `t = 4001`, arrêt à `t = 9000`, direction reprise à `t = 9001` (l'ancien
  code la reprenait à `t = 12001`).
- `cargo test --locked -p reborn-app walkers` : 27 réussis.

## Limites

- `0071ee64` n'existe pas dans le dump texte (`0x71ee38`–`0x71f160` absent) ;
  la condition de départ vient de l'extrait déjà transcrit en 108.
- Rien n'a été mesuré à l'écran : le propriétaire juge le départ des acteurs.
- Piste suivante si l'immobilité demeure : l'activation en client n'a lieu
  qu'à l'apparition de la bulle (village.rs, `set_quest_marker`), alors que le
  binaire active le porteur dès `006c57b8` au chargement ; l'écart serait
  alors l'ouverture de la quête côté HUD.

## UNKNOWNS à ajouter (fichier hors périmètre de ce lot)

- U039 — `*PTR_DAT_01984190`, garde de la reprise de marche dans `0071ee64` :
  jamais écrit ailleurs dans le dump, rôle inconnu, non reproduit.
- U040 — `00856934` (« animation d'arrêt finie », branche courte de `0071ee64`)
  et `0071c0fc` pendant l'arrêt : non repris.

## Suite — acteurs figés jusqu'après le niveau 2

- Cause trouvée : le binaire active le porteur de quête **au chargement**
  (`004c8b64` : `006cc45c` puis `006c57b8` → `006c9af0` → `006cc798` →
  `006cd254`), alors que le client ne posait `quest_offer` qu'à la fermeture du
  panneau de niveau (`release_exit`). `+0x310` restait donc nul : Manny et Sid
  ne bougeaient qu'après le premier panneau franchi.
- Correction (`crates/reborn-app/src/loading/hud.rs`) : ouverture extraite en
  `Habitat::open_quests` et appelée aussi en fin de `Habitat::load`. Test
  `the_opened_quest_gives_the_bubble_carrier`. `cargo test --locked -p
  reborn-app` : 126 réussis.
- Écart restant : la scène n'a pas pu être lancée ici (`./dev run` ne produit
  aucun journal dans cet environnement, pas de `xvfb-run`), donc l'écran n'est
  pas vérifié : le propriétaire juge le départ des acteurs.
