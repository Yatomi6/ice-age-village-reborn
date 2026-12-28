# Tableau de bord — orchestration
## Recette des menus

[Contrôle hors écran obligatoire](../validation/visuel.md). Suivre séparément les fiches techniques et les menus vérifiés.

| Menu | Verdict Linux | Prochaine vérification |
|---|---|---|
| Options | À corriger | Commandes sous le cadre à 1280×720 |
| Boutique | À corriger | Première vignette manquante à 1280×720 |
| Autres menus | À vérifier | Une ligne par parcours à la reprise |


Mis à jour par l'orchestrateur seul. Les agents ne modifient que les fiches
`docs/progress/tasks/<id>.md` et leur note `docs/progress/<tache>.md`.

Légende état : `disponible`, `attribuée`, `bloquée`, `terminée`, `intégrée`.
Priorités : P0 (bloquant le 1:1), P1 (important), P2 (plus tard).

## File UI après audit Ghidra — 28 décembre 2026

[Sources et limites](../../../research/75-audit-dossiers-ui.md) · [Index par domaine](tasks/ui/README.md) · [Distribution](tasks/ui/COORDINATION.md)

**La revue SRC04 est livrée.** Sept enquêtes restent disponibles. Commencer par SRC01 et SRC06 pour éviter les confusions entre les panneaux. SRC03 et SRC07 suivent les animaux et les animations. Les autres enquêtes peuvent avancer indépendamment. Aucune ouverture de Ghidra ni comparaison de captures à attribuer.

Les vagues indiquent la profondeur des dépendances UI. Les prérequis C et la réservation des fichiers restent obligatoires, même en tête de vague. Avancer dès que les dépendances de la ligne sont satisfaites. Une hypothèse documentaire ne constitue jamais une validation.

### Audit livré

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [SRC04](tasks/ui-src04.md) | Bilan documentaire du HUD et provenance Ghidra | P0 | intégrée | — | [Remise](ui-src04.md) |

### Vague 1 — 7 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [SRC01](tasks/ui-src01.md) | Carte des routes et des appelants | P0 | intégrée (FreePi-1, ea68442) | — | `agent/ui-src01` |
| [SRC06](tasks/ui-src06.md) | Ressources de boutique et collections | P0 | intégrée (FreePi-2, e532056) | — | `agent/ui-src06` |
| [SRC03](tasks/ui-src03.md) | Chaîne des ressources animales | P0 | intégrée (FreeBuff, 840e8de) | — | `agent/ui-src03` |
| [SRC07](tasks/ui-src07.md) | Catalogue des séquences du monde | P0 | intégrée (FreePi-2, e1728f1) | — | `agent/ui-src07` |
| [SRC05](tasks/ui-src05.md) | Couverture des panneaux et variantes | P0 | intégrée (FreePi-1, 2990f03) | — | `agent/ui-src05` |
| [SRC02](tasks/ui-src02.md) | Inventaire des éléments de remplacement | P0 | intégrée (FreeBuff, bc56b73) | — | `agent/ui-src02` |
| [SRC08](tasks/ui-src08.md) | Sources des amis et des visites | P0 | intégrée (FreePi-1, 1c7f8a2) | — | `agent/ui-lot-src08-geo01-qst01` |
| [SRC05-01](tasks/ui/suites/SRC05-01-pages-externes-p12.md) | Pages externes de P=12 et échec silencieux de Reading::open | P1 | intégrée (Codex, 5d497d3) | SRC05 | `agent/ui-lot-src05-suites` |
| [SRC05-02](tasks/ui/suites/SRC05-02-reprise-sans-textures.md) | Écran de reprise « aucune texture » (cache absent) | P1 | intégrée (Codex, 5d497d3) | SRC05 | `agent/ui-lot-src05-suites` |
| [SRC05-03](tasks/ui/suites/SRC05-03-bandeaux-notice-sauvegarde.md) | Bandeaux notice et flash de sauvegarde | P1 | intégrée (Codex, 5d497d3) | SRC05 | `agent/ui-lot-src05-suites` |
| [SRC05-04](tasks/ui/suites/SRC05-04-notices-sans-route.md) | Notices et disclaimers : pages déclarées sans route | P1 | intégrée (Codex, 5d497d3) | SRC05 | `agent/ui-lot-src05-suites` |

### Vague 2 — 10 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [GEO01](tasks/ui-geo01.md) | Repères de coordonnées | P0 | intégrée (FreePi-1, 1c7f8a2) | SRC01 | `agent/ui-lot-src08-geo01-qst01` |
| [ART01](tasks/ui-art01.md) | Validation des index de modules | P0 | intégrée (FreePi-2, 3f6b751) | SRC03 | `agent/ui-lot-art01-fau01` |
| [ART02](tasks/ui-art02.md) | Transparence et bords d’atlas | P0 | intégrée (FreeBuff, 73bfc17) | SRC02 | `agent/ui-lot-art02-art05` |
| [ART05](tasks/ui-art05.md) | Mesure des glyphes | P0 | intégrée (FreeBuff, 73bfc17) | SRC02 | `agent/ui-lot-art02-art05` |
| [FAU01](tasks/ui-fau01.md) | Correspondance espèce, fiche et variante | P0 | intégrée (FreePi-2, 3f6b751) | SRC03 | `agent/ui-lot-art01-fau01` |
| [ANI01](tasks/ui-ani01.md) | Horloge et durée des poses | P0 | intégrée (FreePi-2, 307ca0e) | SRC07 | `agent/ui-ani01` |
| [SOC01](tasks/ui-soc01.md) | Destination du bouton Amis | P0 | intégrée (FreePi-1, 124c0f8) | SRC08, SRC01 | `agent/ui-lot-geo02-soc01` |
| [QST01](tasks/ui-qst01.md) | Source des objectifs et du badge | P0 | intégrée (FreePi-1, 1c7f8a2) | SRC01 | `agent/ui-lot-src08-geo01-qst01` |
| [EXT01](tasks/ui-ext01.md) | Titre et chargement | P1 | intégrée (Codex, 4f487b5) | SRC05, C56 | `agent/ui-lot-ecrans-monde` |
| [EXT12](tasks/ui-ext12.md) | Fenêtres système et services indisponibles | P2 | intégrée (Codex, 4f487b5) | SRC05, C59 | `agent/ui-lot-ecrans-monde` |

### Vague 3 — 8 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [GEO02](tasks/ui-geo02.md) | Ancrages et dimensions utiles | P0 | intégrée (FreePi-1, 124c0f8) | GEO01 | `agent/ui-lot-geo02-soc01` |
| [ART03](tasks/ui-art03.md) | Pivots, rotations et symétries | P0 | intégrée (FreePi-2, 9ab68f5) | ART01 | `agent/ui-lot-art03-vil01` |
| [ART07](tasks/ui-art07.md) | Traductions et paramètres dynamiques | P0 | intégrée (FreePi-1, c0e3fc8) | ART05 | `agent/ui-art07` |
| [ART08](tasks/ui-art08.md) | Images absentes et diagnostic | P0 | intégrée (FreeBuff, b564de3) | ART01, ART02 | `agent/ui-lot-art04-art06-art08-vil07` |
| [VIL01](tasks/ui-vil01.md) | Chargement des habitants | P0 | intégrée (FreePi-2, 9ab68f5) | SRC03, ART01 | `agent/ui-lot-art03-vil01` |
| [ART04](tasks/ui-art04.md) | Cadres et fonds extensibles | P1 | intégrée (FreeBuff, b564de3) | ART02 | `agent/ui-lot-art04-art06-art08-vil07` |
| [VIL07](tasks/ui-vil07.md) | Terrain et raccords de tuiles | P1 | intégrée (FreeBuff, b564de3) | ART02 | `agent/ui-lot-art04-art06-art08-vil07` |
| [SOC02](tasks/ui-soc02.md) | Liste des amis | P1 | intégrée (Codex, 4f487b5) | SOC01, C65 | `agent/ui-lot-ecrans-monde` |

