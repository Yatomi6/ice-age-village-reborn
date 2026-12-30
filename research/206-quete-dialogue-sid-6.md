# 206 — La réplique de Sid pendant le glissement de la caméra (lot `quete-dialogue-sid-6`)

## 1. Pourquoi elle ne s'affichait jamais (établi, par lecture du code)
- `hud.rs::draw` sortait avant le bloc de la réplique : `second.shows_lines()` →
  `return` (dialogue Manny ↔ Sid), puis `!draws_p0_layer(family.stage, …)` →
  `return`, puis `self.step == Stage::Market` → `return market.draw(…)`, puis
  `level_up_open()` → `return`, puis `labels.font()` absent → `return`. Le bloc
  de la réplique était le **dernier** de `draw` : aucune de ces sorties ne le
  laissait s'exécuter après l'achat du paresseux.
- Second défaut, de moment : la condition était `second.shows_lines() == false`
  (file P55 finie **et** village revenu) au lieu du début du mouvement de caméra.

## 2. Le moment (sourcé)
`004e8604` enfile `006f3dfc(0)` (acteur 0, sortie commune de la file) →
`006f611c` → `00499958` → `008699d4` → **`00869bcc` (`Pan::glide`)**, le retour
glissé vers Sid. `006f3dfc(1)` (`004e7864`, acteur 1, avant l'attente de 1000 ms)
ne glisse pas (`Pan::new`). Le signal est donc `arms_the_sid_glide(actor)`
(`actor == 0`), posé dans `hud.rs` au moment de `scene.focus_story_actor(actor)`.

## 3. Correctif
- Nouveau champ `sid_glide: Cell<bool>` (`hud.rs`), armé sur `006f3dfc(0)`.
- `quest_greeting_due(sid_glide, quest_offer.is_some(), quest_greeting)` : due
  une seule fois dès le glissement, **pendant** le mouvement, sans attendre le
  retour au village.
- Le bloc (armement + `draw_widget`) est remonté juste après le bloc du second
  dialogue, avant les couches du tutoriel — c'est la cause du « jamais affiché ».
- Sondes `U042` retirées (`hud.rs` : `point()`, `quest_diag` ; `intro.rs` : les
  `eprintln!` du `need!`).

## 4. Inchangé (vérifié par les tests)
Le clic sur la réplique la referme (`release_at`, avant `clicked_panel_phase`) ;
P24 reste réservé au clic sur la bulle (`clicked_panel_phase(bubble, acteur 0)`).

## 5. Limite
Le chemin interactif niveau 2 → village n'a pas pu être rejoué ici (comme au lot
-5) : la preuve est le code et `cargo test --locked -p reborn-app` (152 tests).
