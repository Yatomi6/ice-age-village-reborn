# Consigne · lot `pastille-position-2` — la pastille reste mal placée

Worktree `agent/pastille-position-2`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-pastille-position.md` et
`research/149-pastille-position.md` (le lot précédent, fusionné : l'aframe
déplace la pastille de −34 px), puis `relais-production-prete.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « La pastille n'est toujours pas au bon endroit. »

## Ce qui a été corrigé et ce qui manque encore

Le lot précédent a établi :

- `0070fd9c` pose l'**animation** `0x2e` de `24_004` ; `00856964` ajoute la
  position du sprite **+ le déplacement de l'aframe courante** (`0078bdb4`,
  pivot nul) ; l'aframe 157 porte `(0, −34)`. **Corrigé**.
- Le point de référence est le même que le corps (`0073c1b0`,
  `screen(obj.world, …)`), l'échelle est **1,0** (`fmov s0, #1.0`), les bornes
  `(−29, −30)` sont des décalages de fmodules, pas un décalage à appliquer.

**Non reproduit, et c'est le suspect n° 1** : le terme
`y_projeté + DAT_019ac320 × zoom × [objet+0x350]`. Le lot a établi que
`[objet+0x350]` est la **hauteur mesurée de l'étiquette de nom**, écrite par
`0070bdd0` en fin de fonction sous `if (*(long *)(param_1 + 0x128) != 0)` —
mais il n'a **pas** su la calculer (police `006660c8`, glyphes `00665f6c` /
`00666220`, métriques signées `0078b8e8`, rectangle `0078baac` absents du cache
local).

## Ce qu'il faut faire

1. **Reproduire `[objet+0x350]`** : la hauteur de l'étiquette de nom de
   l'habitat. Est-elle nulle sur le profil neuf (le nom n'est-il pas affiché
   au niveau 1) ? Si elle est nulle, la pastille ne devrait avoir **que** le
   déplacement de l'aframe — et alors le décalage restant vient d'ailleurs.
2. **Vérifier la valeur réellement observée** : le lot précédent a corrigé
   `−34 px`. Le propriétaire dit que ce n'est toujours pas bon — dans quel sens
   est l'erreur restante ? **Écris dans ton relais la position attendue et la
   position obtenue** (écart en pixels et direction) : c'est ce qui permettra
   au propriétaire de trancher sans capture.
3. **Reprendre le calcul de bout en bout** : `0070d28c` (slot `+0x80`) —
   l'ordre des termes (`fadd s1, s9, s0`), le point de `0073c1b0`, et si le
   corps (`0071025c`) reçoit le même point. Compare les deux `fmov`/`fadd` en
   assembleur, pas en pseudo-code.
4. **Le facteur `DAT_019ac320 × zoom`** : en boutique il vaut 0,7 × zoom ; hors
   boutique 1 × zoom. Vérifie que la pastille suit bien le même facteur que le
   corps (sinon l'écart grandit avec le zoom).

Si la valeur n'est pas démontrable : dis-le, chiffre l'écart, propose
`UNKNOWNS` — **n'invente pas un décalage**.

## Outils

```bash
python3 tools/cases.py --addr 0x70d28c --show --lines 60
python3 tools/cases.py --addr 0x70bdd0 --show --lines 120
python3 tools/cases.py --addr 0x78b8e8 --show
python3 tools/resumes.py --query production
python3 tools/correspondance.py --lookup 0x70d28c
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
Le désassemblage brut `llvm-objdump -d --start-address=… --stop-address=…` sur
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + 0x100000)
est souvent plus sûr que le pseudo-code pour les flottants.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`research/150-pastille-position-2.md`,
`docs/progress/relais-pastille-position-2.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `quest.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(la pastille apparaît quand la production est terminée).
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + test déterministe, note `research/150-pastille-position-2.md`,
fichier de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne
pas** : termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** recopiée en clair, avec ce que le propriétaire doit voir.