### Vague 4 — 20 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [GEO03](tasks/ui-geo03.md) | Découpe des listes et panneaux imbriqués | P0 | intégrée (FreePi-1, b4c6cfa) | GEO02 | `agent/ui-lot-geo03-geo04-geo08` |
| [GEO04](tasks/ui-geo04.md) | Correspondance entre dessin et clic | P0 | intégrée (FreePi-1, b4c6cfa) | GEO02, SRC01 | `agent/ui-lot-geo03-geo04-geo08` |
| [ART06](tasks/ui-art06.md) | Longueur des paragraphes et interlignes | P0 | intégrée (FreeBuff, b564de3) | ART05, GEO02 | `agent/ui-lot-art04-art06-art08-vil07` |
| [HUD01](tasks/ui-hud01.md) | Barre supérieure et marges | P0 | intégrée (FreePi-2, 2b19063) | GEO02, SRC04 | `agent/ui-lot-fau02-bout01-col01-hud01` |
| [HUD02](tasks/ui-hud02.md) | Portrait et médaillon | P0 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | SRC04, ART08 | `agent/ui-lot-hud-nursery-qst` |
| [HUD04](tasks/ui-hud04.md) | Plaque et emblème VIP | P0 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | SRC04, ART04 | `agent/ui-lot-hud-nursery-qst` |
| [FAU02](tasks/ui-fau02.md) | Ressource de la carte animale | P0 | intégrée (FreePi-2, 2b19063) | FAU01, ART03 | `agent/ui-lot-fau02-bout01-col01-hud01` |
| [BOUT01](tasks/ui-bout01.md) | Structure de la boutique | P0 | intégrée (FreePi-2, 2b19063) | SRC06, GEO02 | `agent/ui-lot-fau02-bout01-col01-hud01` |
| [VIL02](tasks/ui-vil02.md) | Habitat et occupants | P0 | en attente | VIL01, C49 | — |
| [VIL03](tasks/ui-vil03.md) | Bébé, adulte, couple et famille | P0 | intégrée (Codex, 457699e) | VIL01, FAU01 | `agent/ui-lot-vil03-vil04-vil05-ani02-ani03` |
| [VIL04](tasks/ui-vil04.md) | Position des pattes et pivot au sol | P0 | intégrée (Codex, 457699e) | ART03, VIL01 | `agent/ui-lot-vil03-vil04-vil05-ani02-ani03` |
| [ANI02](tasks/ui-ani02.md) | Vies indépendantes des entités | P0 | intégrée (Codex, 457699e) | ANI01, VIL01 | `agent/ui-lot-vil03-vil04-vil05-ani02-ani03` |
| [COL01](tasks/ui-col01.md) | Panneau et sélecteur commun | P0 | intégrée (FreePi-2, 2b19063) | SRC06, GEO02 | `agent/ui-lot-fau02-bout01-col01-hud01` |
| [GEO08](tasks/ui-geo08.md) | États et dimensions des boutons | P1 | intégrée (FreePi-1, b4c6cfa) | GEO02, SRC02 | `agent/ui-lot-geo03-geo04-geo08` |
| [VIL08](tasks/ui-vil08.md) | Caméra initiale et changement de monde | P1 | en attente | VIL01, C51 | — |
| [ANI07](tasks/ui-ani07.md) | Animations du décor et des bâtiments | P1 | attribuée (FreePi-1, lot ui-lot-mini-main) | ANI01, VIL07 | `agent/ui-lot-mini-main` |
| [SOC03](tasks/ui-soc03.md) | Carte et sélection de voisin | P1 | attribuée (Codex, lot ui-lot-scene-soc) | SOC02 | `agent/ui-lot-scene-soc` |
| [SOC05](tasks/ui-soc05.md) | Invitations, cadeaux et messagerie | P1 | attribuée (Codex, lot ui-lot-scene-soc) | SOC02 | `agent/ui-lot-scene-soc` |
| [EXT03](tasks/ui-ext03.md) | Réglages et langues | P1 | intégrée (FreePi-1, 018ecb9) | ART07 | `agent/ui-lot-ext02-ext03-ext09` |
| [EXT09](tasks/ui-ext09.md) | Événements et bonus journaliers | P2 | intégrée (FreePi-1, 018ecb9) | SRC05, ART07 | `agent/ui-lot-ext02-ext03-ext09` |

### Vague 5 — 22 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [GEO06](tasks/ui-geo06.md) | Grilles et dernières lignes | P0 | intégrée (FreePi-1, 8d36867) | GEO03 | `agent/ui-geo06` |
| [HUD05](tasks/ui-hud05.md) | Nom, étoile et niveau | P0 | intégrée (FreePi-2, 4ddbb4f) | HUD01, ART07 | `agent/ui-lot-hud-shop-2` |
| [HUD06](tasks/ui-hud06.md) | Monnaies et boutons associés | P0 | intégrée (FreePi-2, dd490ae) | HUD01, ART05 | `agent/ui-lot-hud-bout` |
| [HUD08](tasks/ui-hud08.md) | Objectifs et volet gauche | P0 | intégrée (FreePi-2, dd490ae) | HUD01, QST01 | `agent/ui-lot-hud-bout` |
| [HUD09](tasks/ui-hud09.md) | Volet droit et raccourcis | P0 | intégrée (FreePi-2, dd490ae) | HUD01, GEO04, SOC01 | `agent/ui-lot-hud-bout` |
| [BOUT02](tasks/ui-bout02.md) | Catégories et sous-catégories | P0 | intégrée (FreePi-2, dd490ae) | BOUT01 | `agent/ui-lot-hud-bout` |
| [ANI03](tasks/ui-ani03.md) | Repos et changements d’action | P0 | intégrée (Codex, 457699e) | ANI02 | `agent/ui-lot-vil03-vil04-vil05-ani02-ani03` |
| [NUR01](tasks/ui-nur01.md) | Panneau et emplacements | P0 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | GEO02, ART06 | `agent/ui-lot-hud-nursery-qst` |
| [INV01](tasks/ui-inv01.md) | Stock, quantités et état vide | P0 | intégrée (FreePi-2, 4ddbb4f) | COL01 | `agent/ui-lot-hud-shop-2` |
| [GEO05](tasks/ui-geo05.md) | Ordre des fenêtres et retour | P1 | intégrée (Codex, 4f487b5) | GEO03, C59 | `agent/ui-lot-ecrans-monde` |
| [HUD03](tasks/ui-hud03.md) | Badge sous le portrait | P1 | en attente | HUD01, HUD02 | — |
| [FAU05](tasks/ui-fau05.md) | Animaux verrouillés et famille complète | P1 | intégrée (FreePi-2, 4ddbb4f) | FAU02 | `agent/ui-lot-hud-shop-2` |
| [BOUT04](tasks/ui-bout04.md) | Prix, remises et icônes | P1 | intégrée (FreePi-2, dd490ae) | BOUT01, ART05 | `agent/ui-lot-hud-bout` |
| [VIL05](tasks/ui-vil05.md) | Profondeur, occlusion et priorités | P1 | intégrée (Codex, 457699e) | VIL04 | `agent/ui-lot-vil03-vil04-vil05-ani02-ani03` |
| [VIL06](tasks/ui-vil06.md) | Indicateurs de collecte | P1 | en attente | VIL02, GEO04 | — |
| [VIL09](tasks/ui-vil09.md) | Fiche contextuelle des animaux | P1 | en attente | VIL02, ART06 | — |
| [SOC04](tasks/ui-soc04.md) | Village visité et retour chez soi | P1 | en attente | SOC03, VIL08 | — |
| [QST07](tasks/ui-qst07.md) | Tutoriel de première session | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | ART06, C55 | `agent/ui-lot-hud-nursery-qst` |
| [EXT02](tasks/ui-ext02.md) | Pause, aide et crédits | P1 | intégrée (FreePi-1, 018ecb9) | ART07, GEO08 | `agent/ui-lot-ext02-ext03-ext09` |
| [EXT04](tasks/ui-ext04.md) | Profil, avatar et statut | P1 | en attente | HUD02, ART06 | — |
| [EXT06](tasks/ui-ext06.md) | Montée de niveau | P1 | intégrée (Codex, 5e79ea7) | SRC05, GEO08 | `agent/ui-lot-ext06-ani04` |
| [EXT08](tasks/ui-ext08.md) | VIP et avantages | P1 | en attente | HUD04, ART06 | — |

### Vague 6 — 16 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [FAU03](tasks/ui-fau03.md) | Cadrage et échelle des animaux en vente | P0 | intégrée (FreePi-2, 4ddbb4f) | FAU02, GEO06 | `agent/ui-lot-hud-shop-2` |
| [BOUT03](tasks/ui-bout03.md) | Grille du catalogue et pagination | P0 | intégrée (FreePi-2, 4ddbb4f) | BOUT02, GEO06 | `agent/ui-lot-hud-shop-2` |
| [GEO07](tasks/ui-geo07.md) | Échelle et transitions des panneaux | P1 | attribuée (FreePi-1, lot ui-lot-mini-main) | GEO04, GEO05, C75 | `agent/ui-lot-mini-main` |
| [HUD07](tasks/ui-hud07.md) | Jauge XP et temporisation | P1 | intégrée (FreePi-2, c376051) | HUD05, SRC04 | `agent/ui-lot-shop-hud-2` |
| [ANI04](tasks/ui-ani04.md) | Déplacement, orientation et trajectoire | P1 | intégrée (Codex, 5e79ea7) | ANI03, VIL04 | `agent/ui-lot-ext06-ani04` |
| [ANI05](tasks/ui-ani05.md) | Éclosion et évolution familiale | P1 | intégrée (Codex, 4f487b5) | ANI03, VIL03, C47 | `agent/ui-lot-ecrans-monde` |
| [ANI06](tasks/ui-ani06.md) | Collecte et retour des compteurs | P1 | en attente | VIL06, ANI01 | — |
| [NUR02](tasks/ui-nur02.md) | Nids, œufs et verrous | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | NUR01, ART08 | `agent/ui-lot-hud-nursery-qst` |
| [NUR03](tasks/ui-nur03.md) | Familles et choix des parents | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | NUR01, FAU01 | `agent/ui-lot-hud-nursery-qst` |
| [COL02](tasks/ui-col02.md) | Liste des collections | P1 | intégrée (FreePi-2, 4ddbb4f) | COL01, GEO06 | `agent/ui-lot-hud-shop-2` |
| [INV02](tasks/ui-inv02.md) | Cartes et défilement du stock | P1 | intégrée (FreePi-2, c376051) | INV01, GEO06 | `agent/ui-lot-shop-hud-2` |
| [QST02](tasks/ui-qst02.md) | Journal des quêtes | P1 | intégrée (Codex, 4f487b5) | QST01, GEO06, C54 | `agent/ui-lot-ecrans-monde` |
| [EXT05](tasks/ui-ext05.md) | Succès et filtres | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | GEO06, ART06 | `agent/ui-lot-hud-nursery-qst` |
| [EXT07](tasks/ui-ext07.md) | Déblocages | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | EXT06, ART06 | `agent/ui-lot-hud-nursery-qst` |
| [EXT10](tasks/ui-ext10.md) | Offres et fenêtres de paiement simulées | P2 | intégrée (FreePi-1, cab21ca) | BOUT04 | `agent/ui-ext10` |
| [EXT11](tasks/ui-ext11.md) | Mini-jeux, pause et résultats | P2 | attribuée (FreePi-1, lot ui-lot-mini-main) | GEO05, C70 | `agent/ui-lot-mini-main` |

