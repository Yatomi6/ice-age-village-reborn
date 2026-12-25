# Ice Age Village: Reborn

Reconstruction clean-room du jeu mobile **Ice Age Village** (Gameloft, 2012) sur une pile moderne et entièrement maîtrisée : **TypeScript + Phaser 3 + Vite**, pensée pour être jouable au navigateur, sur desktop et packagée pour Android (Capacitor) plus tard.

> État actuel : **v0.1 — tranche verticale jouable**. Le socle (moteur de jeu, sauvegarde, économie, habitats, animaux, élevage, quêtes, niveaux) fonctionne. Les graphismes sont procéduraux (aucun asset propriétaire n'est utilisé).

## Démarrer

```bash
npm install
npm run dev       # http://127.0.0.1:5173
npm test          # tests unitaires du moteur (vitest)
npm run build     # typecheck + build de production
```

## Ce qui est jouable aujourd'hui

- **Village sur grille** (20 × 14 tuiles) : déplacement à la souris, zoom à la molette, placement d'habitats avec prévisualisation et validation (collision, niveau, coût).
- **7 habitats** répartis sur 6 biomes (banquise, forêt enneigée, savane, jungle, terre des dinosaures, lagon), déblocables par niveau.
- **19 espèces** d'animaux inspirées de l'univers Ice Age, avec rareté, production de pièces, temps d'élevage et déblocage par niveau.
- **Économie** : pièces produites en continu même hors ligne (plafonnées par habitat), glands premium, XP et niveaux.
- **Élevage** : 2 animaux dans un habitat → bébé après un temps d'attente, accélération possible contre des glands.
- **Quêtes** données par les personnages (Manny, Sid, Diego, Ellie, Scrat), objectifs calculés depuis l'état du village, récompenses et déblocage en chaîne.
- **Sauvegarde locale** automatique (localStorage), reprise de la production hors ligne.

## Structure

```
src/
  core/                 moteur de jeu pur (aucune dépendance au rendu)
    data/               définitions typées : habitats, espèces, quêtes, courbe d'XP
    engine.ts           état, économie, placement, élevage, quêtes, tick
    types.ts            types du domaine
  game/                 rendu Phaser
    WorldScene.ts       carte, caméra, placement, habitats animés
    textures.ts         génération procédurale des textures (aucun asset externe)
    session.ts          instance partagée du moteur
    worldBridge.ts      bus d'événements scène ↔ UI
  ui/                   HUD et panneaux en DOM/CSS
tests/                  tests du moteur (vitest)
docs/                   conception, architecture, feuille de route, analyse de référence
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Conception du jeu](docs/GAME_DESIGN.md)
- [Feuille de route](docs/ROADMAP.md)
- [Référence & politique d'assets](docs/REFERENCE.md)

## Licence

Code original écrit pour ce projet. Aucune ressource propriétaire de Gameloft / Blue Sky Studios n'est incluse.
