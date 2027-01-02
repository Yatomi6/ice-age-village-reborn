# Lot « grands contenus » — onglet Amis, bateau pirate, Dino World

Consigne : [`docs/prompts/codex-grands-contenus.md`](../prompts/codex-grands-contenus.md).
Travail dans le worktree `codex-grands-contenus`, sans pousser.

## Résultat par volet

| Volet | Décodé | Implémenté | Blocage |
|---|---|---|---|
| 1 · onglet Amis | chaîne `00493de0` → `004e590c` → `004a5b58(ui, 10)`, drapeau social, clés `Network_WorldMap_*`, boutons | le cadenas de l'entrée Amis suit le **niveau courant** comparé au palier `SOCIAL` de `21_018` | U098 (ressource du mode `0x0a`), U099 (message de refus) |
| 2 · bateau pirate / Sid's Egg Rescue | **aucune** cinématique : les 20 clés `Dialog_Pirate_*` n'ont aucune référence ; panneaux P88 (règles) et P89 (fin) identifiés, blobs présents dans le cache | rien de plus que le palier de niveau 11 déjà livré | U100 (placement du bateau, entrée du mini-jeu), U101 (fonction qui renseigne P88/P89) |
| 3 · Dino World | `start_dino.data` se lit avec `parse_village` ; décor `58_007` / `60_000..60_008` ; échelles de `006e21f8` ; gardes des dialogues de Buck | rien de nouveau (catalogue filtré et parcelles par monde inchangés) | U091 (écriture `UI+0x11fe8 = 1` dans le trou `0x523f1c–0x5250d4`), U102 (échelle par défaut des planches `/60`), U103 (P55 à deux boutons) |

Notes : [279](../../research/279-onglet-amis.md),
[280](../../research/280-bateau-pirate-sid.md),
[281](../../research/281-dino-scene-et-dialogues.md).

## Commandes

```bash
cargo test --locked -p reborn-app le_cadenas        # 2 tests, dont le nouveau
cargo test --locked -p reborn-app                   # 309 passed, 29 ignored
cargo build --locked -p reborn-app
```

Capture (écran virtuel `:97`, hors dépôt) : `/tmp/amis-3.png` — tiroir ouvert
avec les six entrées, cadenas sur **AMIS** ; `/tmp/amis-4.png` après un clic
sur l'entrée : le tiroir reste, aucun panneau n'est inventé.

## Ce que le propriétaire doit voir

Le village et le tiroir sont inchangés. Une seule différence visible : après
une montée de niveau 6 (menu `F1`, champ **Niveau**), le cadenas de l'entrée
**AMIS** disparaît, comme `FUN_00526f88` le fait sur le drapeau social.

## Limites

- Aucune comparaison à l'original pour ces trois volets (pas de capture de
  l'original du Friends Map, de Sid's Egg Rescue ni du Dino World).
- Les trois déclencheurs restants (panneau du mode `0x0a`, mini-jeu du
  bateau, bascule de monde) ne sont pas décodables en l'état : rien n'est
  affiché à leur place.

## Suite demandée le 1er janvier : les cinématiques manquantes

Le propriétaire signale que seul le cadenas Amis fonctionne et cite deux
cinématiques : **le bateau pirate qui arrive à côté du village** et
**l'agrandissement de la taille du territoire**.

Les deux passent par `00505f54` (branches de `004e7784`), absentes du client :

| Branche | Niveau | Drapeau | Série | Clés |
|---|---:|---|---|---|
| `00505f54` cas 2 → `00507fac` | > 10 | `0x13` | 100 | `Dialog_BGTransition_Dialog_01..07` |
| `00505f54` cas 3 → `005094cc` | > 42 | `0x14` | 101 | `Dialog_LandExpansionIntroDialogueSid`, `…Manny1..3`, `…Sid1..3` |
| `00505f54` cas 4 → `0050a68c` | ≥ 50 | `0x15` | 102 | `Dialog_Expansion2_01..05` |

**Le bateau pirate n'a pas de cinématique propre** : les 20 clés
`Dialog_Pirate_*` restent sans aucune référence. La scène qui accompagne son
arrivée est la transition de décor du niveau 11 (`Dialog_BGTransition_*`),
après laquelle le décor `start_update.data` — qui contient
`spe_pirate -19 15` — devrait être chargé. Ce dernier point reste bloqué
(U105 : les fonctions qui marquent la clé 19 `FirstUpdateMap` sont hors dump).

Vérifié en jeu (écran virtuel, captures hors dépôt) : niveau 13 → montée au
14 par `+1` du menu `F1` → sept répliques `Dialog_BGTransition_Dialog_01..07`
(« Ellie ! Peaches ! Ca va ? » …). Les niveaux 43 et 50 ne sont couverts que
par les tests unitaires.

