# V12 — Plan de correction 1:1 priorisé (plan-corrections)

## Résultat

- Plan unique consolidé V9/V10/V11 rédigé dans
  `docs/validation/plan-corrections-1to1.md` : **22 items uniques** (5 P0,
  11 P1, 6 P2), dédupliqués par cause/écran, chacun avec écran, écart observé,
  preuve, correction attendue, dépendance et effort.
- Note de recherche `research/53-plan-corrections.md` : sources, méthode,
  matrice de traçabilité items sources → `PC-NN`, bilan chiffré, limites.
- Points résolus vérifiés listés séparément (glyphes magenta, menu `M`, prix
  `0`, recouvrements HUD, libellés techniques, écrans R6) pour éviter les
  régressions et les re-travaux.
- Aucun code, asset, sauvegarde, `.LANG`, son ni secret modifié.

## Fichiers touchés

- `docs/validation/plan-corrections-1to1.md`
- `research/53-plan-corrections.md`
- `docs/progress/plan-corrections.md`

## Commandes exécutées

- Lecture des sources : `AGENTS.md`, `docs/prompts/worker.md`,
  `docs/progress/tasks/v12-plan-corrections.md`, `docs/validation/rapport-v9.md`,
  `rapport-v10.md`, `rapport-v11.md`, `research/45-validation-ecrans.md`,
  `research/50-validation-post-r7.md`, `research/52-validation-post-r9.md`,
  `docs/validation/README.md` et checklists 01–11.
- État Git et coordination : `git status --short`, `./dev agent status`,
  `./dev agent conflicts --mine` (0 chemin partagé).
- Vérification : `./dev agent check` (voir ci-dessous).

## Vérification

- `./dev agent check` : **réussi** (code de sortie 0) — tests unitaires et
  d'intégration OK, Clippy OK avec 3 avertissements préexistants dans
  `crates/reborn-app/src/main.rs` (non modifié par V12), format OK.

## Limites

- Consolidation documentaire : aucune nouvelle capture, mesure 1:1 ni écoute
  sonore ; les preuves locales V9/V10/V11 (`~/iav-validation/`) restent hors
  dépôt.
- La note `research/51-validation-post-r8.md` (V10) n'était pas dans la liste
  de lecture demandée ; les faits V10 sont repris via `rapport-v10.md` et la
  synthèse du README de validation.
- Deux références originales seulement (HUD village 938×522, état de jeu
  différent) ; aucune conformité pixel 1:1 mesurable avant R10.
- Valeurs à confiance basse/moyenne non figées (barèmes, champs numériques
  VIP/événements, sémantique `21_002.category`, durées de transition, clés
  `.LANG` de boutons non confirmées).
- Aucun fichier interdit touché.

## Prochaine action

- Remise par `./dev agent finish` (SHA complet communiqué) ; intégration par
  le coordinateur, puis exécution des correctifs selon l'ordre recommandé du
  plan (PC-06, PC-08, PC-10 en premier ; PC-02/03/04 et PC-01 en parallèle de
  R10).
