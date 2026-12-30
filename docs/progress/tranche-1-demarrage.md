# Tranche 1 — Démarrage

## 30 décembre — boutique, profil neuf

[Soldes](../../research/98-soldes.md), [marqueur](../../research/98-marqueur.md)
et [retournement](../../research/98-b6.md) contrôlés sur le paresseux en français
et en anglais à 955 × 522. Le recto retrouve la même empreinte après
retour. En anglais, un appui sur le prix pendant la rotation ne lance
pas la pose. Après retour, le prix lance la pose dans les deux langues.
Essai propriétaire et comparaison à l’original en attente. Autres
cartes et retour en boutique après dépense non vérifiés.

## 29 décembre — boutique et personnages de quête

[Boutique](../../research/92-boutique.md) contrôlée en français à 955 × 522
avec le cadre, la barre sans soldes, la catégorie active et la fiche
du paresseux. Le trajet privé atteint la fin des deux étapes locales.
Les [personnages de quête](../../research/92-marcheurs.md) ont des animations
distinctes des villageois génériques. Leur activation et le niveau 2
restent à relier au profil neuf. Essai propriétaire en attente.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — chemins, berges et caméra

Le client à 955 × 522 montre les [raccords](../../research/91-raccords.md)
et les [berges](../../research/91-couches.md) devant l’eau au zoom initial.
Une portion du rivage reste visible à droite. La [caméra](../../research/91-camera.md)
suit la consigne puis le compagnon. Parcours privé du logo aux deux
occupants, sans sauvegarde. U030 reste ouvert sur l’apparition dès le
clic et la carte du profil neuf. Comparaison et essai propriétaire requis.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

## 29 décembre — [prix P19 et P6](../../research/90-prix.md)

Contrôle Rust à 955 × 522 en français et anglais. Le bouton d’information
au repos, les pièces et les deux montants sont visibles. Le verso reste
ouvert. Parcours jusqu’au second occupant, sans sauvegarde. Comparaison
partielle et essai propriétaire en attente. Voir [marcheurs](../../research/90-marche.md)
et [eau](../../research/90-ocean.md) pour les limites de projection et de création.

## 29 décembre — [première carte du marché](../../research/89-carte.md)

Le diagnostic market affiche le titre de la boutique, le nom et l'image
de l’animal ciblé. Le premier module de la frame reste propre au village.
Contrôle français en 955 × 522. Comparaison partielle avec la capture
privée anglaise, sans utiliser son solde. Manquent notamment prix et icônes,
autres cartes, catégories, fond et barre de ressources. Essai propriétaire
en attente avec la commande ci-dessous. U030 reste ouvert.

## 29 décembre — [contrôle 955 × 522](../../research/88-p6.md)

Client Rust français, du logo aux deux occupants. Les cinq légendes du menu,
le titre P6 et les deux légendes secondaires sont visibles. Effets 2 et 7
dessinés, second occupant visible pendant les cœurs, miroir du repère corrigé.
La fin de la file Habitat/Animal ne termine pas le tutoriel.
[Carte P19](../../research/88-p19.md) encore vide. Voir U030 et U004.

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Passer les six répliques, ouvrir le menu puis la boutique, cliquer la bande
verte, confirmer sans déplacer, attendre la consigne puis toucher le sol de
l’habitat et le bouton vert. Comparaison originale et essai propriétaire à faire.

## 29 décembre — [premier compagnon](../../research/87-selection-compagnon.md)

Le diagnostic market va du logo aux deux paresseux animés. Vérifié en
français sur le client Rust en 1280 × 720. La file Habitat/Animal s'épuise.
Le niveau 2 et le deuxième dialogue ne sont pas reliés. Restent notamment
les marcheurs, l'océan au zoom, la position proposée, P19 et P6 incomplets,
les effets et le départ du second occupant. Essai propriétaire en attente.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

