# Architecture

## Principe directeur

Le jeu est séparé en **deux couches strictes** :

1. **`game/src/core`** — le moteur de jeu, 100 % TypeScript pur, sans Phaser ni DOM.
   - L'état complet du joueur tient dans un objet `GameState` sérialisable en JSON.
   - Toutes les règles sont des méthodes de `GameEngine` qui prennent un temps injecté (`nowFn`), ce qui rend les tests déterministes et le jeu hors ligne trivial (la production est calculée à la demande à partir d'horodatages).
   - Les données de gameplay sont **data-driven** : elles vivent dans `content/*.json` (hors du projet Vite, servi dynamiquement via `publicDir`) et sont validées au chargement (`content.ts`) et par `tools/validate_content.mjs`. Ajouter un animal, un habitat ou une quête = éditer un JSON, sans toucher au moteur.
2. **La présentation** (`game/src/game`, `game/src/ui`) — consomme le moteur et ne contient aucune règle de jeu.
   - `WorldScene` (Phaser) dessine la carte, les habitats, les animaux et gère caméra/placement.
   - L'UI est en DOM/CSS au-dessus du canvas (HUD, panneaux Boutique / Quêtes / Habitat). C'est plus accessible, plus rapide à faire évoluer et testable séparément du canvas.
   - La communication passe par `engine.events` (événements `changed`, `toast`, `levelUp`) et `worldBus` (sélection, placement, caméra). Au démarrage, `main.ts` charge le contenu (`loadContentFromUrl('/')`) puis initialise le moteur et l'UI.

## Boucle de jeu

- `WorldScene.refreshDynamic()` s'exécute toutes les 500 ms : met à jour les bulles de pièces et les barres d'élevage, puis appelle `engine.tick(now)` qui termine les élevages échus.
- L'UI se rafraîchit à chaque `changed` et une fois par seconde pour les compteurs (temps restant d'élevage).
- `GameEngine.save()` sérialise `GameState` dans `localStorage` (clé `iav-reborn-save-v1`), appelé toutes les 15 s, à chaque clic et à la fermeture.

## Format de sauvegarde

```ts
interface GameState {
  version: number;          // migrations futures
  createdAt, lastTick;
  coins, acorns, xp, level;
  habitats: PlacedHabitat[]; // position grille, animaux, dernier encaissement
  breeding: BreedingJob[];   // tâches en cours (horodatages absolus)
  unlockedSpecies;
  quests: { active: string[]; completed: string[] };
  stats: { coinsCollected, coinsSpent, animalsBred, habitatsPlaced };
  nextUid;
}
```

Pas d'horloge « serveur » : la progression hors ligne repose uniquement sur `Date.now()` et le plafonnement par habitat (`capHours`).

## Décisions techniques

| Sujet | Choix | Raison |
|---|---|---|
| Moteur | Phaser 3.90 | mature, caméra/input/containers, build web léger |
| Langage | TypeScript strict | refactorings sûrs sur un projet long terme |
| UI | DOM + CSS maison | pas de framework à maintenir, accessible, facile à styliser |
| Rendu des assets | textures procédurales pour l'instant | zéro dépendance, remplaçable par un pipeline d'assets plus tard |
| Tests | Vitest | rapide, même config que Vite |
| Android | Capacitor (étape ultérieure) | réutilise le build web sans réécrire le gameplay |

## Points d'extension prévus

- **Système de quêtes** : les objectifs sont calculés depuis `stats`/état via `objectiveCurrent()` ; ajouter un type = un `case`.
- **Biomes/espèces** : données uniquement.
- **IA/animations** : remplacer `textures.ts` par un chargeur de sprites/atlases sans toucher au moteur.
- **Multijoueur / cloud** : `GameState` est déjà sérialisable ; un adaptateur de sauvegarde peut remplacer `localStorage`.
