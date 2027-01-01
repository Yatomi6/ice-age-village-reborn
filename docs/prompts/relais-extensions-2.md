# Consigne · lot `extensions-territoire-2` — P14 : placement des éléments et contour bleu de la parcelle

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-extensions-territoire.md`,
`research/269-extensions-territoire.md` et le code ajouté par le lot précédent
(`land_dialog`, `land_panel`, `land_selected` dans `hud.rs`, `outline` dans
`village.rs`).

## Les retours du propriétaire (après essai)

> « Il reste des problèmes : les éléments de l'interface ne sont pas bien
> positionnés, et il n'y a pas le **contour bleu** autour du territoire qu'on
> souhaite acheter **au moment où l'on clique dessus**. »

Deux défauts à corriger.

### 1. Placement des éléments de P14

Le panneau d'achat d'extension **P14** (table `19_020`) et sa confirmation ne
sont **pas alignés** comme sur l'original : les fiches (titre, texte, prix,
boutons) sont décalées / mal dimensionnées.

À faire : comparer le rendu du client à la capture de l'original (hors dépôt —
`/tmp/ref-extension.png`, à défaut refaire une capture de l'original si tu en
as une), relever **la position écran de chaque fiche** de `19_020` à la taille
de référence 960×640 (`0055e500`, `00553e64` → `005540c4`, cas `0x14`), et
corriger `pos()` / l'échelle (`HD`, facteur `28_002`) pour que chaque élément
tombe au pixel de l'original. Vérifier aussi la **confirmation**
(`MainLand_Expansion_Confirmation`).

### 2. Contour bleu de la parcelle visée

Dans l'original (`0065c36c`, `005f68d0` / `005f7218`), la **parcelle cliquée**
porte un **contour bleu `0x28adff` à 50 %** dès qu'on la touche — le contour
suit la sélection **au moment du clic**, avant et pendant que le panneau ou la
confirmation est ouvert.

Aujourd'hui `land_selected()` ne rend quelque chose que si `land_panel_active`
ou `land_active` est vrai (`hud.rs`) et `scene.draw(..., land_selected)` ne
peint le contour que dans ce cas : la parcelle cliquée n'est **pas** encadrée.
Reproduire la règle de l'original : quelle parcelle est « sélectionnée »
(clic sur une parcelle verrouillée adjacente ? survol ? pendant la
confirmation ?), et l'afficher.

## Ce qu'il faut livrer

1. Une **note** (`research/` numéro libre) : position de chaque fiche de
   `19_020` (mesure), la règle du contour bleu (adresse, durée, cas), ce qui
   était faux.
2. L'**implémentation** : P14 et sa confirmation alignées ; contour bleu
   `0x28adff` à 50 %, 10 traits d'un pixel, sur les quatre côtés de la parcelle
   visée dès le clic, retiré quand on annule ou qu'on ferme.
3. Des **tests** : positions des fiches (valeurs attendues de la mesure),
   `land_selected()` non nul au clic, contour peint pour la bonne parcelle,
   `None` après fermeture.
4. Une **capture** : la parcelle encadrée en bleu + le panneau P14 ouvert.

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 REBORN_DEBUG_MENU=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Ne casse rien des lots validés (tutoriel et son saut, HUD, P19, menu,
  inventaire, déplacement, renommage, bébé/ami, éclosion, rachat sans doublon,
  œuf unique, autres lots d'extension).
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de
  route, `./dev check` une fois à la fin, commits par responsabilité,
  **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
