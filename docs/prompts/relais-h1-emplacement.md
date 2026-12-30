# Consigne · lot `h1-emplacement` — l'habitat du paresseux est proposé au mauvais endroit

Worktree `agent/h1-emplacement`. Tranche 1 ouverte. **Un seul écart : H1.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
[le digest H1](../evidence/H1-pose.md) (commence par lui), puis
`docs/progress/relais-pose-habitat.md`, `relais-pose-case.md` et
`research/97-pose-habitat.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « **L'habitat du paresseux n'est pas placé par défaut au bon endroit.** »

C'est l'écart **H1** : la case proposée par le client n'est pas celle de
l'original.

## Ce qui est déjà établi (ne pas refaire)

- La chaîne décodée est rejouée (`004d68c0`/`00498d84` → `004da8c4` →
  `00531dc4` → `0065d4f0` ×2) et le cœur **suit le binaire** : il rend
  **`(8, 3)`**. Deux lots successifs n'ont pas bougé cette valeur.
- Le seul cas limite corrigé : `market_anchor` sans empreinte libre du bit
  `0x400`.
- `0065d37c` (masque `0x801`) n'appartient pas à la pose de l'habitat.

## Les trois pistes ouvertes, par valeur

1. **U034** — `UI+0xa14` et `w20` (`004c45xx`) au démarrage d'un profil neuf :
   ils décident si le **filtre de création de `004bba68`** s'applique (seuil
   41/55/69/97). S'il s'applique, le mur en `(4,3)` et les routes ne sont pas
   créés et **la proposition devient `(4, 3)`**. C'est la piste la plus
   probable — tranche-la en premier.
2. **U035** — `004c6014` (`00832a04`/`00832a34`) et le retour de `004ba74c`
   sur une sauvegarde neuve : un déverrouillage supplémentaire déplace la case.
3. **La caméra** — la case de départ passée par le client
   (`GRID.cell(CENTER)`) doit suivre `00497504` sur la caméra réelle : un
   décalage de caméra suffit à déplacer la proposition à algorithme identique.

⚠️ **Ne « répare » pas l'algorithme** pour coller à une valeur non prouvée.
Si la preuve manque, dis quelle branche reste et propose `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x4bba68 --show --lines 100
python3 tools/cases.py --addr 0x4c45d8 --show
python3 tools/resumes.py --query emplacement
python3 tools/correspondance.py --lookup 0x4bba68
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-core/src/village.rs`, `crates/reborn-core/src/tutorial.rs`,
`crates/reborn-app/src/loading/village.rs` (minimal),
`research/127-h1-emplacement.md`, `docs/progress/relais-h1-emplacement.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`,
`crates/reborn-core/src/{quests,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Le journal donne la case proposée (`Contrôle P19 depuis [4, 7] vers (8,3)`).
Pendant le travail : `cargo test --locked -p reborn-core <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes, note `research/127-h1-emplacement.md`, fichier
de progression. Commits par responsabilité. **Ne pousse pas, ne fusionne pas** :
termine par le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD` et la **commande de lancement du
jeu** avec ce que le propriétaire doit voir.
