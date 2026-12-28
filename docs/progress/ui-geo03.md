# GEO03 — Découpe des listes et panneaux imbriqués

Audit et correction, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`, branche
`agent/ui-lot-geo03-geo04-geo08`, worktree `ui-lot-geo03-geo04-geo08`
(28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/ui_reborn.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/ui_hud.rs`,
`crates/reborn-app/src/scene_ui.rs`, `crates/reborn-render/src/layout.rs`,
`research/37-reborn-render.md`, `research/65-ui-socle.md`. Aucune session Ghidra,
aucune capture, aucune comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — La découpe gouverne aussi le clic.** `ClipStack` ne portait que la
  géométrie du scissor GL (`current`, `push`, `pop`, `clear`). Aucune API ne
  rapprochait la découpe d'un point de clic : un enfant masqué restait donc
  cliquable pour tout appelant qui ne refaisait pas l'intersection à la main.
  Ajout de `Clip::contains`, `ClipStack::visible` et `ClipStack::visible_rect`.
- **D2 — Bornes incluses.** `Clip::contains` compare `>=` / `<=`, comme les
  hitboxes décodées (`6642c0`, `village_hit`) et `Bounds::contains` (GEO02),
  pour ne pas créer une bande morte d'un pixel entre la découpe et la cible.
  Un clip vide (`w <= 0` ou `h <= 0`) ne contient aucun point, pas même son
  origine.
- **D3 — Aucun changement de comportement existant.** `push`, `pop`, `clear`,
  `intersect`, `current`, `depth` et la conversion `rect()` sont inchangés ;
  les appelants actuels (`ui_hud::action_clip`) gardent le même résultat.

Constats (entrée, appelant, fonction, origine, attendu, mesuré avant, confiance) :

