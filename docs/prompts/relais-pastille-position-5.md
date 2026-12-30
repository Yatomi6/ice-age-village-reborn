# Consigne · lot `pastille-position-5` — la pastille est toujours bien trop basse

Worktree `agent/pastille-position-5`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-pastille-position-4.md` et `research/160-pastille-position-4.md`
(le lot précédent, fusionné : `h = −44`, la seconde hauteur de ligne), puis
`research/150-pastille-position-2.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **C'est toujours bien trop bas.** »

Trois tours de suite la pastille monte de quelques pixels et reste trop basse.
**Change d'angle d'attaque** : ce n'est probablement plus `h`, mais l'**échelle**
ou l'**ancrage** du sprite.

## Piste A — le facteur de feuille `+0x254` (le plus prometteur)

`research/147-b4-fond-zoom-2.md` a montré, pour la feuille `58_006`, que
`0078b830`/`0078b868` rendent `taille_fmodule × *(float*)(sheet + 0x254)` (2,0
pour cette feuille) et que `0078bdb4`/`0078bf88` lisent ce même facteur.
`research/150` dit que `00856964` → `0078b78`? applique
`position = sprite + (−facteur_feuille × aframe × échelle)` : **le déplacement
d'aframe `(0, −34)` est multiplié par le facteur de feuille de `24_004`**.

- Si ce facteur vaut **2,0**, le déplacement réel est `(0, −68)` — **34 px de
  plus**, exactement l'ordre de grandeur d'un écart « bien trop bas ».
- Vérifie aussi si le **fmodule** de la bulle (module 221) subit le même
  facteur dans `0078bf88`.

⚠️ `quest::SCALE` (le client) vaut 1,0 — c'est `008565e4`. Ce n'est pas la même
chose que le facteur de feuille : ne pas les confondre.

## Piste B — l'ancrage du sprite

`0078bdb4`/`0078bf88` centrent le sprite : `0078bf88(x + fVar × w × s, y + fVar
× h × s, …)`. Notre client dessine la bulle (60 × 61) avec `origin` = le point,
donc **coin haut-gauche**. Si le binaire centre, il manque `(30, 30)`.

Signe distinctif : **si le décalage est aussi horizontal**, c'est l'ancrage. Le
propriétaire n'a signalé que le vertical → vérifie quand même les deux axes
(`Item::origin` est un coin haut-gauche dans `reborn-render`).

## Piste C — ce que mesure vraiment `h`

`h = −44` vient de `min(rect.y, −22 + 0, −22 + −22)`. Si `lignes` ou la table
`y` sont mal lus, `h` peut être plus grand. Le lot précédent a lu
`lignes = [u8 lignes, u16 base]` : l'octet est-il bien le nombre de lignes, ou
un drapeau ? Une valeur de `h` plus grande (par exemple un `−88` si le facteur
de feuille s'y applique aussi ! `h × 2`) expliquerait tout.

**Ordre conseillé** : A (le facteur de feuille sur l'aframe et sur `h`), puis B,
puis C. Chiffre chaque piste (obtenu / attendu, en pixels).

## Outils

```bash
python3 tools/cases.py --addr 0x856964 --show --lines 90
python3 tools/cases.py --addr 0x78bdb4 --show --lines 90
python3 tools/cases.py --addr 0x78bf88 --show --lines 90
python3 tools/cases.py --addr 0x78b830 --show --lines 60
python3 tools/resumes.py --query pastille
llvm-objdump -d --start-address=0x856964 --stop-address=0x856a40 ~/apks/iav_work/lib/arm64-v8a/libiceage.so
```

(Rappel : adresse Ghidra = vaddr ELF + 0x100000.) Dump :
`~/tmp/reborn-exports/all.txt`. Ghidra : `-noanalysis` obligatoire,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/163-pastille-position-5.md`,
`docs/progress/relais-pastille-position-5.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `main.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`,
`birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`crates/reborn-import/**`, `tools/**`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe, note `research/163-pastille-position-5.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
