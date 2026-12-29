# Tableau de bord — reconstruction 1:1

Ce tableau remplace les 108 fiches de la période « UI Reborn » (archivées sous
[`docs/archive/progress/`](../archive/progress/board.md)). Il suit des
**parcours joueur**, pas des tâches techniques.

Règles :

- Rien n'est « fait » sans **source** (fonction décodée, table, `.LANG`, asset)
  et **comparaison à l'original**.
- Une seule tranche active à la fois.
- Toute absence de preuve devient une entrée de [`UNKNOWNS.md`](../../UNKNOWNS.md).
- La documentation et les fiches ne sont pas un livrable en soi.

Légende d'état : `à décoder`, `spec prête`, `implémenté`, `vérifié visuel`,
`validé propriétaire`.

| Tranche | Parcours | État | Blocages / inconnues |
|---|---|---|---|
| 0 | Purge de l'interface inventée, réorganisation documentaire, registre des inconnues | terminée | — |
| 1 | **Démarrage** (passation : [`reprise-tranche-1.md`](reprise-tranche-1.md)) : lancement → écran(s) de chargement → écran titre → entrée dans le village | [Import APK et reprise vérifiés](../import.md), logo validé, P55, langue, facteur portrait, six répliques parcourues en 1280 × 720, portrait droit corrigé. [Diagnostic jusqu’à la consigne Habitat](../../research/79-hud-habitat.md) parcouru (neige, attente, zoom, cas 0 `006faf54`). Le HUD complet (barre supérieure, actions) est absent de cet état dans l'original aussi ; il relève d'un état ultérieur (profil niveau 2). Taille du portrait gauche, comparaison visuelle, sélection selon sauvegarde et rendu du monde après fermeture de P55 à vérifier. Cible tactile P55 décodée (relâchement partout) ; flèche P55 animée ; parcours normal P55 → attente/zoom → HUD cas 0, clics STUFF puis Shop vérifiés à l'écran (étapes 1/2) ; [tiroir animé et file Habitat/Animal](../../research/80-tutoriel-habitat.md), [aperçu partiel de P19 et position proposée](../../research/81-marche-placement.md), achat, confirmation et acteurs à vérifier | U014, U015, U024 (police), U025 (locales inconnues), U027, U028 (trajet vers `0048c6b4`), U029 (HUD complet), U030 (tiroir/panneau 0x13) |
| 2 | **Village à l'image** : terrain accessible/inaccessible, caméra initiale, HUD (barre XP, statue, VIP, badge quêtes) | à décoder | U003, U005, U006 |
| 3 | **Interactions du monde** : glisser/zoom, clic sur entité → fiche, petits animaux, indicateurs de collecte | à décoder | U001, U002, U004 |
| 4 | **Quêtes** : compteur exact, dépliage de l'onglet, dialogues | à décoder | U006 |
| 5 | **Boutique** : catégories réelles, listes animaux/attractions, prix, achat | à décoder | U007, U008 |
| 6 | **Inventaire et collections** | à décoder | U009 |
| 7 | **Nurserie** | à décoder | U010 |
| 8 | **Succès, déblocages, complétion** | à décoder | U011 |
| 9 | **VIP, offres et événements** | à décoder | U012 |
| 10 | **Paramètres et langues** | à décoder | U013 |
| 11 | **Boucle de jeu** : économie, production, timers, sauvegarde (une fois les écrans précédents sourcés) | à décoder | U016–U020 |

Pour les exports Ghidra, voir le [guide des appels, arguments et écritures de champs](tranche-1-sonde.md).

## Garde-fous de livraison

| Contrôle | Commande | Statut |
|---|---|---|
| Build, tests, Clippy, garde Git, liens, tests Python | `./dev check` | actif en CI |
| Test graphique synthétique (Xvfb) | `xvfb-run -a ./dev smoke` | actif en CI |
| Recette visuelle par tranche (captures privées hors dépôt) | à recréer pour la nouvelle interface | à définir |
