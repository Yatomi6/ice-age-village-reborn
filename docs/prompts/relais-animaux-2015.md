# Consigne · lot `animaux-2015` — rendre jouables les 36 animaux d'événement

Travaille en français. Lis `AGENTS.md`, `research/266-dlc-gamecontent.md`,
`docs/progress/relais-extraction-cdn.md` et `UNKNOWNS.md` (U080–U083).

## Le point de départ

Le lot `extraction-cdn` a retrouvé, dans les packs de version 2015
(`3.5.0i` / `3.5.2p`) de l'archive CDN, les **36 enregistrements `21_001`** des
animaux d'événement qui manquent à notre table 3.6.9a (libellé EN/FR, planche,
anim, habitats, `sfx`, `holiday`). Ils sont dans
`~/iav-cache-cdn/tables-2015/352p.amz.21_001.json` ; les 217 autres animaux de
la liste serveur sont les nôtres.

**Mais il manque encore trois choses pour qu'ils soient jouables** :

1. **leur prix et leur catégorie de boutique** : les tables `21_002`
   (offres : prix, `flags` de monnaie, catégories de la boutique), `21_003`
   (décorations/bâtiments) et `21_009` (groupes) des packs 2015 n'ont **pas
   été comparées** (U083) ;
2. **la vérification des sprites** : la planche est `46_008.bin` (même archive
   que les autres animaux, l'`anim` distingue l'espèce : 8, 19, 21, 32, 33, 36,
   37, 38 selon l'animal) — il faut vérifier que **ces animations existent**
   dans notre `46_008.bin` de 3.6.9a, et sinon où elles sont (packs 2015, blobs
   DLC — U081) ;
3. **l'injection dans le jeu** : nos tables du cache ne connaissent que 768
   entrées (`217` animaux) ; il faut que le client charge aussi les 36.

## Ce qu'il faut faire

### 1. Les tables 2015 : prix, monnaie, catégorie

- Extraire des packs `3.5.0i` et `3.5.2p` (déjà concaténés dans
  `~/iav-cache-cdn/packs/`) les tables **`21_002`**, **`21_003`**, **`21_009`**
  et comparer leur **schéma** à celui de 3.6.9a (le format a changé entre
  versions : `3.4.0` n'est déjà pas lisible par le parseur 3.6). Documente les
  différences de schéma dans `research/` (numéro libre).
- Pour chacun des **36 animaux** : `prix`, `flags` (monnaie : pièces, glands,
  cœurs `flags == 3`), **catégorie / section de boutique**, et le reste de
  l'offre (`21_002`). Sors un TSV de travail (hors dépôt).
- Dis aussi si `21_002` de 2015 contient des offres **en plus** de nos 217
  (les 36 + éventuellement des objets d'événement).

### 2. Les sprites

- Lister les **animations** de notre `tables/… 46_008.bin` (cache
  `/var/tmp/reborn-p55.qVWSpREh`) et dire lesquelles des anims 8/19/21/32/33/
  36/37/38 y sont.
- Si elles manquent : chercher la même planche dans les packs 2015
  (`3.5.0i`/`3.5.2p`) et dans les blobs DLC extraits
  (`~/iav-cache-cdn/dlc/`). Pour les DLC, l'inconnue **U081** (blob sans nom)
  est le verrou : tente de décoder l'en-tête du blob ou le pied de record.
- Ne devine pas un `anim` : la source est l'enregistrement `21_001` (champ
  `anim`) et la planche `sprite_archive(sprite_id)`.

### 3. Rendre les 36 animaux jouables

- Le client lit ses tables dans le **cache local** (`tables/21_001.bin`,
  `21_002.bin`, …). Trouve comment **ajouter les 36 enregistrements** de façon
  **data-driven** : soit un outil du dépôt (`tools/` ou `reborn-import`) qui
  **fabrique les tables fusionnées** dans le cache, soit une étape d'import
  documentée. **Aucune donnée propriétaire dans le dépôt** : le code oui, les
  tables non.
- Vérifie qu'après fusion le jeu démarre, que les 36 animaux ont leur **carte
  en boutique** (P19, bonne section) et leur **fiche P6** (nom, image, rendement,
  prix) et qu'ils peuvent être **achetés** (famille, ami) puis **élevés**
  (habitat, bébé, éclosion).
- Attention : ne casse rien des lots validés (tutoriel, HUD, P19 et son fond,
  menu, inventaire, déplacement, renommage, verrous de boutique, achat
  bébé/ami, bonus de décoration).

## Ce qu'il faut livrer

- une **note** `research/` (schéma 2015 des tables, prix et catégories des 36,
  sprites) ;
- l'**outil** (ou l'étape d'import) qui fusionne les tables, hors dépôt pour
  les données ;
- **tests** : le parseur lit les tables 2015, la fusion produit 253 animaux,
  les 36 ont un prix et une catégorie ;
- une **capture** de la boutique montrant un animal d'événement ;
- mise à jour d'`UNKNOWNS.md` (U081–U083 selon ce qui est tranché).

## Capturer ton écran

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Règles

- **Aucune valeur inventée** : provenance pour tout (fichier 2015, table,
  adresse, clé `.LANG`) ; sinon `UNKNOWNS.md`.
- Les fichiers du CDN et du cache restent **hors dépôt**.
- `cargo test --locked -p reborn-app` en cours de route, `./dev check` une fois
  à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, le tableau des 36
  (nom, prix, monnaie, section, anim, sprite vérifié) et la commande de
  lancement recopiée.
