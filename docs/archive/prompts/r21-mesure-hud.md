# Prompt FreePi — R21 « Outil de mesure du HUD à partir des captures »

Tu es l'agent **FreePi** de la tâche R21 (worktree `agent/mesure-hud`,
branche `agent/mesure-hud`), sous la coordination de l'orchestrateur.
N'intègre pas dans `main`. Tâche **docs/tools uniquement** : pas de Rust,
pas de lancement du jeu, pas d'adb, pas de Ghidra.

## À lire d'abord

`AGENTS.md`, `docs/orchestration.md`, `docs/prompts/worker.md`,
`docs/progress/tasks/r21-mesure-hud.md`, `docs/progress/board.md`,
`docs/design/ui-reborn.md` (§4.1 HUD), `docs/design/inventaire-captures.md`,
`docs/design/ui-reborn-ecrans.md`, `docs/design/ui-reborn-controle-captures.md`
(R20), `docs/validation/rapport-c17.md`,
`crates/reborn-app/src/ui_reborn.rs` (lecture seule : `HudLayout` actuel),
et `tools/compare_captures.py` / `tools/ui_capture_matrix.py` pour le style et
la lecture PNG standard.

Captures en lecture seule, hors dépôt, ne rien y copier :
`/home/yatomi/code/perso/ice-age-village-reborn/screenshots/` (28 PNG,
1168×730 ; HUD sur #1, #5, #21).

Vérifie `git status -sb` et `./dev agent conflicts --mine`.

## Objectif

1. `tools/ui_hud_measure.py` (Python 3 standard uniquement, pas de dépendance
   externe) :
   - accepte un ou plusieurs PNG en argument (captures originales locales ou
     futures captures adb ; défaut : les captures HUD locales hors dépôt) ;
   - décode le PNG (réutilise la logique stdlib de `compare_captures.py` ou
     une fonction locale équivalente) ;
   - mesure les régions du HUD : barre supérieure, badge niveau/avatar, VIP,
     pastilles pièces et glands, boutons `+`, bouton menu, GOALS + badge,
     STUFF, colonne d'actions droite, zoom ±/plein écran, pied XP ; sort pour
     chaque région boîte en pixels et en % de l'image, couleurs dominantes,
     et un JSON/Markdown reproductible sans horodatage ;
   - accepte `--reborn <png>` pour comparer les boîtes mesurées avec une
     capture Reborn et afficher les écarts ;
   - ne copie, ne modifie et ne versionne aucune image ; erreurs propres
     (code retour non nul) pour fichier absent ou PNG non supporté.
2. `tools/test_infra_hud_measure.py` : tests synthétiques avec PNG générés en
   mémoire/dossier temporaire privé (jamais les captures réelles ni le cache) :
   détection de rectangles colorés, fond uni, image absente, format invalide,
   déterminisme de sortie, absence de dépendance à `HOME`/cache.
3. `docs/design/ui-reborn-hud-mesures.md` : résultats mesurés sur #1/#5
   (hiver) et #21 (jungle), comparaison avec le `HudLayout` actuel de
   `ui_reborn.rs`, valeurs candidates pour C18 avec provenance et confiance,
   limites (résolution unique, états interactifs non observables) et points
   « à confirmer ». Ne recopie aucun contenu propriétaire (pas de texte des
   captures) ; seulement des mesures et des clés `.LANG`.
4. `docs/progress/mesure-hud.md` : résultat, commandes, tests exécutés,
   limites, prochaine vérification (réutiliser l'outil sur les captures adb
   de C18).

N'invente aucune mesure : toute valeur doit être calculée par l'outil ou
relevée sur une capture ; marque « à confirmer » ce qui n'est pas mesurable.

## Concurrence à respecter

- Ne touche à aucun fichier de `crates/**` : Codex C18 et FreeBuff C6
  travaillent sur le code Rust en parallèle.
- Ne modifie ni `docs/progress/board.md`, ni les docs des autres tâches.

## Périmètre fichiers

Autorisés : `tools/ui_hud_measure.py`, `tools/test_infra_hud_measure.py`,
`docs/design/ui-reborn-hud-mesures.md`, `docs/progress/mesure-hud.md`.

Interdits : `AGENTS.md`, `PROGRESS.md`, `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `crates/**`, `docs/progress/board.md`, autres
docs/tools, assets, captures, sauvegardes, secrets.

## Tests et remise

- `python3 -m unittest discover -s tools -p 'test_infra_hud_measure.py'`
- `bash tools/agent.sh env ./dev agent check`
- Commits courts (outil, tests, rapport, note). Termine par
  `./dev agent finish` et rends le SHA complet, les chemins touchés, les tests
  exécutés et les limites.
