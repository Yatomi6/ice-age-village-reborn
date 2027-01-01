# Consigne · lot `extraction-cdn` — dépouiller l'archive CDN d'Ice Age Village

Travaille en français. Lis `AGENTS.md`, `research/05-bsprite-v5.md`,
`research/06-xor32.md`, `research/08-tables.md`, `tools/audit_donnees.py` et
`docs/progress/problemes-2027-01-01.md`.

## Le contexte

Le propriétaire a téléchargé l'**archive CDN d'Ice Age Village** (13,84 Go,
147 fichiers) fournie par GooglyBlox (archive.notaspider.dev). Elle contient ce
que le jeu téléchargeait depuis les serveurs Gameloft :

- des **packs de données par version** `IceAgeVillage_*_ETC_<version>_NNN.amz`
  (de 1.0.1 à 3.7.0, dont 2015 : `340j`, `342b`, `350i`, `352p`, `353a`…) ;
- des **archives DLC** `IADLC-*.zip` (une trentaine, 2 à 170 Mo) — **ce ne sont
  pas de vrais zip** : un court en-tête + du **zlib**, contenant des **packs du
  jeu** (même format que `assets/21|22|48|54|56` : AuroraX + XTEA) ;
- **`iris-config.zip`** : la **liste d'objets du serveur en août 2015** (253
  animaux, plus les décorations, bâtiments et habitats d'événement) — noms et
  catégories, sans stats ni prix ;
- des **arts de promotion** d'événements (cirque, Pâques, Halloween, fête des
  fleurs), en plusieurs langues ;
- `IADLC.zip`, `iris-config.zip`, `Iris_*`, `device_high.zip`, `extra.zip`.

## Où est l'archive

Le propriétaire l'a téléchargée dans **`~/Downloads`** (ou un sous-dossier —
cherche les fichiers `IceAgeVillage_*.amz`, `IADLC-*.zip`, `iris-config.zip`).
**Ne la recopie pas dans le dépôt.** Travaille dans `/tmp` ou `~/iav-cdn-extract`
(112 Go libres sur `/home`, 4,9 Go sur `/tmp` → préfère `/home`).

## Ce qu'il faut faire, dans l'ordre

1. **Inventaire** : liste des fichiers, tailles, familles. Écris
   `docs/progress/relais-extraction-cdn.md` avec cet inventaire et la
   correspondance version ↔ date (le nom contient la version : `340j` = 3.4.0j).
2. **`iris-config.zip`** : l'extraire, trouver la liste d'objets, et la
   **comparer aux 217 animaux de notre `21_001`** (3.6.9a). Sors :
   - la liste des animaux **présents dans iris-config et absents de nos tables**
     (nom interne `ani_…`, catégorie, libellé si présent) ;
   - les **décorations, bâtiments et habitats** d'événement de la même liste.
3. **Les DLC `IADLC-*.zip`** : décoder l'en-tête + le zlib (documente le format
   dans `research/`, numéro libre), récupérer les packs internes, puis les
   passer au pipeline habituel (AuroraX, XTEA `0x7FA1E9`, tables `21_0xx` et
   planches `46/48/54/56_xxx`).
   → **C'est là que doivent être les fiches et les sprites des animaux
   d'événement.**
4. **Les packs de version 2015** (`340j`, `342b`, `350i`, `352p`, `353a`…) :
   comparer leur `21_001` à la nôtre ; noter tout enregistrement d'animal
   nouveau ou différent.
5. **Les arts de promotion** : les inventorier (événement, langue, contenu).
6. **Rapport final** : pour chaque animal récupéré → nom interne, libellé
   EN/FR, catégorie, sprite (planche + anim), habitat ; pour chaque autre
   trouvaille (décoration, bâtiment, habitat, quête…) → la même chose.

## Ce qu'il faut livrer

- **le rapport** ci-dessus dans `docs/progress/relais-extraction-cdn.md` ;
- **les notes de format** dans `research/` (DLC zlib, iris-config) ;
- **les fichiers extraits** rangés dans un cache local **hors dépôt**
  (`~/iav-cache-cdn/`), jamais dans Git ;
- **aucune donnée propriétaire dans le dépôt** (règle absolue : ni table, ni
  texte `.LANG`, ni image, ni sauvegarde).

## Règles

- **Aucune valeur inventée** : provenance pour tout (fichier, adresse, table) ;
  sinon `UNKNOWNS.md`.
- Ne casse rien : `cargo test --locked -p reborn-app` et `./dev check` doivent
  rester verts (au besoin ne touche pas au code du jeu pour ce lot).
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
- Captures **hors dépôt**. `./dev check` une fois à la fin, commits par
  responsabilité, **ne pousse pas**.
- Livrable final : SHA complet, résultat de `./dev check`,
  `git log --oneline main..HEAD`, les `UNKNOWNS` ajoutées, et la liste finale
  des animaux (et objets) récupérés.

## Points de vigilance

- Les `.amz` peuvent être volumineux (100 Mo+) et partagés en morceaux
  (`_001`, `_002`, `_003`) : vérifie s'il faut les concaténer avant de décoder.
- Les DLC ne sont pas des zip : commence par dumper les premiers octets et
  identifier l'en-tête avant de choisir l'outil.
- Les tables `21_0xx` sont **chiffrées XTEA** (`xor32`, clé `0x7FA1E9`) et
  compressées LZMA dans les packs (voir `research/06-xor32.md`) ; les planches
  sont des BSPRITE ETC1 (`research/05-bsprite-v5.md`, `tools/bsprite_extract.py`).
- Ne perds pas de vue le but : **les 36 animaux manquants** (noms dans
  `iris-config`, ex. `ani_up25clownosaurus`, `ani_up24cherry_blossom_elk`,
  `ani_up22easter_rat`) et leurs planches.
