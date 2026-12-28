# C35 — Références et scénarios reproductibles

- **Tâche** : C35, branche `agent/ui-c35`.
- **Base Git** : `f30df8cd789a6c2cac31f99da3fdc7a97e766981` (main propre,
  `128df01` hors périmètre).
- **Périmètre écrit** : `docs/progress/ui-c35.md` uniquement. Aucun changement
  du client, des outils, des manifestes ou des fiches. Captures et images
  synthétiques conservées hors dépôt dans `/tmp/c35-synth/`.
- **Prérequis vérifiés sur la base réelle** :
  - C21 : commit `3c17d55` (`2dbde72`, `79f7cc1`, `b8748be`) —
    `research/64-ui-panneaux.md`, `docs/progress/cartographie-ui.md` et
    scripts `tools/ghidra/` présents.
  - C29 : commits `0b4cb7c` et `60aee60` — `docs/progress/mesures-hud-captures.md`
    et `research/69-hud-mesures-captures.md` présents.
  - C30 : commits `1dcf915` et `949e295` — `docs/progress/p12-controle.md`
    présent, tests P=12 rapportés verts (112 tests `reborn-app`).
- **Vérification orchestration** : `git status --short` vide au départ ;
  `./dev agent conflicts --mine` → `0 shared path(s)`.

## 1. Décisions

- Le contrôle porte sur les **outils existants sans modification** :
  `tools/ui_capture_matrix.py`, `tools/compare_captures.py`,
  `tools/playthrough_scenarios.py`, et leurs tests synthétiques.
- Les captures originales restent lues en lecture seule depuis
  `/home/yatomi/code/perso/ice-age-village-reborn/screenshots/`.
  Aucune image n'est copiée dans Git.
- Les images de recette sont **synthétiques** (PNG 64×32 et 128×64 générés par
  `compare_captures.write_png` dans `/tmp/c35-synth/`). Elles prouvent le
  comportement des outils, pas la conformité visuelle du client.
- Aucun essai graphique du client n'a été lancé : le verdict 1:1 reste borné
  par les références disponibles et les états non observables.
- Les numéros `P` de C21 sont des identifiants d'audit Ghidra ; ils ne sont
  pas assimilés à l'énumération Rust `Panel` (`main.rs:1368`).

## 2. Cas de recette obligatoires (outils sur images synthétiques)

