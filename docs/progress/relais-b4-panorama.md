# B4 — contrôle du fond de P19

## Premier passage, avant lecture du panorama AMZ

[Preuve du filtre et chargement du panorama](../../research/249-b4-panorama.md).
Le terrain et les parcelles restent masqués. Le client applique désormais
la sélection par nom de 00551f60 aux objets triés, y compris les acteurs.
Le filtre ne modifie ni la simulation ni le tri.

Captures privées avant et après en 1863 × 1048 avec le cache P55 français.
Sonde temporaire dérivée de hud_barre_capture, entrée directe dans Market,
Projection::draw à 30 s puis HUD à 1 s. La référence anglaise est recadrée
à partir de x=25. Ces mesures ne valident pas la navigation.

| Zone | Waydroid | Client corrigé |
|---|---|---|
| Ciel, x=25 dans le viewport | (42,163,229) puis (103,204,237) à y=250 | (41,173,255) uniforme |
| Nuage, x=1775 et y=400 | (253,253,253) | absent |
| Eau, x=25 et y=535 | (139,207,249) | (18,84,142), horizon trop sombre |
| Marges à y=850 jusqu'au premier blanc (chaque canal >200) | 179 et 202 px | 179 et 200 px, auparavant berge des deux côtés |
| Neige, x=25 et 1830, premier pixel après y=780 avec chaque canal >190 | y=961 et 962 | y=987 et 996, auparavant 783 et 806 |

Les marges dépendent de la ligne et du seuil retenus. Le sapin en trop
a disparu. La bordure 26_002 reste visible mais sa silhouette diffère.
À reporter dans UNKNOWNS par l'intégrateur, B4 reste ouvert sur la
ressource de panorama, le voile de l'horizon et la bordure basse.
Aucune couleur de capture injectée. Essai propriétaire encore requis.

Contrôles réussis avec `bash tools/agent.sh env ./dev check` (dont le
test market_only_paints_the_names_accepted_by_00551f60 et les 85 tests
Python). Les avertissements préexistants subsistent. Après intégration,
lancer depuis la racine et ouvrir la boutique du tutoriel.

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

## Second passage après retour propriétaire — remplace le bilan précédent

[Source AMZ, dégradé et échelle de la neige](../../research/253-b4-amz.md).
La planche complète était déjà dans le cache. Aucun téléchargement requis.
Le zoom de la boutique reste 0,7 même si le passage a mémorisé 2,2.
La croix de main est conservée. Le contrôle utilise la même sonde privée
à 30 puis 103 secondes de scène pour observer deux positions des nuages.
La seconde capture est comparée à la référence fournie, sans synchroniser
les horloges. Les abscisses sont relatives à la zone active de 1863 × 1048.

| Mesure | Original | Client |
|---|---|---|
| Ciel x=25, y=0 | 42,163,229 | 42,163,229 |
| Ciel x=25, y=250 | 103,204,237 | 103,203,237 |
| Nuage x=1775, y=400 | 253,253,253 | 252,252,252 |
| Eau x=25, y=535 | 139,207,249 | 138,204,246 |
| Première neige à x=25,100,1750,1830 | 961,955,954,962 | 960,955,954,962 |

Le voile débute à y=501. Les nuages dérivent et la marge gauche comporte
encore des fragments de nuages absents de la référence à cet instant.
La phase des vagues et celle des nuages restent à contrôler en jeu.
Essai propriétaire en attente. L'intégrateur peut actualiser U045 avec
ces résultats. La fiche de la boutique, le parseur BSPRITE et la lecture
AuroraX ont dû évoluer avec village.rs pour exploiter ces ressources.

Contrôles après rapprochement avec main via
`bash tools/agent.sh env ./dev check` réussis, dont 203 tests reborn-app,
78 tests reborn-formats et 85 tests Python. La sonde de capture temporaire
a été retirée. Les captures sont privées et restent hors Git.
