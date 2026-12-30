# Consigne · lot `levelup-ui` — l'écran de montée de niveau est bogué

Worktree `agent/levelup-ui`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-panneau-b.md`, `research/114-suite-panneau-b.md`
et `research/121-suite-apres-ami.md` (les lots qui ont construit ce panneau).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **L'écran de l'augmentation de niveau n'est pas bon, il est bogué.** »

Le panneau `0xb` s'ouvre maintenant (lot `suite-apres-ami`), mais **son rendu
n'est pas celui de l'original**. Le propriétaire n'a pas encore détaillé les
défauts : c'est à toi de les identifier par la source, puis de les corriger.

## Le code en place

`crates/reborn-app/src/loading/level_up.rs` (448 lignes) compose la liste
ordonnée des sprites et des textes de `19_011` (74 fiches) après l'init
`005e0850` cas `0xb` :

| Repère | Rôle |
|---|---|
| `BACKGROUND` (fiche 24, `30_001` frame 0) | fond |
| `PLATE` (fiche 9, `28_002` frame 183) | planche |
| `DECOR` (fiche 14, `28_002` frame 85) | décor |
| `BUTTON` (fiche 17, `28_000` frame 27) | bouton CONTINUE |
| `ZONE` (fiche 18, 168 × 71) | zone cliquable |
| `MESSAGE` (fiche 23, bandeau 795 × 103) | message de niveau |
| `DISABLED` = `[8, 10, 11, 12, 15, 16, 19, 21]` | fiches éteintes par l'init |

Non dessinés faute de source (U038) : les sept cases de déblocage (fiches 47 à
60), le bandeau « Unlocked » (fiche 61) et le « LEVEL %d » (fiche 25).

## Les questions classiques à passer en revue

1. **Les positions** : les fiches utilisent-elles le bon ancrage
   (`x * width / 960` pour `MessageLevel_<niveau>`), la bonne échelle
   (`0053f500` ne rétrécit que si l'échelle vaut 0) et le bon centrage
   (`axis_shift`) ?
2. **L'ordre de dessin** : `00497640` empile `0xb` **au-dessus** de P0
   (`UI+0x240`). Les 74 fiches sont-elles dessinées dans l'ordre de la table ?
3. **Les fiches éteintes** : `DISABLED` correspond-il exactement aux `case` de
   `005e0850` cas `0xb` ?
4. **Le texte** : `MessageLevel_<niveau>` — la clé existe-t-elle pour le
   niveau 2 ? Que se passe-t-il si elle manque (U017 : **aucun repli**) ?
5. **Le clic** : `hit()` teste **toutes** les zones de type 7 dont `word[7]` est
   non nul (`00553e64`) — est-ce la bonne règle pour fermer ?
6. **Ce qui est « bogué »** : demande-toi aussi ce qui *déborde* ou *clignote*
   — une frame sans bornes (fiche 14, sprite `28_002` frame 85) est écartée au
   chargement, et un `level` > `LAST_NUMBERED_LEVEL` (0x6e) n'a pas de clé.

## Outils

```bash
python3 tools/cases.py --addr 0x5e0850 --show --lines 120
python3 tools/cases.py --addr 0x497640 --show
python3 tools/resumes.py --query niveau
python3 tools/correspondance.py --lookup 0x5e0850
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`,
`crates/reborn-app/src/loading/hud.rs`,
`research/129-levelup-ui.md`, `docs/progress/relais-levelup-ui.md`.

**Interdits** : `loading/intro.rs`, `village.rs`, `walkers.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'à la montée de niveau (après l'achat de l'ami).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Livre du code corrigé**, pas une note : chaque défaut identifié → une ligne
corrigée + un test. Ce qui reste non établi va en `UNKNOWNS`. Note
`research/129-levelup-ui.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
