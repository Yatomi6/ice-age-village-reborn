# 36 — Campagne de captures et comparaison 1:1 du client (V3)

Campagne du 26 décembre 2026, branche `agent/validation-captures`, base
`45a0d0846543752f8de97ac23bac9748284108a8`. Le harnais H2
([35-validation-1to1.md](35-validation-1to1.md), `tools/playthrough_scenarios.py`)
et H1 ([20-comparison-harness.md](20-comparison-harness.md),
`tools/compare_captures.py`) sont utilisés tels quels : aucun ajustement n'a été
nécessaire.

Toutes les captures, le manifeste, le rapport et les journaux restent locaux,
dans `~/iav-validation` (hors Git). Aucun asset ni sauvegarde n'est copié dans
le dépôt.

## 1. Protocole exécuté

- Client : binaire debug construit par
  `bash tools/agent.sh env cargo build --locked -p reborn-app`, lancé par
  `bash tools/agent.sh env target/debug/reborn-app ~/iav-cache`.
- Données : cache partagé `~/iav-cache` en lecture seule, sprites extraits
  `~/iav-extracted` (défaut). Profil isolé
  `~/.local/state/reborn/agent/validation-captures/saves/IceAgeMap` vide au
  départ (aucune sauvegarde chargée : 0 quête dans la sauvegarde, quête active
  `Decoration1`, 32 collections, 37 succès).
- Langue : français (`.LANG` `22.pak_001.bin`), sans redimensionnement.
- Affichage : Hyprland 0.56.2 (Wayland), écran 1920×1080, fenêtre
  `miniquad-application` « Ice Age Village: Reborn — atlas viewer » rendue à
  **1280×720** (taille native de `window_conf` dans `main.rs`), placée en
  flottante à `0,26` sur un espace de travail temporaire (n° 8), hors des autres
  fenêtres. Capture par `grim -g "0,26 1280x720"` (PNG 8 bits, 1280×720).
- Touches injectées par le compositeur (Hyprland 0.56 : `hl.dispatch` /
  `hl.dsp.send_key_state` via `hyprctl eval`), car `wtype` n'a pas été reçu par
  l'application XWayland. Séquence : `Return` (quitter le titre), `P`
  (sélection boutique suivante), `O` (collections), `K` (succès).
- Instant de capture : au moins 0,5 s après l'action, animations stabilisées
  (aucune animation des arbres/HUD visible dans les captures).
- Journal client local : `~/.local/state/reborn/agent/validation-captures/client.log`.

Commandes de lancement et d'injection (profil isolé) :

```bash
setsid bash tools/agent.sh env target/debug/reborn-app ~/iav-cache \
  >~/iav-validation/logs/client.out 2>~/iav-validation/logs/client.err &
hyprctl eval 'hl.dispatch(hl.dsp.focus({workspace="8"}))
local function find(s) for _,x in ipairs(hl.get_windows()) do
  if x.title:find(s,1,true) then return x end end end
local w=find("Reborn")
hl.dispatch(hl.dsp.window.move({workspace="8",window=w}))
hl.dispatch(hl.dsp.window.float({window=w}))
hl.dispatch(hl.dsp.window.move({x=0,y=26,window=w}))
hl.dispatch(hl.dsp.window.resize({x=1280,y=720,window=w}))
hl.dispatch(hl.dsp.focus({window=w})) return 1'
grim -g "0,26 1280x720" ~/iav-validation/client/01-titre.png
# puis Return, P, O, K avec send_key_state down/up et grim entre chaque étape
```

## 2. Captures du client

