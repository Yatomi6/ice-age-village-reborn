# Prompt Codex — P14 : la carte de prix est trop courte (hauteur) et le reste à vérifier

Travaille en français. Lis `AGENTS.md`, `research/274-extensions-placement-contour.md`,
`research/275-*` (le lot 3) et `crates/reborn-app/src/loading/land_dialog.rs`.

## Le dernier essai n'est pas intégré

Le lot `extensions-territoire-3` (`211ffc8`) n'a **pas** été retenu : l'interface
ne va toujours pas. Reprends le sujet, avec **une mesure exacte**.

## Ce que j'ai mesuré (à confirmer et à corriger)

Captures comparées (hors dépôt) :
- original Waydroid : `/tmp/ta3-orig-panel-en.png` (1920×1080) ;
- client : `/tmp/ta3-v5.png-panel.png` (1920×1080).

Mesure du rectangle **blanc de la carte** (seuil 96 %, même fenêtre de 460×520) :

| | original | client | écart |
|---|---|---|---|
| largeur | **346 px** | 345 px | OK |
| hauteur | **502 px** | 395 px | **−107 px** (≈ 63 unités logiques, facteur 1,688) |
| bord bas | y = 922 | y = 922 | OK |
| bord haut | y = 420 | y = 527 | **la carte commence 107 px plus bas** |

Donc : la carte a la **bonne largeur** et le **bon bas**, mais elle est **trop
courte** — elle doit remonter de ~63 unités logiques. C'est le défaut le plus
visible ; il faut le corriger **et** revérifier le reste au pixel.

## Ce qu'il faut faire

1. **Reproduire la mesure** sur les deux captures : rectangle blanc de la carte
   (largeur, hauteur, bords), barre verte du prix, libellé « Acorns »/« Coins »,
   montants, titre, texte de description, panneau bleu, cadre, croix, mascotte.
   Tableau des écarts avant/après.
2. **Trouver la source** : dans `19_020`, quelle fiche porte la carte et sa
   hauteur (`h` de la fiche, image `28_001` ? zone de découpe ?), et pourquoi le
   client la rend plus courte de 63 unités — la table donne-t-elle une autre
   hauteur que le rendu ? L'original étire-t-il l'image de la carte ?
3. **Corriger** la hauteur (et tout autre écart trouvé), pour la **variante à
   deux cartes** (capture originale ci-dessus) **et** la variante à une carte
   (première extension offerte, celle du client).
4. Refaire la capture, superposer, vérifier que la carte se recouvre à
   l'identique (tolérance ±2 px), puis committer.

## Ce qu'il faut livrer

- note (`research/` ou complément) avec le tableau des écarts avant/après et
  l'origine de la hauteur attendue ;
- le correctif dans `land_dialog.rs` (+ `hud.rs` si besoin) ;
- tests : hauteurs mesurées des fiches de la carte, positions des cartes dans
  les deux variantes ;
- captures : client superposé à l'original (hors dépôt) et capture finale.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1920x1080)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1` → « Sauter le tuto ») met le village en jeu libre : cliquer
une parcelle verrouillée voisine ouvre P14.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset, mesure) ; sinon `UNKNOWNS.md`. Quand la mesure et la table
  se contredisent, **la mesure commande** (notée « mesure ± n px »).
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, contour bleu des extensions, bonus de décoration bleu).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