Passer les six répliques, ouvrir le menu puis la boutique, cliquer sur la
bande verte de la carte vide, puis sur la coche sans déplacer l'habitat.
Après la consigne de Sid, cliquer sur le sol de l'habitat puis sur le
bouton vert du compagnon. Attendre la fin du délai. Aucun état sauvegardé.

## 29 décembre — [consigne Animal](../../research/86-consigne-animal.md)

Le diagnostic market affiche la consigne et la flèche après la coche.
Le calcul de hauteur des commandes de pose tient compte du facteur du sprite.
Parcours local en anglais et français à 1280 × 720, sans sauvegarde.
Restent le décalage horizontal du décor après la pose, le contenu de la
carte P19, les effets et la sélection de l’habitat vers P6. Essai propriétaire en attente.

`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`

Depuis le logo, passer les six répliques puis ouvrir le menu et la boutique.
Cliquer sur la bande verte de la carte encore vide puis sur la coche sans
déplacer l’habitat. Attendre la consigne Animal. Le parcours normal reste au cas 2.

## 29 décembre — contrôle du second dialogue

[Note 84](../../research/84-suite-dialogue.md). La version Waydroid est modifiée.
Exclure les soldes observés. P13 retiré du diagnostic P19.
`REBORN_HUD_PREVIEW=story2 REBORN_P55_LANG=0 ./dev run /var/tmp/reborn-p55.qVWSpREh`
isole les sept répliques de 004e7784. Le parcours normal reste au cas 2.
Reprendre sur les cartes de 19_019, puis le placement et P6 (U030).
La fin de la file Habitat/Animal ne valide pas la fin du tutoriel.

## Essai du parcours : lancement → P55 → village → consigne

**Parcours normal** (logo → P55 → village → consigne) : en paysage 16:9 avec
un cache complet, lancer `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
et relâcher six fois le bouton gauche n'importe où. Le client sélectionne
explicitement les drapeaux de première ouverture `FUN_0048c6b4` et journalise
U028 ; après la sixième réplique, la file `00504e98` (attente 1000, zoom 1000,
callback `004975f8`) ouvre le cas 0 du tutoriel. Vérifié à l'écran le 29/12 :
P55 avec flèche animée, zoom, `OBJECTIFS`/`MENU`, puis clics `MENU` (cas 1,
bulle Shop et flèche tournée) et Shop (cas 2, bulle masquée).

**Diagnostic jusqu'à la consigne Habitat** :
`REBORN_HUD_PREVIEW=start REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(ou `REBORN_HUD_PREVIEW=1` pour isoler la consigne). Même résultat ; tiroir
animé et panneau 0x13 restent U030, acteurs du village et sons U003/U016/U027.

**HUD complet** : il n'apparaît pas à cet état, et ne doit pas y apparaître.
Le cas 0 de `006faf54` est la consigne Habitat ; les captures originales du
tutoriel (`08-village-apres-dialogue.png`,
`original-village-tutoriel-1280x720.png`) montrent le même sous-ensemble sans
barre supérieure ni colonne d'actions. Le HUD complet n'est visible que sur la
capture de profil niveau 2 (`iav_screen.png`). Ses conditions de visibilité
(`FUN_005e0850`, `FUN_005540c4`) restent à décoder (U005, U029).

[Sources et limites](../../research/79-hud-habitat.md). Le lancement normal
parcourt P55 → village (projection partielle `start.data`) → HUD cas 0 → cas
1/2. Acteurs animés, variantes, ordre complet et tuiles d'eau restent à faire
(U003, U005, U006, U027, U029). Essai propriétaire en attente.

Statut : **en cours (implémentation et vérification)** · ouverte le 28 décembre 2026.

## Mise à jour U030 — chaîne P13/P19 et limites de preuve