| Fichier local | État / action | Résolution | Contenu observé |
|---|---|---|---|
| `client/01-titre.png` | Écran titre, avant `Return` | 1280×720 | Titre `.LANG` « L'Âge de Glace : Le Village », invite « CONTINUER », fond en bandes dégradées généré par le client |
| `client/02-village.png` | Village après `Return`, panneau boutique déjà affiché (sélection 2/444) | 1280×720 | HUD haut (nom « JOUEUR », pièces 500, glands 0), badge niveau 1, OBJECTIFS (quête `Decoration1`, 1 tâche), GOALS/STUFF, sûreté, un Sid et des arbres |
| `client/03-boutique.png` | Après `P` (sélection 3/444) | 1280×720 | Panneau boutique à droite : liste localisée + prix + production, sélection déplacée |
| `client/04-collections.png` | Après `O` | 1280×720 | Panneau COLLECTIONS : 32 collections avec compteurs et récompenses |
| `client/05-succes.png` | Après `K` | 1280×720 | Panneau SUCCES : 37 succès |

Écrans demandés non capturables dans le client actuel :

- **Nurserie** : aucune touche ni panneau dans `crates/reborn-app/src/main.rs`
  (seuls `P`, `X`, `C`, `O`, `K`, `S`, `F`, `Tab`, flèches, souris existent en
  mode village).
- **Mini-jeux** : aucune touche ni panneau dans `main.rs`.
- **Quêtes (écran complet)** : seul le bandeau OBJECTIFS de la quête active est
  affiché ; pas d'écran de liste/détail accessible (`GOALS` est un rectangle
  sans interaction).
- **Boutique (écran complet)** : seul le panneau latéral défilant pilote `P` ;
  pas d'onglets de catégories `Mainstore_category_*`.

## 3. Comparaison avec les références existantes

Seules références locales : `~/apks/iav_screen.png`, `iav_screen_xp.png` et
`iav_screen_cur.png`, captures Android originales en **938×522** (HUD village).
Aucune capture de référence n'existe pour le titre, la boutique, les quêtes,
la nurserie, les collections ou les mini-jeux.

Manifeste local `~/iav-validation/suite.json` (seuils stricts de départ
`threshold = 0`, `max_diff_ratio = 0`) :

```json
{
  "defaults": {"threshold": 0, "max_diff_ratio": 0, "crop": null},
  "scenarios": [
    {"name": "village_vs_reference", "original": "orig/iav_screen.png", "reborn": "client/02-village.png"},
    {"name": "boutique_vs_reference", "original": "orig/iav_screen_xp.png", "reborn": "client/03-boutique.png"},
    {"name": "titre_strict", "original": "client/01-titre.png", "reborn": "client/01-titre.png"}
  ]
}
```

Commande et résultat (`~/iav-validation/rapport.json`, SHA de base
`45a0d0846543752f8de97ac23bac9748284108a8`) :

```bash
python3 tools/playthrough_scenarios.py ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport.json --diff-dir ~/iav-validation/diffs
# code de sortie 1
```

| Scénario | Statut | Motif / mesure |
|---|---|---|
| `village_vs_reference` | `fail` | `size mismatch` : référence 938×522, client 1280×720 |
| `boutique_vs_reference` | `fail` | `size mismatch` : référence 938×522, client 1280×720 |
| `titre_strict` | `pass` | identité, 0 pixel divergent, MAE 0, PSNR `inf` |

`summary` : `{"total": 3, "pass": 1, "fail": 2, "error": 0}`. Les deux `fail`
sont attendus : les références et le client n'ont pas la même échelle, et le
harnais ne redimensionne pas (protocole 1:1). **Aucune comparaison 1:1
quantitative n'est donc possible aujourd'hui.** Le contrôle d'identité
`titre_strict` vérifie seulement le harnais et la stabilité de la capture.

## 4. Écarts observés et priorités

