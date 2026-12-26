# R10b — Finalisation visuelle

Branche `agent/finalisation-visuels`, base R10 `81daa1a`.

## Résultat

- Corrige le libellé du bouton ouvrant le menu : `MessageHUD_Tools` désigne
  « STUFF » ; le bouton et l'en-tête du menu utilisent maintenant
  `MessageHUD_Tools_Menu` (clé relevée dans `research/30-interface-1to1.md`
  §4).
- Retire du menu les instructions clavier client présentées comme contenu du
  jeu. La page Événements ne fabrique plus de texte « calendrier
  indisponible » et n'affiche pas d'identifiant technique ou de valeur vide :
  un nom n'apparaît que si sa clé possède une traduction `.LANG` non vide.
- Ajoute des tests pour ces deux comportements. Aucun chiffre de gameplay,
  asset, table, texte propriétaire ou donnée de sauvegarde n'est embarqué.

## Vérifications

- `bash tools/agent.sh env cargo test --workspace` — réussi après les
  changements : 227 tests réussis, 2 ignorés.
- `bash tools/agent.sh env cargo test --locked -p reborn-app` — 46 tests
  réussis ; `... cargo test --locked -p reborn-app scene_ui` — 8 tests
  ciblés réussis.
- `./dev build`, `./dev smoke` et `./dev agent check` — réussis ; `agent
  check` inclut 52 tests Python. Clippy signale des avertissements déjà
  présents hors de ce changement.
- `./dev agent conflicts --mine` — 0 chemin partagé ; `git diff --check` —
  réussi.

## Limites restantes

- **La conformité visuelle 1:1 n'est pas établie.** `research/30` §2 et §9
  précise que le bloc UI d'origine n'est pas décompilé ; les coordonnées et
  tailles natives, états de sprites et durées d'animation ne sont donc pas
  connus. Les seules positions mesurées sont celles du HUD (§5), avec une
  confiance moyenne. Le catalogue de scènes confirme que les autres
  dispositions sont des conventions, pas des mesures (`research/46`).
- Le menu, le titre et les panneaux conservent des placements et dimensions
  client non vérifiés. Aucun logo original de titre n'est identifié. Les
  boutons n'ont pas de correspondance vérifiée entre les états originaux
  normal/pressé/focus/désactivé et les modules d'atlas ; leur parité de
  texture/position n'est pas démontrée.
- Les vues VIP, événements, statut du village, IAP, bonus quotidien, crédits
  et contact restent partielles. La table `21_014` ne contient pas les dates
  LiveOps, et les événements réseau ne peuvent être reconstitués sans leurs
  données de service (`research/31` §3.5).
- Les mini-jeux n'ont pas été vérifiés en partie sur un profil de niveau 3/30.
  Le popup de succès, les sons et les transitions n'ont pas été comparés à
  une capture/vidéo originale. Aucun nouveau test de parité pixel n'est
  possible avec les références disponibles dans V9/V10.
- Ces écarts ne sont pas complétés par des valeurs ou positions devinées :
  il faut une référence originale appariée et une extraction ciblée du bloc
  UI avant de prétendre à la conformité 1:1.
