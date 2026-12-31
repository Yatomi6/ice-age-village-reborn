# Consigne · lot `pastille-recolte` — la pastille de récolte est trop basse

Travaille en français. Lis `AGENTS.md`, `research/166-pastille-position-6.md`
(le dernier lot sur le sujet) et `research/163-pastille-position-5.md`.

## Le retour du propriétaire

> « Les **pastilles de récolte** des **animaux et des attractions** sont **trop
> basses**. » (point 26)

## Ce qui est établi par les six lots précédents (ne pas refaire)

- La pastille est posée à `pivot + aframe + (0, h)`, avec
  **`BADGE_LABEL_HEIGHT = -90.5`** (`crates/reborn-app/src/loading/village.rs`),
  `VALUE_METRIC_Y = -40`, l'aframe `(0, −34)` de l'animation 48 de `24_004`.
- Six lots ont monté `h` : `−22` → `−44` → `−88` → `−90.5`, sans résultat. La
  mesure sur la capture de l'original borne `|h|` entre **75 et 102** : la
  constante est déjà au milieu de la plage.
- **Conclusion du lot 166** : `h` n'est plus le levier. Deux causes réelles
  identifiées :
  1. **l'échelle du monde** : le client rend le monde **9,5 % plus grand** que
     l'original (`zoom/640` contre `1,884/600`) ; l'habitat grossit avec le
     monde tandis que la pastille garde l'échelle fixe 1,0 → elle se lit « trop
     basse » ;
  2. **`h` dépend de la police de l'étiquette du modèle** (`def+0xb8` /
     `def+0x12c`, `y(k=1)` de −8 à −40) : une constante unique ne peut pas
     convenir aux huit habitats.
- Le créneau `sp + 0x64` de `0070bdd0` (`rect.y`) n'a **aucun écrivain** : la
  valeur que le jeu obtient ne se déduit pas du binaire, elle se mesure.

## Ce qu'il faut faire

1. **Mesurer notre écran** (écran virtuel, invisible) et comparer à la capture
   de l'original :
   ```bash
   eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"
   REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 10
   import -window root /tmp/shot.png
   bash tools/infra/ecran-virtuel.sh stop
   ```
   Capture de l'original : `screenshots/screenshot-2026-12-26_22-03-58-1-default.png`
   (huit pastilles, hors dépôt) et `~/Pictures/Screenshots/`.
   Donne l'écart **pastille → pied de l'empreinte** chez nous et dans l'original
   (px du canevas, ± n px), pour un animal **et** pour l'attraction.
2. **Tranche la cause** : est-ce l'échelle du monde (9,5 %), la hauteur par
   modèle (police de l'étiquette), ou la pastille de l'attraction (mécanisme
   différent, lot `collecte-attraction`) ? Cite la source ou la mesure.
3. **Corrige** ce qui est sourçable — par exemple appliquer le décalage par
   modèle (`y(k=1)` de la police de l'étiquette du modèle) au lieu d'une
   constante unique, ou corriger l'échelle du monde si la mesure l'exige.
   Test déterministe : hauteur de la pastille pour un animal donné, avant/après.
4. Rien d'inventé : ce qui n'est pas établi va en `UNKNOWNS` chiffré.

⚠️ Ne casse pas : la pastille (taille, animation, clic), la récolte, le timer
de l'attraction, les habitats, la marche, la caméra, le HUD.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/245-pastille-recolte.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "BADGE_LABEL_HEIGHT\|VALUE_METRIC_Y\|badge_pose\|badge_point" crates/reborn-app/src/loading/village.rs | head
python3 tools/cases.py --addr 0x70bdd0 --show --lines 40
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `research/245-pastille-recolte.md`,
`docs/progress/relais-pastille-recolte.md`.

**Interdits** : le reste.

## Livrables

`cargo test --locked -p reborn-app loading::village` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