| Cas | Chemin d'accès | État initial | Action | Résultat attendu | Observé | Source | Confiance | Verdict | Test reproductible |
|---|---|---|---|---|---|---|---|---|---|
| M1a Référence absente (paire) | `tools/compare_captures.py` | `/tmp/c35-synth/missing.png` absent | comparer `missing.png` à `identity.png`, `--threshold 0` | erreur explicite, code 2, pas de faux `pass` | `{"error":"[Errno 2] No such file or directory: '/tmp/c35-synth/missing.png'","status":"error"}`, code 2 | code `compare_captures.py:run_pair/report/main` | élevée | **vérifié** | `python3 tools/compare_captures.py /tmp/c35-synth/missing.png /tmp/c35-synth/identity.png --threshold 0` |
| M1b Référence absente (scénario) | `tools/compare_captures.py --scenario` | manifeste `scenario_absent.json` pointant `missing.png` | lancer le scénario | étape `error`, code 2 | `steps[0].status="error"`, code 2 | idem | élevée | **vérifié** | `python3 tools/compare_captures.py --scenario /tmp/c35-synth/scenario_absent.json` |
| M1c Référence absente (matrice) | `tools/ui_capture_matrix.py` | dossier synthétique `/tmp/c35-synth/absent` inexistant | lancer `--strict` | dossier absent, 0/28, code 2 | `exists=False`, 28 manquantes, code 2 | `ui_capture_matrix.py:scan_captures/main` | élevée | **vérifié** | `python3 tools/ui_capture_matrix.py /tmp/c35-synth/absent --strict` |
| M1d Capture manquante dans un dossier existant | `tools/ui_capture_matrix.py` | 27/28 fichiers synthétiques vides | retirer la capture #14, lancer `--strict` | `complete=False`, #14 manquante, code 1 | `matched=27`, `missing=["screenshot-2026-12-26_22-06-15-1-default.png"]`, code 1 | idem | élevée | **vérifié** | voir §3 |
| M2 Décalage volontaire de 1 px | `tools/compare_captures.py` | image 64×32 bleue, marqueur blanc 2×2 en x=10 ; variante x=11 | comparer `--threshold 0 --diff` | échec, pixels divergents localisés | `diff_pixels=4`, `max_diff=235`, `diff_ratio=0.00195`, `status=fail`, code 1 ; PNG de diff : 4 pixels rouges | code `compare` et `run_pair` | élevée | **vérifié** | `python3 tools/compare_captures.py /tmp/c35-synth/orig.png /tmp/c35-synth/shift1.png --threshold 0 --diff /tmp/c35-synth/diff_shift.png` |
| M3 Changement de résolution | `tools/compare_captures.py` | 64×32 contre même scène agrandie 2× en 128×64 | comparer `--threshold 0` | échec de type dimensions, pas comparaison pixel à pixel | `status=fail`, `error="size mismatch"`, `original=[64,32]`, `reborn=[128,64]`, code 1 | code `run_pair` | élevée | **vérifié** | `python3 tools/compare_captures.py /tmp/c35-synth/orig.png /tmp/c35-synth/res2x.png --threshold 0` |
| M4 Identité exacte (témoin) | `tools/compare_captures.py` | même image des deux côtés | comparer `--threshold 0` | `pass`, code 0, MAE 0 | `diff_pixels=0`, `max_diff=0`, `psnr="inf"`, code 0 | code `run_pair` | élevée | **vérifié** | `python3 tools/compare_captures.py /tmp/c35-synth/orig.png /tmp/c35-synth/identity.png --threshold 0` |
| M5 Inventaire complet synthétique | `tools/ui_capture_matrix.py` | 28 fichiers vides aux noms attendus | lancer `--strict --json` | 28/28 appariées, `complete=True`, code 0 | `matched=28`, `complete=True`, code 0 | code `scan_captures/build_report` | élevée | **vérifié** | voir §3 |
| M6 Inventaire réel hors dépôt | `tools/ui_capture_matrix.py` | 28 PNG réels (1168×730) dans le dossier hors dépôt | lancer `--json` | 28/28, aucun nom inattendu | `png=28`, `matched=28`, `missing=[]`, `extra=[]`, `unexpected=[]` ; statuts : 9 couverts, 12 partiels, 7 non couverts | `inventaire-captures.md` + outil | élevée sur la présence, moyenne sur la couverture | **vérifié** (présence) / **à confirmer** (couverture client) | `python3 tools/ui_capture_matrix.py --json /tmp/c35-matrix.json` |
| M7 Absence d'étirement d'une référence manquante | `tools/compare_captures.py` + `docs/validation/README.md` | pas de capture originale 1280×720 ou 938×522 dans le dossier fourni | comparer une capture 1168×730 à une image d'une autre résolution | refus par `size mismatch`, aucun redimensionnement implicite | comportement M3 ; aucune mise à l'échelle automatique | code `read_png/run_pair` | élevée | **vérifié** pour l'outil | M3 |
| M8 Cohérence documentation harnais | `docs/validation/README.md` §2.2 vs `tools/compare_captures.py` | usage documenté avec `defaults`/`crop` et `--diff` | tenter `--scenario ... --diff` | la documentation vise le manifeste `playthrough_scenarios.py`, pas `compare_captures.py --scenario` | `--scenario excludes positional images and --diff`, code 2 ; `playthrough_scenarios.py` gère `defaults`, `profiles`, `crop` | `compare_captures.py:parse_args`, `playthrough_scenarios.py:load_manifest` | élevée | **différent** (documentation à préciser) | voir §3 |

