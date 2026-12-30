# Consigne · lot `b4-eau-animee-4` — une seule question, budget de contexte serré

Worktree `agent/b4-eau-animee-4`, créé sur `main` = `974b78b`. Tranche 1
ouverte. **Une seule question.**

Travaille en français. Lis `AGENTS.md`, `research/165-b4-eau-animee-3.md`
(35 lignes : l'état exact du code) et rien d'autre au départ.
**Ne relis pas** 164, 152, 147, 140, 133 : tout ce qui sert est dans 165.

## La question

Le fond de la boutique P19 pave des tuiles de `/58` entrée 6 avec
`SHOP_BACKDROP_METRIC = 2.` (`crates/reborn-app/src/loading/village.rs`).
Ce `2.` vient du facteur `+0x254` de la feuille, que `006e21f8` écrit.

> **Ce facteur vaut-il 2,0 pour `/58`, ou reste-t-il à 1,0 ?**

- `007933ac` (constructeur de feuille) initialise `+0x254` à **1,0**.
- Seules les feuilles `/30`, `/36`, `/28` (`006e1844`) et `/46`…`/68`
  (`006e21f8`) sont candidates à l'écrasement. **`/58` est dans cette plage** :
  vérifie si `006e21f8` met 2,0 pour `/58` ou seulement pour certaines entrées.

Réponse = **2,0** → rien à changer, dis-le et close le lot.
Réponse = **1,0** → `SHOP_BACKDROP_METRIC` passe à 1,0, les tests suivent,
et c'est tout.

## Budget de contexte — règles absolues

Trois agents ont déjà brûlé leur fenêtre sur ce point. Applique-les :

1. **Chaque commande est bornée** : `| head -40`, `--lines 40`,
   `grep -m 5`, `sed -n '100,140p'`. Jamais de sortie de plus de 40 lignes.
2. **Jamais** le corps d'une fonction décompilée en entier ; `--lines 40`
   sur la zone utile, ou `llvm-objdump --start-address/--stop-address` d'une
   seule tranche de 40 instructions.
3. **Délègue toute exploration longue** : `subagent` (agent `scout`,
   lecture seule). Envoie-lui la question précise et exige une réponse de
   **10 lignes maximum** : adresses, valeur, confiance. Ne lis pas ses
   sorties intermédiaires.
4. **Écris après chaque constat** : 5 lignes dans `research/169-b4-eau-animee-4.md`
   puis `git commit`. Jamais plus de 3 étapes sans commit.
5. **À la moitié de ta fenêtre** (ou après 15 échanges) : arrête la recherche,
   écris, commite, rends le relais avec ce qui est acquis. Un lot arrêté
   proprement vaut mieux qu'un lot mort.

## Outils (un seul appel à la fois, sortie bornée)

```bash
python3 tools/cases.py --addr 0x6e21f8 --show --lines 40
python3 tools/cases.py --addr 0x795324 --show --lines 30
python3 tools/resumes.py --query 0x254 | head -20
```

(Adresse Ghidra = vaddr ELF + `0x100000`.) Dump : `~/tmp/reborn-exports/all.txt`.
Ghidra : `-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/village.rs` ;
- un **nouveau** `research/169-b4-eau-animee-4.md` (165–168 pris) ;
- `docs/progress/relais-b4-eau-animee-4.md`.

**Interdits** : le reste de `crates/reborn-app/src/`, `crates/reborn-core/**`,
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml` / `Cargo.lock`, `AGENTS.md`, `PROGRESS.md`,
`UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`.

## Livrables

1. La réponse chiffrée : `/58` entrée 6 → `+0x254` = **2,0** ou **1,0**, avec
   l'adresse qui l'écrit (ou la preuve qu'elle n'existe pas).
2. Le correctif s'il y a lieu + `cargo test --locked -p reborn-app loading::village`.
3. `research/169-b4-eau-animee-4.md` et `docs/progress/relais-b4-eau-animee-4.md`.
4. **`./dev check`** une seule fois, à la fin.
5. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