### Vague 7 — 12 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [FAU04](tasks/ui-fau04.md) | Pose de boutique et animation éventuelle | P0 | intégrée (FreePi-2, c376051) | FAU03, SRC07 | `agent/ui-lot-shop-hud-2` |
| [BOUT05](tasks/ui-bout05.md) | Aperçus des décorations et bâtiments | P0 | attribuée (FreePi-2, lot ui-lot-shop-scene) | BOUT03, ART08 | `agent/ui-lot-shop-scene` |
| [HUD10](tasks/ui-hud10.md) | États du HUD et fenêtres | P1 | en attente | HUD08, HUD09, GEO07 | — |
| [BOUT06](tasks/ui-bout06.md) | Fenêtre de détail | P1 | attribuée (FreePi-2, lot ui-lot-shop-scene) | BOUT03, ART06 | `agent/ui-lot-shop-scene` |
| [ANI08](tasks/ui-ani08.md) | Pause, reprise et coût du rendu | P1 | en attente | ANI02, GEO07 | — |
| [NUR04](tasks/ui-nur04.md) | Décompte et accélération | P1 | en attente | NUR02 | — |
| [COL03](tasks/ui-col03.md) | Vignettes des membres | P1 | intégrée (FreePi-2, c376051) | COL02, FAU02 | `agent/ui-lot-shop-hud-2` |
| [COL04](tasks/ui-col04.md) | Progression et remise | P1 | intégrée (FreePi-2, c376051) | COL02, BOUT04 | `agent/ui-lot-shop-hud-2` |
| [INV03](tasks/ui-inv03.md) | Placement, rangement et retour | P1 | en attente | INV02, C49 | — |
| [INV04](tasks/ui-inv04.md) | Vente et confirmation de quantité | P1 | attribuée (FreePi-2, lot ui-lot-shop-scene) | INV02 | `agent/ui-lot-shop-scene` |
| [QST03](tasks/ui-qst03.md) | Détail des objectifs et récompenses | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | QST02, ART06 | `agent/ui-lot-hud-nursery-qst` |
| [QST04](tasks/ui-qst04.md) | Personnages et dialogues | P1 | attribuée (FreeBuff, lot ui-lot-hud-nursery-qst) | QST02, ART08 | `agent/ui-lot-hud-nursery-qst` |

### Vague 8 — 5 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [FAU06](tasks/ui-fau06.md) | Passage de la vente au village | P1 | attribuée (FreePi-1, lot ui-lot-mini-main) | FAU04, FAU05, VIL01 | `agent/ui-lot-mini-main` |
| [BOUT07](tasks/ui-bout07.md) | Confirmation, refus et annulation | P1 | en attente | BOUT04, BOUT06 | — |
| [NUR05](tasks/ui-nur05.md) | États spéciaux et confirmations | P1 | en attente | NUR04, C47 | — |
| [QST05](tasks/ui-qst05.md) | Guidage vers une action | P1 | en attente | QST03, BOUT02 | — |
| [QST06](tasks/ui-qst06.md) | Remise et popup de récompense | P1 | en attente | QST03 | — |

### Vague 9 — 3 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [BOUT08](tasks/ui-bout08.md) | Placement après achat | P1 | en attente | BOUT07, C49 | — |
| [NUR06](tasks/ui-nur06.md) | Retour vers la famille au village | P1 | en attente | NUR05, ANI05 | — |
| [VAL03](tasks/ui-val03.md) | Navigation et dimensions sur Linux | P1 | en attente | HUD10, QST05, SOC04 | — |

### Vague 10 — 3 fiches

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [VAL01](tasks/ui-val01.md) | Parcours Linux de la boutique au village | P1 | en attente | FAU06, BOUT08, INV03 | — |
| [VAL02](tasks/ui-val02.md) | Parcours Linux du village à la famille | P1 | en attente | NUR06, ANI08, VIL09 | — |
| [VAL04](tasks/ui-val04.md) | Entrées Android et zones sûres | P1 | en attente | VAL03 | — |

### Vague 11 — 1 fiche

| ID | Travail | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [VAL05](tasks/ui-val05.md) | Bilan des preuves par domaine | P1 | en attente | 107 fiches précédentes | — |

## Historique et réservations des lots antérieurs

