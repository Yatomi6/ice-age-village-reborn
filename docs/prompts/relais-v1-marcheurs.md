# Consigne · lot `v1-marcheurs` — écart V1 : les animaux marchent dans le village

Worktree `agent/v1-marcheurs`. Tranche 1 ouverte. **Un seul écart.**

Travaille en français. Lis dans cet ordre : `AGENTS.md` (règles absolues),
[le digest V1](../evidence/V1-marcheurs.md) (une page, commence par lui),
`docs/progress/ecarts-tutoriel.md` (ligne V1).

**Aucune vérification visuelle** : pas de capture, pas de comparaison à
l'original. Toutes les valeurs viennent des fichiers de l'APK. Le propriétaire
juge le rendu à l'écran.

## Outils (dans l'ordre)

```bash
python3 tools/correspondance.py --lookup 0x6cc45c   # déjà réimplémenté ?
python3 tools/resumes.py --query marcheur           # résumés en français
python3 tools/cases.py --addr 0x6cc45c --show       # fiche + corps décompilé
python3 tools/cases.py --called-by 0x6cc45c         # qui l'appelle
```

Dump privé : `~/tmp/reborn-exports/all.txt` (20 233 fonctions).

**Ghidra** : seulement si le dump ne répond pas. Deux cas, deux commandes —
et `-noanalysis` est **obligatoire** (sans lui, `-process` rejoue les 20 min
d'analyse du binaire) :

```bash
# a) l'adresse EST une fonction : lecture seule, ~9 s
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /home/yatomi/tmp/ghidra_proj_shop iav -process libiceage.so \
  -noanalysis -readOnly -scriptPath tools/ghidra -postScript DecompAt.java 0x<adresse>

# b) l'adresse n'est PAS une fonction détectée (cas de 0x71ee64, 0x71f2d8) :
#    DecompNew.java crée la fonction avant de décompiler, il ÉCRIT → copie jetable
cp -a /home/yatomi/tmp/ghidra_proj_shop /tmp/ghidra_proj_v1
/home/yatomi/tools/ghidra_12.2_PUBLIC/support/analyzeHeadless \
  /tmp/ghidra_proj_v1 iav -process libiceage.so -noanalysis \
  -scriptPath tools/ghidra -postScript DecompNew.java 0x<adresse>
```

Le projet partagé est verrouillé en exclusif : un seul `analyzeHeadless` à la
fois. Ne mets pas `| tail -40` sans tee : la sortie ne s'affiche qu'à la fin.

## Question ouverte (le digest donne l'établi)

Le circuit décodé existe (`006cc45c` construit les QuestNPC via `0071e1f8`,
`006cc798` actualise la quête, `0065d37c` cherche une case masque `0x801`),
mais **le chemin pris au démarrage** et **le masque réel au moment de la
recherche** ne sont pas établis. Vérifie aussi la résolution du groupe `/46` :
`0071b45c` demande les indices 3 et 12 pour la direction 1 alors que `46_007`
ne porte qu'un module, une frame et une animation.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `crates/reborn-core/src/anim.rs`,
un nouveau fichier sous `crates/reborn-app/src/loading/` (préfixe `walkers`),
`research/106-v1-marcheurs.md`, `docs/progress/relais-v1-marcheurs.md`.

**Interdits** : `loading/hud.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `intro.rs`, `crates/reborn-core/src/{tutorial,quests,village,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** (décris-les dans ton fichier de
progression) : `Cargo.toml`/`Cargo.lock` racine, `.github/`, `tools/check.sh`,
`AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `main.rs`.

## Méthode

1. Reproduis : `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
   (`./dev` bascule seul sur `tools/agent.sh env` sur une branche `agent/*`).
2. Pendant le travail : `cargo test --locked -p reborn-core <filtre>` (quelques
   secondes). **`./dev check` seulement à la fin.**
3. Une valeur sans source = **pas de code** + entrée `UNKNOWNS` proposée.
4. Preuves dans `research/106-v1-marcheurs.md` **avant** de coder.

## Livrables

Correctif + tests déterministes, note de recherche, fichier de progression
(résultat, commandes, ce qui reste non vérifié, inconnues proposées).
Commits par responsabilité. **Ne pousse pas, ne fusionne pas** : l'intégrateur
fusionne. Termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check` et `git log --oneline main..HEAD`.

**Commande de lancement du jeu** (à recopier dans ta réponse finale, avec ce que le propriétaire doit voir) :

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
