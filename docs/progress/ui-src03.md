# SRC03 — Chaîne des ressources animales (enquête et recette)

Remise du 28 décembre 2026, base `c37d67e9bab81ed96e650e070a44c7c8e0465df8`,
branche `agent/ui-src03`. Aucun code Rust, manifeste, CI, fiche, board,
`PROGRESS.md`, `research/**` ni contenu propriétaire n'est modifié ni ajouté.

## Décision

Enquête en lecture seule sur les quatre fichiers du périmètre et sur le cache
local en lecture seule (`~/iav-cache`, `~/iav-extracted`), sans Ghidra et sans
capture. Seule la chaîne observable du client est mesurée. Les points qui
demandent une preuve absente (comportement original, poses, identité visuelle)
restent ouverts. Aucun nom d'élément, d'espèce, de fichier d'archive, de
sauvegarde ni d'identifiant privé n'est recopié ici.

## Fichiers lus

- `AGENTS.md`, `crates/reborn-app/AGENTS.md`, `docs/developpement.md`,
  `docs/orchestration.md`, `docs/progress/board.md`,
  `docs/progress/tasks/ui/COORDINATION.md`, `docs/progress/tasks/ui-src03.md`.
- `research/75-audit-dossiers-ui.md`, `research/19-vip-animal-tiers-npcs.md`,
  `research/33-boutique-inventaire.md`.
- Périmètre, lecture seule : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/ui_shop.rs`, `crates/reborn-formats/src/tables.rs`,
  `crates/reborn-formats/src/bsprite.rs`.
- Lecture croisée pour comprendre l'appel de rendu (lecture seule) :
  `crates/reborn-render/src/lib.rs`, `crates/reborn-core/src/anim.rs`,
  `crates/reborn-core/src/simulation.rs`, `crates/reborn-core/src/breeding.rs`.
- `.gitignore` et `tools/infra/guard.py`.

## Commandes réellement exécutées

- `git status --short`, `git rev-parse HEAD`, `git status -sb`,
  `./dev agent conflicts --mine` → branche propre, `0 shared path(s)`.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` →
  **265 passed, 0 failed, 1 ignored**.
- Scripts d'analyse Python temporaires dans `/tmp` (hors dépôt), lecture seule
  du cache local : comptages sur `21_001`, `21_002` et en-têtes BSPRITE.
- `./dev agent conflicts --mine` et `git diff --cached` avant commit.

## Chaîne relevée dans le client

1. `ElementDef` (`21_001`, `tables::parse_elements`) fournit `name`, `type_`,
   `sprite_id`, `anim`, `width`, `height`.
2. `tables::sprite_archive(sprite_id)` calcule `bucket = sprite_id / 100` ;
   `bucket > 12` → `None` ; sinon archive `46 + 2 × bucket` et blob
   `sprite_id % 100`.
3. `World::load_sprite` (`main.rs`) charge la feuille depuis l'atlas du cache
   (`cache_index`, en-tête BSPRITE requis depuis `meta`), sinon depuis un blob
   extrait via `find_blob` et `decode_bsprite`. Le résultat, y compris `None`,
   est mémorisé dans `World::sprites`.
4. Le rendu boutique (`ui_shop::preview` / `card_preview`) crée
   `Content::Animation { atlas, index: elem.anim, elapsed_ms: 0, tick_ms: 1 }`
   puis `reborn_render::compose`. Repli : pictogramme local.
5. Le rendu village (`main.rs`) crée `Content::Animation` avec
   `elapsed_ms = temps` et `tick_ms = WORLD_TICK_MS (1)`, puis
   `reborn_render::compose`. Non résolu : carré rouge 4×4.
6. `reborn_render` sélectionne l'animation via `Timeline::new` puis
   `Timeline::sample` (AFrames → index de frame), puis compose les `FModule`
   en `Module::Image` via `module_placement`. `bsprite::compose_frame` et
   `bsprite::anim_first_frame` ne servent pas aux éléments animaux dans
   l'application (polices et exemples uniquement).

## Matrice de statuts par étape

Légende : **OK** = étape mesurée conforme au chemin attendu du client ;
**REPLI** = échec géré par un repli visible ; **ABSENT** = jamais atteint ;
**OUVERT** = comportement original non prouvé. « Adulte », « bébé » et
« habitat » désignent des catégories du cache local sans publier leurs
identifiants. « Invalide » désigne une entrée synthétique ou hors bornes.