| ID | Tâche | Priorité | État | Dépend de | Session |
|---|---|---|---|---|---|
| [R01](tasks/ui/R01.md) | Barre haute et avatar | P0 | historique, repris dans la file active | — | `agent/ui-correctifs` (38a5763) |
| [R02](tasks/ui/R02.md) | Commandes et tiroirs du village | P0 | historique, repris dans la file active | R01 | `agent/ui-correctifs` (38a5763) |
| [R03](tasks/ui/R03.md) | Nom, progression et fondu | P0 | historique, repris dans la file active | R02 | `agent/ui-correctifs` (38a5763) |
| [R04](tasks/ui/R04.md) | Dialogue initial et couches modales | P0 | historique, repris dans la file active | R03, C54, C55, C59, C75 | `agent/ui-correctifs` (38a5763) |
| [R05](tasks/ui/R05.md) | Parcours depuis le HUD | P0 | historique, repris dans la file active | R02, IC1 | `agent/ui-correctifs` (38a5763) |
| [R06](tasks/ui/R06.md) | Écrans secondaires et recette | P1 | historique, repris dans la file active | R04, R05 | `agent/ui-correctifs` (38a5763) |
| [RG1](tasks/ui/RG1.md) | Ghidra · questions résiduelles HUD | P1 | historique, repris dans la file active | constat non résolu | `agent/ui-correctifs` (38a5763) |
| O1 | Orchestration (board, prompts, lanceur) | P0 | intégrée | — | `main` |
| IC1 | Câblage client : intégrer les modules UI livrés dans main.rs | P0 | intégrée (Codex-2, 60e4ba0) | C36–C45, C48–C52, C57–C64 | `agent/ui-integration-1` |
| IC2 | Câblage complémentaire : C42 (vente/inventaire), C46 (nurserie), C53 (sélection quêtes) dans main.rs | P0 | intégrée (Codex, ad53310) | C42, C46, C53 | `agent/ui-integration-2` |
| G1 | Élevage / familles / nurserie (`IceAgeBreeding`) | P0 | intégrée | Ghidra exclusif | `agent/elevage` |
| Q1 | Quêtes : `state`, `reward_a/b/c`, 52 `TaskKinds` | P0 | intégrée | Ghidra exclusif | `agent/quetes-recompenses` |
| F1 | Mapping glyphe → codepoint Unicode | P1 | intégrée | cache local | `agent/glyphes` |
| F2 | Suite mapping glyphes + BSPRITE >1024 modules | P1 | intégrée | F1 | `agent/glyphes-suite` |
| J1 | Simulation déterministe intégrée (`reborn-core`) | P1 | intégrée | G1/Q1/E1/V1/A1 | `agent/simulation-core` |
| K1 | Collections, succès et événements datés | P1 | intégrée | Ghidra (copie) | `agent/collections-evenements` |
| H1 | Harnais de comparaison / playthrough | P1 | intégrée | captures | `agent/harnais-comparaison` |
| E1 | Économie / progression (prix, déblocages, VIP, accélérations) | P1 | intégrée | Ghidra exclusif | `agent/economie` |
| I1 | Interface 1:1 (écrans, positions, transitions) | P1 | intégrée | Ghidra (copie) | `agent/interface-1to1` |
| V1 | Règles du village (grille, collisions, placement) | P1 | intégrée | Ghidra exclusif | `agent/village-regles` |
| S1 | Champs restants des sauvegardes `IceAge*` | P2 | intégrée | captures | `agent/sauvegardes` |
| A1 | Élevage dans le moteur (`reborn-core`) | P1 | intégrée | G1 | `agent/elevage-moteur` |
| A2 | Familles, accélération et collecte d'élevage | P1 | intégrée | G1/A1 | `agent/familles-elevage` |
| M1 | Mini-jeux et Dino World | P1 | intégrée | Ghidra (copie) | `agent/mini-jeux` |
| R1 | Rendu et animations exacts | P1 | intégrée | Ghidra (copie) | `agent/rendu-animations` |
| E3 | Simulation complète commerce/inventaire/production | P1 | intégrée | E1/J1/B2 | `agent/economie-simulation` |
| G2 | Façade de jeu complète et sauvegarde unifiée | P1 | intégrée | E3/T1/W1/J1 | `agent/jeu-complet` |
| R2 | Crate `reborn-render` : couche de rendu 1:1 | P1 | intégrée | I1/F1/F2/R1/D2 | `agent/rendu-1to1` |
| I2 | Import automatique des assets (APK → cache) | P1 | intégrée | reborn-import | `agent/import-automatique` |
| B2 | Boutique, inventaire, décorations, bâtiments fun | P1 | intégrée | Ghidra (copie) | `agent/boutique-inventaire` |
| N1 | Audio en jeu : déclenchements, musiques, canaux | P1 | intégrée | Ghidra (copie) | `agent/audio-jeu` |
| T2 | Dialogues et textes de quêtes (`.LANG`) | P1 | intégrée | cache local | `agent/dialogues-quetes` |
| N2 | Modèle audio déterministe (`reborn-core::audio`) | P1 | intégrée | N1 | `agent/audio-core` |
| Q3 | Audit de conformité des données décodées | P1 | intégrée | cache local | `agent/audit-donnees` |
| E4 | Décoder les 8 tables sans parseur | P1 | intégrée | Ghidra (copie)/cache | `agent/tables-restantes` |
| E5 | Round-trip et validation des tables `21_0xx` | P1 | intégrée | Q3/E4 | `agent/tables-roundtrip` |
| P3 | Build Android réel et vérification APK | P1 | intégrée | P2/I2 | `agent/build-android` |
| I3 | Traiter les échecs de conversion de l'import | P1 | intégrée | I2/P3 | `agent/import-echecs` |
| H3 | Validation automatique en CI | P1 | intégrée | H2/V3/Q3/E5 | `agent/ci-validation` |
| P4 | Intégration du client de jeu dans l'APK Android | P1 | intégrée | P2/P3/I2/I3 | `agent/android-client` |
| V8 | Validation des écrans restants | P1 | intégrée | V4/V5/R3/N4/L3 | `agent/validation-restants` |
| V9 | Validation après R7 (textures et P0) | P1 | intégrée | R7/V5/V8 | `agent/validation-post-r7` |
| V10 | Validation des correctifs R8 | P1 | intégrée | R8/V9 | `agent/validation-post-r8` |
| V11 | Validation après R9 (scènes, menus, boutons) | P1 | intégrée (FreeBuff) | R9/V10 | `agent/validation-post-r9` |
| V12 | Plan de correction 1:1 priorisé | P1 | intégrée (FreeBuff) | V9/V10/V11 | `agent/plan-corrections` |
| D9 | Actualisation page GitHub et diagrammes | P2 | intégrée (FreePi) | R10b/P7/H6 | `agent/readme-actualise` |
| R5 | Système de scènes et mise en page multi-écrans | P1 | intégrée | R2/R3/R4/V4 | `agent/scenes-render` |
| S3 | Robustesse et compatibilité des sauvegardes originales | P1 | intégrée | S1/J1 | `agent/sauvegardes-robustesse` |
| R7 | Chargement et rendu des textures originales dans le client | P0 | intégrée | R6/V5/I2 | `agent/textures-originales` |
| P5 | APK Android complet : activité, cache privé, client jouable | P0 | intégrée (Codex) | P3/P4/I2/I3/R7 | `agent/android-app` |
| E6 | Finaliser le round-trip des tables restantes | P1 | intégrée (Copilot) | E5 | `agent/roundtrip-complet` |
| R8 | Lot de petits correctifs bloquants du client | P0 | intégrée (Codex) | R6/R7/V5/V9 | `agent/correctifs-bloquants` |
| E7 | Finalisation extraction, formats et données (100 %) | P0 | intégrée (Codex) | I3/E4/E5/E6/Q3/N3 | `agent/finalisation-donnees` |
| R9 | Intégrer les scènes et finaliser les écrans | P0 | intégrée (Codex) | R5/R6/R7/R8/V9 | `agent/integration-scenes` |
| R10 | Finalisation visuelle 1:1 : menus, boutons, écrans | P0 | intégrée (remplacée par R10b/R11/V12) | R6/R7/R8/R9/V10 | `agent/visuels-1to1` |
| C1 | Correctifs client rapides (PC-06/08/11/18) | P0 | intégrée (FreePi, 7d895d2e) | V12/R11 | `agent/correctifs-clic` |
| C2 | Sons d'achat + couverture audio UI (PC-10) | P1 | intégrée (Copilot, dcced5c8) | V12/N3 | `agent/audio-achats` |
| C3 | Accents et glyphes manquants (PC-17) | P2 | intégrée (Copilot, 598f3993) | V12/F1/F2 | `agent/glyphes-accents` |
| C4 | Barèmes mini-jeux / Dino / loterie (PC-20) | P2 | intégrée (FreeBuff, 5b77375) | V12/M1/W1 | `agent/decompilation-recompenses` |
| C5 | Menu pause, options, langue, aide, crédits (PC-02/13) — UI Reborn | P0 | abandonnée (branche supprimée sans fusion) | C1/C9/R12 | `agent/menu-pause` |
| C6 | VIP, IAP, bonus quotidien, événements (PC-03/07) — UI Reborn | P0 | intégrée (FreeBuff, 41e39db) | C1/C9/R12 | `agent/vip-evenements` |
| C7 | Statut, nom du village et social (PC-04) — UI Reborn | P0 | bloquée (après C1/C9) | C1/C9/R12 | `agent/statut-village` |
| C8 | Références originales appariées (PC-01) | P2 | intégrée (Copilot, f8d1536) | — | `agent/references-originales` |
| R12 | Spécification UI Reborn à partir des captures | P0 | intégrée (FreeBuff, d6847842) | — | `agent/spec-ui-reborn` |
| D10 | Actualiser `ROADMAP.md` (UI Reborn, dépôt public, état réel) | P2 | intégrée (FreeBuff, 7c160f65) | R12 | `agent/roadmap-actuel` |
| R13 | Inventaire des libellés `.LANG` de l'UI Reborn | P2 | intégrée (FreePi, 76dca743) | — | `agent/libelles-ui-reborn` |
| R14 | Compléments de spécification UI Reborn (écrans secondaires) | P2 | intégrée (FreeBuff, b8fb0e55) | R12 | `agent/spec-ui-ecrans` |
| R15 | Harnais de captures du jeu original (Waydroid) | P1 | intégrée (Copilot, 60463874) | — | `agent/captures-originales` |
| R16 | Captures de référence des animations et dialogues (Waydroid) | P2 | intégrée (Copilot, 0834a53) | R15 | `agent/captures-animations` |
| R17 | Audit des chaînes d'interface et de la couverture `.LANG` du client | P2 | intégrée (FreePi, 09fa49c) | — | `agent/audit-libelles-client` |
| R18 | Inventaire des libellés UI complété (suite R17) | P2 | intégrée (FreePi, 02df2d9) | R17/R13 | `agent/libelles-ui-complets` |
| R19 | Captures originales appariées par adb (suite C8/R16) | P2 | intégrée (Copilot, f0c3824 ; adb shell bloqué, aucune capture) | C8/R16/R15 | `agent/captures-adb-suite` |
| R20 | Matrice de contrôle visuel captures ↔ écrans UI Reborn | P2 | intégrée (FreePi, bb6c19a) | R12/R14/R18 | `agent/controle-captures-ui` |
| R21 | Outil de mesure du HUD à partir des captures originales | P2 | arrêtée (FreePi, contexte épuisé ; aucun fichier) | R20/C17 | `agent/mesure-hud` |
| C9 | Socle UI Reborn + HUD du village | P0 | intégrée (Copilot, b99eb538) | C1/R12 | `agent/hud-reborn` |
| C10 | Boutique, inventaire, collections UI Reborn | P1 | intégrée (FreeBuff, 9df665e) | C9/C1 | `agent/boutique-reborn` |
| C11 | Nurserie et élevage UI Reborn | P1 | intégrée (FreeBuff, 682d7b4) | C9/C1 | `agent/nurserie-reborn` |
| C12 | Carte du monde, voisins et social UI Reborn | P2 | bloquée (après C9/C7) | C9/C7 | `agent/carte-social-reborn` |
| C13 | Mini-jeux UI Reborn | P2 | intégrée (FreeBuff, 2e7a8b9) | C9 | `agent/minijeux-reborn` |
| C14 | Quêtes, dialogues guidés et popups en UI Reborn | P0 | intégrée (FreeBuff, 18f2ae5) | C9/C1/R14 | `agent/quetes-dialogues-reborn` |
| C15 | Tutoriel de première partie (UI Reborn) | P1 | intégrée (Copilot, be22dca) | C14/C9, Ghidra exclusif | `agent/tutoriel-reborn` |
| C16 | Animations scénarisées de déblocage (Buck/Dino World, bateau pirate) | P2 | bloquée (après C9/UI) | C9, Ghidra exclusif | `agent/animations-deblocage` |
| C17 | Refonte visuelle complète de l'UI Reborn d'après les 28 captures | P0 | intégrée (Codex, b367088) | C9..C14 | `agent/refonte-ui-captures` |
| C18 | HUD du village exact d'après captures adb du jeu original | P0 | arrêtée (Codex ; adb absent, note 5d3e3f2) | C17/R20 + adb/Waydroid | `agent/hud-original-adb` |
| C19 | Décodage Ghidra des fonctions du HUD original | P0 | intégrée (Codex, fefc81d) | C17 + Ghidra exclusif | `agent/decodage-hud` |
| C20 | Intégrer le HUD décodé C19 dans le client (changements visibles) | P0 | intégrée (Codex, c7a99eb) | C19/C17 | `agent/integration-hud` |
| C21 | Cartographie Ghidra des panneaux UI (départ UI 1:1) | P0 | intégrée (FreePi, b8748be) | C19/C20 + Ghidra exclusif | `agent/cartographie-ui` |
| C22 | Socle UI 1:1, module HUD dédié et références locales | P0 | intégrée (FreeBuff, 09bd040) | C20 | `agent/socle-ui` |
| C23 | Dossier Ghidra complet du premier panneau UI : P=12 Menu/pause | P0 | intégrée (FreePi, cd8f706) | C21 + Ghidra exclusif | `agent/dossier-panneau-ui` |
| C24 | Implémenter le premier panneau UI décodé | P0 | intégrée (FreeBuff, 5bf58e3) | C23/C22 | `agent/panneau-ui-1` |
| C25 | Modules dédiés pour les panneaux inline (Succès, Déblocages, complétion) | P1 | intégrée (FreeBuff, 8990f57) | C22 | `agent/panneaux-inline-ui` |
| C26 | Préparation de l'implémentation de P=12 Menu/pause (sans Ghidra) | P1 | intégrée (FreeBuff, 628d0f1) | C21/C22/C25 | `agent/preparation-p12` |
| C27 | HUD du village 1:1 : dossier Ghidra complet (P=0) | P0 | intégrée (FreePi, b32a8b5) | C19/C20/C21 + Ghidra exclusif | `agent/hud-1to1` |
| C28 | Intégrer le HUD du village 1:1 décodé (P=0) | P0 | intégrée (FreeBuff, b94f4ea) | C27/C22/C25 | `agent/integration-hud-1to1` |
| C29 | Mesures exactes du HUD original sur les captures de référence (sans Ghidra) | P0 | intégrée (FreeBuff, 33ed4d5) | C26 | `agent/mesures-hud-captures` |
| C30 | Contrôle et finition du panneau P=12 (C24) | P0 | intégrée (FreeBuff, 949e295) | C24 | `agent/p12-controle` |
| C31 | Dossier Ghidra du panneau P=13 Boutique | P0 | intégrée (FreePi, 5b444b8) | C21/C23 + Ghidra exclusif | `agent/dossier-p13` |
| C32 | Préparation de l'implémentation de P=13 Boutique (sans Ghidra) | P1 | intégrée (FreePi-2, f571414) | C21 + cache local | `agent/preparation-p13` |
| C33 | Dossier Ghidra du panneau P=30 Collections | P0 | intégrée (FreePi, c5d88fa) | C21/C23 + Ghidra exclusif | `agent/dossier-p30` |
| [C34](tasks/ui/C34.md) | Préparation de l'implémentation de P=30 Collections (sans Ghidra) | P1 | intégrée (FreeBuff, 70846e2) | C21/C28/C33 + cache local | `agent/c34-collections` |
| [C35](tasks/ui/C35.md) | Références et scénarios reproductibles | P0 | intégrée (FreePi, 4f6104a) | C21, C29, C30 | `agent/ui-c35` |
| [C36](tasks/ui/C36.md) | Navigation, pile de fenêtres et saisie | P0 | intégrée (FreePi-2, 91569ad) | C22 | `agent/ui-c36` |
| [C37](tasks/ui/C37.md) | Composants, images et typographie | P0 | intégrée (FreeBuff, f41e221) | C36 | `agent/ui-c37` |
| [C38](tasks/ui/C38.md) | HUD du village et raccourcis | P0 | intégrée (FreeBuff, 3ee3198) | C28, C29, C35, C37 | `agent/ui-c38` |
| [C39](tasks/ui/C39.md) | Pause et reprise | P0 | intégrée (FreeBuff, bb2d43a) | C30, C37 | `agent/ui-c39` |
| [C40](tasks/ui/C40.md) | Boutique et navigation du catalogue | P0 | intégrée (FreePi-2, dbb54ad) | C31, C32, C37 | `agent/ui-c40` |
| [C41](tasks/ui/C41.md) | Confirmation et achat en monnaie virtuelle | P1 | intégrée (FreePi-2, d20fe03) | C40 | `agent/ui-c41` |
| [C42](tasks/ui/C42.md) | Inventaire, rangement et vente | P1 | intégrée (FreePi-2, 36d2703) | C37 | `agent/ui-c42` |
| [C43](tasks/ui/C43.md) | Collections et progression | P0 | intégrée (FreePi-1, 60746ee) | C33, C34, C37 | `agent/ui-c43` |
| [C44](tasks/ui/C44.md) | Complétion et réception des récompenses | P1 | intégrée (FreePi-1, 4a696f9) | C43 | `agent/ui-c44` |
| [C45](tasks/ui/C45.md) | Succès, niveaux et déblocages | P1 | intégrée (Codex, 273dd8f) | C25, C37 | `agent/ui-lot-menus-vip` |
| [C46](tasks/ui/C46.md) | Nurserie et incubation | P0 | intégrée (FreeBuff, e977c98) | C37 | `agent/ui-c46` |
| [C47](tasks/ui/C47.md) | Éclosion et famille complète | P1 | intégrée (Codex, ef66934) | C46 | `agent/ui-lot-prerequis-c` |
| [C48](tasks/ui/C48.md) | Entités, habitats et améliorations | P1 | intégrée (Codex, cfb08c4) | C38 | `agent/ui-c48-c50-c52` |
| [C49](tasks/ui/C49.md) | Décors, placement et édition | P1 | attribuée (Codex, lot ui-lot-scene-soc) | C42, C48 | `agent/ui-lot-scene-soc` |
| [C50](tasks/ui/C50.md) | Collecte et indicateurs du monde | P1 | intégrée (Codex, cfb08c4) | C48 | `agent/ui-c48-c50-c52` |
| [C51](tasks/ui/C51.md) | Extensions et changement de monde | P1 | attribuée (Codex, lot ui-lot-scene-soc) | C38, C41 | `agent/ui-lot-scene-soc` |
| [C52](tasks/ui/C52.md) | Arbre central, projets et bâtiments spéciaux | P1 | intégrée (Codex, cfb08c4) | C48 | `agent/ui-c48-c50-c52` |
| [C53](tasks/ui/C53.md) | Journal des quêtes et guidage | P0 | intégrée (FreePi-1, 0df5533) | C37 | `agent/ui-c53` |
| [C54](tasks/ui/C54.md) | Dialogues de quête et remise | P1 | intégrée (Codex, ef66934) | C53 | `agent/ui-lot-prerequis-c` |
| [C55](tasks/ui/C55.md) | Tutoriel et première session | P1 | intégrée (Codex, ef66934) | C38, C40, C46, C53 | `agent/ui-lot-prerequis-c` |
| [C56](tasks/ui/C56.md) | Démarrage, chargement et erreurs | P0 | intégrée (Codex, ef66934) | C37 | `agent/ui-lot-prerequis-c` |
| [C57](tasks/ui/C57.md) | Paramètres et langues | P1 | intégrée (Codex, 273dd8f) | C39 | `agent/ui-lot-menus-vip` |
| [C58](tasks/ui/C58.md) | Aide, crédits, support et notices | P1 | intégrée (Codex, 273dd8f) | C39 | `agent/ui-lot-menus-vip` |
| [C59](tasks/ui/C59.md) | Alertes et confirmations génériques | P1 | intégrée (Codex, ef66934) | C37 | `agent/ui-lot-prerequis-c` |
| [C60](tasks/ui/C60.md) | Variantes de fenêtres partagées | P1 | intégrée (FreePi-1, 5131b51) | C35, C59 | `agent/ui-lot-c60-c69` |
| [C61](tasks/ui/C61.md) | Bonus quotidien, calendrier et événements | P1 | intégrée (Codex, 273dd8f) | C37 | `agent/ui-lot-menus-vip` |
| [C62](tasks/ui/C62.md) | Statut VIP | P1 | intégrée (Codex, 273dd8f) | C37 | `agent/ui-lot-menus-vip` |
| [C63](tasks/ui/C63.md) | Catalogue d’offres et achats externes | P1 | intégrée (Codex, 273dd8f) | C62 | `agent/ui-lot-menus-vip` |
| [C64](tasks/ui/C64.md) | Identité et statut du village | P1 | intégrée (Codex, 273dd8f) | C38 | `agent/ui-lot-menus-vip` |
| [C65](tasks/ui/C65.md) | Carte, communauté et visites | P1 | intégrée (Codex, ef66934) | C38, C64 | `agent/ui-lot-prerequis-c` |
| [C66](tasks/ui/C66.md) | Messagerie et connexion sociale | P1 | intégrée (FreePi-1, 5131b51) | C65 | `agent/ui-lot-c60-c69` |
| [C67](tasks/ui/C67.md) | Conflits de sauvegarde et restauration | P1 | intégrée (FreePi-1, 5131b51) | C56, C59 | `agent/ui-lot-c60-c69` |
| [C68](tasks/ui/C68.md) | Consentement et restrictions | P1 | intégrée (FreePi-1, 5131b51) | C56, C59 | `agent/ui-lot-c60-c69` |
| [C69](tasks/ui/C69.md) | Cinéma et contenus optionnels | P1 | intégrée (FreePi-1, 5131b51) | C59 | `agent/ui-lot-c60-c69` |
| [C70](tasks/ui/C70.md) | Accès aux mini-jeux et règles | P1 | intégrée (Codex, ef66934) | C37 | `agent/ui-lot-prerequis-c` |
| [C71](tasks/ui/C71.md) | Mini-jeux, pause, résultats et records | P1 | intégrée (FreePi-1, 5131b51) | C70 | `agent/ui-lot-c60-c69` |
| [C72](tasks/ui/C72.md) | Panneaux de rôle incertain | P1 | intégrée (FreePi-1, 7c19198) | C35 | `agent/ui-c72` |
| [C72-01](tasks/ui/suites/C72-01.md) | Panneau de montée de niveau et déblocages (P=11) | P1 | intégrée (FreePi-1, 6731eda) | C72 | `agent/ui-c72-01` |
| [C72-02](tasks/ui/suites/C72-02.md) | Boutique en ligne P=29 (achats réels / acorns) | P1 | intégrée (FreePi-2, 45c34e3) | C72 | `agent/ui-c72-02` |
| [C72-03](tasks/ui/suites/C72-03.md) | Réglages des notifications push iOS (P=35) | P1 | en attente (périmètre module à confirmer) | C72 | — |
| [C72-04](tasks/ui/suites/C72-04.md) | Popup d'état de transaction IAP (P=36) | P1 | en attente (périmètre module à confirmer) | C72 | — |
| [C72-05](tasks/ui/suites/C72-05.md) | Réglages de partage Open Graph (P=80) | P1 | en attente (périmètre module à confirmer) | C72 | — |
| [C72-06](tasks/ui/suites/C72-06.md) | Panneau Avatar / déblocage d'avatars (P=111) | P1 | en attente (périmètre module à confirmer) | C72 | — |
| [C73](tasks/ui/C73.md) | Rendus délégués et alias | P1 | intégrée (FreePi-1, 0604cb6) | C35 | `agent/ui-c73` |
| [C74](tasks/ui/C74.md) | Identifiants sans dessin propre | P1 | intégrée (FreePi-2, 054cc64) | C35 | `agent/ui-c74` |
| [C74-01](tasks/ui/suites/C74-01.md) | Identifiants sans bras de dessin mais porteurs (P=15,16,31,50,54,87) | P1 | en attente | C74 | — |
| [C75](tasks/ui/C75.md) | Transitions, superpositions et retours sensoriels | P1 | intégrée (Codex, ef66934) | C38, C39, C59 | `agent/ui-lot-prerequis-c` |
| [C76](tasks/ui/C76.md) | Audit multilingue et formats | P1 | historique, repris par VAL03 | C35, C37, C57 | `agent/ui-c76` |
| [C77](tasks/ui/C77.md) | Contrôle des lacunes et corrections complémentaires | P0 | en attente | C60, C72, C73, C74, R06 | `agent/ui-c77` |
| [C78](tasks/ui/C78.md) | Recette Linux et profils de rendu | P0 | en attente | C34 à C77 et leurs fiches filles, R01–R06, bilan RG1 si ouvert | `agent/ui-c78` |
| [C79](tasks/ui/C79.md) | Recette Android ARM64 | P0 | en attente | C78 | `agent/ui-c79` |
| [C80](tasks/ui/C80.md) | Bilan de couverture et décision de livraison | P0 | en attente | C78, C79 | `agent/ui-c80` |
| Q4 | Suivi étendu des types de tâches de quête dans le moteur | P1 | intégrée (FreeBuff, 0b1d7b6) | Q1/research 12/23 | `agent/suivi-taches-quetes` |
| V13 | Validation de l'UI Reborn | P1 | bloquée (après C9..C13/C5..C7) | C9..C13/C5..C7 | `agent/validation-ui-reborn` |
| D6 | Templates GitHub et première contribution | P2 | intégrée (Copilot) | README/CONTRIBUTING | `agent/templates-github` |
| P6 | Vérification Android : lancement, cache et rendu | P1 | intégrée (Copilot) | P5/P4 | `agent/android-verification` |
| H5 | Build Android automatique en CI | P1 | intégrée (Copilot) | P5/P6 | `agent/ci-android` |
| H6 | Workflow de release GitHub (Linux + Android) | P1 | intégrée (Copilot) | L4/H5 | `agent/ci-release` |
| P7 | Test Android réel : émulateur ou appareil | P1 | intégrée (Copilot) | P5/P6/H5 | `agent/android-reel` |
| R10b | Reprise et finition visuelle 1:1 | P0 | intégrée (Copilot) | R6/R7/R8/R9/V10 + R10 partiel | `agent/finalisation-visuels` |
| R11 | Refonte 1:1 de l'interface : atlas UI, alignement, rendu | P0 | intégrée (Copilot) | R7/R9/R10b/V10 | `agent/ui-1to1` |
| T1 | Collections, succès et événements (`reborn-core`) | P1 | intégrée | K1 | `agent/collections-core` |
| H2 | Scénarios de validation 1:1 et non-régression | P1 | intégrée | H1 | `agent/validation-1to1` |
| V3 | Campagne de captures et comparaison 1:1 du client | P1 | intégrée | H2/D2/Q2 | `agent/validation-captures` |
| L1 | Packaging Linux et installation nouvelle machine | P1 | intégrée | — | `agent/packaging-linux` |
| L2 | Progression, niveaux et déblocages (`reborn-core`) | P1 | intégrée | E1/Q1/G2 | `agent/progression-core` |
| N3 | Correspondance sfx/banques audio et couverture | P1 | intégrée | N1/cache | `agent/audio-banques` |
| R4 | Export SVG déterministe des scènes `reborn-render` | P1 | intégrée | R2/D2/U1 | `agent/rendu-svg` |
| V4 | Référentiel de conformité des écrans et checklist | P1 | intégrée | V3/H2 | `agent/checklist-ecrans` |
| V5 | Première passe de validation des écrans | P1 | intégrée | V4/R3/N4 | `agent/validation-ecrans` |
| V6 | Scénarios de comparaison automatisés | P1 | intégrée | H1/H2/V3/V5/H3 | `agent/scenarios-comparaison` |
| H4 | Scénarios V6 dans la CI et tendance | P1 | intégrée | H3/V6 | `agent/ci-comparaison` |
| W1 | Mini-jeux et Dino World (`reborn-core`) | P1 | intégrée | M1 | `agent/mini-jeux-core` |
| Q2 | Intégration app : économie E1 et interface I1 | P1 | intégrée | E1/Q1/I1 | `agent/app-economie` |
| D2 | Rendu app : polices, glyphes et écrans 1:1 | P1 | intégrée | F1/F2/I1/Q2 | `agent/app-rendu` |
| U1 | Intégration app : façade de jeu, collections, mini-jeux | P1 | intégrée | G2/T1/W1/D2/Q2 | `agent/app-integration` |
| R3 | Brancher `reborn-render` dans l'application | P1 | intégrée | R2/D2/U1 | `agent/app-render` |
| N4 | Intégration audio dans le client | P1 | intégrée | N1/N2/N3/R3 | `agent/audio-app` |
| L3 | Intégration progression et déblocages dans le client | P1 | intégrée | L2/R3/N4 | `agent/progression-app` |
| R6 | Finalisation des écrans du client | P1 | intégrée | R3/N4/L3/V4 | `agent/ecrans-client` |
| D5 | Guide du joueur et FAQ | P2 | intégrée | L1/I2 | `agent/guide-joueur` |
| L4 | Release Linux vérifiée et installation machine vierge | P1 | intégrée | L1/R6/R7/R8 | `agent/release-linux` |
| D7 | Mise à jour de la documentation d'architecture | P2 | intégrée (FreePi) | R5/R6/R7/E7 | `agent/doc-architecture` |
| D8 | Notes de version et CHANGELOG | P2 | intégrée (FreePi) | L4/H6/D5 | `agent/notes-version` |
| P2 | Préparation portage Android (packaging) | P2 | intégrée | — | `agent/android-packaging` |

