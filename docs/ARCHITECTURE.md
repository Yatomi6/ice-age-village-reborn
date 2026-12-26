# Architecture (remake Rust 1:1)

## Principe directeur

Réimplémentation 1:1 en **Rust** d'Ice Age Village : mêmes images, sons,
polices, textes, chiffres, comportements et sauvegardes que l'original. Le
dépôt est **public** depuis le 26 décembre 2026. Aucun code, asset, texte
`.LANG`, table ou sauvegarde propriétaire n'y est versionné : le client charge
les données originales depuis un **cache local hors dépôt** alimenté par l'APK
possédé par l'utilisateur. Cibles : application **Linux** d'abord, puis **APK
Android**.

Voir [la politique d'assets](REFERENCE.md), [le guide de développement](developpement.md)
et [le guide de reprise](developpement.md) pour les commandes et l'isolation des
profils.

## Workspace Cargo

| Crate | Rôle | État |
|---|---|---|
| `reborn-formats` | Parseurs/encodeurs des formats Gameloft : AuroraX (LZMA), BSPRITE/ETC1, `.LANG`, XTEA (« XOR32 »), AMZ, cartes de village, tables `21_0xx`, sauvegardes `IceAge*`, audio, polices/glyphes | opérationnel |
| `reborn-import` | CLI : APK possédé ou dossier extrait → cache local (blobs, textures PNG, métadonnées, tables, langues, AMZ, index) avec reprise et verrouillage | opérationnel |
| `reborn-core` | Moteur de jeu pur, déterministe (temps injecté), sans I/O ni rendu : village, économie, commerce, élevage, quêtes, collections, événements, mini-jeux, progression, audio, animation | opérationnel |
| `reborn-render` | Composition graphique déterministe en pixels de référence : calques, glyphes, HUD, transitions, export SVG, catalogue de scènes déclaratif | opérationnel ; scènes pas encore toutes branchées dans le client |
| `reborn-app` | Client Linux (macroquad 0.4) et base Android : écrans, rendu, audio, sauvegardes, diagnostics, mods | opérationnel ; validation 1:1 en cours |

## Modules par crate

### `crates/reborn-formats`

| Module | Contenu |
|---|---|
| `aurora.rs` | En-tête et extraction des archives AuroraX (flux LZMA) |
| `bsprite.rs`, `etc1.rs` | En-tête BSPRITE v5 (modules, frames, animations), composition d'images, décodeur ETC1 avec particularité de plan couleur |
| `lang.rs` | Fichiers `.LANG` (paires clé/traduction + section) |
| `xor32.rs` | Chiffrement XTEA-ECB 32 tours, clé `0x007FA1E9`, utilisé par les tables et sauvegardes |
| `amz.rs`, `village.rs` | Conteneur `iav_data.amz` et cartes de village texte (`start.data`, etc.) |
| `tables.rs`, `tables_extra.rs` | Parseurs des tables `21_0xx` ; schémas restants et champs opaques |
| `table_roundtrip.rs` | Ré-encodage et validation octet pour octet des tables `21_0xx` |
| `quests.rs` | Quêtes (`21_003`), tâches (`21_004`), prérequis et 52 types de tâches |
| `collections.rs` | Collections (`21_012`), succès (`21_005`), sauvegardes associées |
| `vip.rs`, `projects.rs`, `animal_levels.rs`, `npcs.rs`, `prices.rs`, `shop.rs` | Tables VIP (`21_022`–`21_025`), projets (`21_016`), paliers animaux (`21_030`), villages PNJ (`21_013`), prix (`21_002`), boutique/inventaire |
| `breeding.rs` | Format `IceAgeBreeding` (3 emplacements de nurserie) |
| `save.rs` | Sauvegardes `IceAge*` (carte, quêtes, joueur, collections, succès, inventaire) et patchs |
| `font.rs` | Atlas de polices bitmap, glyphes, clé de transparence magenta |

Les formats, provenances et niveaux de confiance sont consignés dans
[`research/`](../research/README.md), notamment les notes
[05](../research/05-bsprite-v5.md), [06](../research/06-xor32.md),
[07](../research/07-amz-data.md), [08](../research/08-tables.md),
[11](../research/11-save-format.md), [12](../research/12-quests.md),
[23](../research/23-quest-rewards.md), [27](../research/27-saves-fields.md),
[40](../research/40-tables-restantes.md),
[49](../research/49-roundtrip-complet.md) et
[50](../research/50-finalisation-donnees.md).

### `crates/reborn-core`

Tous les modules sont sans dépendance rendu/fenêtre/réseau et reçoivent le
temps (`now_ms` ou `tick`) en paramètre.

| Module | Rôle |
|---|---|
| `village.rs` | Grille, masques de collision, placement, clés d'ordre d'insertion |
| `simulation.rs` | façade déterministe (`Simulation`, `Commerce`, `Site`, `Placement`, `Vip`) : achat/vente, stock, production, décoration, points de reprise |
| `game.rs` | Session unifiée (`Session`, `Blocks`, `Tables`, `Snapshot`) : chargement, tick, achats, collecte, élevage, collections, mini-jeux |
| `quests.rs` | `QuestLog` : quête active, suivi des tâches, progression, récompenses de base |
| `collections.rs` | `CollectionLog`, `AchievementLog`, événements datés, articles d'événements, plafonds de monnaie |
| `breeding.rs` | `Nursery` et familles (adoption, emplacements) |
| `progression.rs` | Courbe de niveaux (`21_011`), prérequis de quêtes, paliers de déblocage (`21_018`), avantages VIP |
| `minigames.rs` | Kung Fu Scrat, Sid's Egg Rescue et Dino World : état, règles de score, récompenses |
| `audio.rs` | Modèle déterministe de musiques, ambiances, banques et déclenchements SFX |
| `anim.rs` | Échantillonnage BSPRITE sans rendu : poses, timelines, projection isométrique |
| `lib.rs` | `Catalog`, `Game`, production/collecte, types partagés |

### `crates/reborn-render`

- `lib.rs` : composition pure en pixels de référence (`compose`, `Item`, `Draw`,
  calques, profondeur signée, effets, transformations).
- `layout.rs` : `Viewport`, `Rect`, `Hud`, `Transition`, repères mesurés.
- `text.rs` : texte Unicode à partir des atlas de glyphes et des métriques.
- `svg.rs` : export SVG déterministe des scènes composées.
- `scenes/` : catalogue déclaratif de 13 vues, arbre de nœuds, navigation,
  focus, clics et aperçu SVG. Ce module est une bibliothèque de contrôle ; son
  branchement complet dans le client reste un chantier à part.

### `crates/reborn-app`

Client graphique Linux (`macroquad` 0.4, feature `audio`), réutilisé par le
packaging Android.

- `main.rs` : boucle de jeu, chargement du cache, écrans titre/chargement,
  village, boutique, quêtes, nurserie, collections/succès/déblocages, mini-jeux,
  audio, sauvegarde et entrées.
- `textures.rs` : atlas locaux, conversion de la couverture des PNG `0x4444`
  (clé magenta) et habillage R7.
- `progress.rs` : progression locale (solde, XP, tâches, récoltes) et
  synchronisation avec la carte.
- `transaction.rs` : dossier de sauvegarde à écrivain unique, journal,
  synchronisation des fichiers et génération précédente de secours.
- `diagnostics.rs` : journalisation `REBORN_LOG` / `REBORN_LOG_FILE`, F3/F4.
- `mods.rs` : extensions visuelles déclaratives v1 (`REBORN_MODS`, F5).
- `mutations.rs` : tests de mutation déterministes des lecteurs JSON.

Les variables d'environnement (`REBORN_SAVE`, `REBORN_EXTRACTED`,
`REBORN_MODE`, `REBORN_LOG`, `REBORN_MODS`, etc.) et les touches sont décrites
dans [docs/linux.md](linux.md) et [docs/infrastructure.md](infrastructure.md).

