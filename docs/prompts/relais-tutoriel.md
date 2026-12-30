# Prompt de relais

Tu reprends Ice Age Village: Reborn en Rust, tranche 1 encore ouverte.
Travaille en français. Vérifie git status -sb puis lis AGENTS.md,
CONTRIBUTING.md, UNKNOWNS.md, docs/progress/board.md,
docs/progress/reprise-tranche-1.md et docs/progress/ecarts-tutoriel.md.
Lis les notes research/ liées au point traité avant de coder. Charge le
reste de l’historique seulement si nécessaire.

Reproduis le parcours depuis le logo avec la commande de la fiche.
Commence par le cadenas Amis et l’œuf de nurserie, puis traite les écarts
du village, de la boutique, de la pose et de la recherche de compagnon.
Poursuis jusqu’au niveau 2 et à la fin réelle du tutoriel. Exhausted
indique seulement la fin de la file locale Habitat et Animal.

N’invente rien. Utilise uniquement les fichiers de l’APK fourni et les
preuves qui en sont tirées. Vérifie la version du binaire car une variante
modifie les ressources à la dépense. Limite les interactions avec le jeu
original. Les captures et les retours du propriétaire servent à comparer.
Utilise le dump des fonctions décompilées (`tools/cases.py`, `tools/resumes.py`, `tools/correspondance.py`, voir AGENTS.md) avant tout lancement de Ghidra ; puis Loupe, Appels et Champs sur les exports texte, et REA si disponible.
Pour chaque écart, remonte du dessin à l’appelant et aux écritures d’état.
Vérifie les branches sur un profil neuf. Consigne les preuves dans research/
avant de coder. Si une preuve manque, documente la question dans UNKNOWNS.md
et avance sur un point indépendant. Aucun substitut ni valeur par défaut.

Implémente et teste les corrections dans le client. Vérifie le parcours,
les interactions et les états inverses. Garde tous les contenus privés hors
Git. Respecte les worktrees et les responsabilités de l’intégrateur.
Actualise le relevé, la fiche de reprise et le tableau. Lance ./dev check,
commite par responsabilité et donne au propriétaire la commande exacte
pour chaque jalon. Ne déclare rien validé avant comparaison et essai
propriétaire. Ne pousse pas sans nouvelle autorisation.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
