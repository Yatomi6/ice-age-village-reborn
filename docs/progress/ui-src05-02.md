# SRC05-02 — Reprise sans atlas

main.rs uniquement. needs_recovery(usize) accepte un atlas ou plus. recovery_action arbitre Échap, Entrée et les deux rectangles de draw_recovery. recovery_labels utilise la préférence locale et la langue alternative. Aucun diagnostic de cache absent identifié dans research/65 §2, donc MessageQuestionMark, MainRetry et MainQuit, avec flèche et croix sans langue. Géométrie propre à la reprise, convention client. Aucune intervention sur scene_ui.rs ni sur le chargement normal.

cargo test --locked -p reborn-app isolé, 268 réussis et un ignoré. recovery_empty_partial_ready_and_input vérifie aussi la séparation des rectangles et la réduction sans coupe. ./dev build et ./dev smoke réussis. Profil temporaire, répertoire vide, après correction de l’événement X11 synthétique, Entrée maintient le processus puis Échap donne le code 0. À revoir avec EXT01 si un diagnostic dédié est identifié.

Base du lot `263ff0dadc5a2fcf057d2bcac1519d55fdbaae72`, branche `agent/ui-lot-src05-suites`.