### `crates/reborn-import`

Le binaire accepte un APK possédé (mode principal) ou un dossier extrait
(ancien mode). En mode APK, il vérifie le SHA-256, verrouille le cache, réassemble
les groupes numériques, lit AuroraX et AMZ, déchiffre les tables d'archive 21
(sauf `21_010` en clair), puis écrit :

- `blobs/` et `amz/` : entrées décompressées et fichiers internes de l'AMZ ;
- `textures/`, `meta/`, `contact/` : PNG décodés, en-têtes BSPRITE et planches ;
- `tables/` : 31 tables `21_0xx` ; `lang/` : 16 fichiers de langue ;
- `index.json`, publié en dernier, avec les entrées en échec.

Les conversions lourdes (audio `.mpc` → WAV, liste de mots `21_010`, mapping
des glyphes) restent assurées par les outils Python associés décrits dans
[le guide d'import](import.md). L'import ne réalise pas de conversion audio ni
ne récupère de DLC.

## Flux de données

1. **Acquisition** : l'utilisateur fournit son APK Ice Age Village possédé,
   conservé hors dépôt (`~/apks/`, etc.).
2. **Conversion** : `reborn-import` (Linux/CLI) ou le lanceur Android (stockage
   privé de l'application) produit un cache local. Les scripts `tools/` peuvent
   compléter le cache : `audio_extract.py`, `wordlist_extract.py`,
   `glyph_mapping.py`.
3. **Lecture** : `reborn-app` lit le cache en lecture seule. Les tables et
   ressources sont chargées par `reborn-formats` puis interprétées par
   `reborn-core` ; `reborn-render` produit un plan de dessin que le client
   rasterise avec macroquad.
4. **Sauvegarde** : les fichiers `IceAge*` et le complément local sont écrits
   dans un dossier de profil dédié, avec verrou, journal et génération
   précédente. Le cache n'est jamais modifié par le client.
5. **Validation** : les tests synthétiques Rust/Python n'utilisent aucun fichier
   du jeu. Les campagnes de captures et de comparaison utilisent des dossiers
   locaux hors dépôt (`~/iav-validation/`).

## Formats et données de référence

| Format / donnée | Module(s) | Document / état |
|---|---|---|
| AuroraX (LZMA), chunks découpés | `aurora.rs` | [02-assets-formats](../research/02-assets-formats.md), [16-extraction-complete](../research/16-extraction-complete.md) |
| BSPRITE v5, ETC1+alpha, variante plan couleur seul | `bsprite.rs`, `etc1.rs`, `reborn-import` | [05-bsprite-v5](../research/05-bsprite-v5.md), [import](import.md) |
| `.LANG` (16 langues, 13 784 entrées) | `lang.rs` | [09-fonts](../research/09-fonts.md), [16-extraction-complete](../research/16-extraction-complete.md) |
| XTEA « XOR32 » | `xor32.rs` | [06-xor32](../research/06-xor32.md) |
| `iav_data.amz` (146 entrées) | `amz.rs`, `village.rs` | [07-amz-data](../research/07-amz-data.md) |
| Tables `21_0xx` (31/31, round-trip octet pour octet) | `tables.rs`, `tables_extra.rs`, `table_roundtrip.rs` | [08-tables](../research/08-tables.md), [40](../research/40-tables-restantes.md), [49](../research/49-roundtrip-complet.md), [50](../research/50-finalisation-donnees.md) |
| Quêtes (`21_003`/`21_004`, 1 320 quêtes, 1 518 tâches) | `quests.rs`, `reborn-core::quests` | [12-quests](../research/12-quests.md), [23-quest-rewards](../research/23-quest-rewards.md) |
| Sauvegardes `IceAge*` (Map, QuestStatuses, PlayerVO, Collections, NewAchievements, Breeding, DTData, Inventory) | `save.rs`, `breeding.rs`, `shop.rs`, `collections.rs` | [11-save-format](../research/11-save-format.md), [27-saves-fields](../research/27-saves-fields.md), [47-sauvegardes-robustesse](../research/47-sauvegardes-robustesse.md) |
| Audio `.mpc` / soundpack XML | `reborn-core::audio`, `tools/audio_extract.py` | [13-audio](../research/13-audio.md), [34-audio-jeu](../research/34-audio-jeu.md), [41-audio-banques](../research/41-audio-banques.md) |
| Polices bitmap et glyphes | `font.rs`, `reborn-render::text`, `tools/glyph_mapping.py` | [09-fonts](../research/09-fonts.md), [25-glyph-mapping](../research/25-glyph-mapping.md) |

Bilan de l'import local vérifié en E7 : 31 tables, 16 langues et 275 textures
PNG produites sur 280 candidates ; les 5 rejets (3 blobs sans pixels et 2 PNG
indexés tronqués) sont documentés dans
[50-finalisation-donnees](../research/50-finalisation-donnees.md). La
sémantique de plusieurs colonnes de tables reste explicitement non établie et
ne doit pas être présentée comme une règle de jeu validée.

## Rendu, interface et validation

- `reborn-render` fournit la composition déterministe, les glyphes, le HUD, les
  transitions et l'export SVG ([37-reborn-render](../research/37-reborn-render.md),
  [42-rendu-svg](../research/42-rendu-svg.md), [46-scenes-render](../research/46-scenes-render.md)).
- Le client R6 dispose des panneaux titre/chargement, HUD, boutique (onglets,
  fiche, achat/vente), quêtes, nurserie, collections et succès/déblocages, avec
  les sons et libellés `.LANG` locaux. R7 a remplacé les textures de
  remplacement par les atlas originaux et corrigé la clé magenta.
- La validation comparative utilise `tools/compare_captures.py` et
  `tools/playthrough_scenarios.py` avec les checklists
  [docs/validation/](validation/README.md). La passe V9 (avant R6) obtient
  13 scénarios `pass` sur 20, sans conformité pixel à pixel ; les écrans
  absents et les écarts restants sont listés dans
  [rapport-v9](validation/rapport-v9.md) et
  [50-validation-post-r7](../research/50-validation-post-r7.md).
- Les sauvegardes robustes (S3) font l'objet de
  [47-sauvegardes-robustesse](../research/47-sauvegardes-robustesse.md) et de
  tests de mutation dédiés.

## Packaging et CI

- **Linux** : `packaging/linux/package.sh` produit une AppImage, un paquet Arch
  ou une archive `tar.gz` (voir [docs/linux.md](linux.md)).
- **Android** : `packaging/android/` contient le manifeste `org.reborn.app`, le
  lanceur Java (sélection de l'APK local, stockage privé, processus `:game`),
  les scripts de build et de vérification (`docs/android.md`). Le client et
  l'importeur sont compilés en bibliothèques ARM64 ; l'import est privé à
  l'application.
- **CI** : `.github/workflows/linux.yml` et `android.yml` reposent sur
  `tools/check.sh` ; aucun cache, asset ou sauvegarde n'est publié. Voir
  [docs/developpement.md](developpement.md) et
  [docs/infrastructure.md](infrastructure.md).

## Décisions techniques

| Sujet | Choix | Raison |
|---|---|---|
| Langage | Rust stable, workspace de 5 crates | binaire natif Linux + Android, testabilité |
| Cible 1 | Application Linux (bureau) | test rapide en local |
| Cible 2 | APK Android | plateforme d'origine |
| Assets | Originaux chargés depuis un cache local hors dépôt | fidélité 1:1 sans contenu propriétaire dans Git |
| Audio | Sons originaux `.mpc` décodés en WAV | fidélité 1:1 |
| Sauvegardes | Formats originaux `IceAge*` + complément local | compatibilité et reprise |
| Rendu | Composition déterministe `reborn-render` + macroquad | séparation moteur/rendu, export SVG contrôlable |
| En ligne | Reporté | hors périmètre immédiat |

## Points d'extension et limites

- Les nouvelles règles et données doivent rester **data-driven** : tables
  originales dans le cache, provenance et niveau de confiance dans `research/`.
- Les commandes de jeu (quêtes, boutique, nurserie) disposent d'une API dans
  `reborn-core` ; le client peut ne pas encore exposer toutes les actions
  (par exemple accepter/passer une quête ou élever un bébé faute de tables
  familiales décodées).
- Les scènes déclaratives `reborn-render::scenes` sont prêtes côté
  bibliothèque ; leur branchement complet et la validation 1:1 des écrans
  restent à finaliser.
- Le multijoueur, le cloud et les événements serveur restent hors périmètre ;
  l'état de jeu est sérialisable et déterministe.
