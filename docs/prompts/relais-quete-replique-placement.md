# Consigne · lot `quete-replique-placement` — Sid en bas de l'écran : l'ancre ne s'applique pas

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-quete-clic-bulle-fleche.md` (71 lignes, lot **intégré**) et
`research/223-quete-clic-bulle-fleche.md` (128 lignes).

## Le retour du propriétaire (essai du 31 décembre, après `9e421b0`)

> « Pour `quete-clic-bulle-fleche`, **les changements avec Sid en bas ne sont
> pas présents** ; il y a toujours des problèmes d'interface et de
> positionnement. »

## Ce que le lot a codé (et qui ne se voit pas)

`crates/reborn-app/src/loading/hud.rs`, dans le bloc `if let (Some(actor),
Some(scene)) = (second.actor(), &screen.projection)` :

```rust
let zoom_etabli = {
    let now = (get_time() * 1000.) as u64;
    scene.passage.sample(now).and_then(|(_, _, hud)| hud).is_some()
};
if zoom_etabli && self.focused_actor.replace(Some(actor)) != Some(actor) {
    scene.focus_story_actor(actor);   // 00499958 : ancre à (y − 160/échelle)
    …
}
```

L'ancre n'est posée que si `passage.sample(now)` rend son `hud` (`Some`) — donc
seulement une fois `WAIT + MOVE` écoulés. **Si `sample` ne rend jamais ce
`hud` à cet instant, `focus_story_actor` n'est jamais appelé et la caméra reste
centrée sur Sid** : c'est exactement ce que le propriétaire voit.

## Ce qu'il faut faire

1. **Instrumente** (journal temporaire, retiré ensuite) : au moment de la file
   `second`, imprime `now`, le retour de `passage.sample(now)`
   (`None` / `(ms, ?, hud=None/Some)`) et si `focused_actor` change. Dis si
   `zoom_etabli` est vrai un jour.
2. **Trouve la bonne condition** : dans le binaire, `00499958` est appelé par
   `006f611c` **sans attendre le zoom** ; c'est `focus_anchor` qui a besoin de
   l'échelle. Deux corrections possibles, à trancher par la source :
   (a) appeler `focus_story_actor` tout de suite et **poser l'ancre dès que
   l'échelle est connue** ; (b) utiliser l'échelle courante de la scène au lieu
   de `last_zoom` vide. Cite l'adresse qui donne l'échelle à `00499958`.
3. **Vérifie le résultat** : Sid doit se retrouver à `480/640` (160 unités sous
   le milieu) — reproduis-le par un test déterministe (position de l'ancre après
   l'appel, avec zoom connu).
4. **Les problèmes d'interface et de positionnement** : profite du lot pour
   re-mesurer la réplique (panneau `0,436` large, bulle `0,480`, portrait à
   gauche, flèche orange au-dessus de la bulle) sur la capture de référence
   `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_21-10-22-waydroid.png`
   et **capture ton propre écran** (`DISPLAY=:0`, `magick import -window root`,
   hors dépôt) pour comparer. Corrige ce qui diffère encore, chiffres en main.

⚠️ Ne casse pas : P24 au clic sur la bulle, le panneau 0xb, la barre du HUD, le
pan `guide_to_habitat`, la marche, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/236-quete-replique-placement.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "zoom_etabli\|focus_story_actor\|last_zoom" crates/reborn-app/src/loading/*.rs | head -20
python3 tools/cases.py --addr 0x49958 --show --lines 40
python3 tools/cases.py --addr 0x6f611c --show --lines 40
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `village.rs`, `intro.rs`,
`research/236-quete-replique-placement.md`,
`docs/progress/relais-quete-replique-placement.md`.

**Interdits** : le reste (`quest.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
