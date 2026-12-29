# Historique des reprises de la tranche 1 jusqu’au 29 décembre 2026

Voir la [fiche active](reprise-tranche-1.md) pour le prochain travail.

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

Les deux lecteurs texte ajoutent l’origine en ordre X puis Y. Elle est nulle
dans ce cache. Reprendre sur les modifications des verrous de parcelles.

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

## Reprise Boutique (U030)

[Note 81](../../research/81-marche-placement.md). Le diagnostic
`REBORN_HUD_PREVIEW=market` conserve le parcours depuis le logo.
`004951e8 → 0062c6fc` sélectionne `ani_sloth` par nom dans la liste d'offres
`UI+0xff0..+0xff8`, puis `005f1edc` positionne page et curseur; cette chaîne
ne remplit pas les slots de cartes `UI+0x1050/+0x1068` de P13. [Note 85](../../research/85-effets.md). En mode market, cliquer sans
glisser sur 34 puis sur la coche, sans déplacer l’habitat. La proposition
doit avoir passé la grille stricte et le contrôle de fonds. Le journal
signale la transition vers Animal après les compteurs et la durée de
l'effet. Aucun débit persistant. Le panneau P6 et les effets visuels
restent à relier, ainsi que la composition du catalogue. Ce diagnostic
ne vaut pas validation visuelle ni essai propriétaire.

[Note 80](../../research/80-tutoriel-habitat.md). Le client atteint
`Stage::Market` et ferme le tiroir. Reprendre 006aea64, 006afecc,
006b2064 et les états de première ouverture avant de composer la liste du
marché et de relier ses fiches visibles. Le singleton collection est remis à
vide par `0069d8e8` sur le chemin FirstOpen; le loader `00832ef4` est séparé,
et sa branche connue ne charge que sur `IOS`. Le moteur attend une confirmation
de `004d5a1c` pour avancer.
Les tests injectent les événements jusqu'à la fin des deux entrées.
Le parcours jouable s'arrête au clic sur Boutique.

## Essai du parcours : lancement → P55 → village → consigne

**Parcours normal** (logo → P55 → village → consigne) : avec un cache
complet, en paysage 16:9 :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Relâcher six fois le bouton gauche n'importe où sur l'écran (cible décodée
`FUN_0072a8ac(0)` → `FUN_0049c398`, sans rectangle de flèche). Le client
sélectionne explicitement la branche de première ouverture `FUN_0048c6b4`
(`UI+a33=1, a34=0, a36=1`) et journalise U028 : le trajet automatique du boot
vers cet appel n'est pas prouvé. Après la sixième réplique, le client
applique la file `00504e98` : attente 1000 ms, zoom 1000 ms avec callback
`004975f8`, puis consigne P0 cas 0. Vérifié à l'écran le 29/12 : P55 défilé,
scène zoomée, `OBJECTIFS`/`MENU` et flèche.

**Diagnostic jusqu'à la consigne Habitat** :

