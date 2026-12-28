# 44 — Référentiel de conformité des écrans et checklist de validation (V4)

Note V4 du 26 décembre 2026, branche `agent/checklist-ecrans`, base
`63cb4d9`. Aucun nouvel asset ni nouvelle mesure : ce document organise les
résultats de [30-interface-1to1.md](30-interface-1to1.md),
[35-validation-1to1.md](35-validation-1to1.md),
[36-campagne-captures.md](36-campagne-captures.md),
[41-audio-banques.md](41-audio-banques.md) et des notes d'intégration en un
référentiel de validation par écran, utilisable après R3.

Livrables :

- [docs/validation/README.md](../docs/archive/validation/README.md) : méthode,
  statut des écrans, protocole H2, nommage local, règles de conformité ;
- onze checklists par écran dans `docs/validation/` :
  `01-titre-chargement.md`, `02-hud-village.md`, `03-boutique.md`,
  `04-quetes.md`, `05-nurserie.md`, `06-collections.md`,
  `07-succes.md`, `08-menu-aide.md`, `09-vip-iap-evenements.md`,
  `10-statut-village.md`, `11-mini-jeux.md` ;
- cette note ;
- `docs/progress/checklist-ecrans.md`.

## 1. Inventaire des écrans attendus

Regroupement par familles de clés `.LANG` et non par ID de panneau : la
correspondance ID de panneau (`6`, `7`, `0x2f`, `0x55`, `0x56`, `0x67`,
`0x6d`, `0x4e`, `0x0c`/`0x12`, `0x59`) ↔ nom d'écran reste non établie
(recherche/30 §9.2, confiance basse). Confiance élevée sur l'existence des
familles de clés (fichiers `.LANG` relus, recherche/30 §4).

| Famille d'écran | Fichier de checklist | Clés `.LANG` principales | Tables | Statut client (base `63cb4d9`) |
|---|---|---|---|---|
| Titre, chargement | `01-titre-chargement.md` | `SNS_Game_Title`, `MainContinue`, `MainMiscLoading` | — | titre implémenté, capture V3 |
| HUD village, placement, popups | `02-hud-village.md` | `MessageHUD_*` | `21_001`, `21_002`, `21_004`, `21_013` | partiel, capture V3, référence 938×522 |
| Boutique / Stuff | `03-boutique.md` | `Mainstore_category_*` | `21_002`, `21_001`, `21_003`, `21_019` | panneau latéral seul |
| Quêtes, tutoriels | `04-quetes.md` | `Quest*`, `TutorialsTutorial*` | `21_004`, `IceAgeQuestStatuses` | bandeau OBJECTIFS seul |
| Nurserie | `05-nurserie.md` | `MessageBreedingMenu_*` | `21_001`, `IceAgeBreeding` | absent |
| Collections | `06-collections.md` | `MessageCollection_*`, `Collection_*` | `21_012`, `21_005` | implémenté, capture V3 |
| Succès | `07-succes.md` | `Achievement_*` | `21_005`, `21_007`/`21_008` | implémenté, capture V3 |
| Menu, options, aide, crédits, contact | `08-menu-aide.md` | `Main*`, `MainHelp_*`, `MainCredits_*`, `Contact_*` | `21_026`, `21_021`, `21_027` | titre seulement |
| VIP, IAP, bonus quotidien, événements | `09-vip-iap-evenements.md` | `VIP_*`, `MessageIAP_*`, `MessageDaily*`, `MainComm*` | `21_022`–`21_025`, `21_014`, `21_016`, `21_017`, `IceAgeDailyBonus` | absent |
| Statut/nom du village, social | `10-statut-village.md` | `MessageVillageStatus_*`, `MessageVillageName_*` | `IceAgeVillage`, `IceAgeMap` | absent |
| Mini-jeux, Dino World, loterie | `11-mini-jeux.md` | `Minigame_*`, `Lottery_*` | `21_018`, `21_020` | superposé `M` (2 jeux) |

