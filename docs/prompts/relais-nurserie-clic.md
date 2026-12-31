# Consigne · lot `nurserie-clic` — faire marcher le clic dans la nurserie (P30)

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-achat-bebe-3.md` (69 lignes, lot **intégré**) et
`research/212-tuto-achat-bebe-3.md` (59 lignes).

## Le retour du propriétaire (essai du 30 décembre)

> « La nurserie s'ouvre au bon moment pendant le tuto, mais son interface est
> très mauvaise, et **il faut voir si les boutons fonctionnent**. »

Le lot -3 a branché : `P30` (19_030) affiché à `guide6 == GUIDE6_P30`, le clic
fiche 5 → `adopt_baby` (solde vérifié, `QuestLog::adopt` → `Nursery::adopt`,
solde débité, journal `adoption validée (00670858)`). **Jamais vérifié à
l'écran.** Les **22 fiches type 7** (textes/prix/noms des 3 nids) ne sont pas
peintes.

## Ce qu'il faut faire

1. **Le clic passe-t-il ?** Instrumente (journal temporaire, retiré ensuite) :
   le clic arrive-t-il à `release_at`, tombe-t-il dans la fiche 5, et
   `adopt_baby` s'exécute-t-il (journal `adoption validée` ou raison du refus :
   solde insuffisant, nurserie pleine) ? Donne la ligne de journal obtenue.
2. **Peins les fiches type 7 de P30** : noms et prix des 3 nids (clés `.LANG`,
   clés `21_000` 798/799/800 déjà trouvées par `0049ab18`, format
   `coin_price::amount`, police `0x51b`). Positions : même règle que les
   fiches type 1 (`005536bc`, `word[12]` pour le drapeau d'ancre).
   C'est ce qui rend la nurserie lisible et cliquable aux bons endroits.
3. **Corrige la zone de clic** si le bouton peint ne correspond pas à la zone
   testée (la boîte de la fiche 5 contre la zone mesurée).
4. **Règle le libellé** : aujourd'hui P6/P30 affichent `ani_sloth` (nom brut du
   modèle) au lieu du nom localisé (« Bébé paresseux »). Trouve la clé utilisée
   par le binaire pour ce libellé et affiche-la.
5. **Le dialogue d'échec** `004e2fc8` (solde insuffisant `004da2e0`, nurserie
   pleine `MessageBreedingMenu_Full`/`Full2`) : s'il bloque l'achat, dis-le et
   branche-le ; sinon `UNKNOWNS`.

⚠️ Ne casse pas : l'ouverture de P30, le pan `guide_to_habitat`, P6 état 3, la
barre du HUD, la réplique de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/220-nurserie-clic.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "NurseryPanel\|GUIDE6_P30\|adopt_baby" crates/reborn-app/src/loading/*.rs | head
python3 tools/cases.py --addr 0x6fad18 --show --lines 40
python3 tools/cases.py --addr 0x49ab18 --show --lines 40
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (table `19_030.bin`, `lang/`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/companion.rs`, `hud.rs`,
`research/220-nurserie-clic.md`, `docs/progress/relais-nurserie-clic.md`.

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
