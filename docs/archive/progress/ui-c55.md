# C55 — Filtrer le premier lancement et les appuis interrompus

Base du lot bfd1312d1a482e28cff939a360fc57ab8e0bae65, branche agent/ui-lot-prerequis-c.
Périmètre dans crates/reborn-app/src, ui_tutorial.rs et câblage main.rs si nécessaire.
Village → first_session. Convention locale de confiance moyenne, une carte décodée indique une reprise. La seule indication village est l’introduction, sans cible monde établie.

| État et action | Attendu et observation | Verdict et preuve |
| --- | --- | --- |
| Langue absente ou vide, carte restaurée | Pas de modale | Vérifié, restored_or_empty_intro_and_cancelled_press_do_not_advance |
| Redimensionnement ou sortie de cible | Annulation sur trois tailles | Vérifié, même test |
| Étape passée ou fermeture | Reste terminée | Vérifié, completed_never_restarts |

Compilation initiale corrigée en comparant la taille par représentation binaire. Reprise testée par indicateur, pas de décodage de première action. Prévoir Session::tutorial_step() -> Option<TutorialStepId> au lancement et tester une sauvegarde à mi-parcours. Cible masquée non vérifiée faute de cible documentée.

Source et confiance élevée pour les assertions locales sur données synthétiques.
Identité visuelle, périphérique tactile et comportement original non vérifiés.
Suite réussie avec `bash tools/agent.sh env cargo test --locked -p reborn-app`.
