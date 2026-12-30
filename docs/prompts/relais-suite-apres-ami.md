# Consigne · lot `suite-apres-ami` — après l'achat de l'ami, plus rien ne se passe

Worktree `agent/suite-apres-ami`. Tranche 1 ouverte. **Un seul point : faire
avancer le tutoriel après l'achat du compagnon.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-cablage.md`, `relais-suite-panneau-b.md`,
[le digest F](../evidence/F-suite-niveau2.md), puis `research/99`, `112`, `114`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Toujours aucun changement : **rien ne se passe vraiment après l'achat de
> l'ami et l'animation**. »

Le panneau `0xb` et le second dialogue **sont écrits et branchés** (lots
`suite-cablage` et `suite-panneau-b`, fusionnés), mais le parcours ne les
atteint pas. **Le problème est donc dans le déclenchement**, pas dans le
panneau.

## Ce que le code fait aujourd'hui (`crates/reborn-app/src/loading/hud.rs`)

```rust
fn drive_exit(&self, elapsed: u64) {
    if self.step() != Stage::Exhausted { return; }
    let exit = slot.get_or_insert_with(|| TutorialExit::at_queue_exhausted(true, level));
    if *exit != TutorialExit::XpArmed { return; }
    if exit.award_exit_xp(Some(0), cd1_bit1(self.exit_clock.get()), &mut game) { … }
}
```

`at_queue_exhausted(true, level)` rend `XpArmed` **seulement si `level < 2`** ;
`award_exit_xp` exige **trois** choses : `XpArmed`, `top_panel == Some(0)`, et
`cd1_bit1` — le **bit 9 du compteur `UI+0xcd0`** (cumul des deltas d'image
bornés à 200 ms, `00492a4c`), donc au moins **512 ms** écoulées.

## À établir, dans cet ordre

1. **Est-ce que `Stage::Exhausted` est atteint** après le second achat ?
   Le journal du client le dit (le lot précédent imprimait
   `Tutoriel Exhausted, solde local …`). Vérifie le parcours réel, sans achat
   scripté, depuis le logo.
2. **Est-ce que `cd1_bit1` devient vrai** ? Le compteur est alimenté par les
   deltas **de chaque image** — vérifie qu'il avance pendant l'étape
   `Exhausted` (si `drive_exit` n'est appelé que sur événement, il ne monte
   jamais, et `award_exit_xp` ne passe jamais).
3. **Le niveau** : `at_queue_exhausted` compare à 2. Vérifie la valeur réelle
   de `game.level` après les deux achats (la table `21_011` donne le seuil 1→2).
4. **Le sommet de panneau** : `Some(0)` (P0). Vérifie que c'est bien P0 qui est
   au sommet à cet instant dans l'original — et que `UI+0x11ff6` est
   effectivement armé par `004cc21c` (`006f6aac`, `UI+0xa30 == 0`).
5. Si la cause est une condition d'étape (`Stage`) ou une horloge, **corrige-la**
   et ajoute un test déterministe. Si c'est un drapeau non établi (U038),
   écris-le et propose une entrée `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x6f6aac --show
python3 tools/cases.py --addr 0x4cc21c --show
python3 tools/cases.py --addr 0x4aca24 --show
python3 tools/resumes.py --query tutoriel
python3 tools/correspondance.py --lookup 0x6f6aac
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `loading/intro.rs`,
`loading/level_up.rs`, `crates/reborn-core/src/tutorial.rs`,
`research/121-suite-apres-ami.md`, `docs/progress/relais-suite-apres-ami.md`.

**Interdits** : `loading/village.rs`, `loading/walkers.rs`, `loading/market.rs`,
`coin_price.rs`, `companion.rs`,
`crates/reborn-core/src/{quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le logo : six répliques → zoom → menu → boutique → pose → les deux
achats → **le panneau de niveau doit s'ouvrir**, puis le second dialogue.

Pendant le travail : `cargo test --locked -p reborn-app <filtre>` et
`cargo test --locked -p reborn-core <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/121-suite-apres-ami.md`, fichier
de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
