# GEO08 — États et dimensions des boutons

Audit et correction, base `4c901a00b9b1921ffb24130f8b9075957c7a3b72`, branche
`agent/ui-lot-geo03-geo04-geo08`, worktree `ui-lot-geo03-geo04-geo08`
(28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/ui_reborn.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/ui_shop.rs`,
`ui_nursery.rs`, `ui_quests.rs`, `ui_minigames.rs`, `ui_menu.rs`, `ui_hud.rs`,
`crates/reborn-render/src/scenes/mod.rs`, `research/37-reborn-render.md`,
`research/65-ui-socle.md`. Aucune session Ghidra, aucune capture, aucune
comparaison d'image.

---

## 1. Décisions et méthode

- **D1 — Le focus est un état du bouton d'action.** `ButtonState` porte
  `focused`, mais `ui_reborn::action` l'ignorait : `state_of` (`ui_hud`) et les
  appelants passaient bien un état de focus, aucun anneau n'était dessiné.
  `action` applique désormais le même `focus()` doré que `button`/`tab` et
  `ui_menu`.
- **D2 — Aucun saut de géométrie.** `ActionLook` ne contient que des décisions
  de rendu (aplat, reflet, anneau) ; les bornes et le stylo du libellé ne
  dépendent jamais de l'état. L'anneau est dessiné hors des bornes
  (`x−2, y−2, w+4, h+4`), comme `button`.
- **D3 — Palette R12 intacte.** Les aplats (`GREEN`, `SHOP`, variantes
  survol/pression/désactivé) sont les mesures des PNG R12 déjà présentes dans
  le kit. Les contrastes relevés sont consignés, pas retouchés : la fiche ne
  change aucune couleur pour rester 1:1.

Constats (entrée, appelant, fonction, origine de la donnée, attendu, mesuré
avant, confiance) :

| # | Constat | Entrée | Appelant | Fonction | Origine | Attendu | Mesuré avant | Confiance |
|---|---|---|---|---|---|---|---|---|
| G1 | État de focus sans rendu sur le bouton d'action | `ButtonState { focused: true }` | `ui_menu.rs:705`, `ui_hud.rs` `state_of` (via `button`), `ui_shop/nursery/quests/minigames` `hovered_state` (`focused: false`) | `ui_reborn::action` | `ButtonState.focused` (`ui_reborn.rs`) | anneau de focus visible, comme `button`/`tab` | `action` ignorait `state.focused` : aucun anneau | élevée (code) |
| G2 | Bouton désactivé sans réaction visuelle | `enabled = false`, survol et pression actifs | idem | `action_color` | `enabled` passé par l'appelant | aplat et reflet figés | conforme : `action_color` renvoie le gris `(91,115,128)` pour tout état, `highlight = enabled && !pressed` | élevée (test) |
| G3 | Blocage d'un bouton désactivé | clic sur une entrée indisponible | `ui_shop.rs` `hits.add(..)` sous `!status.locked` ; `Scene::click` via `Element::action()` (`enabled`) | `Rows` / `Scene` | `enabled` du contrôle | aucune action déclenchée | conforme, hors `ui_reborn` : le clic n'entre jamais dans `Rows` | élevée (code) |
| G4 | Contraste des libellés blancs | libellé `WHITE` sur chaque aplat | `draw_button` des modules (`text_in`) | `action_color` | mesures R12 (`research/32`, `63`) | lisible ; AA (≥ 4,5) pour l'état inactif | primaire 2,54 (normal) / 2,09 (survol) / 4,60 (pression) ; secondaire 2,95 / 2,31 / 4,95 ; désactivé 4,99 | élevée (calcul WCAG) |
| G5 | Cinq états visuellement distincts | normal, survol, pression, focus, désactivé | idem | `action_look` | `ButtonState` + `enabled` | cinq rendus distincts | conforme après G1 (le focus ne diffère que par l'anneau) | élevée (test) |

**Correction (G1)** — `ui_reborn::action` : extraction du rendu logique
`ActionLook { fill, highlight, focus }` et `action_look(primary, enabled, state)`
(purs, testables sans GL) ; `action` dessine `focus(r)` quand `look.focus`.
`ui_menu` dessine déjà l'anneau de son côté : l'anneau est alors tracé deux
fois au même endroit (même couleur opaque, aucun effet mesurable) ;
l'appel redondant pourra être retiré par l'intégrateur (`ui_menu.rs:707`).

**Non corrigé (G4)** — les contrastes du survol et de l'aplat nominal sont
sous 4,5:1 pour du texte blanc, mais ces aplats sont les mesures R12 du
client. Changer la couleur du libellé ou des aplats sortirait du 1:1 ; la
décision revient au propriétaire (EXT/ART), pas à cette fiche.

---

## 2. Vérifications par résolution et par état

| État | Aplat (primaire / secondaire) | Reflet | Focus | Bornes | Stylo du libellé |
|---|---|---|---|---|---|
| normal | `GREEN` / `(224,125,18)` | oui | non | inchangées | inchangé |
| survol | `(103,202,30)` / `SHOP` | oui | non | inchangées | inchangé |
| pression | `(54,134,0)` / `(170,92,10)` | non | non | inchangées | inchangé |
| focus | identique au normal | oui | **anneau doré** | inchangées | inchangé |
| désactivé | `(91,115,128)` | non | non | inchangées | inchangé |

Dimensions utiles : la géométrie du bouton ne dépend que de `Bounds` ; les
quatre résolutions (938×522, 1168×730, 1280×720, 1024×768) n'introduisent
aucun cas propre à un état. L'anneau de focus reste dans la marge de 2 px
autour du contrôle, sans déplacer le libellé ni l'icône (icônes dessinées par
`ui.skin.currency`/`skin` à partir du même rectangle, ex. `balances` dans
`ui_reborn.rs`).

Langue longue : libellé allemand synthétique de 68 glyphes
(`Sonderangebot: Mammutschutzgebühr Übergangsrabatt für alle Bewohner`,
largeur 8 px/glyphe, aucun cache ni police) : `fit_label` descend au plancher
`MIN_LABEL_SCALE` (0,55) puis tronque par `...` dans la même boîte ; bornes et
stylo inchangés.

---

## 3. Tests ajoutés (`ui_reborn::tests`)

| Test | Contenu |
|---|---|
| `action_states_show_five_visuals_without_moving` | primaire et secondaire : cinq états distincts, focus sans changement d'aplat, reflet supprimé à la pression, bouton désactivé insensible au survol et à la pression, bornes et stylo identiques dans tous les états, libellé long réduit et tronqué sans déplacer la boîte |
| `action_label_contrast_per_state` | contrastes WCAG 2.x du libellé blanc sur chaque aplat (valeurs mesurées R12 : 2,54 / 2,09 / 4,60 et 2,95 / 2,31 / 4,95) et plancher AA ≥ 4,5 pour l'état désactivé (4,99) |

Test existant réutilisé : `measured_palette_and_button_states` (égalité de
l'aplat désactivé sous pression).

---

## 4. Branchements attendus (transmission à l'intégrateur)

Aucun branchement `main.rs` n'est nécessaire : `ui_reborn::action` garde sa
signature
(`fn action(ui: &Ui<'_, '_>, bounds: Bounds, primary: bool, enabled: bool, state: ButtonState, a: f32)`).

Deux suivis facultatifs :

- `ui_menu.rs:705-708` : l'anneau de focus y est déjà dessiné après `action` ;
  il peut être retiré (le composant partagé s'en charge).
- `ui_hud.rs` `state_of` alimente `focused` pour `button` (journal, avatar) ;
  `ui_shop/nursery/quests/minigames` `hovered_state` fixe `focused: false` :
  le jour où ces modules porteront un focus clavier, `action` l'affichera sans
  autre changement.
- Décision propriétaire attendue sur G4 (contraste sous 4,5 en nominal et
  survol) : aucune modification proposée dans cette fiche.

---

## 5. Limites et points ouverts

- Les fonctions de dessin (`action`, `focus`) ne sont pas exécutées en test :
  pas de contexte graphique en test unitaire. La partie pure (`ActionLook`,
  `action_look`, contrastes, géométrie) est testée ; l'anneau réellement tracé
  n'est pas visualisé.
- Aucun essai client avec cache : tests synthétiques sans texture ni police.
- G3 (blocage du clic) vit dans `Rows`/`Scene` et les appelants, déjà couverts
  par GEO04 ; il n'est pas retesté ici.

---

## 6. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app ui_reborn::tests` | `26 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `279 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/ui_reborn.rs` | formaté |
| `./dev agent check` | OK : 279 tests app, 90 core, 143 tests Python, clippy sans alerte sur ce fichier |
| `./dev build` | OK (binaire debug reconstruit) |
| `./dev smoke` | OK : mode 0, 120 images, `297.7 FPS`, `commit a13cf7be48342d4b847f83ca4d46a474eed0b733` |

---

## 7. Remise

- Branche `agent/ui-lot-geo03-geo04-geo08`, fichier
  `crates/reborn-app/src/ui_reborn.rs` (`ActionLook`/`action_look`, anneau de
  focus dans `action`, 2 tests) et cette note.
- Prochaine vérification : retirer l'anneau redondant de `ui_menu.rs` lors
  d'une fiche sur `ui_menu.rs` et rejouer l'état de focus clavier d'un bouton
  d'action sur le client local.