| # | Constat | Entrée | Appelant | Fonction | Origine | Attendu | Avant | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | Aucune découpe ne relie le dessin au test de clic | listes et colonnes découpées (`ui_hud.rs` `clip` du tiroir, `actions_clip`, cellules) | `ui_hud::draw_hud` (`clips.push/pop`), `village_hit` (pas de clip) | `ClipStack` (`ui_reborn.rs`) | rectangles de découpe et de dessin | un point hors du clip courant ne peut atteindre aucun enfant | `ClipStack` n'expose que `current`/`push`/`pop`/`clear` : aucun test de point | élevée (code) |
| G2 | Clip vide : origine encore « dedans » | clip `w = 0` ou `h = 0` | `Clip::intersect` après `push` disjoint | `Clip::contains` (nouveau) | intersection bornée à zéro | aucun point accepté, y compris `(x, y)` | non testable avant ; `Bounds::contains` de `(0,0,0,0)` acceptait son origine | élevée (arithmétique) |
| G3 | Défilement : enfant sorti de la fenêtre | liste défilée, `scroll` arbitraire | appelant de liste (aucun n'utilise encore `ClipStack`) | `ClipStack::visible_rect` (nouveau) | rectangle enfant défilé ∩ clip | partie visible cliquable, partie masquée refusée | aucune intersection disponible | élevée (arithmétique) |
| G4 | Fermeture anticipée | `clear` ou `pop` surnuméraire en cours de dessin d'un panneau | `ui_hud::draw_hud` | `ClipStack::clear` / `pop` | pile de clips | base restaurée, `depth() == 0`, aucun clip perdu | conforme (`base` et `stack` séparés) — couvert par test | élevée (test) |

**Point non retenu comme défaut** — la colonne d'actions du tiroir droit a une
hitbox élargie (`HudLayout::hit`, ±2 et +10 en X, décodée `6642c0` / branche
`*1982e88 = 0`) plus large que la découpe de dessin `actions_clip` : mesuré
8 px physiques de bande haute cliquable hors découpe à 938×522 (et 9 px à
1168×730 et 1280×720, 8 px à 1024×768). Cette marge est une règle de tolérance
décodée du client, pas un défaut de découpe : elle reste inchangée et hors du
périmètre de cette fiche.

---

## 2. Vérifications par résolution

Liste défilante synthétique (fenêtre 300×200 du canevas 938×522, lignes de
30 px, aucune donnée de cache) projetée par `ScreenMap` :

| Fenêtre | Clip physique | Ligne visible | Ligne masquée | Ligne à cheval | Après défilement |
|---|---|---|---|---|---|
| 938×522 | `(100,80) 300×200` × 1.0 | clic accepté | refusée | partie visible seule | ligne 8 redevient cliquable |
| 1168×730 | uniforme centrée | idem | idem | idem | idem |
| 1280×720 | uniforme centrée | idem | idem | idem | idem |
| 1024×768 | uniforme centrée | idem | idem | idem | idem |

Empilement : deux `push` puis deux `pop` restaurent la découpe précédente
(clip extérieur puis clip initial), `clear` vide la pile, `pop` surnuméraire
laisse la base. Aucun libellé `.LANG` n'intervient : la découpe ne porte pas de
texte (langue longue sans objet ici).

---

## 3. Tests ajoutés

| Test (`ui_reborn::tests`) | Contenu |
|---|---|
| `masked_child_under_a_clip_never_takes_a_click` | quatre résolutions utiles : clip physique, bornes incluses, enfant visible accepté, enfant sous la fenêtre refusé, enfant à cheval limité à sa partie visible, défilement, second clip imbriqué puis retrait (découpe précédente restaurée), clip vide (aucun point accepté), `clear` (fermeture anticipée), `pop` surnuméraire |

Test existant réutilisé : `nested_clips_restore_the_initial_clip` (deux
empilements puis retrait, clip initial restauré).

---

## 4. Branchements attendus (transmission à l'intégrateur)

Aucun branchement n'est nécessaire pour les appelants actuels : `push`, `pop`
et `current` gardent leur signature et leur résultat. Pour qu'un enfant masqué
ne prenne effectivement aucun clic dans le HUD, l'appelant doit filtrer sa
cible par la découpe :

- `ui_hud.rs` `HudLayout::controls` / `scene_ui.rs` `village_hit` : tester le
  point contre la découpe du tiroir (`actions_clip` pour les 5 actions) avec
  `ClipStack::visible`, uniquement si le décodage confirme que la tolérance de
  clic ne s'applique pas hors découpe (question ouverte, voir §5).
- futures listes défilantes (`ui_shop`, `ui_quests`, `ui_collections`,
  `ui_inventory`) : pousser le clip de la fenêtre de liste, calculer
  `ClipStack::visible_rect(Clip::from_rect(enfant_défilé))` et ignorer un
  enfant dont le rectangle visible est vide avant tout test de clic.

Test attendu côté intégrateur : clic dans la partie visible d'une ligne
défilée → sélection ; clic dans la partie masquée → `None`.

---

## 5. Limites et points ouverts

- La tolérance de clic du HUD (`hit` ±2 / +10) est décodée du client original
  (confiance élevée sur le code, non vérifiée à l'exécution). Savoir si le
  client d'origine borne cette tolérance à la découpe de dessin est **inconnu** :
  la fiche ne tranche pas, laisse la géométrie inchangée et laisse la question
  à HUD09/HUD10 et à l'intégrateur.
- Les listes défilantes réelles du client (boutique, quêtes, collections)
  n'utilisent pas encore `ClipStack` : le défaut G1 est corrigé au niveau de
  l'API commune, pas encore branché sur ces écrans (chemins en lecture seule
  ici).
- Aucun essai client avec cache : les tests sont synthétiques, sans textures ni
  polices ; le scissor GL réel (`ui_hud::action_clip`) n'est pas mesuré à
  l'écran.

---

## 6. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests` | `24 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `270 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/ui_reborn.rs` | formaté |
| `./dev agent check` | OK : 279 tests app, 90 core, 143 tests Python, clippy sans alerte sur ce fichier |
| `./dev build` | OK (binaire debug reconstruit) |
| `./dev smoke` | OK : mode 0, 120 images, `297.7 FPS`, `commit a13cf7be48342d4b847f83ca4d46a474eed0b733` |

---

## 7. Remise

- Branche `agent/ui-lot-geo03-geo04-geo08`, fichier
  `crates/reborn-app/src/ui_reborn.rs` (API de découpe cliquable + test) et
  cette note.
- Prochaine vérification : brancher `ClipStack::visible` sur les listes
  défilantes lors des fiches GEO06/BOUT03/QST02 et rejouer le clic dans la
  partie masquée d'une ligne.
