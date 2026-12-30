# Consigne · lot `v1-manny-2` — la branche sociale des marcheurs

Worktree `agent/v1-manny-2`, créé sur `main` = `d761822`. Tranche 1 ouverte.
**Un seul point.**

Travaille en français. Lis `AGENTS.md`, `docs/progress/relais-v1-manny.md`
(50 lignes, lot **validé par le propriétaire**) puis `research/108-v1-marche.md`
§3–4 seulement. Ne relis pas 106 ni 153 en entier.

## Le retour du propriétaire

> « ça semble bon pour le placement initial »

Le placement de Manny `(4,13)` et de Sid `(10,7)` sur la grille `7 × 14` est
acquis (`d761822`). On passe à la suite du **même** parcours : ce que font les
marcheurs quand ils se rencontrent.

## La question

`research/108` §4 laisse un trou nommé, avec les adresses :

- `0071ee64` : quand `(now − +0x2c8) > 60 000` ms **et** qu'un autre acteur est
  à moins de `21_000` réglage `0xc1` = **2 cases** (test `0071b84c`), la mise à
  jour saute la machine d'état et appelle `0071e660` / `0071e660` + `00721f44`
  / `0070c5a4`. **Non reproduit** aujourd'hui : le client saute la machine
  d'état sans jouer la salutation.
- L'emprise de l'acteur (`+0x288`, `+0x28c`) est posée par le slot `+0x48`
  de la classe de base `0073b144` — le client la met à zéro (valeur du
  constructeur de base), donc le test fonctionne mais le reste est vide.

**À établir puis implémenter** : ce que fait `0071e660` (et `00721f44`,
`0070c5a4`) : animation jouée, durée, orientation, remise à zéro des horloges,
et ce que devient la marche après. Chiffres en main (durées, indices
d'animation, distances), puis reproduction dans `walkers.rs` avec un test
déterministe (deux acteurs à `k` cases, horloge `t`, direction et animation
attendues).

Si une des trois fonctions n'est pas dans le dump : désassemble la tranche
utile (`llvm-objdump --start-address/--stop-address`, 40 instructions), ou
déclare-la bloquée en `UNKNOWNS` — **aucune valeur inventée**.

## Question secondaire (seulement si la principale est finie)

L'acteur 3 (`SLOTS[2] = (4, false)`, origin `(7,9)`, feuille `46_004`,
18 animations) existe dans le binaire mais n'est pas activé dans le client.
`005328a4` ne pose pas `+0x354` pour le cas 2. Établis **quand** il devient
visible (si une source le montre) ; sinon dis-le en une ligne, ne code rien.

## Budget de contexte — règles absolues

1. **Chaque commande est bornée** : `| head -40`, `--lines 40`,
   `grep -m 5`, `sed -n '100,140p'`. Jamais plus de 40 lignes de sortie.
2. **Jamais** le corps d'une fonction décompilée en entier ; 40 lignes sur la
   zone utile, ou 40 instructions de désassemblage.
3. **Délègue toute exploration longue** à un `subagent` (`scout`, lecture
   seule) : donne-lui la question précise et exige une réponse de **10 lignes
   maximum** (adresses, valeur, confiance). Ne lis pas ses sorties
   intermédiaires.
4. **Écris après chaque constat** : 5 lignes dans
   `research/170-v1-manny-2.md` puis `git commit`. Jamais plus de 3 étapes
   sans commit.
5. **À la moitié de ta fenêtre** (ou après 15 échanges) : arrête, écris,
   commite, rends le relais avec ce qui est acquis.

## Outils

```bash
python3 tools/cases.py --addr 0x71ee64 --show --lines 60
python3 tools/cases.py --addr 0x71e660 --show --lines 40
python3 tools/cases.py --addr 0x721f44 --show --lines 40
python3 tools/cases.py --addr 0x70c5a4 --show --lines 40
/usr/bin/llvm-objdump -d --start-address=0x61e660 --stop-address=0x61e780 \
  ~/apks/iav_work/lib/arm64-v8a/libiceage.so
```

(Adresse Ghidra = vaddr ELF + `0x100000`.) Dump : `~/tmp/reborn-exports/all.txt`.
Ghidra : `-noanalysis` obligatoire, `-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop`.

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/walkers.rs` ;
- un **nouveau** `research/170-v1-manny-2.md` (165–169 sont pris) ;
- `docs/progress/relais-v1-manny-2.md`.

**Interdits** : le reste de `crates/reborn-app/src/`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml` / `Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`
(liste les entrées dans ton relais), `docs/progress/board.md`,
`docs/prompts/**`.

## Livrables

1. Correctif + test déterministe ; `cargo test --locked -p reborn-app walkers`
   pendant le travail.
2. Note `research/170-v1-manny-2.md` + `docs/progress/relais-v1-manny-2.md`.
3. **`./dev check`** une seule fois, à la fin.
4. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