Limites ajoutées : U104 (portrait/côté absents des appels `006f36cc` de
`00507fac`), U105 (bascule de carte), U106 (confirmation de
`Dialog_Expansion2_*`), U107 (libellés 12 et 545 du panneau `19_016`).
Note : [282](../../research/282-cinematiques-transition-territoire.md).

## Bateau pirate visible (U109 levé)

Les planches `52.pak_000`, `58.pak_007` et `60_*` étaient des stubs dans le
cache : l'APK ne livre que des stubs de 75 o, le contenu réel est dans les
packs `.amz` téléchargés (`~/Downloads/IceAgeVillage_*_ETC_*.amz`). Les packs
`52`, `58`, `60` du `.amz` `ETC_350i_003` ont été convertis par
`tools/aurora_extract.py` + `reborn-import` et copiés dans le cache p55
(hors dépôt, procédure en research/282 §11).

- `carte 2` (`start_update.data`) charge ses **454 objets** sans exception.
- Le bateau `spe_pirate` est peint : case `(-19, 15)`, position monde
  `(-816, 48)`, à l'ouest du village.
- Test de capture `carte2_capture` (`REBORN_TEST_MAP`, `REBORN_TEST_OBJ`) :
  capture hors écran reproductible du décor et du bateau.
- Repères ajoutés pour ces captures : `Projection::placement_world`,
  `Projection::center_on_world`, `Site::model_index`.

## Écran noir après la bascule de carte (corrigé)

La bascule de carte recharge la scène (`Projection::load_map`) mais laissait
son `Passage` vierge : `Passage::sample` rend alors `None`, plus aucune scène
n'est peinte et l'écran reste noir pendant la transition du niveau 11.
`reload_map_if_needed` relance maintenant le passage sur la scène rechargée
(`scene.passage.begin(…)`, même rôle que `004bb754`).

Vérifié en jeu (écran virtuel, captures hors dépôt) : niveau 1 → menu `F1`,
onglet *Progression*, ligne *Niveau* → dix fois `Droite` jusqu'au niveau 11,
`CONTINUER`, répliques, puis niveau 14 → la transition `Dialog_BGTransition_*`
se joue, le décor bascule sur `start_update.data` (`carte 2 : 454 objets`) et
le village est affiché sans écran noir ; en glissant la carte vers l'ouest le
bateau `spe_pirate` est là, peint sur l'eau.

## Panoramiques de la transition (`00507fac`)

`00507fac` déplace la caméra avant les sept répliques : `006f3e5c` vers la
case `(-4, 7)` (la glace), attente `0x5dc` (1500 ms), puis vers `(-16, 21)`
(la mer où arrive le bateau), attente 1000 ms. Le client fait glisser la vue
sur ces deux cases (deux pas : 0–4000 ms, puis au-delà), via
`Projection::glide_to_world` (`00869bcc`, `MOVE` ms). Les panoramiques passent
**avant** la première réplique, village visible : la série 100 retard son
dialogue de `LEAD` = 7500 ms (2500 + 1500 + 2500 + 1000, les quatre attentes de
`00507fac`) et la caméra reste sur la mer quand la carte bascule, là où le
bateau est peint. L'étape intermédiaire `006f3cec(…, "/58", …)` reste hors
client : U110.

Le retard et les panoramiques sont compilés et couverts par les tests unitaires
(311 passed) ; ils n'ont pas encore été contrôlés en jeu : le déclencheur de la
série 100 (`story_plan`) ne se laisse pas reproduire à volonté par le menu de
debug (le drapeau 0x13 est posé une seule fois).

## Contrôle en jeu de la transition (niveau 11 → série 100)

Reproduit : menu `F1` → onglet *Progression* → *Niveau* à 12, `CONTINUER`
(la série 15 du niveau 9 pose le drapeau `0x10`), son acharnement terminé,
puis une nouvelle montée au niveau 12 : `story_plan` choisit la série 100
(`00507fac`).

Vérifié à l'écran (captures hors dépôt) :

- les deux panoramiques glissent bien vers `(-4, 7)` puis vers l'ouest ;
- `Scrat : animation de 4224 ms sur la case (0, 14)` puis
  `Scrat : animation finie apres 4224 ms` dans le journal, et les images de
  fissures de la planche `58_004` sont peintes sur la glace pendant le premier
  panoramique ;
- après 7500 ms, les sept répliques `Dialog_BGTransition_*` se jouent
  (« Ellie ! Peaches ! Ça va ? ») sur le décor de la transition.

Le panoramique et l'animation lisent désormais l'horloge du dessin
(`Projection::scene_clock`, `get_time()`), la même que `LoadingScreen::draw` :
avant ce correctif, `now` (âge de passage `elapsed`) et l'horloge de la boucle
ne différaient que par `WAIT + MOVE`, ce qui sautait le premier panoramique.