**Écart M8** — reproduction minimale : `python3 tools/compare_captures.py
--scenario manifest.json --diff out.png` → code 2. Attendu d'après
`docs/validation/README.md` §2.2 : commande unique de scénario avec réglages
par défaut et crop. Observé : `compare_captures.py --scenario` attend une
liste JSON sans `defaults` et refuse `--diff` ; le manifeste documenté
(`defaults` + `scenarios`) doit être passé à `tools/playthrough_scenarios.py`.
Gravité : **moyenne** (documentation/outillage, aucun impact client).
Fichier responsable : `docs/validation/README.md` §2.2 (ou l'outil si l'API
doit être unifiée). Non modifié dans C35 (périmètre interdit).

## 3. Commandes réellement lancées et preuves

Toutes les commandes Python de test sont préfixées par
`bash tools/agent.sh env` ; le dossier de travail synthétique est
`/tmp/c35-synth/` (hors dépôt).

```bash
# Génération des PNG synthétiques 64x32, variante décalée de 1 px,
# variante 128x64 et manifestes (script Python local, hors dépôt).
bash tools/agent.sh env python3 tools/compare_captures.py \
  /tmp/c35-synth/orig.png /tmp/c35-synth/identity.png --threshold 0
# -> status=pass, diff_pixels=0, max_diff=0, psnr="inf", rc=0

bash tools/agent.sh env python3 tools/compare_captures.py \
  /tmp/c35-synth/orig.png /tmp/c35-synth/shift1.png --threshold 0 \
  --diff /tmp/c35-synth/diff_shift.png
# -> status=fail, diff_pixels=4, max_diff=235, diff_ratio=0.00195, rc=1
# -> diff_shift.png : 4 pixels rouges (64x32), vérifié par read_png

bash tools/agent.sh env python3 tools/compare_captures.py \
  /tmp/c35-synth/orig.png /tmp/c35-synth/res2x.png --threshold 0
# -> status=fail, error="size mismatch", original=[64,32], reborn=[128,64], rc=1

bash tools/agent.sh env python3 tools/compare_captures.py \
  /tmp/c35-synth/missing.png /tmp/c35-synth/identity.png --threshold 0
# -> status=error, No such file or directory, rc=2

bash tools/agent.sh env python3 tools/compare_captures.py \
  --scenario /tmp/c35-synth/scenario_absent.json
# -> status=error, steps[0].status=error, rc=2

bash tools/agent.sh env python3 tools/ui_capture_matrix.py --list-captures
# -> 28 lignes, rc=0

bash tools/agent.sh env python3 tools/ui_capture_matrix.py \
  --json /tmp/c35-matrix.json
# -> 28/28 appariées, 0 manquante, 0 en trop, 0 inattendue, rc=0
# -> summary.statuses : couvert 9, partiel 12, non couvert 7
# -> uncovered_screens : 11 (non couvert 3, à confirmer 8)

bash tools/agent.sh env python3 tools/ui_capture_matrix.py \
  /tmp/c35-synth/caps --strict --json /tmp/c35-synth/m28.json
# -> rc=0 sur 28 fichiers synthétiques vides

# puis suppression de la capture #14
bash tools/agent.sh env python3 tools/ui_capture_matrix.py \
  /tmp/c35-synth/caps --strict --json /tmp/c35-synth/m27.json
# -> 27/28, missing=#14, complete=False, rc=1

bash tools/agent.sh env python3 tools/ui_capture_matrix.py \
  /tmp/c35-synth/absent --strict --json /tmp/c35-synth/missingdir.json
# -> exists=False, 28 manquantes, rc=2

bash tools/agent.sh env python3 -m unittest \
  tools.test_infra_capture_matrix tools.test_infra_compare
# -> Ran 37 tests, OK
```

Aucune image synthétique ni sortie JSON n'a été ajoutée au dépôt.

## 4. Rapprochement des 28 captures ↔ client