Une seule tâche marquée « Ghidra exclusif » peut être attribuée à la fois.
Les tâches sans Ghidra (F1/F2, H1, S1) peuvent tourner en parallèle.

## Décisions d'orchestration

- 2026-12-27 : **priorité au câblage `main.rs`** (constat : `main.rs` inchangé depuis C28 le 27/12 13:07 ; 0 appel dans `main.rs` à `PurchaseState`, `CompletionQueue`, `CollectionsState`, `MenuOutcome`, `ExitRequest`, `toggle_goals`, `ClipStack`, `wrap_label`, `world::Target`, `world::bubbles`, `world::draw_card`, `mod ui_levelup`, `mod ui_online_store`). Lot `agent/ui-integration-1` ouvert par l'orchestrateur pour câbler les modules déjà intégrés et rendre les changements visibles. Gel des nouvelles attributions de modules tant que le premier lot visible n'est pas intégré. Reconstruire `target/debug/reborn-app` et `target/release/reborn-app` après chaque intégration.

- 2026-12-27 : **bascule vers le 1:1 par fonctions décodées, UI d'abord**
  (propriétaire). La direction UI Reborn est remplacée comme source de vérité.
  FreePi devient **opérateur Ghidra UI** (C21 : carte des 116 panneaux, sans
  Rust) ; FreeBuff prépare le **socle UI** (C22 : modules par panneau, HUD
  dédié, captures locales) puis implémente les panneaux décodés et intègre.
  Chaque panneau suit : dossier Ghidra local hors dépôt → fiche `research/` →
  module Rust dédié → tests → essai visuel par le propriétaire. Cibler d'abord
  les fonctions UI ; ne pas décompiler les 58 000 fonctions. Si FreePi est
  trop lent sur Ghidra, inverser les rôles pour un lot.
