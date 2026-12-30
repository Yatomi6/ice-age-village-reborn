# Consigne · lot `hud-barre-haut-5` — trouver l'agencement de la barre dans la source

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-hud-barre-haut-4.md` (52 lignes) et
`crates/reborn-app/src/loading/hud.rs` : les fonctions `position`, `anchor`,
`delta`, `bar_position`, `bar_amount_center` et les constantes `BAR_ROOT`,
`BAR_ROWS` (lignes ~88–140 et ~250–330).

## Le retour du propriétaire (essai du 30 décembre, après `635e160`)

> « On voit l'HUD au bon moment, mais il est **toujours mal agencé**. »

Aucune capture ne montre la barre du village : **ne cherche pas de capture**.
L'agencement doit se déduire de la **source** — la table `19_000` et la routine
qui calcule la position d'une fiche.

## Ce qui est en place

- `BAR_ROWS = [5, 6, 7, 11, 12, 13, 15, 67, 93, 94]`, `BAR_ROOT = 7`.
- `bar_position(rows, i, width)` = `row[2] + (rows[BAR_ROOT][2]·width/960 − rows[BAR_ROOT][2])`
  pour x, `row[3]` pour y — **formule écrite à la main**, sans source citée.
- `position(rows, i, width)` (l. ~258) est la routine générale du HUD :
  elle passe par `anchor(...)` et `delta(base, width, 960, 1)` / `delta(..., 640, 4)`
  pour les autres fiches.

## Ce qu'il faut faire

1. **Lis les lignes de `19_000` pour `BAR_ROWS`** (table du cache propriétaire :
   `tables/19_000.bin`, hors dépôt) : `x`, `y`, `w`, `h`, `image`, `frame`, et
   **les colonnes d'ancre / delta** utilisées par `position()`.
   Donne le tableau brut (10 lignes).
2. **Établis la règle réelle** : dans le binaire, comment la barre est-elle
   positionnée ? Compare `0055e500` (peinture des fiches) et le calcul d'ancre
   (`005536bc` / `delta` / `anchor`, voir `research/176` et le code existant) :
   la barre suit-elle la règle générale `position()` (ancre + delta par
   résolution), ou une règle propre ?
3. **Corrige `bar_position` / `bar_amount_center`** pour qu'elles appliquent
   **la règle sourcée** au lieu de la formule actuelle : déplacements par
   résolution (`delta`), ancres (`anchor`), éventuels offsets du groupe.
4. **Tests déterministes** : positions de chaque élément de `BAR_ROWS` à
   960 et à 1280 (valeurs issues de la règle sourcée), et le centrage des
   montants sur les fiches 59/60.
5. Ce qui reste non établi va en `UNKNOWNS` — aucune position inventée.

⚠️ Ne casse pas : la barre visible au niveau 1, le panneau 0xb par-dessus P0, le
dialogue de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/207-hud-barre-haut-5.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 60
python3 tools/cases.py --addr 0x5536bc --show --lines 40
grep -n "fn position\|fn anchor\|fn delta\|fn bar_position" crates/reborn-app/src/loading/hud.rs
python3 - <<'PY'
import pathlib
b=pathlib.Path('/var/tmp/reborn-p55.qVWSpREh/tables/19_000.bin').read_bytes()
print(len(b), b[:32].hex())
PY
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/207-hud-barre-haut-5.md`,
`docs/progress/relais-hud-barre-haut-5.md`.

**Interdits** : tout le reste (`village.rs`, `quest.rs`, `intro.rs`,
`walkers.rs`, `level_up.rs`, `market.rs`, `companion.rs`, `birds.rs`,
`ecran_demarrage.rs`, `loading.rs`, `main.rs`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; commits par responsabilité ; **ne pousse pas, ne
fusionne pas**. Termine par : SHA complet (`git rev-parse HEAD`), résultat de
`./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de
lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
