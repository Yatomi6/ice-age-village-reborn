# 128 — H2 : la croix rouge du panneau de pose pendant le tutoriel

Écart H2 : « La croix rouge ne devrait pas être disponible pendant le
placement, car c'est le tutoriel. » Toutes les valeurs viennent de l'APK, du
cache local et du dump `~/tmp/reborn-exports/all.txt` / `/tmp/iceage_full.asm`
(Ghidra, adresses = adresse ELF + `0x100000`). Aucune capture.

## 1. La croix : bouton 2 du panneau de pose (`24_004`)

Le panneau de pose est construit par `004a9328` (écran 7, autour de
`4aa120–4aa548`) : trois vecteurs de frames sont passés à `00647410` :

| Bouton | Rôle | Repos | Appuyé | Désactivé |
|---|---|---|---|---|
| 0 | coche verte (valider) | 59 | 321 | 397 |
| 1 | rotation bleue | 60 | 322 | 398 |
| 2 | croix rouge (annuler) | 61 | 323 | 399 |

Le vecteur repos est en `x29-0xc8`, `x29-0xf8` pour appuyé et `x29-0xe0` pour
désactivé. `00647410` mappe : `param_2` (= repos) → `param_1[6]`,
`param_3` (= appuyé) → `param_1[9]`, `param_4` (= désactivé) →
`param_1[0xc]`. Chaque bouton reçoit `006647f4(button, 4, -1, repos, appuyé, 0,
0)` (repos en `+0x60`/`+0x68`, appuyé en `+0x64`), puis `006563b4` avec le
descripteur de callback (`0x18` octets).

Frames `24_004` (cache `/var/tmp/reborn-p55.qVWSpREh/meta/24_004.bin`) :
`frames[59]` bornes `-38,-34,77,68` ; `frames[60]` `-38,-38,78,76` ;
`frames[61]` `-32,-34,67,68` ; `frames[397]` `-38,-33,78,67` ;
`frames[398]` `-38,-37,78,75` ; `frames[399]` `-32,-34,67,68`.
Les crops de contrôle (hors dépôt) montrent : coche verte, rotation bleue,
croix rouge, puis les variantes grisées.

Le panneau `19_019` (P19, boutique) ne contient pas cette croix : ses fiches
utilisent `24_004` frame 45 (plus vert), `28_000` frames 12/53/55/76/78/116/119
et d'autres sprites, aucune croix rouge. La croix rouge de fermeture de P6
(`19_006` fiche 0, `28_000` frame 49) est un autre panneau (recherche 117) et
n'est pas le panneau de pose.

## 2. Visibilité : condition de désactivation

`006f0a28(param_1, objet, 1, liste_options, 1)` : pour chaque bouton dont
l'indice figure dans la liste `param_4` (arbre), les deux frames sont écrasées
par `param_1[0xc][i]` (table désactivée 397–399). La liste est donc la liste
des **boutons désactivés**.

