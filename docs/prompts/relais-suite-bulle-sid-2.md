# Consigne · lot `suite-bulle-sid-2` — caméra au mauvais moment, mauvais dialogue

Worktree `agent/suite-bulle-sid-2`. Tranche 1 ouverte. **Un seul point : la
suite du tutoriel, revue sans rien inventer.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-bulle-sid.md` et `research/144-suite-bulle-sid.md`
(le lot précédent, fusionné), puis `relais-suite-apres-dialogue-3.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **La caméra ne bouge pas au bon moment**, **ce n'est pas le bon dialogue**,
> etc. Il faut revoir, et **ne rien inventer**. »

Le lot précédent a livré : la caméra sur Sid (`008697e0`, seuil 50 px,
tolérance 0,4, interpolation 1000 ms), l'arrêt par `+0x310`, la bulle de texte
sur la surface P55 (`19_055`, `006f36cc`, texte `loc_intro` =
`Quest_Intro_Breeding1`, libellés `MessageCashConfirmYes`/`MessageCashConfirmCancel`,
icône `+0xf0`) — **sans les deux boutons**. Et il a décodé sans la peindre
l'ouverture du panneau de quête (`006c89b0` branche `+0x52` nul →
`00497640(UI, 8, 1, 1)`, panneau `19_008`, 23 fiches).

## Ce qui est contesté

1. **Le moment de la caméra.** Le lot l'a branché « à l'ouverture de la bulle » —
   le propriétaire dit que ce n'est pas le bon moment. Établis **l'appelant
   exact** de `008697e0` dans `144` : qui l'appelle, quand (avant/après la
   bulle, avant/après l'arrêt de Sid), et avec quels arguments (position
   cible : `y − 160/zoom` ? zoom cible 0,4 ?).
2. **Le dialogue.** Ce n'est pas le bon texte / la bonne surface. Vérifie que
   `loc_intro` (`Quest_Intro_Breeding1`) est bien la réplique de *cette* étape,
   et non celle d'une autre quête ; vérifie la clé réellement lue par
   `006f36cc` pour ce cas, et la **sorte** (3) et les boutons.
3. **L'ordre complet** : dans l'original, la séquence est-elle
   `caméra → arrêt → bulle → clic → panneau` ? Le lot a supposé cet ordre.
   Prouve-le par les appelants, ou corrige-le.

## Règle absolue du lot

**Ne rien inventer.** Chaque élément peint ou déclenché doit citer la fonction et
la branche qui l'exécutent. Si un maillon manque : dis-le et propose `UNKNOWNS`.
Mieux vaut retirer un déclenchement non prouvé que le garder.

## Outils

```bash
python3 tools/cases.py --called-by 0x8697e0
python3 tools/cases.py --addr 0x6c89b0 --show --lines 90
python3 tools/cases.py --addr 0x6f36cc --show
python3 tools/resumes.py --query quête
python3 tools/correspondance.py --lookup 0x8697e0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `loading/hud.rs`, `loading/quest.rs`,
`loading/intro.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-core/src/quests.rs`,
`research/148-suite-bulle-sid-2.md`,
`docs/progress/relais-suite-bulle-sid-2.md`.

**Interdits** : `loading/market.rs`, `coin_price.rs`, `companion.rs`,
`level_up.rs`, `walkers.rs`, `birds.rs`,
`crates/reborn-core/src/{village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'au second dialogue et après.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note `research/148-suite-bulle-sid-2.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
