# Contribuer à Ice Age Village: Reborn

Merci de votre intérêt ! Ce projet accepte les contributions **humaines** et
**assistées par agents IA**. La règle d'or est simple : **on n'invente rien**.

## Avant de commencer

- Lire [AGENTS.md](AGENTS.md) (règles absolues) et
  [`UNKNOWNS.md`](UNKNOWNS.md).
- Consulter [docs/progress/board.md](docs/progress/board.md) : une seule
  tranche (parcours joueur) est active à la fois.
- Les assets originaux, APK, sauvegardes et secrets restent **hors du dépôt**.

## Principe de travail

1. Choisir ou traiter la tranche active du tableau (ordre du parcours joueur :
   démarrage → village/HUD → interactions → panneaux).
2. **Décoder d'abord** : établir la spec sourcée (fonction Ghidra, table
   `21_0xx`, clé `.LANG`, asset) dans `research/` et la note de tranche.
3. **Implémenter** uniquement ce qui est sourcé. Si une valeur manque : entrée
   dans `UNKNOWNS.md`, pas de valeur par défaut.
4. **Comparer à l'original** (captures privées hors dépôt, 1280×720, mêmes
   états) et faire essayer par le propriétaire.
5. Vérifier `./dev check` avant de remettre.

Une tranche n'est jamais déclarée terminée sur la seule base de tests verts.

## Worktree isolé

```bash
./dev agent start <tranche>
cd ../ice-age-village-reborn-agents/<tranche>
bash tools/agent.sh env ./dev check
./dev agent finish
```

L'intégrateur fusionne depuis `main` propre :

```bash
./dev agent integrate <tranche> <SHA-complet>
./dev check
```

## Règles pour les agents

- Ne pas inventer de texte, couleur, position, constante ou panneau.
- Ne jamais commiter d'assets, de sauvegardes ni de secrets.
- Ne pas toucher aux fichiers partagés (`AGENTS.md`, `PROGRESS.md`,
  `UNKNOWNS.md`, `Cargo.*` racine, `.github/`, `tools/check.sh`) sans
  coordination.
- Signaler toute inconnue dans `UNKNOWNS.md` et toute limite dans la note.

## Tests et vérifications

```bash
./dev doctor   # prérequis
./dev check    # build, tests, Clippy, garde-fous, liens, tests Python
./dev smoke    # test graphique synthétique (xvfb-run -a ./dev smoke)
```

Les tests doivent fonctionner sans cache utilisateur. Les tests dépendant de
données réelles restent locaux.

## Signaler un problème

Ouvrez une issue en décrivant le parcours, l'écart observé par rapport à
l'original, et si possible la source de la règle 1:1 (table, note `research/`,
capture hors dépôt).

## Licence et assets

Le code est publié sous licence MIT. Voir [docs/REFERENCE.md](docs/REFERENCE.md).
