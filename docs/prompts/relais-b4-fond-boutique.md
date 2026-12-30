# Consigne · lot `b4-fond-boutique` — l'image fixe derrière la boutique

Worktree `agent/b4-fond-boutique`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest B4](../evidence/B4-fond-boutique.md), puis
`research/91-couches.md`, `research/92-boutique.md`, `research/90-ocean.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Il n'y a pas de changement de fond lorsque l'on ouvre la boutique : on voit
> le village en arrière-plan, alors qu'**on devrait voir une image fixe
> derrière**. »

C'est l'écart **B4** du relevé (« le fond derrière la boutique diffère du
village seul »).

## Ce qui est déjà établi

- L'ordre de dessin du village est décodé : `004bc134` → `0049814c` ;
  `00498898` → `00497fc8` → `004980d8` appelle `0052fd10` sur la liste 0 ;
  en dessin direct `0052adb0` puis `0052bde0` appellent `00551f60`, et la
  deuxième boucle appelle `+60` puis suit `+100`.
- Le tri : `0073d140`–`0073d15c` (demi-dimensions) ; priorité par `0073b304`
  (`+284` initialisé à 3 par `0073b36c`), `00721160` (chemins), `00713e80`
  (sous-types 2 et 3, ou `+144 = 2`) et `00713ee8` (sous-type 5).
- P19 est ouvert par `00497640` ; `004cff30` (liste des catégories) est appelé
  par `00494228` et `0051ad10`.

## Ce qu'il faut établir

1. **L'image fixe** : quel asset (sprite `NN_MMM`, frame) est dessiné derrière
   P19 ? Est-ce le fond du panneau (`19_019` fiche de fond), une image dédiée
   de la boutique, ou un décor de village figé ?
2. **Le moment de la bascule** : à l'ouverture de P19, qu'est-ce qui remplace le
   dessin du village ? Cherche la condition (panneau au sommet ? drapeau ?) et
   la couche qui la porte.
3. **L'ordre** : l'image est-elle dessinée *avant* P19 (donc derrière) et *après*
   le village ? Y a-t-il un voile ou une vignette par-dessus ?
4. **Le cas inverse** : à la fermeture de P19, le village revient — vérifie que
   la bascule est bien réversible.

## Outils

```bash
python3 tools/cases.py --addr 0x497640 --show
python3 tools/cases.py --addr 0x4cff30 --show
python3 tools/resumes.py --query fond
python3 tools/correspondance.py --lookup 0x497640
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-app/src/loading/market.rs`,
`research/133-b4-fond-boutique.md`, `docs/progress/relais-b4-fond-boutique.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `walkers.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `v1-positions` (autre agent) touche aussi `village.rs` : garde ton
diff **minimal**.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (le fond de la boutique n'est pas le même que
celui du village, et le village revient à la fermeture), note
`research/133-b4-fond-boutique.md`, fichier de progression. Une valeur sans
source = pas de code + entrée `UNKNOWNS`. Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