| Étape | Adulte (`type_ = 0`) | Bébé | Habitat (`type_ = 4`) | Entrée invalide |
|---|---|---|---|---|
| Élément `21_001` | OK | OUVERT : aucune fiche « bébé » distincte ; l'espèce porte le même élément que l'adulte | OK (42 entrées) | ABSENT : nom inconnu → `resolve` rend `None` |
| `sprite_id` → `sprite_archive` | OK | OK (même `sprite_id` que l'espèce) | OK | `bucket > 12` → `None` |
| Archive | OK pour les archives décodables | OK (identique à l'adulte) | OK pour les archives décodables | ABSENTE ou blob de 103 octets → `decode_bsprite` rend `None` |
| Animation (`elem.anim`) | OK sur archives réelles | OK (même index que l'adulte) | OK sur archives réelles | 174 entrées de la table visent une archive à 1 animation avec `anim ≥ 1` → hors bornes |
| Frame (`Timeline::sample`) | OK | OK (même frame) | OK | Animation refusée par `Timeline::new` → aucun frame produit |
| Modules (`FModule` → `Image`) | OK | OK | OK | Index hors bornes ou module non-image ignoré |
| Boutique : liste | OK (209 entrées `ani_` éligibles avec prix et source) | Listé comme animal via l'espèce, même aperçu que l'adulte | ABSENT : le filtre `ani_`/`deco_` exclut les 42 habitats | Exclu si hors table, sans prix ou sans source ; 47 entrées stub restent listées |
| Boutique : aperçu | OK | OK | ABSENT (onglet habitat vide pour les nouveaux achats) | REPLI : pictogramme local si `compose` vide |
| Village : rendu | OK | OK : `WorldObj` ne porte que `name`, `x`, `y`, sans âge ni stade | OK si présent dans la sauvegarde | REPLI : carré rouge 4×4 ; mémorisé `None` jusqu'au redémarrage |

## Constats détaillés

### F1 — Archives stub admises par la boutique

- **Entrée** : `21_001` (768 éléments) et `21_002` (621 entrées), archives
  extraites ; 38 archives distinctes référencées.
- **Appelant** : `main.rs`, construction de `shop` au démarrage.
- **Fonction** : `World::has_sprite_source` puis `World::resolve` /
  `World::load_sprite` ; `ui_shop::preview` / `card_preview`.
- **Origine de la donnée** : `ElementDef.sprite_id` et présence du blob local.
- **État attendu (client)** : une entrée au catalogue boutique doit avoir un
  aperçu résolvable ; un blob non décodable ne devrait pas être admis comme
  source valide.
- **Résultat mesuré** : `has_sprite_source` vérifie seulement la présence du
  blob ou de l'atlas du cache, pas le succès de `decode_bsprite` ni la
  validité de `anim`. **47 entrées éligibles** pointent vers des blobs
  d'en-tête seul (103 octets, `decode_bsprite` rend `None`) et restent listées
  en boutique ; l'aperçu affiche le pictogramme de repli, le village affiche le
  carré rouge si l'objet est présent. Les 174 index d'animation hors bornes
  observés dans la table appartiennent tous à ces archives stub.
- **Confiance** : élevée sur le comportement Rust et les comptages locaux ;
  moyenne sur la sémantique attendue côté original.
- **Suite** : propriétaire `main.rs` (intégrateur / FAU01 / BOUT05).

### F2 — Habitats exclus de la boutique

- **Entrée** : `21_001` (42 éléments `hab_`, `type_ = 4`), `21_002` (42 entrées
  `hab_` avec prix), onglet `Mainstore_category_habitat`.
- **Appelant** : `main.rs`, filtre de construction de `shop` ;
  `ui_shop::shop_category` et `category_items`.
- **Fonction** : condition
  `(e.name.starts_with("ani_") || e.name.starts_with("deco_"))`.
- **Origine de la donnée** : préfixe du nom d'élément et table `21_002`.
- **État attendu (client)** : l'onglet habitat existe
  (`shop_category` mappe `hab_` vers 6) ; un élément habitat pourvu d'un prix
  et d'une source devrait pouvoir apparaître dans cet onglet.
- **Résultat mesuré** : **0 habitat éligible** par le premier filtre ; les
  habitats déjà présents dans la sauvegarde peuvent entrer par la seconde
  boucle (objets du jeu) seulement. Un onglet habitat reste vide pour tout
  nouvel achat. À croiser avec l'exclusion des `type = 4` de l'inventaire
  (`research/33` §7).
- **Confiance** : élevée sur le code et les comptages ; ouverte sur le canal
  d'achat prévu par l'original (expansion/C51, boutique spécialisée).
- **Suite** : propriétaire `main.rs` / BOUT01 / VIL02.

### F3 — Bébé sans ressource distincte

- **Entrée** : `21_001`, `IceAgeBreeding` (`species`, `baby_id`), objets du
  village (`WorldObj`).
- **Appelant** : `World::resolve` / `load_sprite` (boutique et village) ;
  `reborn-core::breeding` et `simulation` pour l'adoption.
- **Fonction** : résolution par `name` d'élément seulement ; aucun champ
  d'âge, de stade ni de `baby_id` n'entre dans `SpriteRef`, `WorldObj` ou
  `Content::Animation`.
- **Origine de la donnée** : `species` de l'emplacement de nurserie, nom
  d'élément `21_001`.
- **État attendu (client)** : la chaîne décrite par SRC03 est tracée pour un
  adulte et un bébé ; aucun test client n'existe pour cette distinction.
- **Résultat mesuré** : aucune entrée de `21_001` ne porte `baby` dans son nom
  (0 / 768) ; les espèces de nurserie observées dans les tests du dépôt
  utilisent une fiche de type animal ordinaire (`type_ = 0`). Bébé et adulte
  partagent donc archive, animation, frame et modules dans la boutique et le
  village. Une différence éventuelle de pose ou d'échelle dans l'original
  n'est pas prouvée.
- **Confiance** : élevée sur le comportement client ; ouverte sur l'original.
- **Suite** : propriétaire FAU01 / VIL03 / ANI05.

### F4 — Entrée invalide : deux replis différents sans validation commune

- **Entrée** : nom absent de `21_001`, `sprite_id` de bucket > 12, archive
  absente ou indécodable, `anim` hors bornes, animation vide ou temps nul.
- **Appelant** : `main.rs` (`shop`, `load_world`, rendu village) ;
  `ui_shop.rs` (`preview`, `card_preview`).
- **Fonction** : `sprite_archive`, `World::load_sprite`, `decode_bsprite`,
  `reborn_render::compose` → `Timeline::new`.
- **Origine de la donnée** : `21_001` et en-tête BSPRITE.
- **État attendu (client)** : un élément invalide ne produit pas de dessin
  silencieux incohérent ; le diagnostic est identifiable.
- **Résultat mesuré** : `sprite_archive` rend `None` pour bucket > 12 ;
  `load_sprite` rend `None` si l'archive manque ou ne décode pas ; le village
  dessine alors un carré rouge 4×4 et incrémente `unresolved` ; la boutique
  affiche le pictogramme de repli. Si l'archive est valide mais `anim` hors
  bornes (174 cas locaux), `resolve` réussit, `Timeline::new` échoue et
  `compose` n'émet aucun dessin : en village, aucun carré rouge n'est dessiné
  et l'objet est invisible ; en boutique, le pictogramme de repli apparaît
  quand même. `World::sprites` mémorise aussi les échecs (`None`) jusqu'au
  redémarrage.
- **Confiance** : élevée (source et comptages).
- **Suite** : propriétaire `main.rs` / ART08 / FAU02.

### F5 — Bornage des plages d'animation

- **Entrée** : en-têtes BSPRITE des 38 archives référencées.
- **Appelant** : `reborn_render::compose` → `Timeline::new`.
- **Fonction** : `Timeline::new` (`reborn-core/src/anim.rs`) lit
  `first_aframe` en `i16` et tronque `aframe_count` en `u8`.
- **Origine de la donnée** : `Anim` (champs `u16`).
- **État attendu (client)** : bornage stable pour toutes les animations.
- **Résultat mesuré** : sur le cache local, `first_aframe` maximal = 2405,
  `aframe_count` maximal = 254, aucun dépassement de capacité ; le tronquage
  reste un risque latent non observé. `Timeline::new` rejette aussi les temps
  nuls, ce qui est correct.
- **Confiance** : élevée sur la mesure locale ; moyenne sur la généralité.
- **Suite** : propriétaire ANI01 / `reborn-core`.

### F6 — Horloge et pose d'aperçu

- **Entrée** : `Content::Animation` créé par la boutique et le village.
- **Appelant** : `ui_shop::preview` et `main.rs` (rendu village, fond titre).
- **Fonction** : `Timeline::sample` avec `tick_ms = WORLD_TICK_MS (1)`.
- **Origine de la donnée** : `AFrame.time`, constante client `WORLD_TICK_MS`.
- **État attendu (client)** : non établi pour l'original (tick natif non
  décodé, commentaire de confiance basse déjà présent).
- **Résultat mesuré** : l'aperçu boutique et le fond titre utilisent
  `elapsed_ms = 0` (première pose de l'animation), le village utilise le temps
  écoulé global non mis en pause par objet. Aucune preuve de durée ou de pose
  d'origine n'est disponible ici.
- **Confiance** : élevée sur le comportement du client ; ouverte sur l'original.
- **Suite** : propriétaire FAU04 / ANI01 / VIL04.

## Limites

- Pas de Ghidra ni de comparaison de captures : l'identité visuelle des poses,
  l'échelle et le rôle exact de `anim` dans l'original ne sont pas tranchés.
- Les comptages viennent du cache local en lecture seule ; aucune donnée
  propriétaire n'est copiée dans Git, seuls des totaux et des constats de code
  figurent dans cette note.
- Aucun essai graphique `./dev build` / `./dev smoke` n'a été lancé : le périmètre
  est en lecture seule et aucun code client n'a été modifié.
- Les tests exécutés ne couvrent pas directement la résolution BSPRITE des
  éléments ; `preview_transform` est testé seul.

## Prochain contrôle

1. Faire valider par l'intégrateur les constats F1 et F2 sur `main.rs`
   (propriétaire du filtre `shop` et de `has_sprite_source`).
2. Confier F3/FAU01 à la vérification des ressources de stade de l'original
   quand une source documentée sera disponible.
3. Pour F4, ajouter un contrôle qui distingue « source absente », « blob
   indécodable » et « animation hors bornes » sans publier d'identifiant privé.
4. Rejouer le chemin boutique → achat → village sur un profil isolé quand une
   correction client sera livrée.
