# Consigne · lot `boutique-fiches-005faf64` — débloquer B2, B5 et B6 par `005faf64`

Worktree `agent/boutique-fiches-005faf64`, créé sur `main` = `f68443c`. Tranche 1
ouverte. **Un seul verrou à lever, trois écarts derrière.**

Travaille en français. Lis `AGENTS.md`, `docs/evidence/B2-catalogue.md`,
`B5-marqueur.md`, `B6-verso.md` (chacun ~20 lignes).

## Le point de départ

`FUN_005faf64` — le **dessin des fiches** de la boutique (29 132 octets) — ne se
décompilait pas. Ce n'était pas un délai : c'était le **plafond de charge utile**
du décompilateur (8 Mo). `tools/ghidra/DecompAt.java` et `DecompBatch.java`
règlent maintenant `setMaxPayloadMBytes(512)`.

**Relance la décompilation de `005faf64`** : c'est par elle que **B2**, **B5** et
**B6** se débloquent.

Rappel des contraintes Ghidra (AGENTS.md) : `-noanalysis` **obligatoire**,
`-readOnly` sur `/home/yatomi/tmp/ghidra_proj_shop` (verrou exclusif : un seul
processus à la fois), et `DecompNew.java` exige une copie jetable du projet.
Le dump texte est `~/tmp/reborn-exports/all.txt` ; le binaire ARM64 privé est
`~/apks/iav_work/lib/arm64-v8a/libiceage.so` (adresse Ghidra = ELF + `0x100000`).

## Ce qu'il faut établir, dans l'ordre

1. **Ouvre `005faf64`** et décris son rôle : ce qu'elle lit, par fiche, pour
   dessiner la page courante (12 emplacements `UI+0x1008[0..12]`, curseur
   `UI+0x1150`, filtre `006aea64`, page `005f1edc`).
2. **B2 — le catalogue** : ce que `005faf64` dessine par emplacement
   (illustration, titre, prix, verrou), et comment il consomme le filtre/tri —
   visibilité `+0x6b`, niveau (`*(short*)(carte+100)` contre
   `*(int*)(*(global+0x4c0)+0x280)`), liste de clés `+0x67`, prix `+0x34`/`+0x48`,
   réordonnancement `+0x78`.
3. **B5 — le marqueur `!`** au-dessus du bouton d'information (fiche **36**,
   `28_000` frames **76/77**, appui `004db4c0`, relâchement `004db824`) : sa
   **condition** et son **ancrage**. Sans condition sourcée, ne dessine rien.
4. **B6 — le verso** : la bascule `+fa8 → +fc0` par `005faecc`, puis les champs,
   textes et la mise en page des statistiques du verso.

## Livrables

- **La décompilation de `005faf64` sortie dans le dump** (ou la note qui dit
  pourquoi elle échoue encore, avec le message exact).
- Pour chacun des trois écarts : la source (adresse, champ, condition) et, si
  elle est établie, le correctif dans `market.rs` avec un test déterministe.
- Ce qui reste non établi : `UNKNOWNS` chiffré, aucune valeur inventée.
- Ne déclenche **aucun achat** : la dépense se teste en test unitaire.

⚠️ Ne casse pas : la face avant (illustration, titre, prix), le prix et
l'icône d'information déjà rendus, la croix de fermeture, les soldes.

## Budget de contexte — règles absolues

1. Chaque commande bornée : `| head -40`, `--lines 40`, `grep -m 5`. Jamais plus
   de 40 lignes de sortie.
2. Jamais le corps d'une fonction décompilée en entier dans la conversation :
   lis la sortie par tranches (`sed -n 'a,bp'`), résume dans la note.
3. Exploration longue déléguée à un `subagent` (`scout`, lecture seule),
   réponse exigée en **10 lignes maximum**.
4. Écris après chaque constat : 5 lignes dans
   `research/195-boutique-fiches-005faf64.md` puis `git commit`. Jamais plus de
   3 étapes sans commit.
5. À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x5faf64 --show --lines 40
python3 tools/cases.py --addr 0x5f1edc --show --lines 40
python3 tools/cases.py --addr 0x5faecc --show --lines 40
python3 tools/resumes.py --query boutique | head -20
```

## Fichiers que tu peux écrire

- `crates/reborn-app/src/loading/market.rs` ;
- un **nouveau** `research/195-boutique-fiches-005faf64.md` ;
- `docs/progress/relais-boutique-fiches-005faf64.md`.

**Interdits** : `hud.rs`, `quest.rs`, `intro.rs`, `village.rs`, `walkers.rs`,
`level_up.rs`, `companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml` / `Cargo.lock` racine, `.github/`, `tools/check.sh`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md` (liste les entrées dans ton relais),
`docs/progress/board.md`, `docs/prompts/**`.

⚠️ `market.rs` est partagé avec le lot `b7-croix` (croix de fermeture) :
modifications **localisées**, commits par responsabilité, zones touchées citées
dans le relais.

## Vérification

1. `cargo test --locked -p reborn-app market` pendant le travail.
2. **`./dev check`** une seule fois, à la fin.
3. Commits par responsabilité. **Ne pousse pas, ne fusionne pas.**

Termine par : le **SHA complet** (`git rev-parse HEAD`), le résultat de
`./dev check`, `git log --oneline main..HEAD`, les entrées `UNKNOWNS` à ajouter,
et la commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
