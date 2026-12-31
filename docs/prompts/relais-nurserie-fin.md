# Consigne · lot `nurserie-fin` — finition à 1 gland, clic après confirmation, dialogue de Sid

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-nurserie-clic.md` (27 lignes, lot **intégré**) et
`research/220-nurserie-clic.md` (5 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `9ec9a41`)

> « Ça a bien avancé, mais :
> 1. il manque **toujours les fenêtres de dialogue de Sid** ;
> 2. il faut que **ça coûte 1 gland de finir** (la finition instantanée) ;
> 3. il faut que **le clic fonctionne bien après** ;
> 4. **il ne faut rien inventer**. »

## Ce que le lot précédent a établi

- Le clic **P6/3** réserve et paie le **premier nid** avant le dessin de P30 ;
  le journal donne `adoption validée (00670858) : ani_sloth emplacement 0,
  prix 1000, solde 2000`.
- La **fiche 5** de P30 demande la **finition instantanée** ; `00671f6c` appelle
  `MessageBreedingMenu_AskInstant`, `MessageCashConfirmYes`, `MainWait_Button`
  pour `0081de64` vrai. Le lot a écrit : « **coût nul** si ces trois conditions
  sont réunies » (`004e5130` Breeding1 → 6, `+ab9` ; `006f8930` `+a31`) —
  **c'est ce que le propriétaire conteste : la finition doit coûter 1 gland**.
- `006f36cc` → `006f4858` (`+7c = 1`) → `006f4ae8` active P3/3,6,7 et masque
  18,19 ; `006f8744` pointe 7 à `X+40` ; `005190d8` → `00672b88` force l'état 5
  et actualise `0066f1c8` ; `0056df28`/`0056dfc0` donnent la frame 3 et
  `Button_Place`.
- **U039** : la clé et le déclencheur de la **consigne de Sid** ne sont pas
  identifiés (`006f87e0` ne commande que la flèche ; aucune réplique ajoutée).

## Ce qu'il faut faire

1. **Le coût de la finition** : relis le calcul de `00671f6c` (et `0081de64`,
   `004e5130`, `006f8930`) et **trouve où est débité 1 gland**. Si le binaire
   débite réellement 1 gland, corrige le `coût nul` écrit au lot précédent et
   fais-le payer. Si le coût vient d'une autre table, cite-la (`21_000`,
   `19_030`, `+0x90`…). **Aucune valeur inventée** : si la source ne donne pas
   « 1 », dis-le en `UNKNOWNS`.
2. **Le clic après confirmation** : une fois la confirmation acceptée
   (`MessageCashConfirmYes`), le clic doit valider la finition et rafraîchir
   l'affichage (frame 3 / `Button_Place`, `0066f1c8`). Vérifie que le clic
   aboutit bien à ce chemin et que le débit est unique.
3. **La fenêtre de dialogue de Sid** (U039) : cherche la **clé `.LANG`** et le
   **déclencheur** de cette réplique dans le binaire ; si elle est trouvable,
   affiche-la comme les autres (widget P55, `QuestGiver` en est un modèle) ;
   sinon `UNKNOWNS` chiffré avec la prochaine adresse à lire.
4. **Test déterministe** pour chacun des points corrigés (coût, clic, débit
   unique).

⚠️ Ne casse pas : P6 état 3, l'adoption, l'ouverture de P30, la flèche sur
l'œuf, la barre du HUD, la réplique de Sid du niveau 2, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/229-nurserie-fin.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x671f6c --show --lines 60
python3 tools/cases.py --addr 0x6f8930 --show --lines 40
python3 tools/cases.py --addr 0x4e5130 --show --lines 40
grep -n "instant\|Instant\|finish" crates/reborn-app/src/loading/companion.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (`19_030.bin`, `lang/`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/companion.rs`, `hud.rs`,
`research/229-nurserie-fin.md`, `docs/progress/relais-nurserie-fin.md`.

**Interdits** : le reste (`quest.rs`, `intro.rs`, `walkers.rs`, `village.rs`,
`level_up.rs`, `market.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`,
`main.rs`, `crates/reborn-core/**`, `crates/reborn-render/**`,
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
