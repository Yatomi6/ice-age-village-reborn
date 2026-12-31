# B4 — contrôle du fond de P19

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
