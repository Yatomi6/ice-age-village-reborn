# 277 — Quêtes du village après le premier élevage

Lecture du dump local et de la bibliothèque ARM64 (adresses Ghidra).
Les données privées restent dans le cache.

## Ouverture et porteurs

- 006c9af0 collecte les candidats de 006ca0c0, les trie par 006c99a8
  (pour les quêtes ordinaires, niveau de 008713d4, 1 si absent, puis nom).
  006c9c88–006c9d08 réserve les acteurs déjà pris, limite à six la liste
  ordinaire et teste le porteur, pas l'unicité globale. 006c9ec4 réserve
  aussi chaque nouveau porteur. Le cas spécial +11d sort de ce périmètre.
- 21_003 au niveau 2 donne Breeding1 seule puis, après sa fin,
  CompleteFamily1 (acteur 0) et Placement1 (acteur 1). Le client annulait
  toute sélection multiple au niveau comme après une fin. La sélection
  automatique de QuestLog après achèvement ignore les prérequis.
- 006ca48c place le gestionnaire en état 3 et lit Quest_NewQuest sans
  l'afficher (voir [135](135-suite-quete.md)). 0071eae8 compare +104
  et +340, retient le rang en +344 et l'icône +f0. La bulle de 0071e6bc
  est liée à l'offre, le clic 0071f160 ouvre 006c89b0 puis 004e5064
  accepte. Les personnages permanents restent présents.
- 006cc45c et 005328a4 construisent les acteurs 0, 1 et 2 du village
  standard (feuilles /46 indices 5, 3 et 4). 0 et 1 ont +354 même sans
  quête. 006cc798 active aussi 2 si +344 est valide, depuis (7,9).
  Les indices 3 à 11 dépendent de la branche g_preferSDFolder.
  Ces marcheurs sont distincts des éléments de start.data et les actions
  d'histoire réutilisent les mêmes acteurs. Voir [92](92-marcheurs.md).
- 006f1e9c compare l'original à la pose confirmée, orientation +f1
  (événement 29) puis coordonnées +e0 (4). Pour 21_004, tâches unitaires
  de Placement1, une différence suffit. Pour CompleteFamily1 le contrôle
  de famille (0063f4ec, 004e56fc) est satisfait à l'arrivée du quatrième
  membre de l'espèce demandée (12), sans cumul de familles partielles.

## Onglet et indice

- 0049d4c8 état 3 expose la fiche 55 de 19_000, parent de 56.
  004cfbf8 calcule le nombre de rangs par la taille du vecteur et arme
  la fiche 39 avec l'animation 0x13 moins le dernier rang. Les modules
  des images finales donnent les centres des boutons. 004e501c à
  004e5058 ouvrent le rang correspondant (voir [176](176-quete-objectifs.md)).
- 006c89b0 copie +104 en UI+b1c. 005e0850 indexe 0165b5b0 pour
  la fiche 0 de P24 et P8 (indices 0, 1, 2 pour les acteurs standard).
- 005e9578 charge /36 entrée 0 dans UI+4a0, animation 0 jouée une fois.
  La table 0165a874 de 00561d64 dirige les fiches 7 et 9 vers 00561d84.
  00561dd4 ajoute le X signé de l'AFrame à l'ancre de la zone, écrit
  le pivot de la fiche 2, puis appelle 006ce2e4. Celle-ci masque le fond
  si la traduction +a8 est vide, sinon centre le texte de la fiche 3
  relativement à 2, police 0x51f palette 1 du village standard.
  Aucun temps ni décalage d'interpolation à choisir.

Contrôle sur écran virtuel du saut initial. Le gain de la récompense
peut déjà monter le niveau via village_levels::gain_xp. Dans ce cas
exit.close_panel ne s'exécute pas et le saut vidait levels.opened sans
passer par la mise à jour des quêtes. Recalculer aussi à cette fermeture.
0055dd84–0055de8c lit les décalages de modules avec 0078b8a0 et 0078b8e8,
sans ajouter le décalage d'AFrame à la position tactile.

La frame 358 des boutons de 24_004 n'a aucun module. Son rectangle 0
est la cible de clic (0055e1c8, 006642c0), pas ses bornes visuelles nulles.
L'animation 14 pour six quêtes aboutit également à une image vide.
Le circuit standard de trois porteurs utilise les animations 17 à 19.

0059a65c–0059a6c0 relit 006c7e48(-1), divise la différence des
pointeurs par huit et peint le nombre décimal en 0x51b (1_001), palette
0, alignement 3. Il s'agit des entrées du tiroir, pas du nombre de tâches.
006e1844 (006e1e44, profil HD) applique 0x3faa3d71 à /28 entrée 2.
La planche 202 porte les fonds de P24, P8, son indice et la ligne de tâche.
Sa demi-taille de ligne doit intégrer ce facteur (0078b830, 0078b868).
La planche 600 (/36 entrée 0) ne passe pas le filtre de cette branche.

Le test du tiroir après le saut a reproduit une image unie avant la
première bulle. Le rejeu avançait son horloge locale avant de transmettre
le début d'effet 7 (0070b34c) à la scène. draw_residents refusait alors
la soustraction d'une date future. Dans le seul saut de diagnostic,
l'origine de scène est l'instant fourni au saut, le temps simulé reste
interne à la progression.
