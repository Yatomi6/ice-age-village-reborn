# Relais B4 — fond de boutique mesuré

| Grandeur | Modèle repris | Mesure / lecture de la capture originale |
|---|---|---|
| Viewport | supposé 960 × 600 | Image 1914 × 1048 ; pixels actifs x=25..1887, y=0..1047, soit 1863 × 1048. `REFERENCE_HEIGHT=640` (`crates/reborn-app/src/loading.rs`) donne 1,6375 px/logical et une largeur visible d’environ 1138 unités. |
| Boîte P19 | 924 × 555 à (14, 57) | Projection ≈1513 × 909 px, autour de (193, 93), ±15 px ; le cadre visible tombe vers x=190..1710, y=93..1000. |
| Part de l’écran | 96 % × 92,5 % | Sur l’aire logique complète ≈1138 × 640 : 81,3 % × 86,7 %. Dans la boîte de conception 960 × 640 centrée : 96,25 % × 86,7 %. Le 92,5 % provient du dénominateur 600, qui n’est pas la hauteur logique du rendu. |
| Eau visible | 14 px de chaque côté et bande basse | Marges latérales ≈168 px à gauche et ≈181 px à droite (±15), de y≈535 à y≈950 ; le bas est recouvert par neige/rochers dès y≈990, pas par l’eau. |
| Bande de ciel | `SKY` uniforme, origine d’eau y=327 | Transition progressive vers l’eau vers y≈520–540 px ; `327 × 1,6375 = 535,5 px`. Le ciel mesuré est dégradé : à x=50, RGB (42,163,229) à y=0 et (103,204,237) à y=250. |
| Période horizontale | pas sourcé 235,2 unités | Projection ≈385 px à l’échelle de la capture ; non mesurable directement, les fenêtres d’eau visibles (≈168/181 px) sont chacune plus étroites qu’une période. |
| Bord haut P19 | y=57 | y≈93 px dans la capture, ±15 px, compatible avec `57 × 1,6375 = 93,4 px`. |

## Constat et périmètre

- Capture consultée en lecture seule : `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png` (hors dépôt). Aucune capture ni asset propriétaire n’a été copiée.
- Le viewport de l’application est élargi par le ratio de fenêtre ; le code le fait déjà dans `village.rs` avec `width = (size[0] as f32 * (REFERENCE_HEIGHT / size[1] as f32)) as u32` et `Viewport::new([width, 640], size)`. La largeur 960 n’est donc pas la largeur totale du viewport.
- Le point d’eau `y=327` est cohérent avec la transition de la capture. L’animation et le pavage déjà sourcés ne sont pas modifiés.
- La divergence restante est visible hors P19 : la capture montre un ciel dégradé, un nuage, la bordure neigeuse et des rochers. Le chemin local `Stage::Market` efface avec `SKY` uniforme, ajoute la sprite d’eau `/58` 006 (`606`) et ne parcourt pas `ground_frames` ni `plot_layers` (`crates/reborn-app/src/loading/village.rs`, branche autour de 1531–1603).
- Le dump confirme `00494228 → 004cff30 → 004d0208 → 00497640` ; `0051ad10` est un autre appelant. Les extraits bornés consultés n’établissent pas quelle passe native ni quels assets fournissent le ciel périphérique, le nuage et la neige/les rochers. Il n’y a donc pas de correctif visuel sourcé à appliquer dans `village.rs` ; inventer un calque serait contraire à la règle d’or.
- Aucun changement à `village.rs`, `UNKNOWNS.md`, `PROGRESS.md` ou `docs/progress/board.md` : le relais interdit ces fichiers partagés pour cette tâche, et la source du décor manquant reste à établir.

## Entrée `UNKNOWNS.md` à ajouter par l’intégrateur

| ID proposé | Domaine | Inconnue | Source / raison | État |
|---|---|---|---|---|
| U044 | Boutique / décor périphérique | Passes natives, ordre et assets qui produisent le ciel dégradé, le nuage et la bordure neige/rochers visibles autour de P19 quand la boutique est ouverte ; les bandes latérales de cette capture ne permettent pas de vérifier une période horizontale complète. | Capture Waydroid du 30 décembre ; `004cff30`, `00494228`, `0051ad10`, `0052adb0` ; [198](../../research/198-b4-fond-boutique-mesure.md). | ouvert |

## Vérification

- `cargo test --locked -p reborn-app loading::village` : 66 passés, 0 échec.
- `./dev check` : à exécuter une seule fois après le commit de ce relais ; résultat dans le compte-rendu final.
- Essai propriétaire depuis la racine du dépôt : `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`. Le client affiche l’aperçu P19 courant (eau pavée sur fond bleu uniforme) ; ce n’est pas encore la composition périphérique complète observée sur la capture originale.