- 2026-12-27 : **file d'attente UI 1:1 pour éviter tout temps mort**.
  FreePi : C21 (carte) → C23 (dossier complet d'un panneau) → dossiers
  suivants. FreeBuff : C22 (socle) → C24 (implémentation du panneau C23) →
  implémentations suivantes. Dès qu'un agent rend son SHA, l'intégrateur
  fusionne, met à jour le suivi et lance immédiatement la tâche suivante de
  la file ; l'autre agent continue. Si FreeBuff finit C22 avant C23, il prend
  une tâche sans Ghidra (captures, revue d'écarts, module préparatoire) sans
  ouvrir le projet Ghidra. Si FreePi finit C23 avant C22, il enchaîne sur le
  dossier du panneau suivant ; FreeBuff implémente C24 dès que C22 est
  intégrée. Un seul agent ouvre Ghidra à la fois.
- 2026-12-26 : **direction UI Reborn** (propriétaire) — le HUD, les menus et
  l'interface sont **reconstruits par nous** à partir des 28 captures du jeu
  original (`screenshots/`, hors Git) : meilleure efficacité et QoL joueur.
  La conformité pixel 1:1 (PC-01/C8) n'est plus bloquante. Lot R12 (design
  system) puis C9 (kit `ui_reborn.rs` + HUD), C10/C11/C12/C13 et C5/C6/C7
  réorientés vers ce kit. Les valeurs de gameplay restent data-driven.
- 2026-12-26 : **un seul agent à la fois sur `crates/reborn-app/src/main.rs`**
  (C1 puis C5/C6/C7, séquentiellement). C2/C3/C4/C8 n'y touchent pas et
  peuvent tourner en parallèle.
- 2026-12-27 : vague parallèle décidée par le propriétaire : **C17 (Codex)**
  refait toute l'UI depuis les 28 captures (écrivain principal de `main.rs`,
  `scene_ui.rs` et des modules UI) ; **C15 (Copilot)** met en place le tutoriel
  dans `ui_tutorial.rs` + câblage minimal additif dans `main.rs` + Ghidra
  exclusif ; **Q4 (FreeBuff)** étend le suivi des tâches de quête dans
  `reborn-core` uniquement ; **R20 (FreePi)** produit la matrice de contrôle
  des captures (outil + docs, sans Rust ni jeu).
