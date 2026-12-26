# 18 — Plan de décompilation pour le 1:1 (hors réseau)

Décision du 26 décembre 2026 : le **prototype Linux est mis en pause**. La priorité
est la rétro-ingénierie du jeu original pour que chaque comportement observable
ait une source vérifiable (table `21_0xx`, fonction de `libiceage.so`, capture de
l'émulateur) — aucune valeur inventée.

## Point de départ

| Élément | État |
|---|---|
| Assets APK | 100 % extraits et vérifiés (`tools/verify_extraction.py`) |
| Tables `21_000..030` | 31/31 extraites et déchiffrées ; ~10 schémas complets |
| Langues | 16/16 `.LANG`, 13 784 entrées chacune |
| Audio | 381 `.mpc` → WAV (+ 212 référencés absents de l'APK) |
| `libiceage.so` | 58 090 fonctions reconnues par Ghidra (22 113 nommées) |
| Code décompilé | ~25 fonctions : chargement tables/sauvegardes, entité→sprite, seuils d'XP (`21_011`), prérequis de quêtes (`21_003`), parseur de messages |
| Validation comparative | aucune |

Le projet Ghidra analysé vit dans `/tmp/ghidra_proj` (volatile) ; recréer au besoin
avec `analyzeHeadless` + base d'image `0x100000` (voir `research/10-...`).

## Ce qu'il faut décompiler (par priorité)

1. **Économie / progression** — prix, production, durées, capacités, déblocages,
   récompenses de niveau (`21_023` ?), bonus VIP (`21_025`), accélérations,
   inventaire, nourrissage, amélioration d'habitats.
2. **Animaux / familles / élevage** — adoption, mâle/femelle/bébé, probabilités,
   gestation, nurserie, croissance, états, effets des décors.
3. **Quêtes** — tous les `kind` de `21_004` (seuls 2/9/12/18/19 connus), sémantique
   de `state`/`reward_a,b,c`, dialogues, déclencheurs, événements.
4. **Village** — grille, collisions, placement, occupation, tri de profondeur,
   caméra/déplacement, règles d'affichage.
5. **UI 1:1** — écrans, positions, tailles, transitions, timings, sons UI, flux ;
   **mapping glyphe → codepoint** des polices (non résolu).
6. **Sauvegardes** — tous les champs de `IceAgePlayerVO`, en-tête `IceAgeMap`,
   18 octets d'état, autres `IceAge*` ; acceptation par le jeu original.
7. **Animations / rendu** — timings exacts, ancrages, flips, variantes saisonnières,
   particules, résolution originale.
8. **Collections/succès, bonus quotidiens, événements datés**.
9. **Mini-jeux** (Kung Fu Scrat, Sid's Egg Rescue) et **Dino World** —
   documenté dans `research/28-mini-jeux-dino.md` (déclenchement, tables,
   écrans ; les valeurs chiffrées restent dans le magasin de réglages distant).
10. **Android** (après le 1:1 bureau), **en ligne** reporté.

Inutile de décompiler le runtime C++/STL et le code plateforme (la majeure partie
des 58 090 fonctions) : on cible les règles visibles par le joueur.

## Méthode

- Chaque valeur de gameplay : source (fichier/table + adresse Ghidra ou capture) et
  niveau de confiance, dans `research/`.
- Implémenter data-driven, avec tests unitaires issus des tables/captures.
- Valider par comparaison : captures pixel par pixel de l'émulateur Android,
  playthroughs scriptés (coûts, durées, récompenses, déblocages), aller-retour de
  sauvegardes avec le jeu original.
- Prioriser par impact joueur ; ne pas « tout décompiler » aveuglément.

## Prochaines actions

1. Décompiler élevage/familles + déblocages (objets village, habitats).
2. Décoder la sémantique restante des tâches `21_004` et des récompenses de quêtes.
3. Mettre en place le harnais de comparaison avec les captures de l'émulateur.
