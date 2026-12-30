# Consigne · lot `levelup-etoiles-4` — mesurer la montée de niveau sur la capture

Travaille en français. Lis `AGENTS.md` et
`docs/progress/relais-levelup-etoiles-3.md` (60 lignes). Rien d'autre au départ.

## Le problème

Le propriétaire (essai du 30 décembre) : « **c'est toujours très mauvais, rien
n'a changé** » pour l'écran de montée de niveau (panneau **0xb**). Trois lots
ont relu le binaire sans rien peindre. **Change de méthode : mesure l'original.**

## Fais exactement ceci, dans cet ordre

1. **Trouve la capture** : `screenshots/` à la racine du dépôt (28 PNG du
   26 décembre) ou `~/Pictures/Screenshots/`. Repère par script celle où le
   panneau `0xb` est ouvert. Signatures (mesurées dans le cache) :
   - intérieur du panneau : crème **(229, 220, 190)**, bordure noire ;
   - mot `LEVEL` et chiffres : orange **(235, 178, 89)** ;
   - étoiles bleues si présentes : **(65, 162, 223)** / **(114, 191, 245)**.

   Exemple de départ : `magick capture.png -resize 80x40\! txt:- | head -40`.
2. **Mesure** au canevas 960 × 600 (± n px) : boîte du panneau, part de l'écran
   couverte, boîte du mot `LEVEL`, des chiffres, de la planche, du bouton
   CONTINUE, des étincelles, **et de tout élément bleu**.
3. **Compare à notre modèle** : fond `30_001` **783 × 591**, marges 24/25 px,
   étincelles `24_001` (11 fiches), aucun élément bleu. **Toute différence
   corrige le modèle** : la capture est une mesure de l'original, elle prime sur
   la lecture du code. Corrige dans `level_up.rs` avec un test déterministe
   portant la valeur mesurée.
4. **S'il n'existe aucune capture de cet écran** : dis-le en une ligne, puis
   liste en `UNKNOWNS` ce qui manque — ne code rien.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/171-levelup-etoiles-4.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/171-levelup-etoiles-4.md`,
`docs/progress/relais-levelup-etoiles-4.md`.

**Interdits** : tout le reste (`hud.rs`, `quest.rs`, `village.rs`, `walkers.rs`,
`intro.rs`, `market.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par :
SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
