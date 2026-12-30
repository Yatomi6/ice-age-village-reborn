# V2 — Les oiseaux volent

**Détail** : aucune note dédiée à ce jour — c'est la première question du lot.
**Fichier à modifier** : `crates/reborn-app/src/loading/village.rs`.

## Point de départ

Rien n'est établi sur les oiseaux : ni le créateur, ni la mise à jour, ni la
couche de dessin. **Ne pas présumer** qu'ils partagent le circuit des
marcheurs ([V1](V1-marcheurs.md)) : `006cc45c` ne construit que des
personnages, et la table Villager ne mentionne pas d'oiseau.

## Méthode conseillée

1. Les oiseaux sont des éléments de carte : chercher leur entrée dans
   `start.data` / `21_001` (nom en `env_*`, `spe_*`, `fau_*`) et dans le dump
   (`python3 tools/cases.py --dossier <nom>`).
2. Chercher la fonction de mise à jour qui déplace plusieurs objets (boucle sur
   une liste, pas un acteur unique) — `cases.py --str` sur les noms d'animation.
3. Établir la couche de dessin (priorité, ordre, `+284`) avec
   [91-couches.md](../../research/91-couches.md).

## Rappel

Les oiseaux ne sont pas dans `research/92-marcheurs.md`. Toute conclusion doit
venir du binaire ; sans preuve, entrée `UNKNOWNS` et pas de code.
