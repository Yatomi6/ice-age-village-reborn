# Consigne · lot `v1-marche` — V1, faire marcher les occupants

Worktree `agent/v1-marche`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md), puis
`docs/progress/relais-v1-marcheurs.md` (le lot précédent, fusionné) et
`research/106-v1-marcheurs.md` (§ « Ce qui reste ouvert »).

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire

> « Les deux entités sont bien là, mais pas de la bonne taille et **elles ne
> marchent pas**. »

Le lot `v1-taille` (autre agent, en parallèle) traite la taille. **Toi tu
traites la marche, et rien d'autre.**

## Le verrou, tel qu'il est établi

- `+0x2b8 = 0` après la pose : `0071c0fc` ne fait pas un pas. **Qui écrit
  `+0x2b8` non nul ?** C'est la question centrale.
- `0071ed0c` (choisit une direction par `0071bbb4` puis appelle `0071b45c`)
  n'a **aucun appelant** dans le dump. Vérifié aussi : aucune référence à cette
  adresse dans les relocations du `.so` ni dans le fichier — l'hypothèse
  « slot virtuel du binaire » est donc **à confirmer, pas acquise**.
- `0071ee64` (slot `+0x10` de `01934c40`, mise à jour QuestNPC) et
  `0071f2d8` (test de case franchissable, `+0xf8`) **ne sont pas dans le
  dump** : elles tombent hors de toute fonction détectée par Ghidra.

## Comment débloquer ces deux adresses

`DecompAt.java` répondra `no function at …`. Il faut **créer la fonction** :
`tools/ghidra/DecompNew.java` le fait, mais il **écrit** — donc copie jetable,
et **jamais** `-readOnly` sur le projet partagé. `-noanalysis` est
**obligatoire** (sinon `-process` rejoue les 20 min d'analyse) :

```bash
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_v1marche
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_v1marche iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x71ee64 0x71f2d8
```

Le projet partagé est verrouillé en exclusif : un seul `analyzeHeadless` à la
fois. `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace avant la copie.

## Outils à essayer avant Ghidra

```bash
python3 tools/cases.py --addr 0x71ed0c --show          # il est dans le dump
python3 tools/cases.py --tree 0x71ed0c --depth 2
python3 tools/cases.py --called-by 0x71b45c            # qui pose la direction
python3 tools/resumes.py --query direction
python3 tools/cases.py --find 0x2b8 --limit 20         # writers de +0x2b8
```

Le dump ne voit pas les appels indirects : une table de pointeurs construite
à l'exécution n'y apparaît pas. Cherche aussi la table `01934c40` (la vtable
des QuestNPC) et ses voisines dans le dump.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/walkers.rs`,
`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/anim.rs`,
`research/108-v1-marche.md`, `docs/progress/relais-v1-marche.md`.

**Interdits** : `loading/hud.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/src/{tutorial,quests,village,progression,breeding,shop,audio}.rs`,
`tools/**`.

⚠️ L'autre lot (`agent/v1-taille`) touche aussi `walkers.rs` et `village.rs` :
garde ton diff **minimal** (la marche seule).

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
(le journal affiche `2 marcheurs actifs`). Pendant le travail :
`cargo test --locked -p reborn-app <filtre>`. **`./dev check` seulement à la fin.**

Une valeur sans source = **pas de code** + entrée `UNKNOWNS` proposée. Si la
marche ne peut pas être établie, livre la **preuve** du chemin manquant (c'est
un résultat valable) plutôt qu'une animation inventée.

Correctif + tests déterministes, note `research/108-v1-marche.md`, fichier de
progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check` et `git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
