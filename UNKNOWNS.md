# Registre des inconnues

**Règle d'or : on n'invente rien.** Quand une fonction, une valeur, un texte ou
un asset du jeu original n'est pas retrouvé avec preuve (fonction décompilée,
table `21_0xx`, clé `.LANG`, asset de l'APK), on l'inscrit ici au lieu de
l'approximer dans le code.

Chaque entrée indique : identifiant, domaine, question précise, impact, preuve
nécessaire pour la lever, état (`ouvert`, `en cours`, `levé`). Une entrée levée
conserve sa date et la référence de la preuve.

Statut initial : **28 décembre 2026**, après l'étape 0 (purge de l'interface
inventée). Voir la décision
[`docs/decisions/2026-12-28-purge-et-reconstruction.md`](docs/decisions/2026-12-28-purge-et-reconstruction.md).

| ID | Domaine | Question / élément introuvable | Preuve nécessaire | État |
|---|---|---|---|---|
| U001 | Caméra village | Entrées de déplacement (glisser) et de zoom, formules et bornes exactes | Fonctions de `libiceage.so` appelées par les entrées tactiles/souris ; test en jeu | ouvert |
| U002 | Village / picking | Comment un clic sur un animal, une attraction ou une décoration ouvre sa fiche, et quelle fiche | Graphe d'appels depuis la zone cliquable ; ressource et panneau associés | ouvert |
| U003 | Terrain | Rendu exact des tuiles accessibles/inaccessibles, raccords et zones hors limites | Tables de carte + fonction de dessin des tuiles | ouvert |
| U004 | Village / faune | [Gestionnaire Villager](research/90-marche.md) identifié. État de téléchargement, grille, choix des cibles et trajets à établir | Table ou fonction d'ambiance du village | ouvert |
| U005 | HUD | Barre XP (géométrie, remplissage, pourcentage), bouton statue du village, bouton VIP | Fonctions HUD décodées et constantes vérifiées ; captures de référence | ouvert |
| U006 | Quêtes | Nombre exact de quêtes en cours affiché dans l'onglet et comportement de dépliage au clic (pas de menu de quêtes séparé dans l'original) | Fonction du bouton quête et de la liste dépliée | ouvert |
| U007 | Boutique | Correspondance catégorie → éléments (le client déduisait par préfixe de nom), contenu réel des listes animaux/attractions, pagination | Table de catégories ou fonction de filtrage décodée | ouvert |
| U008 | Boutique / attractions | Nombre réel d'attractions listées et ordre d'affichage | Données de la table boutique et fonction de liste | ouvert |
| U009 | Collections / Inventaire | Contenu, mise en page et navigation d'origine (retirés avec l'interface inventée) | Dossiers décodés et captures de référence | ouvert |
| U010 | Nurserie | Contenu et mise en page d'origine (retirés avec l'interface inventée) | Dossier décodé et captures de référence | ouvert |
| U011 | Succès / Déblocages / Complétion | Panneaux d'origine et leurs conditions d'accès | Dossier décodé et captures de référence | ouvert |
| U012 | VIP / IAP | Écrans d'origine, offres et actions réelles | Dossier décodé et captures de référence | ouvert |
| U013 | Paramètres / langues | Contenu et disposition de l'écran d'options d'origine | Dossier décodé et captures de référence | ouvert |
| U014 | Démarrage | Séquence de lancement, écran(s) de chargement, écran titre : images, textes, durées, transitions | Machine à états `FUN_004a5568` décodée (écrans 1..11, `research/76` §2.11) ; reste l'ordre visuel exact des panneaux de chargement | en cours |
| U015 | Transitions | Durées, glissements et sons des ouvertures/fermetures de panneaux (les valeurs D2 provisoires ont été retirées) | Fonctions de transition décodées | ouvert |
| U016 | Sons d'interface | Déclencheurs exacts des sons de boutons, achats et panneaux | Banques XML + appels décodés | ouvert |
| U017 | Textes | Comportement quand une clé `.LANG` manque (aucun repli anglais ni texte inventé n'est autorisé) | Règle du moteur original | ouvert |
| U018 | Polices / glyphes | Glyphes non mappés (accents, symboles) et métriques de ligne exactes | Mapping complet + métriques décodées | ouvert |
| U019 | Progression locale | L'ancien complément `<carte>.reborn.json` (inventé) a été retiré ; définir ce qui est écrit hors format original | Fonctions de sauvegarde originales | ouvert |
| U020 | Gameplay | Valeurs encore en confiance moyenne (barèmes mini-jeux/Dino/loterie, multiplicateurs `21_015`, etc.) | Décompilation ou test en jeu | ouvert |
| U021 | Économie | Le profil neuf initialise les deux champs du portefeuille à 5000 et 20 via `0080834c` (exécution isolée documentée en [82](research/82-file-habitat-animal.md)); restent le décodage des champs monnaie/XP/niveau de l'en-tête de sauvegarde opaque et leur évolution après chargement | En-tête `IceAgeMap` décodé ou test en jeu | partiellement levé |
| U022 | Événements | Frontière d'activation des thèmes saisonniers : convention `[début, fin)` choisie par nous, comparaison binaire non décodée | Fonction `FUN_007e9854` ou test en jeu | ouvert |
| U023 | Animation | Unité de `DEFAULT_TICK_MS = 33` (0x8563cc) présumée en millisecondes | Décompilation de l'appelant ou test en jeu | ouvert |
| U024 | Démarrage / chargement | Choix de l'astuce décodé (table `21_000` clé 847 = 23, MT19937 `FUN_0072ac9c` graine `time(NULL)`, clé `MessageLoadingScreenHint<index+1>`) ; reste à confirmer la police exacte de la ligne d'astuce affichée par la couche Java (`showLoadingScreen`) | `FUN_004a5bb0` cas 0, `FUN_00493a74`, `FUN_00657b20`, `FUN_00746020`, [76](research/76-demarrage.md) §2.15 | partiellement ouvert |
| U025 | Démarrage / chargement | Correspondance native `GetDeviceLanguage()` → indice `.LANG` décodée et utilisée pour la locale système Linux; reste à vérifier le comportement des locales non prises en charge | `FUN_004b71c0`, gestionnaire `UI+0x11e84`, [Recherche 78](research/78-dialogue-p55.md) | partiellement levé |
| U026 | Démarrage / chargement | Condition exacte de fermeture du logo | `FUN_005f4b2c` (`+0xd16`, `+0xd0c == 3`) et `FUN_004a5bb0` (`FUN_0074534c` en fin de boot) : aucune durée, fermeture au chargement effectif (`research/76` §2.12) | résolu |
| U027 | Démarrage / P55 | Les six répliques, l'alternance de layout, la cible tactile (relâchement n'importe où, `FUN_0072a8ac(0)` → `FUN_0049c398`), l'animation de la flèche (animation 0 de `28_000`, boucle `008569e8`) et la sortie de file (`00504e98` : attente 1000, zoom 1000, callback `004975f8`, attente 1500) sont décodées et parcourues par le client normal. Restent le placement exact des glyphes, la condition de sauvegarde, et la scène complète du village (acteurs animés, variantes `start_update`, superpositions, découpe des tuiles d'eau : U003, U006) ainsi que les sons d'interface (U016). | [Recherche 78](research/78-dialogue-p55.md), [Recherche 79](research/79-hud-habitat.md), UI+0xa33, UI+0xa34, UI+0xa36, UI+0xb40, `FUN_006f56ac`, `FUN_004c888c`, `FUN_004e6714` | ouvert |
| U028 | Démarrage / P55 | Trajet automatique du lancement (écrans 1→2→3→4→5→3→7) jusqu'à l'appel de `FUN_0048c6b4` qui pose `UI+0xa33=1, +0xa34=0, +0xa36=1` et ouvre P55. Les seuls callers décodés sont `FUN_0050e170` (callback de `MessageUpdatePrompt2`), `FUN_00525ff0` et les entrées des écrans 8/9 ; les demandes des écrans 8/9 viennent d'interactions (`FUN_004d1da8`, `FUN_0053a504`). La branche hors ligne de l'écran 5 recharge l'écran 3 avec `d78=7` sans appel direct prouvé à `0048c6b4`. | Décompilation du chemin entrée 7→8/9 ou du dialogue de nouvelle partie, puis trace en jeu de `UI+0xa33/a36` ; [Recherche 79](research/79-hud-habitat.md) | ouvert |
| U029 | HUD complet / première ouverture | Conditions d'affichage de la barre supérieure (niveau, XP, nom, VIP, avatar, pièces) et de la colonne d'actions de P0, ainsi que la transition tutoriel → HUD complet. Les captures originales du tutoriel (08–16) ne montrent que GOALS/STUFF, Sid, la bulle et la flèche ; la capture de profil niveau 2 montre le HUD complet. La visibilité est recalculée par `FUN_005e0850` et `FUN_005540c4` ; les champs statiques `+0x14` ne suffisent pas et `Habitat` ne charge que 8 fiches. | État de sauvegarde/profil déclencheur, conditions `UI+0xa33`, `UI+0xa36` et quêtes, comparaison avec les captures de référence ; [Recherche 79](research/79-hud-habitat.md) | ouvert |
| U030 | Tutoriel Habitat / P0 | [Contrôle 87](research/87-selection-compagnon.md) jusqu’aux deux occupants. [Contrôle 88](research/88-p6.md) sur le menu, P6 et les deux effets. Restent les tirages précédant le décalage du second, la vignette et la production P6, les drapeaux 19–21 de sélection de carte, le rivage encore visible après [tri](research/91-couches.md) et l’[apparition dès le clic](research/91-camera.md) signalée pour les deux achats malgré les décomptes de 00709fec. [Contrôle 84](research/84-suite-dialogue.md) sur APK modifiée, soldes exclus. P19 distinct de P13. Relier la montée de niveau à 004e7784 et vérifier la suite vers la nurserie. Après Shop, `004951e8 → 0062c6fc` trouve `ani_sloth` dans la liste d'offres `UI+0xff0..+0xff8` et positionne page/cursor via `005f1edc`. P13 remplit ses slots par `00494a90` depuis le singleton renvoyé par `0069eaac`; `004945ec` peut sélectionner `ani_sloth` si la clé y existe, mais l'initialisation de ce singleton après reset n'est pas prouvée pour le premier lancement Android. `0050bf6c` cases `0x32/0x33` peut appeler le callback de tuto avec `0x13` et `006f6aac` sous un garde sur `UP13SidDiving_T0`, sans interaction déclenchante établie. [Diagnostic 85](research/85-effets.md) limité à la coche immobile et au profil sans avantage. [Consigne Animal](research/86-consigne-animal.md) visible, décor décalé horizontalement après la pose. Vérifier les parcelles et la position proposée. [P19](research/89-carte.md) dessine la première illustration et les titres dans le profil standard. [Prix P6/P19 et information](research/90-prix.md) visibles. Vérifier la liste +f90, le clic et le verso, le catalogue, les catégories et le fond. Restent la validation de la pose et de ses autres commandes, la sortie de la file Animal vers le niveau 2. La factory `006f8930` contient d'autres types, sans preuve suffisante d'un enchaînement après la file initiale; les xrefs directes n'excluent pas tous les appels indirects. | Valeurs runtime du profil neuf, remplissage des slots P13, branches d'achat/pose, callbacks P6 et dispatch indirect des étapes ; [Recherches 80](research/80-tutoriel-habitat.md), [81](research/81-marche-placement.md), [82](research/82-file-habitat-animal.md) | ouvert |

## Convention dans le code

- Aucun écran, texte, couleur, position ou constante sans source ne doit être
  écrit « en attendant ».
- Un blocage se manifeste par une entrée dans ce registre, référencée dans la
  note de travail (`UNKNOWN Uxxx`), jamais par une valeur par défaut.
