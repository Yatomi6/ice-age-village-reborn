# RG1 — Ghidra · questions résiduelles HUD

Base de diagnostic `f05db06`. Vérifier le [tableau](../../board.md) avant attribution. Dépendances — constat non résolu.

## Périmètre

docs/progress/ui-rg1.md. Les fichiers Rust sont sous `crates/reborn-app/src/`. Réserver les chemins avant écriture. Lire AGENTS.md, les consignes de la crate et [la revue](../../ui-revue.md).

## Travail et recette

Audit conditionnel. Les notes 63, 68 (§9–10) et 69 existent déjà. Ne pas relancer C19/C27 en bloc. Examiner d’abord le cache, les traces du client et les captures disponibles. Pour chaque question indiquer preuve existante, hypothèse, confiance et ce qui manque.

- R01/R02 — les associations des ressources 200, 201, 202, 500, 501 et 903 sont peu sûres. Distinguer un chargement manquant d’un défaut de composition. Le rôle de la fiche 92 reste ouvert.
- R01 — la hauteur logique générale et les ancrages hors formats mesurés sont incertains. Demander une seconde observation comparable avant de généraliser.
- R03 — le déclenchement et le pas du fondu manquent. Une image fixe ne donne pas la chronologie.
- R04 — distinguer variante de fenêtre et défaut de câblage. Les débordements de texte et contrôles hérités sont reproductibles sans Ghidra.

Si une question reste sans preuve, l’inscrire pour revue Ghidra exclusive sur copie privée. Le projet local c27 existe, son ouverture n’a pas été vérifiée. Aucun export brut dans Git. Fermer chaque question par une source et un test, ou la laisser explicitement non vérifiée.

## Remise

Worktree isolé `agent/ui-rg1`, profil temporaire, cache en lecture seule. Suivre [la coordination](COORDINATION.md). Consigner dans `docs/progress/ui-rg1.md` le SHA de base, les sources, les essais, les écarts restants et la prochaine vérification. Pour toute correction, joindre un test de régression et rejouer le client. Captures et journaux hors Git. Terminer par `./dev agent finish`.