```bash
REBORN_HUD_PREVIEW=start REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Même parcours. `REBORN_HUD_PREVIEW=start` n'est plus nécessaire ; il reste
accepté. Ensuite, relâcher sur `MENU` (bouton 79) : la bulle passe à
`TutorialsTutorial_1_Habitat_Shop` et la flèche vise Shop (P0/87, animation
50 tournée). Relâcher sur Shop masque la bulle (cas 2). Vérifié à l'écran ;
le tiroir standard est animé et légendé. Le panneau 0x13 manque (U030). Langue 0
pour l'anglais. `REBORN_HUD_PREVIEW=1` isole la consigne.

**Pourquoi le HUD complet n'apparaît pas** : cet état est le cas 0 de
`006faf54`, la consigne Habitat de première ouverture. Les captures privées de
l'original au même état (`r16-20261227/08-village-apres-dialogue.png`,
`original-village-tutoriel-1280x720.png`) montrent aussi seulement
GOALS/STUFF, Sid, la bulle et la flèche, sans barre supérieure ni colonne
d'actions. Le HUD complet (niveau/XP/nom/VIP/avatar/pièces, actions) n'est
visible que sur une capture de profil niveau 2 (`iav_screen.png`). Ses
conditions d'affichage (visibilité recalculée par `FUN_005e0850` et
`FUN_005540c4`) restent non décodées (U005, U029). Le diagnostic ne charge que
les huit fiches du tutoriel.

[Sources et limites](../../research/79-hud-habitat.md). Le lancement normal
parcourt maintenant P55 → attente/zoom → HUD cas 0 → cas 1/2. La scène du
village reste une projection partielle de `start.data` : acteurs animés,
variantes, ordre complet et tuiles d'eau ne sont pas encore rendus (U003,
U005, U006, U027, U029). Essai propriétaire en attente.

**Tranche 1 — [dialogue P55](../../research/78-dialogue-p55.md)**. Le chemin de première ouverture chargé par le client est P55, avec la langue `FUN_004b71c0`, le facteur de portrait décodé et les six répliques sourcées. L'ancienne capture comparait le panneau de chargement P=1 (récit + astuce) au dialogue P55 de l'original : ce ne sont pas le même état. Pour contrôler le P55 actuel, lancer `./dev run <cache>` sur une fenêtre paysage 16:9. U027 reste ouvert pour la cible tactile, le placement précis du texte, la condition de sauvegarde et l'état après le callback final.


**Mise à jour 29/12 — U024** : le choix de l'astuce est décodé et implémenté (`21_000` clé 847 = 23, MT19937 `FUN_0072ac9c` à graine `time(NULL)`, clé `MessageLoadingScreenHint<index+1>`). La police exacte de la ligne d'astuce côté Java reste à confirmer.

> Fichier de passation. Si la session précédente s'est interrompue, lire ce
> fichier en entier avant toute action. Dernière mise à jour : 29 décembre 2026.

## 1. Mission et règles absolues

- Projet : **Ice Age Village: Reborn**, réimplémentation 1:1 en Rust,
  reconstruction **uniquement** à partir de l'APK original (`libiceage.so`,
  tables `21_0xx`, `.LANG`, assets du cache local).
- **Rien d'inventé** : tout texte, asset, position, couleur, durée doit avoir
  une source (adresse Ghidra, table, clé `.LANG`, asset APK). Sans source :
  entrée dans `UNKNOWNS.md`, pas de valeur par défaut ni de repli.
- **Pas d'assets propriétaires dans Git** (dépôt public). Cache local
  `~/iav-cache` en lecture seule.
- **Langue d'affichage : locale système** via `FUN_004b71c0`; l'essai avec
  l'original anglais peut forcer `REBORN_P55_LANG=0`.
- Ne pas s'arrêter sans question réelle ou jalon testable. Avant de rendre la
  main : vérifications, commit local ciblé et commande de test. Ne pas pousser
  sans accord explicite du propriétaire.
- Consigner aussi les impasses et corrections dans `research/77-journal-decouvertes.md`.
- Mettre à jour `research/76-demarrage.md`, `UNKNOWNS.md`,
  `docs/progress/tranche-1-demarrage.md` et `PROGRESS.md` à chaque étape.
- Les fichiers partagés (`Cargo.toml` racine, `main.rs`, `PROGRESS.md`,
  `AGENTS.md`) sont réservés à l'intégrateur ; en solo, on travaille sur `main`
  après avoir vérifié `git status --short`.

## 2. État courant

- Le propriétaire a validé le logo. La fermeture est liée au chargement
  effectif (U026 résolu, recherche 76 §2.12).
- **29/12 — HUD complet et lancement** : le diagnostic `start` parcourt P55 →
  attente → zoom → cas 0 `006faf54` (Sid, bulle, OBJECTIFS/MENU, flèche).
  C'est l'état de l'original au même moment : pas de barre supérieure ni de
  colonne d'actions dans les captures du tutoriel. Le HUD complet appartient
  à un état ultérieur (profil niveau 2, U005/U029). La branche hors ligne est
  précisée : écran 5 → écran 3 (`d78=7`) → écran 7. Les seuls appels décodés à
  `FUN_0048c6b4` (drapeaux P55) sont des callbacks ou les entrées des écrans
  8/9 ; le trajet automatique reste U028. Le client rend `FirstOpen` explicite
  et garde le diagnostic séparé.
- Pour le chemin de première ouverture, le client affiche P55 et sa file de
  six répliques. Le contrôle visuel joint à la conversation montre l'ancien
  rendu P=1 à gauche et P55 à droite ; il ne valide donc ni le placement ni
  la qualité du rendu P55 courant.
- Le callback final `FUN_004c888c` nettoie les états de panneaux puis appelle
  `FUN_004e6714`, qui ne fait que mettre à jour les badges des nouvelles. Il
  ne prouve pas l'entrée dans le village. La transition native reste à relier.
- Le choix de police de l'astuce P=1 n'est pas une preuve pour le texte P55.
  Voir les [commandes de contrôle et de recherche](tranche-1-loupe.md).

## 3. Commande de test propriétaire

Le cache historique ~/iav-cache manque de panneaux et de blobs.
Suivre le [guide de préparation](../import.md) pour créer un cache privé
avec `./dev prepare <apk> <cache>`, puis lancer `REBORN_P55_LANG=0 ./dev run <cache>`.

Après le logo, cliquer six fois sur la flèche en suivant ses déplacements.
Le sixième clic doit signaler une seule fin de file dans le terminal.
Le rendu conserve la dernière image (U027). Échap quitte.

Pour contrôler le passage décodé jusqu'à la consigne Habitat (attente 1000,
zoom 1000, P0 cas 0) sans modifier le parcours normal :
`REBORN_HUD_PREVIEW=start REBORN_P55_LANG=1 ./dev run <cache>`. Le HUD complet
(barre supérieure, actions) n'est pas attendu à cet état (U005, U029).

## 4. Environnement de décodage (déjà prêt)

Consulter le [guide de lecture des exports](tranche-1-sonde.md) avant de
relancer Ghidra. Pour retrouver les écritures directes et celles qui passent
par un paramètre, utiliser `python3 tools/champs.py /tmp/reborn-t1 0xd10 --ecritures --origines 2`.
Pour isoler les valeurs transmises au deuxième argument, utiliser
`python3 tools/appels.py /tmp/reborn-t1 0x4a5b58 --arg 2`.
Pour situer une constante dans les branches imbriquées, utiliser
[Loupe](tranche-1-loupe.md) avec `python3 tools/loupe.py /tmp/reborn-t1/p1-p62.txt --find 0x51b`.
Vérifier ensuite les branches citées dans les fichiers locaux.

- Binaire : `/home/yatomi/apks/iav_work/lib/arm64-v8a/libiceage.so`
  (SHA-256 `4b3b342b8ac7350ce78d8792362a09612e9d563811ea0a4fa003cbbe7f94d037`).
  Adresse Ghidra = vaddr ELF + `0x100000` (ex. `NewApp` ELF `0x35bd18` →
  Ghidra `0x45bd18`).
- Projet Ghidra privé : `/tmp/reborn-t1/proj/projet iav` (copie de
  `~/tmp/ghidra_proj_e7`). S'il a disparu :
  `cp -r ~/tmp/ghidra_proj_e7 /tmp/reborn-t1/proj`.
- Outil :
  `/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless`
- Scripts maison : `tools/ghidra/` (`DecompAt.java`, `DecompXrefs.java`,
  `FindStr.java`, `ListFns.java`, `At.java`, `Asm.java`, `UiSlice.java`,
  `UiArmFlow.java`, `Sym.java`, `MemStr.java`, `MemVal.java`).
- Exemple de décompilation :
  ```bash
  /home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
    /tmp/reborn-t1/proj iav -process -noanalysis -readOnly \
    -scriptPath "$PWD/tools/ghidra" -postScript DecompAt.java 0x5f4b2c
  ```
- Journaux de décodage déjà produits : `/tmp/reborn-t1/*.log` et
  `*.txt` (`startupend.log`, `p1-p62.txt`, `asm-intro*.txt`,
  `drawhelpers.log`, `hintfunc.log`, `memstr.log`, `memval.log`).
  **Les réutiliser avant de relancer Ghidra.**

## 5. Ce qui est déjà décodé (démarrage)

- `GL2JNILib_init` (`0x7444a4`) → `FUN_007433b4` ; ponts JNI LogoViewPlugin.
- `GL2JNILib.ShowLogo` → `LogoViewPlugin.ShowLogo` ;
  `GL2JNILib.hideloading` → `FUN_0074534c`.
- `FUN_005e4b2c` (en réalité `FUN_005f4b2c`) : état de démarrage, musique
  `m_title`, traitement `MessageUpdateCheck`/`MessageSpacePrompt`/
  `MessageConnectionPrompt`/`MainHealth_Info` ; ferme le logo via
  `PackageUtils::CloseLogo()` quand `param_1+0xd0c == 3`, puis appelle
  `FUN_0074534c` si `param_1+0xd70 == 1 && param_1+0xd98 == 0`.
- Boucle principale `FUN_010c7750` ; `NewApp` (`0x45bd18`) →
  `glf::Application` ; `Application::SecondaryInit` (`0x45bee0`) appelle
  `PackageUtils::ShowLogo`.
- `FUN_004a5bb0` initialise l'état de jeu, pose `+0xd80 = 0x517`, appelle
  `FUN_0074534c`.
- Panneau de chargement P=1 (branche `0xb` de `arm_561ab0`) :
  - charge `/30` id 6 → `30_003` (frame 0 : 768×577), échelle X =
    `largeur_logique / 768` (`FUN_00743f98` : hauteur de référence 640,
    largeur = largeur_écran × 640 / hauteur_écran), échelle Y = 1.0, centré ;
  - construit l'astuce (`FUN_00493a74`) : `MessageLoadingScreenHintTip` +
    `MessageLoadingScreenHint<N>` ; position centrée à `y = H - 40`
    (`DAT_019860d0 = 1.0`, `DAT_01658788 = -40.0`) ;
  - redessine ensuite `30_003` avec les modes 2/3 puis réinitialise le scissor.
- Panneau P=62 (`0x563304`) : affiche `MainMiscLoading` (« Chargement... »)
  centré, police `UI+0x1cf8+0x28d0`, via `FUN_0053f500`.
- Pages narratives `MainLoading1..4` : constructeur `FUN_0061c87c`
  (`0x61c87c`) appelé depuis le bloc `0x59b4c8` (grosse fonction d'interface
  `arm_561ab0`, font `0x520`, helper `0x61ca5c` pour le numéro de page).
  Textes FR présents dans `22.pak_001.bin`.
- Aides de dessin : `FUN_006e1844`/`FUN_006e1f58` (chargement ressource),
  `FUN_0078bccc`/`FUN_0078bf34`/`FUN_0078bf88` (sprite), `FUN_0053f500`
  (texte localisé), `FUN_005e07c8` (remap d'ids), `FUN_0066637c` (préfixes
  de noms de ressources).

## 6. Prochaines étapes, dans l'ordre

1. Comparer P55 au bon état original sur une fenêtre paysage 16:9 : fond,
   portrait, texte et flèche (U027).
2. Décoder la cible native de la flèche et l'état de sauvegarde qui choisit
   cette file (U027).
3. Suivre la branche 008219d4 de l’écran 7 et la valeur de Breeding1
   dans 006c9aa4. La fermeture via 006f3fdc et 004cc024 est établie.
   Déterminer le rendu du monde derrière P55 et les panneaux encore ouverts.
4. Continuer la séquence de démarrage (U014/U015), notamment le chargement
   P=1 lorsqu'il est effectivement atteint.

## 7. Inconnues ouvertes liées au démarrage

- `U014` : séquence complète de lancement, écran(s) de chargement, écran titre.
- `U015` : transitions (durées, glissements, sons).
- `U024` : choix de l'astuce affichée et police exacte de l'astuce.
- `U025` : sélection de langue au lancement.
- `U028` : trajet automatique du boot vers `FUN_0048c6b4` (écrans 8/9 ou
  callback de nouvelle partie) qui ouvre P55.
- `U029` : conditions du premier HUD complet (barre supérieure, actions) et
  transition tutoriel → HUD complet.

## 8. Vérifications avant de rendre la main

```bash
bash tools/check.sh        # ou ./dev check
cargo test -p reborn-app
git status --short
```

Ne jamais déclarer un écran terminé sans l'avoir fait tourner ou testé.
