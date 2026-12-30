# Relais `suite-quete` — la quête ouverte devient visible

Branche `agent/suite-quete`. Preuves et commandes :
[135-suite-quete.md](../../research/135-suite-quete.md).

## Résultat

Après le second dialogue, le client peint maintenant la **consigne de la quête
ouverte** sur la surface du HUD P0 déjà décodée (fiches 107 / 109 / 110 / 113),
avec la flèche de pointage sur **l'onglet des quêtes** (fiche 52, clé `.LANG`
`MessageHUD_Quest`).

Ce qui a été établi par la source (dump + `21_003` + `.LANG`) :

- `006ca48c` ne montre rien : le message `Quest_NewQuest` est construit par
  `0072ea74` puis libéré, et **la clé n'existe dans aucun des 16 `.LANG`**.
  `0068ebac` est de la télémétrie (`IceAgeGLOT`), `006c96a8` remplit une liste
  `+0x1c0` sans lecteur dans le chemin du HUD.
- Le **panneau de quête** (`006ce6b0` → `006ce860`, feuille **8** =
  `blobs/19_008.bin`, 23 fiches, 13 sprites) n'est pas décodé : ni le nom de
  la quête, ni `Quest_GoToBTN`. Aucune source pour le peindre sans inventer.
- Les bulles `TutorialsTutorial_Quest_*` existent dans les `.LANG` mais
  **aucune des 20 233 fonctions** ne les cite, et aucun fichier du cache hors
  `.LANG` ne les contient : le script de tutoriel de quête n'est pas dans le
  dump. Le texte de la consigne P0 n'a qu'un écrivain, `006f6804`, alimenté
  par les objets d'étape de ce script.
- La consigne du HUD P0 est bien la surface où l'original arbitre par les
  quêtes : `005540c4` masque la bulle quand `006c7e08` trouve
  `UP8_HomeTree1|2|3`.

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/quest.rs` | **nouveau** : `TAB_ROW` (52), `POINTER_ANIM` (52), `POINTER_LIFT` (50), `bubble_frame` (99 / 98), `consigne_key` (`loc_hint`), `Consigne` ; 3 tests. |
| `crates/reborn-app/src/loading/hud.rs` | consigne chargée au démarrage depuis la quête que `006c9af0` ouvre au niveau 2 ; `quest_consigne` + `quest_open` ; `release_exit` arme l'affichage ; `draw` peint la consigne après la dernière réplique du second dialogue ; `draw_consigne` extrait (mêmes fiches, même flèche) ; journal de chargement et d'armement. |
| `crates/reborn-app/src/loading/intro.rs` | `SecondScreen::done()` (les sept répliques sont finies). |

Aucun autre fichier du dépôt n'est modifié. Le second dialogue et le panneau
de niveau `0xb` gardent leur ordre de dessin et leurs journaux.

## Commandes exactes

```bash
cargo test --locked -p reborn-app quest
cargo test --locked -p reborn-core --lib tutorial
cargo build --locked -p reborn-app
./dev check
```

Vérifications faites ici : la table réelle `21_003` rend **exactement**
`Breeding1` à niveau 2 (`loc_hint = Quest_Hint_Breeding1`) et rien à niveau 1
(test jetable, non gardé) ; `unlocked_quests` est appelé avant l'ouverture du
second dialogue, comme `004d1858`. **Aucun lancement graphique** : `xvfb-run`
n'est pas installé dans cet environnement, donc aucun contrôle visuel.

## Journaux attendus

```
Consigne de quête chargée : « Breeding1 » (N ligne(s), bulle 98 ou 99, 21_003 loc_hint).
...
006c9af0 : quête « Breeding1 » ouverte au niveau 2 (006ca48c, message Quest_NewQuest).
Consigne de quête « Breeding1 » armée : bulle 109, texte 113, flèche sur l'onglet des quêtes (fiche 52).
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
0050b734(UI, 2, 0) : niveau 2 sous le palier 6 (21_000 0x142), sortie sans effet.
```

## Non vérifié et limites (U038)

- Aucune capture : le propriétaire juge l'écran.
- Le nom de la quête et le bouton `Quest_GoToBTN` appartiennent au panneau 8
  (`19_008`), non décodé ; la consigne affiche le champ `loc_hint`.
- Le script de tutoriel des quêtes (`TutorialsTutorial_Quest_*`) n'a pas de
  source dans le dump ; la clé n'est donc pas restituée.
- Les lecteurs de `+0x50`, `+0x52`, `+0x55` et de la liste `+0x1c0` restent
  inconnus.

## Commande de lancement pour le propriétaire

```bash
./dev run ~/iav-cache
```

Depuis le logo : six répliques P55 → zoom → tiroir → boutique → carte →
pose → animal → P6 → panneau de niveau (`0xb`) → **un clic ouvre le second
dialogue (sept répliques)** → après la septième réplique, la **consigne de la
quête** apparaît : portrait, bulle avec le texte de la quête (`Quest_Hint_*`),
bouton et **flèche pointée sur l'onglet `OBJECTIFS`** en haut du HUD.