`004d5a1c` (création de l'aperçu de pose depuis la boutique, appelée par
`004d1da8`, point d'entrée `LAB_004d68c0`) contient, vers la ligne 258524 du
dump :

```c
if ((!bVar6) && (*(char *)(param_1 + 0xa30) == '\0')) {
    local_1704 = 2;
    FUN_00655db0(&local_1700, &local_1704);
}
```

- `bVar6` : la classe de l'étape de tutoriel courante est `01933520`
  (`19LiveOpsTutorialStep`, vérifié par relocation ELF `0x1833528` → addend
  `0x15739d0`) ou une classe dérivée.
- `UI+0xa30` vaut 0 pendant la file de tutoriel initiale et passe à 1 à la
  sortie de la file (`006f6aac`, recherche 82).

Donc :
- **pose guidée du tutoriel initial** (`a30 == 0`, pas ≠ LiveOps) : option 2
  poussée → la croix est dessinée avec la frame **399 grisée** (et 323/399 pour
  les états appuyé/désactivé ; `006f0604` utilise toujours la table `[0xc]` pour
  un bouton de la liste) ;
- **pose libre hors tutoriel** (`a30 != 0`) : liste vide → la croix garde
  **61/323** ;
- **pas LiveOps** (`01933520`) : croix active même avec `a30 == 0` (l'autre
  chemin `00498d84`, depuis `00498b64`/`008184a0`, ajoute aussi l'option 2
  selon `LiveOpsTutorialStep +0x64 == 3` ou
  `LiveOpsLotteryEventTutorialStep` `01938c50`, chaîne RTTI
  `31LiveOpsLotteryEventTutorialStep`, addend `0x157d790`).

## 3. Zone cliquable et refus du clic

La zone d'appui d'un bouton du panneau (`006f0d04` → `006642c0`) est un
rectangle centré sur l'origine du bouton, de la taille de la frame, avec une
marge de 2 px (`[a-2, a+w+2] × [b-2, b+h+2]` ; demi-taille tronquée via
`00664324`/`00664344` avant `00663d7c`). Les frames 61 et 399 ont les mêmes
bornes `-32,-34,67,68` : la zone est **identique** en actif et en grisé ; elle
ne dépend pas de la visibilité.

Callback de la croix = `0049cca0` (3ᵉ descripteur construit en `4aa8a8`) :
joue `sfx_ui_back`, remet `UI+0xa45 = 0`, `UI+0x1118 = 0`, vide `UI+0x27c` des
objets et appelle `00499c54(..., 0)`. Mais si `UI+0x3b8 != 0` (gestionnaire de
tutoriel) et que `FUN_006f7e3c(UI+0x3b8, 0, 99999, 0xd903)` (filtre de
tutoriel, widget `0xd903`, panneau 0) échoue, il joue `sfx_ui_denied` et
retourne sans annuler. Branche spéciale : étape `01933520` avec `+0x64 == 0xf`
et (`UI+0xa30 == 0` ou `UI+0xab9 != 0`) → `006f7164(UI+0x3b8, 0x1f)`.

`004d1394`, cité dans la consigne, n'est pas dans ce callback : il est appelé
par le cas 3 de `006faf54` (`0x6fb054`) et écrit seulement `UI+0x11ff5 = 0` ;
`0x11ff5` est mis à 1 par `004e22e0`/`005250d4` et lu dans le cas `0x92` de
`005540c4` — hors visibilité de la croix.

## 4. État du client Rust et correctif

`crates/reborn-app/src/loading/hud.rs::Habitat::draw_placement` dessinait en
dur la croix avec la frame 61 et ne testait le clic que sur la coche gauche.
Aucun fichier autorisé par la consigne (`village.rs`, `market.rs`,
`core/tutorial.rs`) n'influence ce dessin : la condition et le choix de frame
vivent dans `hud.rs`, que la consigne interdisait. Le correctif minimal touche
donc :

- `crates/reborn-core/src/tutorial.rs` (autorisé) :
  - `PLACEMENT_CROSS_FRAME = 61`, `PLACEMENT_CROSS_DISABLED_FRAME = 399` ;
  - `placement_cancel_frame(ui_a30, liveops_step)` : rend 61 si `ui_a30` ou
    `liveops_step`, sinon 399 ;
  - `placement_button_hit(origin, size, point)` : rectangle centré, troncature
    de la demi-taille, marge 2 px (même règle que la coche) ;
  - test `placement_cross_is_disabled_in_guided_tutorial_and_available_free` :
    guidé (399), pose libre (61), LiveOps (61), zone identique.
- `crates/reborn-app/src/loading/hud.rs` (exception minimale à signaler à
  l'intégrateur, 2 blocs de quelques lignes dans `draw_placement`) :
  - la croix est dessinée avec `placement_cancel_frame(false, false)` = 399 en
    pose guidée (ce client n'a que le tutoriel initial, `UI+a30 == 0`, hors
    LiveOps) ;
  - le clic sur la croix utilise `placement_button_hit` sur son cadre ; une
    croix grisée ne pose pas de `confirm_press` et ne peut pas valider. La
    pose libre n'est pas encore accessible dans le client ; le test de la
    fonction pure couvre l'état inverse (`ui_a30 = true` → 61).

## 5. Limites / propositions `UNKNOWNS`

- L'action d'annulation en pose libre (callback `0049cca0` : `sfx_ui_back`,
  vidage `UI+0x27c`, `00499c54`) n'est pas câblée dans le client : aucune
  pose libre n'existe encore. À traiter avec le lot de pose libre.
- Le test `006f7e3c(..., 0, 99999, 0xd903)` exact (filtre de tutoriel) et la
  branche `01933520 +0x64 == 0xf` ne sont pas réimplémentés dans le client
  (pas de gestionnaire de tutoriel `UI+0x3b8`). Proposition d'entrée
  `UNKNOWNS` (à ajouter par l'intégrateur, `UNKNOWNS.md` réservé) :
  « U0xx — H2 : filtre `006f7e3c(UI+0x3b8, 0, 99999, 0xd903)` et branche
  LiveOps `+0x64 == 0xf` du callback d'annulation `0049cca0` non modélisés ;
  le client guide la pose par `Stage::Placement` (tutoriel initial). »
