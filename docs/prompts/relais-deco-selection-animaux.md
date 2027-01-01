# Consigne · lot `deco-selection-animaux` — bonus de décoration, sélection au contour, interface de tous les animaux

Travaille en français. Lis `AGENTS.md`, puis les problèmes **J**, **K** et **L** de
`docs/progress/problemes-2027-01-01.md`.

## 1. Problème J — bonus d'une décoration dans son interface

Quand on **clique sur une décoration** posée, son interface doit afficher son
**bonus en pourcentage**. Capture de référence (hors dépôt) :
`/tmp/ref-deco-bonus.png`.

À faire : décoder **d'où vient ce bonus** (même source que le problème E : la
zone d'influence et le bonus par bâtiment), puis l'afficher dans la fiche de la
décoration avec la clé `.LANG` et le format de l'original (signe `+`, `%`,
position).

## 2. Problème K — sélectionner au contour visible

Pour sélectionner une entité (habitat, décoration, animal…), il ne faut pas
cliquer sur un point précis : un clic **sur ce qui est visible d'elle** — son
**contour** — doit la sélectionner.

Aujourd'hui : `hit_animal`, `guide_target_polygon`, `disc_hit` testent des
zones ou des points trop étroits. Remplace le test par l'**empreinte visible**
de l'entité (polygone du sprite / cadre de la ficelle / zone de collision au
sol **selon la source**) ; donne l'adresse qui le prouve et vérifie qu'on ne
casse pas le clic sur la bulle de quête ni les boutons du HUD.

## 3. Problème L — interface complète pour tous les animaux

Seul le **paresseux** a aujourd'hui son interface complète ; **tous les
animaux** doivent avoir la leur (nom localisé, image, statistiques, rendement
avec bonus, boutons — ce que P6/P7/P30 affichent pour le paresseux).

Points à vérifier : tables `21_001` (animaux) et clés `.LANG`
(`ElementName_Ani_*`), fiches `19_0xx` du panneau de l'habitat, et le câblage
du client qui ne traite que la première espèce ; les 217 animaux doivent
fonctionner (dont `DLC`, `UP`, événements).

## Ce qu'il faut livrer

- une note (`research/` numéro libre) par problème, avec adresses et tables ;
- l'implémentation des trois ;
- tests déterministes : bonus affiché, sélection au contour sur chaque type
  d'entité, interface complète pour au moins trois espèces différentes
  (une base, une DLC, une UP) ;
- capture(s) de vérification (écran virtuel ou `REBORN_TEST_CAPTURE`).

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : tout le tutoriel, le HUD et sa barre, P19 et son fond, la
croix, le menu P12/P16/P25/P34, le déplacement des bâtiments, l'inventaire et
le renommage.

## Règles

- **Aucune valeur inventée** : provenance pour chaque constante (adresse, table,
  clé `.LANG`, asset) ; sinon `UNKNOWNS.md`.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours de route,
  `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, la commande de
  lancement recopiée.
