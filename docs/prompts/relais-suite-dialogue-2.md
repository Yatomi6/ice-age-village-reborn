# Consigne · lot `suite-dialogue-2` — après le second dialogue, plus rien

Worktree `agent/suite-dialogue-2`. Tranche 1 ouverte. **Un seul point :
continuer le tutoriel après le second dialogue.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-apres-ami.md`, `relais-suite-panneau-b.md`,
[le digest F](../evidence/F-suite-niveau2.md), puis `research/99-suite-niveau2.md`
§ 6-7, `research/112-suite-cablage.md`, `research/114-suite-panneau-b.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il y a bien le dialogue après la montée de niveau, **mais après ce dialogue
> il ne se passe rien**. Il faut continuer. »

Le second dialogue (`Dialog_NewStoryDialog_2_1..4,6..8`, sept répliques) se
déroule et se termine. **Ensuite, plus rien.** C'est ce qui manque.

## Ce qui est déjà en place

- La queue `0050b734(UI, niveau, 0)` est **journalisée seulement** à la fin du
  second dialogue (`SecondScreen::update`, à `done()`).
- `research/99` §6 décrit `0050b734` : il lit `UI+0x4c0` (joueur), les champs
  `+0x274`, `+0x2e4`, `+0x2e8`, `+0x35b`, `+0x360`, les réglages `0x142`,
  `0x143`, `0x323` ; il incrémente `player+0x2e4`, et quand
  `(player+0x2e4) % (w23 + 1) == 0` il remet `+0x2e4 = 0`, incrémente
  `player+0x2e8` et pose le bit 0 de `UI+0x8e0`.
- Les drapeaux `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7`, `player+0x2e4/+0x2e8`
  restent **non établis** (U038).

## Ce qu'il faut établir, dans cet ordre

1. **Ce que fait `0050b734` exactement** : les compteurs `+0x2e4` / `+0x2e8`
   et le bit 0 de `UI+0x8e0` — que déclenchent-ils ensuite ? Qui lit
   `player+0x2e8` ?
2. **Ce qui suit dans l'original** : après `0050b734`, quelle étape du tutoriel
   est censée s'enchaîner (une consigne ? une quête ? la nurserie ? un
   panneau ?) ? Cherche les appelants de la suite et les tests d'état.
3. **Les conditions manquantes** : un drapeau non armé (`UI+0x17f2` ?) ou une
   quête non créée peut couper la chaîne — identifie celle qui bloque.
4. Si la suite réelle est **hors de la tranche 1** (par exemple l'ouverture de
   la nurserie ou une quête), dis-le : c'est la conclusion, avec la preuve, et
   le lot suivant sera ouvert sur cette étape.

## Outils

```bash
python3 tools/cases.py --addr 0x50b734 --show --lines 100
python3 tools/cases.py --called-by 0x50b734
python3 tools/resumes.py --query niveau
python3 tools/correspondance.py --lookup 0x50b734
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/intro.rs`, `loading/hud.rs`,
`loading/level_up.rs`, `crates/reborn-core/src/tutorial.rs`,
`research/131-suite-dialogue-2.md`, `docs/progress/relais-suite-dialogue-2.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`,
`crates/reborn-core/src/{quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le logo jusqu'au second dialogue et **au-delà**.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

**Livre du code** : la suite doit se déclencher (nouvelle étape visible ou
journalisée). Si elle est hors périmètre, dis exactement quelle étape est
attendue et pourquoi on ne peut pas la produire ici.

Correctif + tests déterministes, note `research/131-suite-dialogue-2.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
