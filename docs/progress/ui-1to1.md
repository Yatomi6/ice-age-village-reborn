# R11 — Interface 1:1

## Inventaire et provenance

Inventaire en lecture seule du cache privé `~/iav-cache` (aucun binaire ni
contenu propriétaire copié dans Git). Les atlas UI identifiés visuellement
dans les PNG locaux sont `24_004` (interface principale), `24_000` (devises),
`24_001` (portraits) et `24_002` (étoiles). Le code emploie uniquement
`24_004` pour les éléments ci-dessous :

| Atlas/module | Rôle UI | Source et confiance |
|---|---|---|
| `24_004` / 2 | gland | repérage visuel R7, confiance élevée |
| `24_004` / 14, 16 | fonds des boutons STUFF et GOALS | repérage visuel R7, confiance élevée |
| `24_004` / 27 | badge/étoile | repérage visuel R7, confiance élevée |
| `24_004` / 366 | bandeau HUD | repérage visuel R7, confiance moyenne |
| `24_004` / 467 | pièce | repérage visuel R7, confiance élevée |
| `24_004` / 471 | pastille, plaque et contrôle | repérage visuel R7, confiance moyenne |

Les clés `.LANG` `MessageHUD_Quest`, `MessageHUD_Tools`,
`Mainstore_category_*`, `MessageBreedingMenu_*`, `Quest_*` et
`MessageCollection_*` localisent les libellés et les écrans, pas les
coordonnées de modules. `21_001` référence les éléments du jeu et leurs
sprites/animations ; `21_002` les données de boutique ; `21_004` les quêtes ;
`21_005` les succès. Comme le constate `research/30-interface-1to1.md`
§§2, 4 et 6, aucune de ces tables ne donne une mise en page ni un lien
vérifié entre un libellé UI et un module. Aucun lien supplémentaire n’a été
inventé.

## Changements

- Les panneaux, sélections de lignes, onglets, contrôles, popup et bandeau
  utilisent les découpes de `24_004`; les grandes surfaces réutilisent les
  modules 471 et 366 avec une découpe 9-slice. Les icônes monétaires et le
  badge conservent leur rapport d’aspect.
- Filtrage linéaire des atlas artistiques redimensionnés ; les textures dont
  le nom logique commence par `1_` (atlas de polices bitmap) gardent le
  filtrage nearest.
- `Viewport::hud` applique un facteur uniforme maximal et centre le canvas
  938×522. Les positions de panneaux, boutons, labels et badge suivent ce
  canvas ; la conversion des clics inverse la projection et ignore les
  bandes de letterboxing.
- Tests ajoutés pour le filtrage, les coins 9-slice, la projection uniforme,
  les bandes de letterboxing et la sélection des lignes aux résolutions
  938×522 et 1280×720.

## Vérifications

- `bash tools/agent.sh env cargo test --locked -p reborn-app` — 48 tests OK.
- Le premier test `bash tools/agent.sh env cargo test --locked -p reborn-render`
  a révélé les anciennes attentes d'étirement. Après leur mise à jour,
  `hud_fits_uniformly_and_rejects_letterbox_clicks` passe (1/1) et les 23 tests
  renderer passent dans la suite workspace ci-dessous.
- `bash tools/agent.sh env cargo test --workspace` — succès ; 1 test de
  captures originales ignoré faute de `REBORN_CAPTURE_DIR`.
- `./dev build` — succès.
- `./dev smoke` — succès sur l’atlas synthétique, mode 0, 120 images ;
  résolution de fenêtre non consignée, ce résultat n’est pas une mesure
  comparative de performance.
- `./dev agent check` — succès.
- `cargo fmt --all --check` — non conforme, avec des écarts de format dans
  plusieurs sources non modifiées et dans les longues sources client ; aucun
  reformatage général n’a été appliqué.
- Aucune capture réelle n’a été produite : pas de serveur d’affichage isolé
  disponible et session Wayland partagée avec fenêtres actives. Aucun écran
  utilisateur n’a été déplacé ni remplacé.

## Limites restantes

- L’inset 9-slice est une heuristique calculée à partir de la taille du module
  (22 %), pas une donnée décodée du jeu ; les modules 366 et 471 restent à
  confirmer sémantiquement. Les variantes d’état/focus et les autres écrans UI
  ne sont pas encore toutes reliées à des modules originaux.
- Pas de capture ou comparaison pixel à pixel contre une référence originale
  avec le même profil. Le smoke n’ouvre pas le cache réel ; l’aspect final du
  panneau et du HUD reste donc à valider visuellement dans une session isolée.
