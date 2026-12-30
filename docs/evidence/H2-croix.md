# H2 — La croix d'annulation est indisponible pendant la pose guidée

**Détail** : [81-marche-placement.md](../../research/81-marche-placement.md), [85-effets.md](../../research/85-effets.md), [97-pose-habitat.md](../../research/97-pose-habitat.md).
**Fichier à modifier** : `crates/reborn-app/src/loading/village.rs`.

## Point de départ

Rien n'est encore établi sur cette croix dans les notes : ni sa fiche, ni sa
condition de visibilité, ni sa zone cliquable. `81-marche-placement.md` note
seulement que `004d1394` annule `UI+11ff5` — ce qui ne prouve pas le solde.

## Ce qu'il faut établir, séparément

1. **Visibilité** : quelle condition masque la croix pendant la pose guidée
   (chercher l'écriture du champ dans `cases.py --find`, puis ses appelants).
2. **Zone cliquable** : indépendante de la visibilité — une croix invisible
   mais cliquable reste un défaut.
3. **L'état inverse** : la **pose libre**, où la croix doit être disponible.

## Rappel

Le circuit de pose complet est dans [H1](H1-pose.md) : `004d68c0`,
`00498d84`, `004da8c4`, `00531dc4`, `0065d4f0`. Commence par là.
