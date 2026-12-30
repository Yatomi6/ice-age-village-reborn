# Consigne · lot `connexion-ecrans` — manque-t-il des écrans de connexion avant le tutoriel ?

Worktree `agent/connexion-ecrans`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`research/76-demarrage.md`, `research/78-dialogue-p55.md`, puis la ligne
**U028** et **U014** de `UNKNOWNS.md` (le trajet automatique du lancement).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## La demande du propriétaire

> « Regarde s'**il ne manque pas des écrans de connexion** avant le début du
> tutoriel et des dialogues. »

Autrement dit : est-ce que l'original affiche, avant P55 et le tutoriel, un ou
plusieurs **écrans ou boîtes liés à la connexion** que notre client ne montre
pas ? Ce peut être un écran de connexion, une boîte « pas de réseau », un
choix de compte, une demande de consentement, etc.

## Point de départ : les chaînes existent dans l'APK

37 clés `.LANG` du cache portent « connect » : `MainConnect`,
`MainGameloftConnect`, `MainNoInternetConnection`, `MessageConnectionProblems`,
`MessageConnectionPrompt`, `MessageGeneralConnectionProblems`,
`MessageNotConnected`, `MessageNotConnected2`, `MainLiveOpsNotConnect1/2`,
`Cloud_ProblemConnectingCloud`, `MessageIAP_Popup_ConnectionFailedCash/Coin`,
`Android_ConnectToFacebook_ANMP`, `IOS_MessageFBConnect`…

**Une clé existante ne prouve pas un écran affiché au lancement** : il faut
trouver le chemin.

## Ce qu'il faut établir

1. **La séquence de lancement réelle** : `FUN_004a5568` (machine à états des
   écrans 1..11) et le trajet `U028` (écrans `1→2→3→4→5→3→7` jusqu'à
   `0048c6b4` qui ouvre P55). Y a-t-il un état de plus, ou un test de
   connexion, avant `0048c6b4` ?
2. **Qui décide d'afficher une boîte de connexion** : cherche les lecteurs des
   clés ci-dessus (par leur identifiant de chaîne dans la table `.LANG`, pas
   par le texte) et remonte aux appelants.
3. **Le cas « hors ligne »** : `U028` note qu'« une branche hors ligne de
   l'écran 5 recharge l'écran 3 avec `d78=7` **sans appel direct prouvé** à
   `0048c6b4` ». C'est exactement la zone à trancher.
4. **Le cas normal en ligne** : sur un appareil connecté, l'écran de connexion
   s'affiche-t-il (Gameloft Connect / Facebook / Game Center) ou est-il sauté ?
   Compare avec ce que décrit `research/55-tutoriel.md` et la liste des écrans
   Java (`showLoadingScreen`, `FUN_004a5bb0` cas 0).

## Livrable

- Si un écran/une boîte est prouvé : sa **composition** (fiches, clés,
   boutons) et son **moment** dans la séquence, avec la source.
- Sinon : la **preuve** que le lancement ne comporte aucun test de connexion
  affiché avant P55 — c'est un résultat valable, il évite de chercher plus
  longtemps.
- Les inconnues restantes, en entrées `UNKNOWNS` proposées.

## Outils

```bash
python3 tools/cases.py --addr 0x4a5568 --show --lines 120
python3 tools/cases.py --called-by 0x48c6b4
python3 tools/resumes.py --query connexion
python3 tools/resumes.py --query lancement
python3 tools/correspondance.py --lookup 0x4a5568
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

⚠️ Les clés `.LANG` se lisent par **identifiant**, pas par texte : le client ne
contient pas les chaînes en clair. Passe par les tables de clés du cache
(`~/iav-cache/lang`) ou `research/localization-catalog.json`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/intro.rs`, `loading/hud.rs`,
`crates/reborn-app/src/loading.rs`,
`research/123-connexion-ecrans.md`, `docs/progress/relais-connexion-ecrans.md`.

**Interdits** : `loading/village.rs`, `walkers.rs`, `market.rs`,
`coin_price.rs`, `companion.rs`, `level_up.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
depuis le logo. Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note `research/123-connexion-ecrans.md`, fichier de progression (résultat,
commandes, ce qui reste non vérifié, inconnues). Commits par responsabilité.
**Ne pousse pas, ne fusionne pas** : termine par le **SHA complet**
(`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
