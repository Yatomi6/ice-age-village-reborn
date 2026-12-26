# C1 — Correctifs client rapides (PC-06, PC-08, PC-11, PC-18)

- **Identifiant** : C1 (worktree `agent/correctifs-clic`)
- **Objectif** : corriger quatre défauts fonctionnels du client relevés en V11
  (plan `docs/validation/plan-corrections-1to1.md`) :
  - **PC-06** — supprimer l'achat implicite au clic sur le sol vide
    (`crates/reborn-app/src/main.rs`, branche `else if !shop.is_empty()` du clic
    monde, ~l. 4503-4525) ; ne déplacer l'aperçu de placement que sur une action
    de placement explicite ; ne collecter que sur une action ciblée ; test
    unitaire « clic sol vide = aucun achat, aucune collecte ».
  - **PC-08** — formater les substituants `.LANG` (`Quest_SkipBTN` « Passer pour
    %i\[29] ») ou masquer le bouton si la valeur n'est pas disponible ; test de
    rendu de chaîne à substituant ; documenter la convention de formatage
    retenue (nouvelle note `research/54-formatage-lang.md`, provenance/confiance).
  - **PC-11** — ajouter une étape de confirmation d'achat distincte (second
    `Entrée`/bouton Confirmer) en cherchant une clé `.LANG` existante ; si
    aucune clé sourcée n'existe, documenter le comportement retenu et sa
    confiance sans inventer de libellé propriétaire non sourcé.
  - **PC-18** — remplacer le repli silencieux `unwrap_or_else(|| name.to_string())`
    par un libellé générique localisé + diagnostic journalisé (hors capture) ;
    test de couverture des clés du catalogue.
- **Priorité** : P0/P1
- **Dépendances** : R9, R10b, R11, V12 (fusionnés).
- **Fichiers autorisés** : `crates/reborn-app/src/main.rs`,
  `crates/reborn-app/src/scene_ui.rs`, tests de `crates/reborn-app/`,
  `docs/progress/correctifs-clic.md`, `research/54-formatage-lang.md`.
- **Fichiers interdits** : `AGENTS.md`, `PROGRESS.md`,
  `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
  `crates/*/AGENTS.md`, `docs/progress/board.md`, assets, sauvegardes, secrets,
  cache utilisateur.
- **Critères de réussite** : clic sur sol vide sans effet ; `Quest_SkipBTN`
  formaté ou masqué ; achat avec confirmation distincte ; plus de nom brut
  `ani_*` affiché ; tests unitaires ajoutés ; suite verte.
- **Tests** : tests ciblés `cargo test -p reborn-app --locked` puis
  `./dev agent check`.
- **Livrables** : code + tests + note `docs/progress/correctifs-clic.md`.
- **Conditions d'intégration** : branche propre, `./dev agent finish`, SHA complet.