- 2026-12-26 : backlog actif = plan V12 (`docs/validation/plan-corrections-1to1.md`),
  découpé en C1..C8. R10 est absorbée par R10b/R11/V12.

- 2026-12-26 : **1 seule session productive à la fois** + l'orchestrateur
  (les 502 serveur apparaissent avec 2 productives) ; parallélisme par
  sous-agents lecture seule dans la session.
- 2026-12-26 : 1 compilation Cargo à la fois, `CARGO_BUILD_JOBS=3`.
- 2026-12-26 : sous-agents réservés aux lectures/analyses/revues.
- 2026-12-26 : accès Ghidra sérialisé (un seul agent à la fois).
- 2026-12-26 : 3 sessions principales simultanées vérifiées (orchestre + `elevage` + `glyphes`), aucune erreur de limite de session ; mais des erreurs `HTTP 502` sont apparues avec 2 productives → une seule désormais.

## Intégrations en attente

| Tâche | Branche | SHA | Revue |
|---|---|---|---|
| — | — | — | — |

## Problèmes / blocages

- Projets Ghidra : `/tmp/ghidra_proj` est volatile ; utiliser les copies
  sauvegardées dans `~/tmp/ghidra_proj_*` (référence `e7`, ~744 Mo) et toujours
  travailler sur une copie privée neuve. Ne jamais modifier les originaux.
- Waydroid est `STOPPED` et `adb devices` est vide (27 déc. 2026) : à démarrer
  avant C18 ; si adb reste indisponible, C18 doit documenter le blocage sans
  inventer de captures ni de mesures.
- G1 : aucune capture avec un emplacement de nurserie occupé ; le sens de
  `flag` et `timer_or_value` reste à confirmer (confiance moyenne).
- Q1 : nom exact de la 2ᵉ monnaie (`reward_b`) non fourni par le code.

## Prochaines actions

Suivre la [file après audit](tasks/ui/README.md). Ne pas relancer SRC04 ni les lots historiques de recherche. Les dix réservations C sont conservées.

## Journal des attributions antérieures

