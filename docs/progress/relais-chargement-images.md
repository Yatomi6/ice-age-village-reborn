# Relais — images de chargement

## Résultat

- L'APK source contient les candidates `data_downloader_slideshow_image_4.png` (800 × 480, Sid en plein saut vers un gland) et `loading_bg.png` (1136 × 638); leur affichage au boot n'est pas relié. `loadingbg.xml` source une barre de 200 dp / max 100 / 16 dp de marge basse, avec fond blanc et remplissage bleu `progress_bar_blue`.
- Le panneau natif P=1 est associé à `30_003`, frame 0, avec une sélection d'astuce sourcée; la correspondance avec `loading_bg.png`, le démarrage effectif, la barre et sa valeur de progression ne l'est pas.
- `FUN_00492a4c` calcule un delta plafonné à 200 et accumule `UI+0xcd0`; aucune conversion vers le `0..100` visible n'est démontrée. Le trajet d'état général reste conditionnel et U028 ne relie pas encore avec preuve le boot à P55.

## Limite et suite

Aucun écran n'a été ajouté : le cache courant n'a ni `loading_bg.png` ni `data_downloader_slideshow_image_4.png`, et les chemins nécessaires à l'import et au point d'entrée sont hors de la liste autorisée de ce relais. Ne pas afficher une valeur ou un écran de remplacement. Proposer à l'intégrateur d'étendre U014 (ressource, ordre, conditions, géométrie/fill et liaison du progrès) et U024 (layout/police de l'astuce), puis d'autoriser explicitement les chemins d'import et de démarrage nécessaires.

Source détaillée : [`research/156-chargement-images.md`](../../research/156-chargement-images.md). Aucun test comportemental n'a été écrit ou lancé, car aucune modification d'exécution n'est justifiable avec les preuves et chemins autorisés.