# Consigne · lot `b4-eau-animee` — l'eau de la boutique doit être animée

Worktree `agent/b4-eau-animee`. Tranche 1 ouverte. **Un seul écart : B4.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-b4-fond-zoom-3.md` et `research/152-b4-fond-zoom-3.md`
(le lot précédent, fusionné : cadrage de P19 réactivé, eau étirée par le facteur
`+0x254`), puis `research/147-b4-fond-zoom-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Toujours pas bon : **le ciel n'est pas là** et **l'eau n'est pas animée**. »

Le cadrage de P19 (`SHOP_CENTER = [−159, −370]`) et le facteur `+0x254` sur
l'échelle de l'eau viennent d'être intégrés — le ciel bleu doit maintenant
apparaître au-dessus de `y = 327`. **Vérifie-le** et traite le point restant :

## L'eau doit être animée

Le client peint **une seule frame fixe** : la frame 32 de la ressource `/58`
(`SHOP_BACKDROP_TILE`, `0052b70c`). Dans le jeu d'origine, les vagues
**bougent**.

À établir :

1. **La planche `/58` porte-t-elle une animation ?** Lis son en-tête : nombre
   d'anims, `word[7]` des fiches. `0052b70c` choisit la frame 32 — mais par quel
   champ (fiche, anim, frame fixe) ? Si la fiche 32 a un `word[7]` non nul,
   c'est une **animation** qu'il faut jouer au lieu de la frame fixe.
2. **Le rythme** : `FUN_00553e64` (`0x28` = 40 ms par unité ?) — retrouve le
   tick réellement utilisé par cette planche (`table_ratio`, U038).
3. **L'image du ciel** : le propriétaire dit qu'il manque. Le ciel est-il
   seulement le `glClear` bleu ciel (`SKY`, 41/173/255), ou une **image** ?
   Cherche un sprite de ciel/gradient dans les tables du panneau ou dessiné
   avant l'eau (`0052adb0`) — et vérifie si `p19` (fiche 83, `36_002`) ou un
   autre sprite le porte.
4. **Chiffre** dans ton relais ce que le propriétaire doit voir : bande de ciel
   bleu en haut (ou image), eau animée en dessous, P19 par-dessus.

## Outils

```bash
python3 tools/cases.py --addr 0x52b70c --show --lines 120
python3 tools/cases.py --addr 0x553e64 --show
python3 tools/cases.py --addr 0x52adb0 --show --lines 120
python3 tools/resumes.py --query boutique
python3 tools/resumes.py --query eau
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra : `-noanalysis` obligatoire,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/164-b4-eau-animee.md`,
`docs/progress/relais-b4-eau-animee.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `main.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`,
`birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`crates/reborn-import/**`, `tools/**`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`,
boutique ouverte.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/164-b4-eau-animee.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
