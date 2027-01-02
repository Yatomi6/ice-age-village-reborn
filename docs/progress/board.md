# Tableau de bord — reconstruction 1:1

**2 janvier 2027 · soirée.** **31 points** signalés par le propriétaire, un
dossier chacun dans [`docs/problemes/`](../problemes/README.md) (texte + champs
à compléter + emplacements des captures original / actuel hors dépôt). Audit
des valeurs sans source : [`non-source.md`](non-source.md).

**2 janvier 2027 · Kung Fu Scrat** intégré (`a9fa37d`) : écran d'accueil
`19_048`, partie jouable, jetons (3ᵉ solde), panneau P6 ; inconnues U120–U126.

**2 janvier 2027 · passe codex 283** (`22f7ab4`) : amas (animations de gain,
gland rare), cartes et repères, navire, transition niveau 11, zoom Wayland.

**2 janvier 2027 · 2ᵉ passe des correctifs** : T (zoom 1,2), V (−10 px),
Y (−24 px), X/Q/R validés, P (cache CDN restauré), U (échelle 0,5).

**2 janvier 2027 · [Transitions des niveaux 11, 43 et 50](codex-grands-contenus.md).**
P3, panoramiques, bascule de décor et répliques P55 intégrés.
Contrôle graphique sur cache privé, comparaison à l'original et essai
propriétaire en attente (U105, U110, U111 et U118).

**30 décembre · Tranche 1 ouverte après essai propriétaire.**
[Reprise](reprise-tranche-1.md) · [16 écarts à vérifier](ecarts-tutoriel.md) · [Prompt](../prompts/relais-tutoriel.md)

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
| 1 | **Démarrage** — *close le 31 décembre, sauf 3 points ouverts* : **dialogue de Sid** (Codex), **police des catégories** de la boutique, **Manny/Sid du mauvais côté** | (passation : [`reprise-tranche-1.md`](reprise-tranche-1.md)) : lancement → écran(s) de chargement → écran titre → entrée dans le village | [Import APK et reprise vérifiés](../import.md), logo validé, P55, langue, facteur portrait, six répliques parcourues en 1280 × 720, portrait droit corrigé. [Diagnostic jusqu’à la consigne Habitat](../../research/79-hud-habitat.md) parcouru (neige, attente, zoom, cas 0 `006faf54`). Le HUD complet est absent de cet état dans l'original aussi. Cible tactile P55 décodée ; flèche animée ; parcours P55 → attente/zoom → HUD cas 0, clics STUFF puis Shop vérifiés (étapes 1/2). [P19 et placement proposés](../../research/81-marche-placement.md) avec [confirmation immobile en diagnostic](../../research/85-effets.md), sans sauvegarde. [P19 corrigé](../../research/83-p19.md), [deuxième dialogue isolé](../../research/84-suite-dialogue.md). Captures de la version modifiée jusqu’à la nurserie, économie exclue. [Consigne Animal](../../research/86-consigne-animal.md) affichée en diagnostic. [Deux occupants et achat P6](../../research/87-selection-compagnon.md) parcourus en diagnostic. [Menu, effets et orientation](../../research/88-p6.md) vérifiés sur le client en 955 × 522. [P19](../../research/89-carte.md) affiche le titre, le nom et l’image de la première carte. [Prix et information](../../research/90-prix.md) visibles en diagnostic. [Raccords](../../research/91-raccords.md), [berges](../../research/91-couches.md) et [caméra](../../research/91-camera.md) contrôlés à 955 × 522. [Cadre et catégorie P19](../../research/92-boutique.md) contrôlés. Restent les autres cartes, la position proposée, le complément de P6, le rivage au zoom, l’apparition dès le clic, les [marcheurs](../../research/92-marcheurs.md), le niveau 2, déclencheur du dialogue et suite. **30 déc. (soir)** : cadenas *Amis* et nurserie vide **validés par le propriétaire**. P19 : les six libellés dont l'affectation aux fiches 84 à 89 était supposée ont été **retirés** ; seule la catégorie courante (fiche 173, `005a1b2c`) est de nouveau dessinée. Catégories visibles, ordre, sélection et défilement à établir ([103](../../research/103-boutique-refonte.md)). [Soldes](../../research/98-soldes.md), [marqueur](../../research/98-marqueur.md) et [verso](../../research/98-b6.md) contrôlés sur le paresseux en FR et EN.  **31 déc.** : 26 lots intégrés — démarrage (chargement, lancement « première fois »), HUD (visibilité par étape, barre du haut, capture hors écran), **montée de niveau validée**, ombres des oiseaux, timer + pastille de l'attraction, pastille de récolte à −118, décorations, flèche orange et nom du bébé, nurserie (clic, P30, finition 1 gland), éclosion, réplique de Sid. Confiés à Codex : [problèmes](problemes-codex.md) (dialogue de Sid, barre du HUD, B4, B7, renommage). Restent H3, police des catégories, Manny/Sid. **2 janv. 2027** : corrigés — C (amas de neige MVP), E (zone et bulles de bonus au déplacement), 13 (fenêtre de Sid), 15 (voile P24/P8), O (panneau de renommage) ; [liste](problemes-ouverts.md), notes de relais, essai propriétaire en attente. | U014, U015, U024, U025, U027, U028, U029, U030, U031, U032, U033, U037, U099–U104 |
| 2 | **Village à l'image** : terrain accessible/inaccessible, caméra initiale, HUD (barre XP, statue, VIP, badge quêtes) | à décoder | U003, U005, U006 |
| 3 | **Interactions du monde** : glisser/zoom, clic sur entité → fiche, petits animaux, indicateurs de collecte | à décoder | U001, U002, U004 |
| 4 | **Quêtes** : compteur exact, dépliage de l'onglet, dialogues | à décoder | U006, U038 ; sous-tranche P8/GO documentée et implémentée, comparaison originale/essai propriétaire encore requis (`codex-quetes-pnj.md`) |
| 5 | **Boutique** : catégories réelles, listes animaux/attractions, prix, achat | à décoder | U007, U008 |
| 6 | **Inventaire et collections** | à décoder | U009 |
| 7 | **Nurserie** | à décoder | U010 |
| 8 | **Succès, déblocages, complétion** | à décoder | U011 |
| 9 | **VIP, offres et événements** | à décoder | U012 |
| 10 | **Paramètres et langues** | à décoder | U013 |
| 11 | **Boucle de jeu** : économie, production, timers, sauvegarde (une fois les écrans précédents sourcés) | à décoder | U016–U020 |
| 12 | **Dino World** : entrée/sortie, scène jungle, catalogue et état par monde | à décoder | U091–U094 |

Pour les exports Ghidra, voir le [guide des appels, arguments et écritures de champs](tranche-1-sonde.md).

## Garde-fous de livraison

| Contrôle | Commande | Statut |
|---|---|---|
| Build, tests, Clippy, garde Git, liens, tests Python | `./dev check` | actif en CI |
| Test graphique synthétique (Xvfb) | `xvfb-run -a ./dev smoke` | actif en CI |
| Dump des fonctions décompilées et catalogue | `python3 tools/cases.py --stats` | `~/tmp/reborn-exports/all.txt`, 20 233 fonctions |
| Résumés et correspondance adresses → code | `python3 tools/correspondance.py --stats` | 3 513 résumés, 1 447 adresses |
