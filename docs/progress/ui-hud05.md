# HUD05 — Nom, étoile et niveau

Remise du 28 décembre 2026, base `e8e3698efe79e27693d889c62d75d6681e0038eb`,
branche `agent/ui-lot-hud-shop-2`, worktree `ui-lot-hud-shop-2`.
Écriture limitée à `crates/reborn-app/src/ui_hud.rs` et à cette note.
Travail sans Ghidra, sans capture, sans cache ; tests synthétiques.

## Réserves SRC04 et décisions

- Les états de fondu restent documentés (`name_alpha`, `xp_alpha`) ; HUD05 ne
  fige aucune durée ni aucun déclencheur (hors SRC04, propriétaire HUD07).
- **Aucun défaut établi dans le périmètre** : `hud_name` reproduit la règle
  décodée (repli `.LANG` `MessageHUD_Name` si vide, 7 scalaires Unicode puis
  `...` au-delà, `research/63` `5a9cb0`/`646818`/`4663ec`, élevée) ; le nom
  passe ensuite par `draw_hud_text`/`fit_label` (plancher C37), donc un nom de
  7 scalaires accentué n'est pas tronqué à tort dans sa zone. Le niveau est
  dessiné centré sur la fiche 16 (`layout.level.pen(0.72)`, `Align::Center`),
  avec une largeur utile `w − 4` ; 1 à 147 tiennent sans ellipse aux quatre
  tailles utiles.
- L'identité visuelle de la pastille/étoile de niveau (`skin.hud_frame(1, …)`)
  reste hors preuve (SRC04 : ressource de niveau incertaine) et n'est pas
  modifiée.
- Origine du nom : le client transmet `PlayerProfile.name` (sauvegarde
  `IceAgePlayerVO`) ; le panneau 51 « Nom du village » utilise la même clé
  `.LANG` (`research/64`). Aucun branchement `main.rs` modifié.

## Constats et mesures

| # | Entrée | Appelant | Fonction | Origine de la donnée | État attendu | Résultat mesuré | Confiance |
|---|---|---|---|---|---|---|---|
| 1 | Nom absent, blanc ou `None` | `main.rs` → `draw_hud` | `hud_name` | `profile.name` sinon `.LANG` `MessageHUD_Name` | Repli localisé, jamais de chaîne vide | `Some("Village été")` ; nom absent sans clé → `None` | Élevée (test) |
| 2 | Accents et scalaires Unicode (`Éléphan`, `é🙂34567x`) | idem | `hud_name` | Règle décodée 7 unités + `...` | Accents conservés, 7 scalaires exacts sans ellipse, 8e → `...` | `Éléphan` conservé, `Éléphant` → `Éléphan...` ; test existant étendu | Élevée (test) |
| 3 | Nom utile et libellé long synthétique, 4 tailles | `draw_hud` → `draw_hud_text` | `hud_text_layout`, `fit_label` | Zone fiche 10 (`w − 10`) | Tient dans la zone, plancher 0,55 puis `...` | `Éléphan` sans troncature supplémentaire ; libellé long borné et tronqué aux 4 tailles | Élevée (test) |
| 4 | Niveau 1, 9, 12, 147, 4 tailles | `draw_hud` §3 | `layout.level.pen`, `hud_text_layout` | Fiche 16 `(17,17) 30×23` | Plusieurs chiffres lisibles, texte centré dans la fiche | Aucune troncature (`shown == texte`), largeur bornée, `pen.x == centre de la fiche` | Élevée (test) |

## Fichiers modifiés

- `crates/reborn-app/src/ui_hud.rs` : test
  `hud_name_and_level_fit_their_zones_without_arbitrary_cut`.
- `docs/progress/ui-hud05.md` : cette note.

## Commandes réellement exécutées

- `bash tools/agent.sh env cargo test --locked -p reborn-app ui_hud::tests`
  → `26 passed; 0 failed`.
- Vérifications de remise (`cargo test -p reborn-app`, `./dev build`,
  `./dev smoke`, `./dev agent check`, `./dev guard`) dans la note de lot.

## Limites

- Aucun rendu pixel : les assertions portent sur le texte produit, l'échelle
  `fit_label` et le centre logique de la fiche 16.
- L'échelle préférée (0,72/0,8) et le plancher 0,55 restent des conventions
  client (C37) ; aucune taille native de police n'est déduite.
- L'icône « étoile »/pastille de niveau reste non rapprochée (SRC04).

## Branchement `main.rs`

Aucun requis : `draw_hud` garde sa signature ; le nom provient toujours de
`profile.name` (`main.rs` l. 5765) et le niveau de `game.level`.

## Prochain contrôle

HUD07 (jauge XP et temporisation) réutilise `draw_hud_text` et les bornes de
largeur ; vérifier à l'écran, dans un profil isolé, un nom de 7 caractères
accentué et un niveau à trois chiffres.
