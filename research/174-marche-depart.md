# 174 — Les marcheurs tardent à partir (lot `marche-depart`)

Plainte du propriétaire : « Depuis le placement de Manny et Sid, j'ai
l'impression qu'ils mettent du temps à se mettre à marcher. » Point de départ :
`crates/reborn-app/src/loading/walkers.rs`, `IDLE_MS = 0xfa1`.
Dump texte `~/tmp/reborn-exports/all.txt` (adresses citées).

## 1. Horloges à la création — `0071e1f8`

`0071e1f8` (ligne 491325) appelle `0071b018` (constructeur de base) puis écrit,
en unités de `undefined8 *param_1` :

| Écriture | Champ | Valeur |
|---|---|---|
| `param_1[100] = FUN_007298d4()` | `+0x320` | `gettimeofday` en **ms** (`007298d4` : `tv_usec/1000 + tv_sec*1000`) |
| `param_1 + 0x66` | `+0x330` | `0072ac14() % 4000 + 8000` |
| `param_1 + 0x344` | `+0x344` | `0xffffffff`, puis `0071eae8` |
| `param_1 + 0x354` | `+0x354` | `0` (fiche `005328a4` : `1` seulement pour les cas hors 0/1/2) |

`+0x320` ne part donc **pas** à zéro : c'est déjà « maintenant ». Le client
(`idle_since: 0` puis `now` au premier `update`) est fidèle sur ce point.

## 2. Condition de départ — `0071ee64`

`research/108-v1-marche.md` (ligne 56, extrait du dump) : la branche « à
l'arrêt » teste `+(u64)(param_1 + 0x320)` **avant** le départ :

```c
if (*(int *)(param_1 + 0x2b8) == 0) {            // +0x2b8 nul
    if ((now - *(u64 *)(param_1 + 0x320)) < 0xfa1) { /* cas court */ }
    else if (*PTR_DAT_01984190 == 0) { 0071ed0c(param_1); +0x320 = now; }
}
```

L'attente s'applique donc aussi au **premier** pas, et repart de la valeur
courante de `+0x320`.

## 3. Départ de l'acteur au chargement

- `006cc45c` crée les acteurs (`+0x310 = 0`), appelle `006cc798` puis
  réécrit `+0x310 = 0` pour les acteurs 0 et 1 ; `004c8b64` enchaîne
  `006cc45c` puis `006c57b8` (lignes 252040–252042) → `006cc798` →
  `006cd254` : `+0x310 = 1`, `0071e350` **et** `0071ed8c` réécrivent
  `+0x320 = 007298d4()`, `0071b45c(..., 0)` remet `+0x2b8 = 0` et `0071b7fc`
  pose `+0x330`. Un acteur activé est donc à l'arrêt, horloge neuve : 4001 ms.
- `0071ed54` (ligne 491588) n'appelle que `0071b45c`, `0071b7f4` et
  `0085664c` ; `0071b7fc` (ligne 491601) n'écrit que `+0x330`.
  `00499958` les enchaîne (`0071ed54(acteur,2)`, `0071ed54(acteur,0)`,
  `0071b7fc`) **sans** `007298d4` ni écriture de `+0x320`.

## 4. Écart chiffré et correction

Notre `Herd::stop` (chemin `00499958` via `focus_story_actor`) écrivait
`idle_since = now` : chaque arrêt ajoutait **4001 ms** d'immobilité
supplémentaire, `now − +0x320` repartant de zéro. Le binaire ne touche pas
`+0x320` : si l'arrêt est déjà vieux de plus de 4001 ms, l'acteur repart au
tick suivant. `stop` garde `+0x2b8 = 0` et `+0x330` (tirage unique).

- `crates/reborn-app/src/loading/walkers.rs` : `stop` ne remet plus
  `idle_since` ; test `a_stop_keeps_the_idle_clock` — acteur créé à `t = 0`,
  départ à `t = 4001`, arrêt à `t = 9000`, direction reprise à `t = 9001`
  (et non à `t = 12001`).
- `activate` reste tel quel : `0071e350` et `0071ed8c` réécrivent bien
  `+0x320 = now`, donc **4001 ms** après activation.
- `cargo test --locked -p reborn-app walkers` : 27 réussis.

## Limites

- `0071ee64` n'est pas dans le dump texte (`0x71ee38`–`0x71f160` absent) ; la
  condition de départ vient de l'extrait de `research/108-v1-marche.md`
  (ligne 56). Le drapeau `*PTR_DAT_01984190` reste non reproduit.
- Aucune mesure en jeu : le client et le binaire partagent désormais la même
  chronologie (4001 ms après activation, 0 ms après `00499958`), mais la
  perception visuelle reste à juger par le propriétaire.

## 5. Acteurs figés jusqu'au niveau 2 — ouverture de la quête au chargement

Le propriétaire précise : Manny et Sid restent figés jusqu'après le panneau
de niveau 2. Cause : dans le binaire, le porteur est activé **au chargement**.

- `004c8b64` (ligne 252040) : `FUN_006cc45c()` puis `FUN_006c57b8()`
  immédiatement après. `006c57b8` (ligne 444341) appelle `006c9af0`, puis
  `006cc798` ; `006c9af0` (seul appelant : `006c57b8`) ouvre la quête du
  niveau et `0071eae8` pose `+0x344` ; `006cc798` → `006cd254` active le
  porteur (`+0x310 = 1`, `+0x320 = now`). La bulle et la marche existent donc
  dès l'ouverture du village.
- Client : `quest_offer` n'était posé que dans `release_exit`, à la fermeture
  du panneau de niveau (`006c9af0` après `004d1858`). Au chargement il restait
  nul, `scene.set_quest_marker(None)`, donc `+0x310` restait à 0 : les acteurs
  ne bougeaient qu'après le premier panneau de niveau franchi.

Correction : le bloc d'ouverture est extrait en `Habitat::open_quests`
(`006c9af0` : `unlocked_quests` → définition unique → `quest::offer` →
`quest_offer`/`quest_def`) et appelé aussi en fin de `Habitat::load`, comme
`004c8b64`. Test `the_opened_quest_gives_the_bubble_carrier` (niveau 1 : rien,
niveau 2 : porteur 0, niveau 5 : deux quêtes → aucune). `cargo test --locked
-p reborn-app` : 126 réussis.
