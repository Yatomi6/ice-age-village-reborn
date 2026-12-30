# Consigne agent · `recette-visuelle` (outil de comparaison privée)

Tu travailles dans le worktree `agent/recette-visuelle` du dépôt Rust
`ice-age-village-reborn`. Branche déjà créée : `agent/recette-visuelle`.
Tranche 1 encore **ouverte**.

Travaille **en français**. Lis, dans cet ordre, avant d'écrire une ligne :

1. `AGENTS.md` — règles absolues (aucun asset ni texte propriétaire dans Git,
   rien d'inventé).
2. `docs/progress/board.md` — lis la section **Garde-fous de livraison** : la
   ligne « Recette visuelle par tranche (captures privées hors dépôt) » est
   marquée **« à recréer pour la nouvelle interface — à définir »**.
3. `docs/progress/reprise-tranche-1.md` et `docs/progress/ecarts-tutoriel.md`.
4. `docs/prompts/relais-tutoriel.md` (§ méthode, § comparaison capture/capture).
5. `research/README.md` (règles des notes) et `tools/compare_captures.py`,
   `tools/orig_capture.py` — l'outillage existant, à réutiliser avant d'en
   écrire du neuf.

## Le problème à résoudre

La méthode du projet exige une **comparaison capture/capture avec l'original**
avant toute validation. Aujourd'hui, aucun agent n'a pu la faire :

- la machine n'a pas de serveur X exploitable pour capturer la fenêtre du
  client (Wayland/Hyprland ne liste pas la fenêtre dans `hyprctl clients`,
  `grim` ne capture que le bureau) ;
- la recette n'est documentée nulle part pour la nouvelle interface.

Résultat : des lots entiers (boutique, village, P6) sont livrés « non
comparés », et rien ne peut passer en `vérifié visuel`.

## Objectif du lot

Rendre la comparaison **reproductible et documentée**, en gardant **toutes**
les captures **hors du dépôt** (elles contiennent des visuels Gameloft).

À livrer :

1. **Une recette exécutable** — une commande unique, documentée, qui :
   - lance le client sur le cache privé dans un affichage isolé
     (`xvfb-run -a` ou équivalent disponible sur la machine) ;
   - capture le cadre client à une résolution de référence (voir ci-dessous) ;
   - écrit la capture **hors du dépôt** (répertoire temporaire privé ou
     `~/.local/state/reborn/...`), jamais dans `assets/` ni dans `docs/` ;
   - compare à une capture de référence fournie par le propriétaire (écart
     pixel, ou superposition) et imprime un verdict lisible plus le chemin de
     l'image de comparaison.
2. **La résolution et le parcours de référence.** La fiche de reprise cite un
   contrôle privé à **955 × 522** en français ; l'ancien contrôle de police
   était en **1280 × 720**. Fais dire au propriétaire (dans ta note, sous
   forme de question) quelle est la résolution de référence retenue, et rends
   la résolution un paramètre de la commande plutôt qu'une constante.
3. **Les captures de référence de l'original** ne sont pas dans le dépôt et
   ne doivent pas y entrer. La recette doit accepter un **dossier externe**
   passé en argument (« références ») et fonctionner sans lui (elle dit
   simplement qu'elle n'a rien à comparer).
4. **La mise à jour de la section « Garde-fous de livraison »** du tableau de
   bord : propose le texte (l'intégrateur l'appliquera).
5. Vérifie que la recette **ne dépend d'aucun fichier de jeu versionné** et
   qu'elle fonctionne **sans cache utilisateur** pour les tests automatiques
   (`./dev check` doit rester vert sans cache).

## Fichiers que tu as le droit d'écrire

- `tools/compare_captures.py`
- `tools/orig_capture.py`
- un nouveau script sous `tools/` (par exemple `tools/recette.py`)
- ses tests sous `tools/` (`tools/test_infra_recette.py`, découvert par
  `python3 -m unittest discover -s tools -p 'test_infra*.py'`)
- `research/101-recette-visuelle.md` (numéro réservé pour toi)
- `docs/progress/relais-recette-visuelle.md`

**Interdits** : tout `crates/**` (d'autres agents y travaillent en
parallèle), `tools/check.sh`, `tools/infra/**`.

**Fichiers partagés réservés à l'intégrateur** — ne les modifie pas, décris
les changements souhaités dans ton fichier de progression :
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode

1. Lis d'abord ce que font déjà `tools/compare_captures.py` et
   `tools/orig_capture.py` (et leurs tests) : ne duplique pas ce qui existe.
2. Vérifie ce qui est réellement disponible sur la machine avant de coder :
   `command -v xvfb-run grim hyprctl adb ffmpeg python3`, présence d'un
   `PIL`/`numpy`. **N'installe rien** et ne déploies aucun service payant.
3. Écris la note de recherche **avant** le code : ce qui marche, ce qui ne
   marche pas, quelle méthode de capture est retenue et pourquoi.
4. Si une partie est impossible sur cette machine (par exemple l'accès à
   l'original), documente la limite, fournis quand même la recette côté
   client, et propose une entrée `UNKNOWNS`.
5. Aucune image de jeu, aucune capture, aucune mesure dans Git.

## Livrables

1. La recette (script(s) + tests Python).
2. `research/101-recette-visuelle.md` : méthode, commandes, limites.
3. `docs/progress/relais-recette-visuelle.md` : résultat, commandes exactes,
   ce qui reste non vérifié, texte proposé pour le tableau de bord, entrées
   `UNKNOWNS` proposées.
4. `./dev check` vert, dont
   `python3 -m unittest discover -s tools -p 'test_infra*.py'`.
5. Commits **par responsabilité**. Termine par `git log --oneline main..HEAD`.
6. Ne pousse pas, ne fusionne pas, n'intègre pas : **c'est l'intégrateur qui
   fusionne**. Termine ta réponse par le **SHA complet** (`git rev-parse HEAD`)
   de ton dernier commit et la liste des chemins touchés.

Ne déclare rien « validé ». Donne au propriétaire la commande exacte à lancer.