Observations visuelles sur les captures 1280×720 (confiance : capture directe du
client ; aucune référence de même résolution pour confirmer l'écart chiffré).

| Priorité | Écart | Preuve | Action corrective proposée |
|---|---|---|---|
| P0 | Aucune référence original/Reborn à la même résolution | Rapport : 2 `fail` `size mismatch` | Capturer l'original sur Waydroid/émulateur à 1280×720 (ou configurer le client à 938×522), même état, même langue, même instant, puis rejouer `suite.json` avec `threshold = 0` |
| P0 | Écran titre, village et tous les panneaux utilisent des formes/fonds de remplacement (bandes dégradées, rectangles bleus/oranges pour barre, GOALS, STUFF, pastilles) au lieu des atlas originaux | `01-titre.png`, `02-village.png`, `03-boutique.png` | Couvrir par le rendu 1:1 des écrans (R2/D2/U1) : fond titre, barre HUD, boutons hexagonaux, icônes pièces/glands, bulles |
| P0 | Nurserie et mini-jeux absents du client ; quêtes et boutique réduites à des panneaux/bandeaux | `main.rs` : aucune touche/panneau ; captures | Implémenter les écrans/panneaux dans le client (U1/R2) ou acter leur absence dans la roadmap |
| P1 | Textes du HUD bas débordent et se chevauchent : ligne boutique coupée à droite (`Boutique [P] 3/444: ani_aardvark2 ...`), ligne d'info coupée, barre de 58 px recouvrant GOALS/STUFF | `02-village.png`, `03-boutique.png` | Revoir la mise en page de la barre basse (`main.rs`) : limiter/écrémer chaque colonne, ou masquer la ligne boutique quand le panneau latéral est ouvert |
| P1 | Panneau boutique : textes trop longs coupés hors du panneau à droite ; nom affiché en identifiant brut `ani_aardvark2` dans la ligne basse | `02-village.png`, `03-boutique.png` | Tronquer/retourner à la ligne dans `main.rs` ; utiliser la clé `.LANG` pour le nom dans la ligne basse |
| P1 | Panneaux collections/succès : recouvrent OBJECTIFS et passent sous la barre basse ; bordures de texte à droite du panneau dépassent pour certains libellés | `04-collections.png`, `05-succes.png` | Ajuster hauteur/zone (défilement ou colonnes) et réserver la barre basse |
| P2 | Libellés `SUCCES` sans accent (limite du jeu de glyphes chargé) et textes de diagnostic/crochets `[P]`, `[O]` hors `.LANG` | `02-village.png` à `05-succes.png` | Documenter les glyphes manquants (F2/D2) et déplacer les libellés de diagnostic hors des captures 1:1 |
| P2 | Écran titre sans musique/art d'origine visible et sans contrôles d'options ; objectif unique affiché sans panneau de quêtes complet | `01-titre.png`, `02-village.png` | Compléter par I1/R2/U1 une fois les panneaux disponibles |

## 5. Seuils proposés pour la suite

- Écrans statiques (titre, panneaux collections/succès/boutique) : commencer à
  `threshold = 0`, `max_diff_ratio = 0` dès qu'une paire original/Reborn de même
  résolution existe.
- Relâcher uniquement avec justification archivée (anticrénelage, police
  système, compression PNG), par exemple `threshold = 8` et
  `max_diff_ratio = 0.01` après mesure ; ne pas hériter d'un relâchement sans
  note.
- Zones animées (village, arbres, bulles) : isoler une zone fixe via `crop` ou
  figer l'état (sans sauvegarde chargée) avant de comparer.
- Non-régression : rejouer le même manifeste après chaque changement de rendu ;
  tout `pass` devenant `fail`/`error` est une régression.

## 6. Limites

- La campagne n'a pas produit de mesure de fidélité 1:1 : aucun couple
  original/Reborn à résolution égale n'existe encore.
- Les captures ont été faites sur un bureau Wayland réel ; `wtype` n'a pas
  fonctionné avec la fenêtre XWayland, l'injection par `hyprctl eval` est
  propre à Hyprland. Un environnement sans compositeur Wayland (Xvfb) reste à
  valider pour automatiser la campagne.
- Le harnais compare des PNG statiques sans piloter le jeu, sans gérer l'alpha ni
  les profils colorimétriques (limites H1/H2 inchangées).