`004951e8 → 0062c6fc` sélectionne `ani_sloth` par nom dans
`UI+0xff0..+0xff8`, puis `005f1edc` positionne la page et les pointeurs visibles.
Cette liste est distincte des slots P13 `UI+0x1050/+0x1068` lus par `61cda4`.
`00494a90` remplit les rangs P13 depuis `0069eaac`; `004945ec` peut chercher
`ani_sloth` dans cette collection sous une garde du tuto, mais un index de
repli à zéro n'atteste pas que l'article y soit. `0050bf6c` cases `0x32/0x33`
peuvent appeler le callback de file puis `006f6aac` si l'article courant
diffère de `UP13SidDiving_T0`; l'interaction source de ces cases reste inconnue.
Le premier chemin `0048c6b4 → 00642f60 → 0069d8e8` vide le singleton de
collection. `00832ef4` sait le repeupler, mais le seul appelant de corps
identifié `007b196c` ne charge que sur la branche IOS; aucun chemin Android
de première ouverture n'est prouvé. La composition dynamique, l'achat, la
pose, la file Animal et la fin du tutoriel restent donc incomplètes. Les
captures originales locales ne documentent ni l'achat, ni la pose, ni la fin du
tutoriel. Voir [recherche 82](../../research/82-file-habitat-animal.md) et
[U030](../../UNKNOWNS.md).

## Objectif

Reproduire à l'identique ce que voit le joueur en ouvrant le jeu :

1. lancement de l'application ;
2. écran(s) de chargement (texte, astuce, progression éventuelle) ;
3. écran titre / menu d'accueil ;
4. passage vers le village (dernière étape décodée de cette tranche).

Fiche de passation immédiate : [`reprise-tranche-1.md`](reprise-tranche-1.md).

Aucun élément non sourcé ne sera implémenté. Toute absence de preuve devient
une entrée de [`UNKNOWNS.md`](../../UNKNOWNS.md) (U014, U015, etc.).

**Source unique : l'APK.** Les assets (textures, polices, `.LANG`, sons) et le
comportement (fonctions décodées dans `libiceage.so`) sont contenus dans l'APK
et le cache local. Aucune capture de l'original n'est nécessaire pour décoder
ou implémenter. Les captures servent uniquement de contrôle visuel a posteriori
lorsqu'elles sont disponibles ; sinon, la validation repose sur l'essai du
propriétaire.

## Critères de sortie

- [ ] Spec `research/76-demarrage.md` complète : fonctions, constantes, clés
      `.LANG`, ressources, durées, transitions, conditions de passage.
- [ ] `UNKNOWNS.md` : U014 et U015 mis à jour (levés ou précisés).
- [ ] Implémentation dans `reborn-app` strictement sourcée.
- [ ] Vérification des interactions (attendre, cliquer, passer).
- [ ] Essai et validation du propriétaire (commande fournie avec le jalon).
- [ ] Comparaison aux captures de référence si le propriétaire en fournit.

## Ressources inventoriées (28 décembre 2026)

### Clés `.LANG` (EN / FR, cache local)

| Clé | EN | FR |
|---|---|---|
| `MainMiscLoading` (37) | Now Loading... | Chargement... |
| `MainMiscTapToCont` (38) | Tap the screen to continue | Touche l'écran pour continuer |
| `MainContinue` (44) | CONTINUE | CONTINUER |
| `SNS_Game_Title` (23) | Ice Age Village | L'Âge de Glace : Le Village |
| `MessageLoadingScreenHintTip` (555) | Tip: | Astuce : |
| `MessageLoadingScreenHint1..23` (532–554) | astuces de chargement | idem FR |

### Audio

- `~/iav-cache/audio/m_title.wav` présent (musique du titre/menu).

### Pistes de code (Ghidra, projet copié en privé)

