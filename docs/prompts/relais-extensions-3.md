# Consigne · lot `extensions-territoire-3` — P14 : rendre l'interface identique à l'original

Travaille en français. Lis `AGENTS.md`, `research/274-extensions-placement-contour.md`
(le lot précédent), `docs/progress/extensions-territoire-2.md` et
`crates/reborn-app/src/loading/land_dialog.rs`.

## Le retour du propriétaire

> « Le contour lors de la sélection est bon, mais pour l'interface, ça ne va
> toujours pas. »

Le contour bleu est donc acquis. **Reste le panneau P14** (`19_020`) et sa
confirmation : ils ne ressemblent toujours pas à l'original.

## Méthode imposée : la comparaison d'images, pas la table

Le lot 2 s'est appuyé sur la table `19_020` et sur une mesure partielle. Ça n'a
pas suffi. Cette fois :

1. **Capture l'original** (Waydroid, `tools/orig_capture.py shot`, 1920 × 1080)
   sur l'écran P14 **et** sur la confirmation, hors dépôt, sous `/tmp`.
2. **Capture le client** sur le même écran (écran virtuel Xvnc, 1920 × 1080
   pour être au même facteur, plus 1280 × 720).
3. **Compare-les côte à côte et au pixel** (par ex. `magick compare`, images
   superposées à 50 %), et **liste chaque écart** : quel élément (cadre 30_003,
   panneau bleu 28_002, croix 28_000, mascotte 36_000, cartes 28_001, barres
   vertes 28_000 f53/f54, textes, prix, séparateur de milliers), de combien de
   pixels il est décalé, sa taille, son échelle, sa police, sa couleur.
4. Corrige **chaque** écart, refais la capture, recommence jusqu'à ce que la
   superposition ne montre plus de décalage visible.

Rappel : quand une mesure d'écran contredit la lecture du binaire, **c'est la
mesure qui commande** (elle est notée « mesure ± n px » dans la note).

Points connus à vérifier en premier (limites avouées du lot 2) :

- la **largeur de carte** : `00516210` force 212 (`213 & ~1`), le client laisse
  213 → 2 unités d'écart ;
- l'**ancre** et le **profil HD** n'ont été vérifiés que sur capture, la passe
  `005e0850` n'est pas décodée : le panneau bleu remplissait le cadre dans la
  mesure, est-ce toujours le cas après correction ?
- le **cadre** (682 unités mesurées contre 768 dans la table) et le **panneau
  bleu** (663 contre 564) : ce sont les deux plus gros écarts de la mesure, ils
  doivent être réglés ensemble ;
- le **formatage des montants** (`00730534`, « 10 000 » / « 10,000 »), la
  **police** et la **taille** des textes, l'**alignement** des libellés, prix
  et du bouton ;
- la **croix** de fermeture et la **mascotte** (bord orange à 352 unités ;
  client 246 au lot 1).

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : le tableau des écarts **avant /
   après** (élément, attendu mesuré, client, delta), la cause corrigée et les
   adresses.
2. L'**implémentation** : P14 et la confirmation alignés à la mesure, pour les
   deux variantes (2 cartes / carte unique).
3. Des **tests** : les positions et tailles mesurées des fiches (valeurs
   exactes), la taille des cartes, le centrage des libellés, le format des
   montants.
4. Une **capture** du client superposée / côte à côte avec l'original (dans la
   note, hors dépôt).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1920x1080)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Le menu debug (`F1` → « Sauter le tuto ») met le village en jeu libre ; cliquer
une parcelle verrouillée voisine ouvre P14. Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset, mesure) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, contour bleu des extensions).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