Matrice complète reproductible :
`bash tools/agent.sh env python3 tools/ui_capture_matrix.py --md /tmp/c35-matrix.md`.
Synthèse (statut de l'outil au 27 décembre 2026, à revérifier après C36/C37) :

| # | Écran | Statut | Écart principal / état sans preuve |
|---|---|---|---|
| 1 | Village hiver | partiel | pastilles de collecte (`MainCollectButton*`) absentes ; états survol/appui non testés |
| 2 | Village + fiche bâtiment | non couvert | popup contexte bâtiment absent |
| 3 | Village + tiroir gauche | non couvert | tiroir latéral absent |
| 4 | Quête « GLORIOUS FOOD » | partiel | bouton Skip masqué (`SKIP_PRICE` non décodé) |
| 5 | Village hiver (variante) | partiel | même limite que #1 |
| 6 | STUFF → nouvel onglet | couvert | comparaison pixel 1:1 non faite |
| 7 | STUFF → Decorations | couvert | comparaison pixel 1:1 non faite |
| 8 | STUFF → Friends | partiel | prix en cœur non géré |
| 9 | STUFF → Animals | couvert | comparaison pixel 1:1 non faite |
| 10 | Nurserie 3 nids | partiel | compteur « Families Completed » affiché `-` |
| 11 | Nurserie 2 nids + verrou | partiel | même limite que #10 |
| 12 | Nurserie œuf en cours | couvert | états temporels non vérifiés |
| 13 | Nurserie bébé prêt | couvert | états temporels non vérifiés |
| 14 | Mini-jeu d'éclosion | non couvert | 3 œufs/barre absents du terrain générique |
| 15 | Inventaire | couvert | comparaison pixel 1:1 non faite |
| 16 | Collections | couvert | comparaison pixel 1:1 non faite |
| 17 | VIP Platinum | partiel | page texte simple, gabarit violet/or en attente |
| 18 | Boutique pièces IAP | non couvert | écran IAP absent |
| 19 | Boutique glands IAP | non couvert | écran IAP absent |
| 20 | Chargement jungle | partiel | tip et barre de progression absents |
| 21 | Village jungle/savane | partiel | même limite que #1 ; C29 signale #21 comme composite 16 bits hors format 1168×730 |
| 22 | Dialogue quête étape 1 | couvert | comparaison pixel 1:1 non faite |
| 23 | Dialogue quête étape 2 | partiel | bouton Skip masqué |
| 24 | Confirmation destination | couvert | états annulation non testés |
| 25 | Chargement glace | partiel | même limite que #20 |
| 26 | Popup jeu Kung Fu Scrat | non couvert | popup contexte absent |
| 27 | Menu mini-jeu | partiel | bouton Play inactif, coût `?` |
| 28 | Carte du monde | non couvert | écran absent (C12 bloquée) |

La matrice liste aussi **11 écrans hors captures** : menu/options/aide
(`à confirmer`), succès (`à confirmer`), déblocages (`à confirmer`), statut du
village (`à confirmer`), événements/bonus (`à confirmer`), nom du village
(`non couvert`), social complet (`non couvert`), tutoriel (`non couvert`),
détail/confirmation boutique (`à confirmer`), résultat/pause mini-jeu
(`à confirmer`), survol/appui/focus/transitions (`à confirmer`).

## 5. Rapprochement des onze fiches de validation

| Fiche | Écrans | Preuve disponible | Preuve manquante / état sans preuve | Verdict |
|---|---|---|---|---|
| `01-titre-chargement.md` | Titre, chargement, Continuer | V9 : glyphes sains, fond titre approximatif | aucune capture originale ; logo, chargement/téléchargement absents ; fondu 0,22 s non mesuré | **différent / bloqué références** |
| `02-hud-village.md` | HUD, placement, bulles, popups | V9 H2 938×522 fail (~97 % de pixels divergents) ; C29 mesures 1168×730 | pas de paire 1:1 à résolution identique ; bulles, placement, sons et états interactifs non vérifiés | **différent** |
| `03-boutique.md` | STUFF, catégories, achat, vente | captures #6–#9 couvertes/partielles par la matrice | détail, confirmation d'achat, prix en cœur, comparaison native non vérifiés | **partiel / à confirmer** |
| `04-quetes.md` | Objectifs, détail, tutoriels | captures #4, #22, #23, #24 | Skip masqué, transitions et son non vérifiés | **partiel** |
| `05-nurserie.md` | Nurserie, éclosion, familles | captures #10–#13 | compteur familles `-`, mini-jeu d'éclosion (#14) absent, états temporels non testés | **partiel / non couvert** |
| `06-collections.md` | Collections, récompense, partage | capture #16, tests client | comparaison native, partage, états vides/erreur non vérifiés | **couvert code / non vérifié 1:1** |
| `07-succes.md` | Succès, popup | V8 ; panneau client | aucune capture originale ; mise en page non comparable | **à confirmer** |
| `08-menu-aide.md` | Menu, options, langue, aide, crédits, contact | V11 (R9) : aide/menu ouverts au clavier/souris | aucune capture originale 1:1 ; R9 est un écran de remplacement | **différent** |
| `09-vip-iap-evenements.md` | VIP, IAP, bonus, événements | C6/V8/V11 côté client | écrans IAP #18/#19 absents ; VIP texte simple ; aucune capture originale IAP | **partiel / non couvert** |
| `10-statut-village.md` | Statut, nom du village, social | V11 côté client | aucune capture originale ; carte/social #28 absent | **non couvert / à confirmer** |
| `11-mini-jeux.md` | Mini-jeux, Dino World, loterie | captures #27 partielle ; menu `M` V10 | #14 absent ; partie réelle non vérifiée à 1:1 ; aucune capture originale de manche | **partiel / à confirmer** |

## 6. Protocole reproductible proposé (sans référence inventée)

1. Figer résolution, langue (`.LANG` EN/FR), progression, instant et caméra ;
   archiver hors dépôt dans un dossier privé.
2. Capturer l'original et le client à **résolution native identique** :
   1280×720, 938×522 ou format large, sans redimensionner une référence
   absente. Une différence de dimensions est un `fail` (`size mismatch`).
3. Stabiliser les animations (≥ 0,5 s) ou recadrer une zone fixe justifiée.
4. Comparer avec `tools/compare_captures.py` (paire) ou
   `tools/playthrough_scenarios.py` (manifeste `defaults`/`profiles`/`crop`),
   seuils de départ `threshold=0`, `max_diff_ratio=0` ; relâcher seulement
   avec justification archivée.
5. Consigner par cas : chemin, état initial, action, attendu, observé, source,
   confiance, verdict et test reproductible ; pour tout écart, donner pixels,
   repro minimale, gravité et fichier responsable.
6. Rejouer le même manifeste après chaque changement de rendu (non-régression
   client ↔ client, distincte de la conformité 1:1).

**Résolutions et états restant sans preuve** : aucune paire originale/client
à 1280×720, 938×522 ou format large n'est fournie dans les captures #1–#28
(1168×730 seulement) ; aucun état vide, indisponible, erreur, annulation,
reprise, survol, appui, relâchement hors cible, double activation,
interruption ou transition animée n'est observable sur des images fixes. Ces
cas sont **non vérifiés** et restent ouverts.

## 7. Échecs, limites et prochaine vérification

- Aucun blocage de prérequis : C21, C29 et C30 sont présents sur la base.
- Le contrôle outil est vert (37 tests synthétiques + 8 cas M1–M8 rejoués).
- `python3 tools/infra/links.py` : rc=0.
- `./dev agent check` : rc=0 (117 tests `reborn-app`, 143 tests infra
  Python, build/Clippy sans erreur ; avertissements Clippy préexistants hors
  périmètre).
- Écart documentaire M8 laissé ouvert (périmètre interdit).
- La matrice ne lit ni ne décode les images ; elle prouve la présence et
  liste la couverture supposée, pas la concordance 1:1.
- **À intégrer / prochaine vérification** : produire des paires natives à
  1280×720 et 938×522 (et un format large) hors dépôt, avec un état de
  sauvegarde synthétique et horloge injectée, puis les passer au harnais ;
  ajouter les scénarios d'états interactifs (appui, relâchement hors cible,
  retour, double activation, interruption) et le contrôle souris/tactile.
