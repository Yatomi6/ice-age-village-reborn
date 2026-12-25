# Référence & politique d'assets

## Statut légal / éthique

Le projet est une **réécriture clean-room** : aucun code, aucune image, aucun son ni texte de l'APK originale n'est inclus dans ce dépôt. Les noms de personnages et d'espèces sont utilisés à titre de référence culturelle pour un projet personnel ; toute distribution publique devra être réévaluée (marque, droits sur l'univers Ice Age).

## Ce qui existe sur la machine de travail (hors dépôt)

Des éléments d'analyse de l'APK originale ont été produits lors de travaux précédents et restent **hors du projet** :

- `/home/yatomi/apks/` — APK de travail, données extraites (`iav_assets`), captures d'écran.
- `/tmp/cap2/data/com.gameloft.android.ANMP.GloftIAHM/` — données de l'application (sauvegardes chiffrées `IceAgeMap`, `IceAgeMarketPrices`, etc.).
- `/home/yatomi/apks/iav_work/` — manifeste et fichiers DEX décompressés.

### Observations techniques sur l'original

- Le jeu original est basé sur un moteur maison/Gameloft, avec des archives d'assets propriétaires (`assets/0`, `assets/1`, …) contenant des XML (ex. `soundpack`) et des ressources packées ; le gros des données est dans `assets/iav_data.amz` (~105 Mo).
- Les sauvegardes locales de l'application (`IceAgeMap`, `IceAgeSystem_33`, `IceAgeMarketPrices`) sont des binaires **chiffrés/encodés** (pas du JSON lisible).
- Ces éléments peuvent servir à **documenter les règles de jeu** de l'original (noms des objets, coûts, formules) mais ne doivent pas être copiés dans le code ou les assets du remake sans décision explicite.

## Pipeline d'assets envisagé pour le remake

1. **Aujourd'hui (v0.1)** : textures générées par code (`src/game/textures.ts`) — dessins vectoriels simples, zéro dépendance, remplaçables.
2. **Étape suivante** : sprites originaux (créés pour le projet ou générés), organisés en `public/assets/` avec un manifeste JSON typé (atlas, animations).
3. **Optionnel** : outil d'extraction/inspection des archives de l'original, utilisé uniquement comme **référence de conception**, pas comme source d'assets.

## Référence de gameplay à compléter

À mesure que l'analyse avance, documenter ici les valeurs de l'original (coûts, durées, tableaux d'espèces, quêtes) dans un fichier `docs/reference/` séparé, puis les traduire en données de jeu (`src/core/data/`).
