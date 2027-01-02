# État d'avancement

**2 janvier 2027 · soirée — 31 points signalés et audit des sources.**
Le propriétaire a livré une liste de **31 problèmes** (textures, personnages de
quêtes, portraits, tuto, sélection, overlay, gains de récolte, Kung Fu Scrat,
bateau pirate niveau 11, onglet Amis, collection, boutique, VIP, collecte
frenzy, familles niveau 18, Buck niveau 21, Dino World, caméra bornée…).
Un dossier par point est ouvert dans [`docs/problemes/`](docs/problemes/README.md)
(texte, champs à compléter, emplacements des captures original / actuel hors
dépôt). Audit des valeurs sans source : [`docs/progress/non-source.md`](docs/progress/non-source.md).

**2 janvier 2027 · Kung Fu Scrat intégré** (`a9fa37d`, agent
`codex-kung-fu-scrat` jusqu'à `a2aff30`) : simulation déterministe
(`reborn-core/src/kung_fu.rs`), écran d'accueil `19_048`, partie jouable, HUD,
résultat, jetons = 3ᵉ solde du porte-monnaie (premier jeu du jour gratuit),
panneau P6 de l'attraction et ouverture depuis le bâtiment. Source
`research/281-kung-fu-scrat.md` ; inconnues **U120–U126**.

**2 janvier 2027 · passe de codex (recherche 283)** (`22f7ab4`) : amas de neige
— la pastille permanente est retirée au profit de l'**animation de gain** du
tap (`00712240` → animation 16 glands, 17 gland rare, 59 pièces) ; gland rare
des paliers 299/300 conservé dans un solde distinct ; cartes et repères
(limites 41/55/69/97, tuiles d'eau prolongées aux bords), navire pirate
(animations 3/1/5/7, 18 au niveau 30), transition du niveau 11, zoom molette
Wayland (un cran par événement).

**2 janvier 2027 · retours propriétaire (2ᵉ passe)** :
- **T** bulles de quête masquées sous zoom **1,2** (seuil relevé sur demande,
  `0073dc34` reste à 0,85) ; **V** pastilles de récolte **−10 px** ; **Y**
  pourcentages de déplacement **−24 px** ; **X** zone de décoration en contour
  bleu validée ; **Q** achat de l'oiseau à gros bec validé ; **R** quêtes
  réalisables sans avoir vu la bulle validées.
- **P** (bâtiments à 50 %) : c'était le **cache** — l'import CDN du 1er janvier
  23:35 avait écrasé 34 feuilles par leurs versions 2015 deux fois plus petites
  (paroi peinte 180 × 170 → 96 × 91). Restaurées depuis `~/iav-cache`.
  `docs/progress/relais-echelle-cache.md`.
- **Q** : `prepare_building` refusait `flags & 0x3c` ; l'animation de pose de
  `ani_gastornis` porte `0x20` → filtre ramené à `0x0c`.
- **R** : une quête **offerte** progresse et se termine sans clic de bulle
  (`006c6428` parcourt tout statut non clos).
- **U** : échelle des amas `zoom × 0,5` (`004c78b8`/`004c7aa8`), crédit au tap.

**2 janvier 2027 · lancement Linux** : le client bascule sur Wayland quand la
session le propose et que le socket X11 local manque (`3b625bb`). Village et
HUD contrôlés sur le bureau avec `DISPLAY=:0`.

**2 janvier 2027 · Lancement Linux.** Le client utilise Wayland quand
la session le propose et que le socket X11 local manque. Village et HUD
contrôlés sur le bureau avec `DISPLAY=:0`. Les écrans Xvfb restent utilisables.

**2 janvier 2027 · [Transitions des niveaux 11, 43 et 50](docs/progress/codex-grands-contenus.md).**
P3, panoramiques, bascule de décor et répliques P55 intégrés.
Contrôle graphique sur cache privé, comparaison à l'original et essai
propriétaire en attente (U105, U110, U111 et U118).

## 2 janvier 2027 — cinq correctifs (C, E, 13, 15, O)

Cinq lots intégrés au-dessus de `codex-quetes-go` (`7a784c0`) et de la base du
1er janvier : notes de relais [`monticules-neige`](docs/progress/relais-monticules-neige.md),
[`deco-zone-bonus`](docs/progress/relais-deco-zone-bonus.md),
[`sid-dialogue-haut`](docs/progress/relais-sid-dialogue-haut.md),
[`fenetre-famille`](docs/progress/relais-fenetre-famille.md) et
[`renommage-ui`](docs/progress/relais-renommage-ui.md). Essai propriétaire en
attente ; inconnues reportées en U099–U104.

- **C — Monticules de neige** : MVP des amas interactifs (`46_001`, spawn sur
  parcelles ouvertes, gate niveau ≥ 3, croissance 30 s, plafond 10, tap avec
  pièces/gland, quête kind 20) et entrée QA « Amas de neige » du menu debug.
- **E — Déplacement de décoration** : zone d'influence `#29adff` (5 passes
  alpha 0,2) et bulles `MessageBuilding_Bonus` (police `1_001`, ombre) par
  bâtiment receveur ; transposition de `bonus_for` corrigée.
- **13 — Dialogue de Sid** : hauteur P55 selon `00619f8c` (ligne comptée en
  plus, marge 30), centre 227/640, queue rattachée, plafond −75, wrap EN à
  3 lignes.
- **15 — Fenêtre « vie de famille »** : voile blanc alpha `0x66` de `005f68d0`
  avant les fiches de P24 et P8 ; taille HD 1,33 de `28_002` vérifiée par test.
- **O — Renommage `0x33`** : cadre et champ HD, croix disque `f70`/`f71` dans
  l'anneau, titre `1_000` et bouton `1_003`, champ éditable (curseur, sélection,
  répétition, Ctrl+C/V/X), Échap annule via le hook `main.rs`.

