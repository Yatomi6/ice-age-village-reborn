# ANI04 — Déplacement et orientation

Base df8a82fc21a0592ecc8a3196d68a6aa8f128596d, branche agent/ui-lot-ext06-ani04.
Périmètre de cette fiche limité à crates/reborn-app/src/main.rs et cette note.
Sources examinées dans les recherches 32, 37, 75 et les remises ANI03 et VIL04.

## Parcours en production

La boucle village projette les coordonnées de PlacedObject par iso.
VillageClocks::sync reçoit le temps et la pause. ResidentPlayback::item
regroupe désormais sample et la création de l'objet transmis à compose,
également utilisé pour le diagnostic des limites. Le pivot et l'échelle
restent ceux de la caméra. L'orientation et le déplacement local viennent
des AFrame, appliqués une seule fois par le rendu. Aucun défaut de mouvement
établi dans ce chemin, aucune correction de trajectoire ajoutée.

## Mesures synthétiques

resident_turn_pause_and_resume_keep_habitat_fixed injecte les ticks
0, 1, 2, 50, 90, 91 et 92. Rangs mesurés 0, 1, 2, 2, 2, 3 et 0.
À chaque zoom (0,5, 1 et 2), le milieu bas avance de deux unités locales,
reste au même endroit pendant le demi-tour, la pause et la reprise,
puis revient au pivot (32,40). Le miroir change au demi-tour puis à la
boucle. Aucun déclenchement d'action. Le second objet stationnaire garde
son contact (80,64) et son orientation. Confiance élevée pour ces commandes.

La simulation expose une case fixe, sans direction de marche ni limites
de promenade identifiées. L'arrêt testé est une pause du lecteur. L'habitat
du test est une piste distincte. Une trajectoire autonome, les limites réelles
et le contact anatomique restent inconnus. Prochaine vérification pour le
responsable simulation et l'intégrateur, établir une source de positions
et de bornes avant tout ajout de mouvement ou de contrainte.

## Vérifications communes EXT06 et ANI04

- bash tools/agent.sh env cargo test --locked -p reborn-app a réussi avec
  292 tests et un ignoré, dont les deux nouvelles régressions réussies.
- ./dev build et ./dev smoke réussis sous Linux, mode 0, 120 images.
  tools/bench.py via bash tools/agent.sh env avec profil temporaire, cache
  local en lecture seule et audio désactivé a chargé le village et terminé
  120 images en mode 2. Fenêtre demandée de 1280×720.
- ./dev agent check réussi avec 514 tests Rust réussis, trois ignorés et
  143 tests Python réussis. Avertissements de compilation et Clippy,
  notamment code sans appelant pour le panneau de niveau.
- python3 tools/infra/links.py et ./dev agent conflicts --mine réussis.
  Aucune comparaison de captures, interaction manuelle ou validation Android.
