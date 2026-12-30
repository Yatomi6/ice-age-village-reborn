# Consigne · lot `tuto-achat-bebe-4` — la nurserie (P30) s'ouvre mais n'est pas bien placée

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-achat-bebe-3.md` (69 lignes, lot **intégré**) et
`research/212-tuto-achat-bebe-3.md` (59 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `b12b1a2`)

> « La **nurserie s'ouvre** mais **n'est pas bien en place**. »

Le lot -3 a chargé **P30** (`0x1e`, table `19_030`, 50 fiches) : 28 fiches
type 1 (25 images + 3 frames vides `24_004` 495) peintes par indice croissant à
la position `005536bc` (masques `word[26]` / `word[28]`). Le clic fiche 5
adopte et débite le solde. **Le panneau s'affiche donc, mais sa géométrie ne
colle pas.**

## Ce qu'il faut faire

1. **Vérifier la règle de position de `005536bc`** pour les fiches de `19_030`
   comme elle l'a été pour la barre du HUD (lire la fonction, `--lines 90`) :
   - drapeau d'ancre : `word[28]` (type 1) / `word[12]` (type 7), bits 0/1 ;
   - `dx = (int)(DAT_019860d0 · x) − x`, `dy` ; et l'échelle `FUN_0054313c`
     (`word[28]` bits 0/1 → `unit / d`) ;
   - donne la valeur des drapeaux pour **chaque** fiche de P30 (tableau).
2. **Comparer avec ce que peint `companion.rs`** aujourd'hui : position retenue,
   échelle, ordre. L'écart (« pas bien en place ») doit apparaître dans ce
   tableau (obtenu / attendu, en u).
3. **Corriger** : applique la règle sourcée (ancre + échelle + offset de
   groupe/racine si la source en donne un) et un **test déterministe** par
   élément déplacé.
4. **Les 22 fiches type 7** (textes/prix/noms des 3 nids) ne sont pas peintes :
   établis leur position et leur contenu (clés `.LANG`, `21_000`), ou dis
   précisément ce qui manque en `UNKNOWNS`.
5. **Vérifie le cadrage** : P30 est-il centré comme le binaire le pose (même
   origine/ancre que P6 ou P24, ou panneau plein écran ?).

⚠️ Ne casse pas : P6 à l'état `+0xec` 3, le clic fiche 3, l'adoption, la barre
du HUD, la réplique de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/220-tuto-achat-bebe-4.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x5536bc --show --lines 90
python3 tools/cases.py --addr 0x554313 --show --lines 60
grep -n "NurseryPanel\|GUIDE6_P30" crates/reborn-app/src/loading/*.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (table `19_030.bin`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/companion.rs`, `hud.rs`,
`research/220-tuto-achat-bebe-4.md`,
`docs/progress/relais-tuto-achat-bebe-4.md`.

**Interdits** : tout le reste (`quest.rs`, `intro.rs`, `walkers.rs`,
`village.rs`, `level_up.rs`, `market.rs`, `birds.rs`, `ecran_demarrage.rs`,
`loading.rs`, `main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