`cargo test --locked -p reborn-app` : 342 réussis, 0 échec, 36 ignorés ;
`./dev check` complet (build, tests workspace, clippy, garde-fous, 88 tests
Python) : OK. Captures de contrôle hors dépôt (`target/`).

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## 1er janvier — menu de debug (outil de développement)

[Menu de triche/débogage](docs/progress/relais-menu-debug.md) : panneau de
session ouvert par `REBORN_DEBUG_MENU=1` puis `F1` (`=open` pour l'ouvrir au
lancement). Il donne des pièces, glands et cœurs, règle les multiplicateurs
d'XP et de pièces de récolte, divise les durées de production des animaux,
attractions et décors, rejoue le tutoriel comme s'il avait été joué (famille,
habitat, bébé, éclosion, trois paresseux, `Breeding1`, niveau 2), change le niveau,
prend une capture dans `/tmp` et se remet à zéro. Aucune valeur de jeu n'est
inventée : tout est relu au moment du calcul, journalisé, et rien n'apparaît
sans la variable. 9 tests du panneau, `production_kind` et le minuteur testés,
porte-monnaie et gain d'XP vérifiés sur le HUD.

`REBORN_DEBUG_MENU=open REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 1er janvier 2027 — Dino World, sources et limites

[Note 277](research/277-dino-world.md). Confirmés : seuils `21_018` (accès
anticipé au niveau 25, gratuit au niveau 35), dialogues de monde et sélection
des deux ressources de carte. Ajout du filtre `list_a` par `World` au catalogue
et du chemin de parcelles `IceAgeMap` / `IceAgeDinoMap`; tests synthétiques
vérifiant les catalogues croisés et l'isolation de sauvegarde.

Le cache local contient `start_dino.data`, mais le client n'a toujours qu'une
projection de `start.data`. Le dispatch complet de bascule, la scène jungle et
les sauvegardes Dino autres que les parcelles restent ouverts (U091–U094).
Aucune capture Dino n'est produite : le client ne peut pas afficher ce monde
sans inventer un écran ou un chemin d'entrée.

## 30 décembre — boutique, profil neuf

[Soldes](research/98-soldes.md), [marqueur](research/98-marqueur.md)
et [retournement](research/98-b6.md) contrôlés sur le paresseux en français
et en anglais à 955 × 522. Le recto retrouve la même empreinte après
retour. En anglais, un appui sur le prix pendant la rotation ne lance
pas la pose. Après retour, le prix lance la pose dans les deux langues.
Essai propriétaire et comparaison à l’original en attente. Autres
cartes et retour en boutique après dépense non vérifiés.

## 30 décembre — retour propriétaire

La tranche 1 reste ouverte. Le [relevé de 16 écarts](docs/progress/ecarts-tutoriel.md)
et la [fiche de reprise](docs/progress/reprise-tranche-1.md) remplacent
les anciennes consignes de test pour ce parcours. Aucun correctif de jeu
dans cette mise à jour documentaire.

## 29 décembre — boutique et personnages de quête

[Boutique](research/92-boutique.md) contrôlée en français à 955 × 522
avec le cadre, la barre sans soldes, la catégorie active et la fiche
du paresseux. Le trajet privé atteint la fin des deux étapes locales.
Les [personnages de quête](research/92-marcheurs.md) ont des animations
distinctes des villageois génériques. Leur activation et le niveau 2
restent à relier au profil neuf. Essai propriétaire en attente.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — chemins, berges et caméra

Le client à 955 × 522 montre les [raccords](research/91-raccords.md)
et les [berges](research/91-couches.md) devant l’eau au zoom initial.
Une portion du rivage reste visible à droite. La [caméra](research/91-camera.md)
suit la consigne puis le compagnon. Parcours privé du logo aux deux
occupants, sans sauvegarde. U030 reste ouvert sur l’apparition dès le
clic et la carte du profil neuf. Comparaison et essai propriétaire requis.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — [prix P19 et P6](research/90-prix.md)

Contrôle Rust à 955 × 522 en français et anglais. Le bouton d’information
au repos, les pièces et les deux montants sont visibles. Le verso reste
ouvert. Parcours jusqu’au second occupant, sans sauvegarde. Comparaison
partielle et essai propriétaire en attente. Voir [marcheurs](research/90-marche.md)
et [eau](research/90-ocean.md) pour les limites de projection et de création.

## 29 décembre — [première carte du marché](research/89-carte.md)

Le diagnostic market affiche le titre de la boutique, le nom et l'image
de l’animal ciblé. Le premier module de la frame reste propre au village.
Contrôle français en 955 × 522. Comparaison partielle avec la capture
privée anglaise, sans utiliser son solde. Manquent notamment prix et icônes,
autres cartes, catégories, fond et barre de ressources. Essai propriétaire
en attente avec la commande ci-dessous. U030 reste ouvert.

## 29 décembre — [contrôle 955 × 522](research/88-p6.md)

Client Rust français, du logo aux deux occupants. Les cinq légendes du menu,
le titre P6 et les deux légendes secondaires sont visibles. Effets 2 et 7
dessinés, second occupant visible pendant les cœurs, miroir du repère corrigé.
La fin de la file Habitat/Animal ne termine pas le tutoriel.
[Carte P19](research/88-p19.md) encore vide. Voir U030 et U004.

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Passer les six répliques, ouvrir le menu puis la boutique, cliquer la bande
verte, confirmer sans déplacer, attendre la consigne puis toucher le sol de
l’habitat et le bouton vert. Comparaison originale et essai propriétaire à faire.

## 29 décembre — [premier compagnon](research/87-selection-compagnon.md)

Le diagnostic market va du logo aux deux paresseux animés. Vérifié en
français sur le client Rust en 1280 × 720. La file Habitat/Animal s'épuise.
Le niveau 2 et le deuxième dialogue ne sont pas reliés. Restent notamment
les marcheurs, l'océan au zoom, la position proposée, P19 et P6 incomplets,
les effets et le départ du second occupant. Essai propriétaire en attente.

## 29 décembre — [consigne Animal](research/86-consigne-animal.md)

Le diagnostic market affiche la consigne et la flèche après la coche.
Le calcul de hauteur des commandes de pose tient compte du facteur du sprite.
Parcours local en anglais et français à 1280 × 720, sans sauvegarde.
Restent le décalage horizontal du décor après la pose, le contenu de la
carte P19, les effets et la sélection de l’habitat vers P6. Essai propriétaire en attente.

## 29 décembre — contrôle du second dialogue

[Note 84](research/84-suite-dialogue.md). La version Waydroid est modifiée.
Exclure les soldes observés. P13 retiré du diagnostic P19.
`REBORN_HUD_PREVIEW=story2 REBORN_P55_LANG=0 ./dev run /var/tmp/reborn-p55.qVWSpREh`
isole les sept répliques de 004e7784. Le parcours normal reste au cas 2.
Reprendre sur les cartes de 19_019, puis le placement et P6 (U030).
La fin de la file Habitat/Animal ne valide pas la fin du tutoriel.

**Tranche 1 — [dialogue P55](research/78-dialogue-p55.md)**. Le lancement ouvre P55 via les drapeaux explicites de première ouverture (`FirstOpen`, `FUN_0048c6b4`); la file des six répliques, leur alternance de layout et l'activation par flèche sont implémentées depuis les fonctions natives. Le diagnostic `REBORN_HUD_PREVIEW=start` parcourt en plus l'attente, le zoom et la consigne Habitat (cas 0 de `006faf54`). Le HUD complet (barre supérieure, actions) n'appartient pas à cet état, comme dans les captures originales du tutoriel : conditions non décodées (U029). Le trajet automatique du boot vers `FUN_0048c6b4` reste U028. La cible tactile, le placement exact du texte, le callback final vers le village et la sélection selon sauvegarde restent à vérifier par comparaison et essai propriétaire. Voir [recherche 79](research/79-hud-habitat.md).

La capture comparée dans la conversation montrait P=1 (récit + astuce) dans le client à gauche et P55 (Scrat + dialogue) dans l'original à droite. Elle ne permet pas de mesurer la netteté du rendu P55. Sur cette machine, la fenêtre du client est haute et étroite; il faut l'essai propriétaire en paysage 16:9 pour valider fond, placement et interaction.


_Mise à jour du 29 décembre 2026._

## 29 décembre 2026 — boutique du tutoriel et sortie de file

- `004945ec` ouvre P13 et recherche `ani_sloth` dans la collection renvoyée par
  `0069eaac`; l'indice est aligné sur le pair inférieur avant la composition
  de la page par `00494a90` (index zéro si la recherche ne trouve pas la clé).
  Le chemin de première ouverture passe par `0069d8e8`, qui vide les deux
  arbres du gestionnaire P13. `00832ef4` peut recharger ce singleton depuis un
  flux par `0069dd68`, mais son appelant identifié ne charge que sur `IOS`; la
  branche `ANDROID` ne le fait pas, sans prouver l'état complet du profil neuf.
  La cible `ani_sloth` est cherchée dans la liste d'offres `UI+0xff0..+0xff8`
  et place page/cursor via `005f1edc`; cela ne remplit pas les vecteurs
  `UI+0x1050/+0x1068` que le rendu des cartes consomme. Les écritures de
  visibilité de ces slots restent à trouver, donc le rendu dynamique reste
  bloqué.
- `005e0850` expose les clés numériques candidates `0x47`, `0x48` et `0x5d`
  dans le chemin P6, mais leur correspondance aux actions visibles et l'état
  effectif de l'objet ne sont pas prouvés.
- La file initiale est bornée à Habitat puis Animal. À son épuisement,
  `006f6aac` remet l'index à `-1`, appelle la fermeture du panneau d'id 3 et
  déclenche une sauvegarde sous conditions. Les classes et textes d'autres
  tutoriels existent dans la factory `006f8930`; le dispatch explicite retrouvé
  (`004c5148`) lance la file initiale. Aucun dispatch après son épuisement
  n'est prouvé, mais la recherche de xrefs directe n'exclut pas tous les appels
  indirects au slot. U030 reste ouvert;
  aucune fin de tutoriel ni jalon testable propriétaire n'est déclaré.
- Sources et limites : [P13](research/71-panneau-p13.md),
  [file Habitat/Animal](research/82-file-habitat-animal.md),
  [registre U030](UNKNOWNS.md).

## Étape 0 — purge de l'interface inventée (terminée)

Décision : [docs/decisions/2026-12-28-purge-et-reconstruction.md](docs/decisions/2026-12-28-purge-et-reconstruction.md).

- Tous les modules d'interface non prouvés ont été supprimés de
  `reborn-app` (`ui_reborn`, `ui_hud`, `ui_quests`, `ui_shop`, `ui_nursery`,
  `ui_completion`, `ui_achievements`, `ui_unlocks`, `ui_levelup`,
  `ui_minigames`, `ui_tutorial`, `ui_vip`, `ui_online_store`, `ui_text`,
  `ui_menu`, `menu`, `scene_ui`, `textures`, `progress`, ancien `main.rs`).
- `reborn-render` : catalogue de scènes, repères HUD et transitions provisoires
  retirés ; primitives de composition, glyphes et export SVG conservés.
- Outils de l'ancienne interface supprimés (`audit_ui_lang.py`,
  `ui_capture_matrix.py`, `ui_reborn_labels.py`, tests associés,
  `tools/infra/visual.sh`) ; commande `./dev visual` retirée.
- Le client est réduit à une **coquille de diagnostic** : elle charge le cache,
  journalise son contenu, accepte `REBORN_BENCH_FRAMES` et `REBORN_MODS`, et
  affiche clairement qu'aucun écran de jeu n'est décodé.
- Les inconnues identifiées sont inscrites dans
  [`UNKNOWNS.md`](UNKNOWNS.md) (U001–U020).
- Documentation réorganisée : archives sous `docs/archive/`, tableau de bord
  par parcours dans [docs/progress/board.md](docs/progress/board.md), README,
  ROADMAP, AGENTS et CONTRIBUTING réécrits.
- Vérifié : `./dev check` passe. `./dev smoke` n'a pas pu être lancé
  localement (xvfb-run absent sur la machine) ; il reste exercé en CI.

### Conservé et non modifié

| Domaine | État |
|---|---|
| Formats, extraction, import APK | opérationnels |
| Tables `21_0xx` (31/31, 27 round-trip) | opérationnels |
| Moteur `reborn-core` | conservé pour la reconstruction |
| Infra client (diagnostics, mods, transaction) | conservée |
| Outils d'extraction/audit des données | conservés |

## Prochaine étape

**Tranche 1 — Démarrage** : décoder la séquence de lancement, les écrans de
chargement et l'écran titre, puis les implémenter avec leurs assets et textes
d'origine. Voir [docs/progress/board.md](docs/progress/board.md) et les
inconnues U014–U015.

## 29 décembre 2026 — passation tranche 1

- Passage automatique logo → écran de chargement lié au préchargement, sans délai arbitraire (condition réelle U026).
- Fiche de reprise complète : [`docs/progress/reprise-tranche-1.md`](docs/progress/reprise-tranche-1.md).

## Tranche 1 — texte du chargement

Le passage du logo au chargement est automatique (U026 résolu). Le correctif
de transparence des polices `0x4444` passe le [contrôle sur fond noir](docs/progress/tranche-1-loupe.md).
Le test de composition vérifie aussi l’ordre de dessin sur deux éléments
superposés. La progression reste fixe. L’essai visuel du propriétaire est
attendu avec `./dev run ~/iav-cache`.

## 29 décembre 2026 — clé magenta et couleur du récit

- Polices `0x4444` : la clé magenta est convertie en alpha avant le rendu GPU
  (plus de contour rose). Contrôle GPU ajouté.
- Pages de récit `MainLoadingN` : teinte sourcée `FUN_0053f910(ui, 0x520, 2)`
  → RGB 0/53/83 en français (`STORY_COLOR` dans `loading.rs`).

## Tranche 1 — lecture des décompilations

Les [outils de recherche dans les exports locaux](docs/progress/tranche-1-sonde.md)
retrouvent les appels directs, leurs arguments et les écritures de champs
avec références aux lignes. Ils signalent les origines possibles des valeurs.
Le déroulement à l’exécution reste à vérifier.

## Vérification de la taille du portrait P55

- `/27_003` est bien extrait : sa donnée est `00\r\n`. `FUN_004bfba0` laisse
  le facteur à 1 en profil standard et le réduit à 0,5 en profil compact,
  selon `DAT_019ac290` et les extraFlags `0x200` de `/26_003`.
- `FUN_006e1844` applique 4/3 à `/30`, `/36` et `/28`, pas à `/26`.
  L'entrée P55 est sourcée via `UI+0xa36` → `FUN_00505dc8` → `FUN_00504e98`.
- Le démarrage affiche maintenant P55; le choix de langue suit la table de
  `FUN_004b71c0` et la locale Linux. La sélection liée à la sauvegarde,
  l'interaction et la comparaison visuelle du rendu courant restent à établir.

## 29 décembre 2026 — tirage de l'astuce de chargement

- `FUN_004a5bb0` (cas 0) lit le nombre d'astuces dans `21_000` (clé 847 =
  23.0), tire 0..22 avec MT19937 (`FUN_0072ac9c`, graine `time(NULL)`) et
  `FUN_00493a74` construit `MessageLoadingScreenHint<index+1>`.
- `loading.rs` porte le MT19937 et lit la table ; l'astuce fixe `Hint1` est
  remplacée par ce tirage. Reste ouverte la police exacte de la ligne
  d'astuce côté Java (U024).
- Vérifié : `cargo test -p reborn-app` (16 tests), `./dev check`.

## 29 décembre 2026 — cible P55 et suite du tutoriel

- P55 valide au relâchement du bouton gauche n'importe où (`FUN_0072a8ac(0)`
  → `FUN_0049c398`) ; le rectangle de flèche était inventé.
- Tutoriel Habitat : clic sur `MENU` (P0/79) → bulle `Shop` et flèche 50 vers
  Shop (P0/87) ; clic sur Shop → cas 2 (bulle masquée). Tiroir animé et
  panneau 0x13 : U030. Voir [recherche 80](research/80-tutoriel-habitat.md).

## 29 décembre 2026 — parcours P55 → village → tutoriel réparé

- Logo bloqué : la flèche 50 du tutoriel porte `flags = 4` (quart de tour
  horaire) ; `Sprite::draw_flags` applique le masque 4 autour de l'origine
  (`0078c64c`) et le chargement accepte les bits 0–2.
- Dernière réplique P55 bloquée : le parcours normal charge la projection et
  le HUD P0, et `dialogue_open` passe à faux à la fermeture de P55 ; la file
  `00504e98` (attente 1000, zoom 1000, callback `004975f8`) s'exécute.
- Flèche P55 animée (animation 0 de `28_000`, boucle `008569e8`) ; flèches
  P0 52/50 bouclées, temps remis à zéro à chaque pas.
- Vérifié à l'écran : six relâchements P55, zoom, cas 0, clic MENU → bulle
  Shop + flèche tournée, clic Shop → bulle masquée. Acteurs du village, sons
  et tiroir/panneau 0x13 restent U003/U016/U027/U030.


### 29 décembre — [contrôle de pose](research/85-effets.md)

Le diagnostic market passe par les contrôles de fonds et la coche à
l'origine proposée. La durée de chaque effet est lue dans 46_000.
Rendu des effets et étape Animal à compléter. Le parcours normal reste au cas 2.

## 30 décembre 2026 — tranche 1 : M1/M2 validés, P19 remis à sa source

- **Validé par le propriétaire** : cadenas *Amis* (M1) et nurserie vide sans
  œuf (M2).
- P19 : les six libellés de catégories affectés sans preuve aux fiches `84` à
  `89` sont **retirés**. Seule la catégorie courante est de nouveau dessinée
  depuis la fiche `173` (`00561270` → `005a1b2c`, [92](research/92-boutique.md)).
  La liste active (`004cff30`) et la table de frames (`0049437c`) restent
  décodées dans `reborn-core/src/shop.rs` mais ne sont plus rendues.
- Catégories visibles, ordre, sélection et défilement : **U037**
  ([103](research/103-boutique-refonte.md)). Soldes : U032. Marqueur et verso :
  U033.
- H1 : le rejeu de la pose rend toujours `(8, 3)` ; l'écart reste ouvert
  (U034–U036, [97](research/97-pose-habitat.md)).

## 31 décembre 2026 — 26 lots intégrés, le tutoriel se déroule du logo à l'œuf

- **Démarrage** : écran de chargement recalé sur la capture (barre, texte, police,
  logo *Ice Age Village*) ; **lancement « première fois »** — plus de
  `REBORN_HUD_PREVIEW`, deux options seulement (`REBORN_P55_LANG`,
  `REBORN_SAVE_ON`), la première famille et l'habitat candidat venant des tables
  du profil neuf.
- **HUD** : visibilité par étape du tutoriel ; barre supérieure peinte avec les
  dix fiches du groupe 103 et les deux montants, avatar étiré aux bounds
  (U052), chiffre de niveau dans l'étoile, **capture hors écran de la barre**
  (`hud_barre_capture`). Écart de largeur (U059) et titre absent (U060) confiés à
  Codex.
- **Montée de niveau (0xb) validée** : géométrie mesurée, fond bleu, cinq cartes,
  étoiles bleues animées.
- **Village** : ombres des oiseaux (V4), timer de récolte de l'attraction et sa
  pastille, pastille de récolte portée à −118, bonus des décorations appliqué au
  rendement.
- **Tutoriel / achat** : flèche orange sur l'habitat, nom localisé du bébé,
  nurserie (clic, adoption, P30, finition à 1 gland), éclosion.
- **Dialogue de Sid** : réplique `QuestGiver` pendant le glissement de caméra,
  Sid immobile, clic sur la bulle qui ouvre P24.
- **Réparation** : la caméra ne bougeait plus vers l'habitat (l'ancre de la
  réplique réécrivait la cible à chaque image) — corrigé.
- **Outillage** : écran virtuel invisible (`tools/infra/ecran-virtuel.sh`, Xvnc)
  et capture hors écran (`REBORN_TEST_CAPTURE`) ; `docs/progress/captures-ecran.md`.
- **Confiés à Codex** : `docs/progress/problemes-codex.md` — dialogue de Sid,
  barre du HUD, fond de la boutique (B4), croix de fermeture (B7), renommage du
  village.
- Restent ouverts : H3 (déplacement de l'habitat), police des catégories de la
  boutique, Manny et Sid du mauvais côté (point 20).

### Fin de la tranche 1 (31 décembre)

La tranche 1 (démarrage → village → tutoriel) est **close** : le parcours se
déroule du logo jusqu'à la fin du tutoriel (boutique, pose, achat du paresseux,
niveau 2, montée de niveau, dialogues, quêtes P24/P8, nurserie, éclosion,
renommage du village), lancement « première fois » sans option cachée.

Quatre points restent ouverts et sont suivis ailleurs :

1. **dialogue de Sid** — `docs/progress/problemes-codex.md` §1 (Codex) ;
2. **H3** — déplacer l'habitat pendant le tutoriel ;
3. **police des libellés de catégories** de la boutique ;
4. **Manny et Sid du mauvais côté / pas assez gros** (dialogue du niveau 2).

La suite (tranches 2 à 11 : village à l'image, interactions, quêtes, boutique,
inventaire, nurserie, succès, VIP, langues, boucle de jeu) reste à ouvrir ; le
tutoriel en a déjà couvert une partie (voir le tableau de bord).

### Menu du village libre et boutons du tiroir (1er janvier 2027)

Lot `codex-menu` intégré (`828d353`) : le bouton 98 du tiroir ouvre le **menu**
(P12) en village libre, qui intercepte les entrées du village ; croix et Retour
remontent jusqu'au village ; **P16** (son, notifications, langue — neuf langues
de l'atlas latin/cyrillique, alertes), **P25** (quatre catégories de **P26** et
contact **P108**), **P34** (crédits). Les services externes restent inactifs.
Aussi : Boutique libre avec défilement, Nurserie (trois nids, compte à rebours,
éclosion du deuxième bébé), Inventaire vide du profil neuf, récolte remise à
l'échelle du zoom du producteur, montée de niveau en pourcentage.
Limites : réglages de session seulement, seul le profil neuf couvert. Nouvelles
inconnues : U061 à U067.