| Élément | Adresse / preuve |
|---|---|
| Chaîne `MainMiscLoading` | `01662152`, xréfs `004b2610`, `004b31fc`, `00563320` |
| Chaîne `SNS_Game_Title` | `01662dc9`, xréfs `00630ddc`, `006359b0`, `007aaedc` |
| Chaîne `MessageLoadingScreenHint` | `0165c6d5` / `0166236b`, xréfs `00493108`, `00492a4c`, `00495fd0`, `00493a74` |
| Panneau P=1 (chargement / astuce) | corps `561ab0` (bloc UI fusionné) |
| Panneau P=62 (chargement) | corps `563304`, chaîne `MainMiscLoading` |
| État d'écran `0x22` | musique `m_title` (note 34-audio-jeu) |
| Pages `MainLoading1..4` | `FUN_0061c87c` (`0x61c87c`) construit la clé et lit le texte ; appelants indirects par tables |
| Entrée native | `GL2JNILib_init` (Ghidra `0x7444a4`) → `FUN_007433b4` : ponts JNI et écran de chargement Java (`showLoadingScreen(...)`) |
| Écran de démarrage | `res/layout/gi_layout_logo.xml` + `res/drawable/logo_background_color.xml` + `data_downloader_spash_logo.png` (APK) |
| `MainMiscTapToCont` | aucune xréf dans le binaire (ne pas l'utiliser) |
| `SNS_Game_Title` | xréfs uniquement sociales/partage, pas un écran titre |

## Questions de décodage prioritaires

1. Quel est l'écran/stade exact affiché au lancement avant le titre ?
2. Quelles ressources (textures, atlas, polices) sont utilisées par ces écrans
   et par les astuces ? Où sont-elles référencées dans le code ?
3. Le texte de chargement, l'astuce et « toucher pour continuer » dépendent de
   quelles conditions ?
4. Y a-t-il une barre de progression, un fondu, une durée imposée ?
5. Quel événement (clic, touche, fin de chargement) déclenche le passage au
   titre puis au village ?
6. Quelles transitions et quels sons sont joués ?

## Jalons testables

- **Jalon 1 — écran de démarrage bleu + logo Gameloft** (28 décembre 2026).
  Validé par le propriétaire (« oui, c'est le bon logo »), commit `9bc3e2a`.
- **Jalon 2 — chargement P=1**. Le passage depuis le logo est automatique
  (U026 résolu). P=1 et ses astuces/pages `MainLoadingN` sont des états de
  chargement décodés, mais la capture antérieure comparait P=1 à gauche avec
  le dialogue P55 de première ouverture à droite. Elle ne constitue pas une
  comparaison visuelle valide.
- **Contrôle du texte**. La conversion de la clé magenta est limitée au
  format de police `0x4444`. Le test de composition vérifie que le glyphe et
  le fond se superposent et que le glyphe est dessiné en dernier.
  Le [contrôle graphique](tranche-1-loupe.md) est passé sous Xvfb.
  L’essai propriétaire du correctif reste à faire avec `./dev run ~/iav-cache`
  (quitter avec Échap).

## Journal

- **28/12** — Inventaire initial des clés `.LANG`, de l'audio et des pistes
  Ghidra. Premier passage sur P=1/P=62 et les pages `MainLoading1..4`
  (`FUN_0061c87c`). Entrée native et ponts JNI de chargement identifiés.
  Aides de dessin (`6e1844`, `78bccc`, `53f500`) et atlas candidats (`/30`,
  `/32`, `/34`…) relevés. Décodage en cours, voir `research/76-demarrage.md`.

### HUD complet, lancement et P55 (29/12)

- Le diagnostic `start` parcourt P55, l'attente 1000, le zoom 1000 et le cas 0
de `006faf54` (Sid, bulle, OBJECTIFS/MENU, flèche). La barre supérieure et la
colonne d'actions ne sont pas dessinées : `Habitat` ne charge que les fiches
52/58/79/82/107/109/110/113, et la visibilité des autres est recalculée par
`FUN_005e0850`/`FUN_005540c4` (U005, U029). Les captures originales du
tutoriel confirment cet état ; le HUD complet est un état ultérieur (profil
niveau 2).
- Branche hors ligne : écran 5 → écran 3 avec `d78=7` → écran 7. Les seuls
appels décodés à `FUN_0048c6b4` (drapeaux P55) sont `FUN_0050e170` (callback
`MessageUpdatePrompt2`), `FUN_00525ff0` et les entrées des écrans 8/9 ; les
écrans 8/9 sont demandés par des interactions. Trajet automatique : U028.
- Code : `FirstOpen` explicite la consommation unique de `UI+a33/a34/a36`
(`0082108c` → `00505dc8` → `00504e98`) ; le diagnostic reste forcé par
`REBORN_HUD_PREVIEW`. Test unitaire ajouté.
- Commandes : parcours normal `REBORN_P55_LANG=1 ./dev run <cache>` ;
diagnostic `REBORN_HUD_PREVIEW=start REBORN_P55_LANG=1 ./dev run <cache>`.

### Choix de l'astuce (29/12)

`FUN_004a5bb0` (cas 0) lit le nombre d'astuces dans `21_000` (clé `0x34f` = 847,
soit 23.0), tire un index 0..22 avec `FUN_0072ac9c` (MT19937, graine
`time(NULL)`), puis `FUN_00493a74` résout `MessageLoadingScreenHint<index+1>`.
`loading.rs` porte le MT19937 et lit la table ; l'astuce fixe `Hint1` est
remplacée par un tirage réel. La police exacte de la ligne d'astuce reste
ouverte (U024). Vérifié par `cargo test -p reborn-app` (16 tests).

### Contrôle isolé P55

Voir [recherche 78](../../research/78-dialogue-p55.md). Après réimport dans un cache privé avec les polices et le logo, lancer `./dev run <cache>` : le client choisit la langue selon `FUN_004b71c0`, applique le facteur portrait de `FUN_004bfba0` et rend les six répliques mises en file par `FUN_00504e98`, avec l'alternance gauche/droite. Le clic dans la zone dessinée de la flèche avance. Restent à vérifier au toucher la cible exacte, le placement des glyphes, le lien avec la sauvegarde, le callback final vers le village et la comparaison propriétaire.

Les fichiers partagés `UNKNOWNS.md`, `PROGRESS.md` et le tableau de bord ont
été mis à jour dans cette reprise solo. Aucun asset propriétaire n'a été
ajouté au dépôt.

### Correction après comparaison de la capture (28 décembre 2026)

- Le bon état de première ouverture visible dans la capture originale est
  P55 : le portrait gauche et `Dialog_NewStoryDialog_1_1`. L'ancien rendu local visible à
  gauche était P=1, avec récit et astuce. Ils ne sont pas le même état.
- Le client démarre désormais sur P55; l'ancien rendu de secours P=1 a été
  supprimé de `loading.rs` pour qu'il ne puisse pas se présenter comme
  l'ouverture du jeu.
- La capture de l'application actuelle sur cette machine s'est faite sur une
  fenêtre haute et étroite; elle ne permet pas de trancher la netteté ni le
  cadrage par rapport à la référence paysage. Aucune modification de zoom ou
  de texture n'est justifiée sans cette comparaison dans le même format.
- Le callback final `FUN_004c888c` appelle `FUN_004e6714`, qui met à jour les
  badges de nouvelles. Il ne prouve pas l'entrée dans le village. Le client
  conserve donc le dernier dialogue jusqu'au décodage de cette transition.

### Contrôle paysage de P55

La comparaison en 955 × 522 montre un portrait gauche trop petit. Le facteur
au chargement ne suffit pas à expliquer la taille finale. Le portrait droit
utilise désormais la frame 9 en miroir selon la [recherche 78](../../research/78-dialogue-p55.md).
En 1280 × 720, cinq clics X11 sur les flèches ont fait défiler les six
répliques en anglais. La cible native et la transition finale restent ouvertes.
Commande utilisée : `REBORN_P55_LANG=0 ./dev run /tmp/reborn-p55-cache`.

### Import de première ouverture

`./dev prepare` regroupe import APK, génération des glyphes et vérification
des fichiers P55. Import neuf et reprise sur le même cache privé effectués.
Le logo laisse place au premier dialogue anglais. Le mode dossier conserve
également 27_003.bin. Voir le [guide](../import.md).

### Fin logique de la file P55

La [recherche 78](../../research/78-dialogue-p55.md) situe la file dans
l’écran 7. Le sixième clic consomme la dernière entrée. L’image reste
affichée pour inspection et les clics suivants sont ignorés. Le dessin du
monde et la réouverture conditionnelle de P0 restent à établir (U027).

Contrôle local en anglais à 1280 × 720 avec le cache APK préparé.
Sept clics X11 (dont deux sur la dernière flèche) donnent une seule
notification de fermeture. La dernière composition reste visible.

### Contrôle privé du 28 décembre 2026

Six activations dans le client Linux en 1280 × 720 puis contrôle du
rapprochement et du premier HUD. Comparaison anglaise avec la séquence
originale de [59](../../research/59-captures-animations.md), contrôle
français des libellés. 759 placements chargés depuis le cache complet.
La neige est trop uniforme, la route est discontinue, une surface
rectangulaire d'eau apparaît à droite avant le zoom. Les acteurs mobiles
et la pièce au-dessus de l'habitat manquent. Les conditions de sauvegarde,
le tri, les variantes et la couche de terrain accessible restent à tracer
(U027, U003, U005, U006). Les boutons du HUD ne sont pas interactifs.

### Correctif parcours P55 → tutoriel (29/12)

- Logo bloqué en diagnostic : `Habitat::load` refusait le flag 4 (quart de tour)
  de la flèche 50 ; `Sprite::draw_flags` gère maintenant les miroirs et le
  quart de tour horaire autour de l'origine (`0078c64c`).
- Dernière réplique P55 bloquée : le parcours normal charge désormais la
  projection et le HUD, et `dialogue_open` repasse à faux à la fermeture de
  P55 pour que les relâchements suivants atteignent `006fb1b0`.
- Flèche P55 animée (animation 0 de `28_000`), flèches P0 52/50 bouclées avec
  remise à zéro du temps à chaque pas.
- Vérifié à l'écran (955 × 522) et par journal : étapes 1 puis 2 journalisées.

## 29 décembre — ouverture du tiroir

Vérification Linux en 1280 × 720, langues 1 et 0 avec le cache de la
fiche de reprise. Six relâchements puis ouverture du tiroir. Cinq icônes
et libellés, flèche vers la première. Le clic ferme la colonne et la bulle.
Les captures privées 10, 10b, 11, 13 et 16 de r16 montrent encore le
tiroir fermé. La comparaison du tiroir ouvert reste à faire.
[Note 80](../../research/80-tutoriel-habitat.md) pour le filtrage et les
deux entrées du moteur. La vérification hors écran injecte les événements
de marché, du monde et de P6. Le client ne les produit pas encore.
U030 et essai propriétaire ouverts.

## Diagnostic P19 et position proposée (U030)

[Sources](../../research/81-marche-placement.md). Lancer en paysage
`REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Six clics depuis le dialogue, attendre le zoom, Menu, Boutique, puis
appuyer et relâcher sans bouger sur la bande verte. Vérifié en 1280 × 720
sur le client local. Un clic au milieu de la carte ne valide rien.
Départ (4,7), proposition (8,3) sur ce cache. Le cadre et la flèche
sont partiels, la carte n'a ni contenu ni prix. Le bouton de fermeture
est inactif. Pas de débit, de sauvegarde, de confirmation ni de séquence
Animal. Comparaison avec l'original et essai propriétaire en attente.
Le parcours normal reste au marché. Test de grille et compteurs via
`cargo test -p reborn-core`. Vérification globale avec `./dev check`.


### 29 décembre — [contrôle de pose](../../research/85-effets.md)

Le diagnostic market passe par les contrôles de fonds et la coche à
l'origine proposée. La durée de chaque effet est lue dans 46_000.
Rendu des effets et étape Animal à compléter. Le parcours normal reste au cas 2.