- [File UI C34–C80](tasks/ui/README.md) et [consigne du coordinateur](tasks/ui/COORDINATION.md). Transmettre chaque fiche entière.
- Première vague attribuée sur la base `f30df8c` : C34 (`agent/c34-collections`, rapports seulement), C35 (`agent/ui-c35`, rapports seulement), C36 (`agent/ui-c36`, `ui_reborn.rs`). Modèles à confirmer par le propriétaire. Worktrees créés ; aucun chemin partagé entre les trois.
- Vague 1 intégrée : C34 (FreeBuff, `70846e2`), C35 (FreePi, `4f6104a`), C36 (FreePi-2, `91569ad`) ; C72 (FreePi-1, `7c19198`) intégrée et 6 fiches filles C72-01..C72-06 créées.
- Vague 2 attribuée sur base `0ae416d` : **C37** (FreeBuff, `agent/ui-c37`, `ui_reborn.rs` + `textures.rs`), **C73** (FreePi-1, `agent/ui-c73`, rapport seul), **C74** (FreePi-2, `agent/ui-c74`, rapport seul). Fichiers disjoints.
- C73 intégrée (FreePi-1, `0604cb6`, fusion `638f221`) : 11 identifiants P 92–110 classés (routes distinctes, écrans externes, implémentation absente), sans fiche fille. **C72-01** attribuée à FreePi-1 (`agent/ui-c72-01`, base `638f221`) : module `crates/reborn-app/src/ui_levelup.rs` + note, sans `main.rs` (branchement orchestrateur).
- C74 intégrée (FreePi-2, `054cc64`, fusion `defa7e1`) : `docs/progress/ui-c74.md` + fiche fille `suites/C74-01.md`. Découverte : « sans bras de dessin » ≠ écran vide (rendu possible par les bras génériques de fiches) ; P=31, 50, 54 réellement ouverts ; C74-01 en attente (vérification dynamique, Waydroid/adb requis). **C72-02** attribuée à FreePi-2 (`agent/ui-c72-02`, base `defa7e1`) : module `crates/reborn-app/src/ui_online_store.rs` + note, sans `main.rs`. Correction documentaire `research/64-ui-panneaux.md` à reprendre en lot dédié.
- Écart C35 M8 ouvert : `docs/validation/README.md` §2.2 décrit `compare_captures.py --scenario` au lieu de `playthrough_scenarios.py` (doc/outillage, gravité moyenne). À traiter en fiche fille dédiée.
- Correction documentaire C72 : `research/64-ui-panneaux.md` table P=29 (`165a80c` → `1659f0c`) et compteurs de bras P=3/5/8/11/35/36/80/104 ; à reprendre dans un lot de correction dédié.
- **C37 intégrée** (FreeBuff, `f41e221`, fusion `5077a16`) : typographie (`label_scale`, `fit_label`, `wrap_label`, `replace_missing_glyphs`), `Clip`/`ClipStack`, image contenue centrée, pivots de modules miroirs et teinte de repli corrigés dans `ui_reborn.rs`/`textures.rs` (+10 tests, 139 tests app OK). Non branché dans `main.rs`/`ui_hud.rs` (lot d'intégration orchestrateur) ; rendu réel non visualisé.
- **Déblocage après C37** : C38 attribuée à FreeBuff (`agent/ui-c38`, base `5077a16`) ; C39, C40, C42, C43, C45, C46, C53, C56, C59, C61, C62, C70 passent disponibles (un écrivain par module).
- C38 intégrée (FreeBuff, `3ee3198`, fusion `6980cef`) : `ui_hud.rs` (+479/−74, 16 tests) — hauteurs logiques décodées, plancher typographique 0,55 via C37, XP borné, tiroirs purs `toggle_*`/`close_drawers`, priorité d'actions alignée ; branchements `main.rs` à faire par l'orchestrateur. C72-01 intégrée (FreePi-1, `6731eda`, fusion `67fa256`) : `ui_levelup.rs` (1379 l., 14 tests rustc) + note ; non déclaré dans `main.rs`. C72-02 intégrée (FreePi-2, `45c34e3`, fusion `f833b25`) : `ui_online_store.rs` (1727 l., 17 tests rustc) + note ; non déclaré dans `main.rs`.
- **Vague 3 attribuée** (base `f833b25`) : **C39** à FreeBuff (`agent/ui-c39`, `ui_menu.rs`+`menu.rs`), **C43** à FreePi-1 (`agent/ui-c43`, `ui_completion.rs`), **C40** à FreePi-2 (`agent/ui-c40`, `ui_shop.rs`). Fichiers disjoints. C48 disponible (après C38) ; lots d'intégration `main.rs` en attente (C36/C37/C38/C72-01/C72-02).
- C43 intégrée (FreePi-1, `60746ee`, fusion `2440222`) : `ui_completion.rs` (+673/−34, 8 tests) — modèle `CollectionsState`, `collection_row/rows`, `RewardStatus`, libellés génériques localisés, popup robuste ; branchement `main.rs`/`ui_shop.rs` à faire par l'orchestrateur. **C44** attribuée à FreePi-1 (`agent/ui-c44`, base `2440222`) : même module `ui_completion.rs` (série), file de complétion et récompenses.
- C40 intégrée (FreePi-2, `dbb54ad`, fusion `fde2cb8`) : `ui_shop.rs` (+474/−69, 12 tests). Motifs d'indisponibilité localisés, bouton désactivé corrigé, pagination bornée sans page vide, chevrons d'onglets sans zone de touche si tout tient, libellé de liste vide boutique/inventaire, catégorie ≠ palier de prix. Écarts ouverts documentés : **structure P=13 1:1 non conforme** (2 onglets + grille 2×6 horizontale décodés par C31 vs 9 onglets 3×2 actuels), onglets 2/5 vides faute de table produit→onglet, molette pendant modale, 2 devises au lieu de 3, ligne debug F2. **C41** attribuée à FreePi-2 (`agent/ui-c41`, base `fde2cb8`) : même module `ui_shop.rs` (série), confirmation/achat en monnaie virtuelle.
- C39 intégrée (FreeBuff, `bb2d43a`, fusion `9ce7ae5`) : `ui_menu.rs`/`menu.rs` (+452/−67, 6 tests). `MenuOutcome` (Close/Back/OpenSubpage/Unavailable/ExitClient) sépare fermeture, retour et sortie ; `transition_locked`/`input_ready` bloquent les activations pendant le fondu ; `focus_lost` ; entrée village bloquée tant qu'un panneau est ouvert ; retour à la ligne de l'aide via `wrap_label` C37. Limites : branchements `main.rs` à faire (`ExitRequest`, `focus_lost`, verrou de transition), capture 1:1 non vérifiée, durée de fondu 220 ms de confiance basse. C57 et C58 passent disponibles (même module `ui_menu.rs`, série). **C46** attribuée à FreeBuff (`agent/ui-c46`, base `9ce7ae5`) : nurserie/incubation.
- **Lot Codex C48+C50+C52 attribué** (`agent/ui-c48-c50-c52`, base `8e0cd6a`) : trois fiches sur `scene_ui.rs` en séquence (C48 fiches entités/habitats/améliorations → C50 collecte/indicateurs → C52 projets/bâtiments), changement visuel direct. Fichiers disjoints de C41/C44/C46.
- C44 intégrée (FreePi-1, `4a696f9`, fusion `0691818`) : `ui_completion.rs` (+392/−1, 15 tests). Modèle pur `CompletionQueue` : file de fenêtres, ordre du cœur, récompenses cumulées avec plafond, acquittement, anti-rejeu (`resumed`), notification distincte de l'attribution, `share_target` non consommante ; P=23/37/70 traités. Limites : branchement `main.rs` à faire, persistance « déjà vue » absente du cœur, aucune validation visuelle 1:1. **C53** attribuée à FreePi-1 (`agent/ui-c53`, base `0691818`) : journal des quêtes et guidage.
- C41 intégrée (FreePi-2, `d20fe03`, fusion `74437f9`) : `ui_shop.rs` (+799/−15, 21 tests). Résumé d'achat `PurchaseSummary` (coût/solde/devise/capacité/motif), `PurchaseState` en deux temps avec revalidation prix/devise, annulation, double appui unique, échec d'écriture sans débit, capacité via `Grid::first_free` ; P=43/112 écartés (hors périmètre). Limites : `main.rs` utilise encore `PurchaseConfirm` local (branchement décrit), rendu non visualisé, libellé de capacité de confiance moyenne. **C42** attribuée à FreePi-2 (`agent/ui-c42`, base `74437f9`) ; **C51** devient disponible (scene_ui.rs occupé par le lot Codex).
- Lot Codex C48+C50+C52 intégré (`cfb08c4`, fusion `ad403b4`) : `scene_ui.rs` (+613, 3 notes). Modèle cible/fiche contextuelle et discrétisation de l'inventaire, bulles de collecte triées et geste annulé au mouvement de caméra, projets liés aux tables ; défauts à brancher dans `main.rs` (boucle village, bulles, fiche). 171 tests app rapportés ; aucun rendu comparé. **Nouveau lot Codex `agent/ui-lot-menus-vip` attribué** : C45+C57+C58+C61+C62+C63+C64 (7 fiches, modules `ui_menu.rs`/`menu.rs`, `ui_vip.rs`, `ui_achievements.rs`, `ui_unlocks.rs`), en séquence sur une branche.
- Ne pas confondre la couverture de la carte avec une validation visuelle. Réserver les fichiers avant lancement et vérifier les dépendances dans la file.
- **IC1 intégrée** (Codex-2, `60e4ba0`, fusion `9333906`) : `main.rs` (+1988), `scene_ui.rs`, `ui_hud.rs`, note `ui-integration-1.md`. Câblage C36–C45, C48–C52, C57–C64, modules C72 déclarés ; `cargo test --workspace` 438 OK puis intégration verte ; binaires debug/release reconstruits et `./dev smoke` OK (93 avertissements dead_code). Suites : après C42/C46/C53 (intégrés après la base IC1), prévoir un lot de câblage complémentaire (vente/placement, détails nurserie, `QuestSelection`) ; aucun rendu 1:1 certifié.
- **Lot Codex-3 `agent/ui-lot-monde` attribué** (base `9333906`) : C49 (décors/placement), C51 (extensions/monde), C56 (démarrage/chargement), C65 (carte/communauté/visites) sur `scene_ui.rs` ; C59 (alertes/confirmations) puis C75 (transitions/sons) sur `ui_reborn.rs` ; C55 (tutoriel) sur `ui_tutorial.rs` — 7 fiches en séquence, changement visuel.
- Lot Codex-1 C45+C57+C58+C61+C62+C63+C64 intégré (`273dd8f`, fusion `6777b0c`) : preferences/langue, reader pages, éditeur de nom, calendrier/événements, VIP/TVA, IAP simulé hors ligne, succès/déblocages. 200 tests app rapportés, 1 ignoré ; API et branchements détaillés dans les 7 notes.
- C5 est clôturée sans fusion. Conserver la branche de C18 pour revue.

## Historique des vagues précédentes

1. Vague en cours (27 déc. 2026) : **C17** (Codex, refonte UI depuis les
   captures), **C15** (Copilot, tutoriel + Ghidra exclusif), **Q4** (FreeBuff,
   suivi des tâches de quête dans le moteur), **R20** (FreePi, matrice de
   contrôle des captures). Intégrer ensuite C17, C15, Q4 et R20, puis reprendre
   la file UI : C16, C5, C6, C7 **un à un** ; C12 après C7 ; V13 en dernier.
   C15 est intégrée (`be22dca`, fusion `c89a1f6`), Q4 est intégrée
   (`0b1d7b6`, fusion `af2cfcc`) et **C17** est intégrée (`b367088`, fusion
   `99696e0`). **C5** (menu pause, options, langue, aide, crédits) est
   attribuée à **Copilot** (`agent/menu-pause`) en module autonome
   `ui_pause.rs` + câblage minimal additif dans `main.rs` ; Copilot s'est
   arrêté sans crédit, le WIP est conservé (`d7df2a5`) et repris par
   l'orchestrateur. **C6** (VIP, IAP, bonus quotidien, événements) est
   attribuée à **FreeBuff** (`agent/vip-evenements`) en module autonome
   `ui_vip.rs` + câblage minimal additif dans `main.rs` + `reborn-core`/
   `reborn-formats`, en concurrence avec C5. **R20** est intégrée (`bb6c19a`,
   fusion `d805a21`). **C18** est attribuée à **Codex** (`agent/hud-original-adb`) :
   captures adb du vrai jeu original + HUD exact dans `ui_reborn.rs`/`main.rs`/
   `scene_ui.rs`/`textures.rs`, Waydroid/adb à démarrer avant lancement
   (actuellement `STOPPED`). **R21** est attribuée à **FreePi**
   (`agent/mesure-hud`) : outil de mesure du HUD captures (docs/tools seulement),
   en support de C18. **C18** est arrêtée par le propriétaire après constat de
   l'absence d'adb (note conservée dans `agent/hud-original-adb`, `5d3e3f2`).
   **C19** est intégrée (Codex, `fefc81d`, fusion `25a1293`) : spécification
   `research/63-hud-code.md`, 16 tranches UI décompilées et 8 callbacks
   indirects recréés ; aucun code client modifié. **C20** est intégrée
   (Codex, `c7a99eb`, fusion `5a6abc9`) : ombre des textes, nom tronqué à
   7 unités, XP découpé avec pourcentage, GOALS/STUFF localisés, cinq actions
   avec les clés C19 et zones cliquables élargies ; Social reste mappé sur
   Succès (C12). Vérifié sur Xvnc avec captures locales ; suite locale verte
   (100 tests app, 142 tests Python). **C6** est intégrée
   (`41e39db`, fusion `634ec4a` + correction test R20 `82c044b`), suite locale
   verte (94 tests app, 142 tests Python). **R21** est arrêtée par FreePi
   (contexte épuisé, aucun fichier produit) ; reprise possible en lot plus
   court. R19 est clôturée en l'état : `adb shell` a encore expiré pendant la
   reprise ; reprise possible des captures si adb redevient fiable.
3. Canvas UI (décision R12) : positions exprimées en % de la zone utile
   mesurée sur les captures 1168×730 ; layout testé en 1280×720 et 938×522.
4. **C8** (références originales) : non bloquante (PC-01 remplacé par UI Reborn),
   en cours avec Copilot via adb ; voir `research/59-captures-animations.md`.
5. R16 intégrée : `research/59-captures-animations.md` sert de référence
   pour C14 (dialogues/intro), C15 (tutoriel) et C16 (animations de déblocage).
