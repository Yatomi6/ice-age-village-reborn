# Prompt de travail (reconstruction sourcée)

Pour le parcours en cours, utiliser le [prompt de relais du tutoriel](relais-tutoriel.md).

Tu travailles dans un worktree Git du projet Rust `ice-age-village-reborn`.

1. Lis `AGENTS.md`, `UNKNOWNS.md`, `docs/progress/board.md` et la note de ta
   tranche. Vérifie `git status -sb`.
2. Applique **une seule tranche** (un seul parcours joueur), sans élargir le
   périmètre.
3. **Règle d'or : n'invente rien.** Chaque texte, image, position, couleur ou
   constante doit venir d'une source : fonction décompilée (adresse Ghidra),
   table `21_0xx`, clé `.LANG`, asset de l'APK. Sans source : pas de code.
   Ajoute une entrée dans `UNKNOWNS.md` et explique le blocage.
4. N'utilise aucun asset, texte, sauvegarde ni secret propriétaire dans Git ;
   le cache local reste en lecture seule.
5. Vérifie avec `./dev check` (et `xvfb-run -a ./dev smoke` si disponible).
   Les tests automatiques ne prouvent pas la conformité visuelle : joins la
   comparaison capture/capture avec l'original, faite localement hors dépôt.
6. Consigne résultat, commandes, limites et inconnues dans
   `docs/progress/<tranche>.md`, commite par responsabilité, puis remets le SHA
   complet et la liste des chemins.
