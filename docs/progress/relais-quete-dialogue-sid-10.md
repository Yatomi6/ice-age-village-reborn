# Relais · `quete-dialogue-sid-10` — la réplique de Sid n'est plus recouverte

## Fait
- **Ordre d'affichage tranché (source)** : la réplique `QuestGiver` et la file du premier
  dialogue sont le **même** widget P55 (`panels/19_055.bin`, cas 55 de `005e1844`, ouvert
  par `006f4ae8` → `00497640`, research/78 et 144) ; la pile des panneaux (`005f68d0`) le
  parcourt une seule fois. Correction (b) : `loading.rs` ne peint plus la file du premier
  dialogue pendant que la réplique occupe P55 (`intro_file_shown`).
- `hud.rs` : `Habitat::quest_reply_open()` (`pub(crate)`) factorise l'état « réplique
  ouverte » ; il sert aussi au gel du marcheur (`hold_walker`), sans changer son sens.
- Test déterministe : `loading::tests::la_replique_de_sid_occupe_seule_le_widget_p55`.
  `cargo test --locked -p reborn-app` : 160 passés, 0 échec.
- **Agencement mesuré (research/216)** : aucune constante à corriger — cadre, bulle, queue,
  portrait, texte et flèche sortent des enregistrements bsprite de `19_055` et les boîtes
  mesurées les confirment (research/218 §4). Rien n'a été codé en dur.
- Non cassé par construction : P24 au clic sur la bulle, panneau 0xb, barre du HUD, pan
  `guide_to_habitat`, marche après la réplique, achat du bébé (aucun de ces chemins n'est
  touché ; seule la peinture de la file du premier dialogue est conditionnée).

## Reste à faire
- **Vérification à l'écran** non faite ce lot : capturer le client pendant la réplique
  (`xvfb-run -a -s "-screen 0 1280x720x24"`, `magick import -window root`, hors dépôt) et
  comparer avec `~/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`.
- La flèche reste une **mesure, ± 8 px** (`QUEST_ARROW_TIP_RATIO = 0.53`) : l'adresse qui
  la pose hors widget P55 n'est pas identifiée → UNKNOWNS (voir la réponse du lot).