Sons transverses : `sfx_ui_open`, `sfx_ui_close`, `sfx_ui_back`,
`sfx_ui_snap`, `sfx_ui_select`, `sfx_ui_confirm`, `sfx_ui_denied`
(recherche/30 §7, confiance élevée sur les xréfs, moyenne sur chaque
contexte) ; musique `m_title` sur les panneaux `0x0c`/`0x12` (`FUN_004bcc38`,
confiance élevée sur l'appel).

## 2. Structure d'une checklist

Chaque fichier `docs/validation/NN-*.md` suit le même ordre et peut être
coché sans relire la recherche :

1. **Écrans attendus** ;
2. **Éléments d'interface** (boîtes mesurées quand elles existent, ex.
   recherche/30 §5 pour le HUD) ;
3. **Clés `.LANG`** avec section et confiance ;
4. **Tables et sons** avec provenance (xréf ou fonction Ghidra) ;
5. **Transitions** (son, durée, pile de retour) ;
6. **Actions de test** (touche ou action → effet attendu) ;
7. **Scénario H2** (extrait JSON à copier dans `~/iav-validation/suite.json`,
   chemins locaux hors dépôt) ;
8. **Critères de réussite** (seuil strict, libellés, sons, écarts V3) ;
9. **Limites et points à confirmer**.

## 3. Méthode de capture et de comparaison (harnais H2)

Reprise de recherche/35 et recherche/36, sans changement d'outil :

- Outil : `tools/playthrough_scenarios.py` (stdlib, lecture seule sur les
  PNG, rapport JSON déterministe, codes 0/1/2).
- Une paire = même résolution, même version APK, même langue, même
  sauvegarde, même instant (≥ 0,5 s après l'action), sans
  redimensionnement ni bordure de compositeur.
- Résolution de référence à figer : 938×522 (captures Android existantes)
  **ou** 1280×720 (fenêtre native actuelle du client) ; ne jamais comparer
  les deux directement (cause des deux `fail size mismatch` de V3).
- Seuils de départ : `threshold = 0`, `max_diff_ratio = 0`. Relâchement
  uniquement avec justification archivée ; un écart de dimensions reste un
  `fail`.
- Zones animées (village, bulles, arbres) : `crop` sur une zone fixe ou état
  figé (profil vide, caméra fixe).
- Archives locales hors Git dans `~/iav-validation/` (captures, manifeste,
  rapport, diffs, journal, SHA).
- Non-régression : rejouer le même manifeste après chaque changement de
  rendu ; tout `pass` → `fail`/`error` est une régression.

## 4. Écarts connus à traiter par les checklists (issus de V3)

| Priorité | Écart V3 | Checklists concernées |
|---|---|---|
| P0 | Aucune paire original/Reborn à la même résolution | toutes |
| P0 | Formes/fonds de remplacement (titre, HUD, boutons, icônes) | 01, 02, 03, 06, 07 |
| P0 | Nurserie, mini-jeux complets, quêtes et boutique complètes absents | 03, 04, 05, 09, 10, 11 |
| P1 | Débordement/chevauchement de la barre basse et des panneaux | 02, 03, 06, 07 |
| P2 | Accents/glyphes manquants (`1_000`), libellés de diagnostic | 02, 06, 07 |

## 5. Limites

- Le référentiel s'appuie sur des mesures de capture et des xréfs ; il ne
  remplace pas les constantes natives et les timings du bloc UI non
  décompilé (recherche/30 §2, §9).
- Les positions/tailles HUD restent à ±2 px (mesures 938×522) et le client
  les projette par axe (`sx` ≠ `sy` si ratio différent) : un écart de ratio
  est un écart de rendu à documenter.
- Aucun scénario n'a été capturé ni comparé dans cette tâche : seules les
  captures V3 et les références 938×522 existantes sont citées. Les seuils et
  scores restent à mesurer après R3.
- Les checklists des écrans absents sont des plans de test actionnables, pas
  des constats de non-conformité.
- Aucun asset, texte, son, sauvegarde ou capture n'a été ajouté au dépôt ;
  le garde-fou `tools/infra/guard.py` est exécuté par `./dev agent check`.
