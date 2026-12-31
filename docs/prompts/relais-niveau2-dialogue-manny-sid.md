# Consigne · lot `niveau2-dialogue-manny-sid` — le dialogue Manny ↔ Sid après le niveau 2

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-camera-dialogue-niveau2.md` (98 lignes) et l'en-tête de
`crates/reborn-app/src/loading/intro.rs` (les écrans de dialogue).

## Le retour du propriétaire (essai du 30 décembre)

> 1. « Dans le dialogue après le niveau 2, **Manny et Sid sont du mauvais côté
>    de l'écran** et ils ne sont **pas assez gros**. »
> 2. « Après ce dialogue, Sid doit être **immobile et debout** ; là il est
>    immobile mais il **garde son animation de marche**. »

## Ce qu'il faut faire

1. **Position des acteurs pendant le dialogue** : `place_second_story`
   (`village.rs`, `SECOND_STORY_POSITION_ACTOR0`, `SECOND_STORY_DIRECTIONS`)
   place Sid et Manny avant la file. Compare avec la source : `004e7784` cas 2,
   `0073cdfc`, `0071ed54`, `0071ed8c` (déjà transcrits en `research/187` et
   `research/184`). Corrige le côté (x) et la **taille** (échelle du sprite : le
   binaire applique-t-il un zoom de scène plus fort à ce moment ? regarde
   `UI+0x11e50` / le cadrage du dialogue).
2. **Animation de Sid après le dialogue** : il reste immobile (gel `hold_walker`)
   mais sur une **frame de marche**. Il faut la **frame d'arrêt** de sa
   direction. Cherche l'adresse qui pose l'animation d'arrêt après la file
   (`0071b45c`, `0071ed8c`) et applique-la.
3. **Tests déterministes** : position et échelle de chaque acteur pendant la
   file ; après la file, animation = frame d'arrêt de la direction courante.

⚠️ Ne casse pas : la caméra du dialogue (validée), la réplique de Sid, P24 au
clic sur la bulle, la barre du HUD, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée en entier.
- Écris 5 lignes dans `research/222-niveau2-dialogue-manny-sid.md` et
  **commite après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "SECOND_STORY_POSITION_ACTOR0\|SECOND_STORY_DIRECTIONS\|place_second_story" crates/reborn-app/src/loading/village.rs
python3 tools/cases.py --addr 0x4e7784 --show --lines 40
python3 tools/cases.py --addr 0x71ed8c --show --lines 40
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `walkers.rs`, `intro.rs`, `hud.rs`,
`research/222-niveau2-dialogue-manny-sid.md`,
`docs/progress/relais-niveau2-dialogue-manny-sid.md`.

**Interdits** : `quest.rs`, `level_up.rs`, `market.rs`, `companion.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
