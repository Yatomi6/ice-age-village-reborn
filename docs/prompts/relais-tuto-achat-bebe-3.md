# Consigne · lot `tuto-achat-bebe-3` — après le clic d'achat, P30 puis l'adoption

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-tuto-achat-bebe-2.md` (77 lignes, lot **intégré**) et
`research/204-tuto-achat-bebe-2.md` (57 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `d95be83`)

> « Ça avance un peu : il y a maintenant **l'interface d'achat du bébé
> paresseux**, le clic est perçu, mais **rien ne se passe une fois le clic
> d'achat fait**. »

Le lot -2 a ouvert **P6** (état `+0xec` 3) au clic sur l'habitat et branché le
clic **P6 fiche 3** — il journalise la demande de P30 puis s'arrête :
`Tutoriel 6 : clic P6 fiche 3 (005e0850), 004e2368 → P30 (004cc148), rendu P30 absent (U039)`.

## Ce qui reste à faire (blocage exact, du relais -2)

1. **P30** : `0x1e`, table **`19_030`**, **50 fiches**, **fiche 5** — **ni chargé
   ni rendu**. C'est le panneau de choix du nid / de l'achat. Charge-le et
   dessine-le (mêmes mécanismes que P6/P24 : `cost` tableau, ancre, frames).
2. **Le prix ajusté** : `0049ab18(..., +0xec, ...)`. Décode-le et affiche le
   prix du bébé.
3. **La confirmation** : `004e2fc8` (`MessageCashConfirmYes` / `_Cancel`,
   `MessageBreedingMenu_Full` / `Full2`). Établis quand elle apparaît et ce
   qu'elle fait (oui → achat, non → retour).
4. **L'adoption** : `00670858` (`Baby`, coût `+0x90`, action `+0x9c`,
   `008085cc`). C'est le pas qui manque : **rien ne se passe** après le clic
   parce que cette chaîne n'est pas branchée. Branche-la, avec le journal HUD
   (une adoption validée doit se voir : compteur/état).
5. **La branche `00589bd4`** autour de `00670618` (nids / état 4) n'a pas été
   relue jusqu'au dessin ; le libellé retenu est le nom brut du modèle
   (`ani_sloth`) au lieu de `Buy` — confirme par la source le libellé correct.
6. La **croix P6** (fiche 0) en guide est traitée comme un refus, fermeture non
   branchée : regarde ce que fait le binaire.

⚠️ Si un besoin existe côté `reborn-core` (état/nom des nids `00643ad8` états
2/3/4, espèce et `+0xec` de l'habitat, solde, prix ajusté, résultat d'adoption),
**décris-le dans ton relais** : `crates/reborn-core/**` est interdit à ce lot.

⚠️ Ne casse pas : P6 au clic sur l'habitat, la fiche 3, la barre du HUD, la
réplique de Sid, le pan `guide_to_habitat`, la marche.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée en entier.
- Écris 5 lignes dans `research/212-tuto-achat-bebe-3.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x4cc148 --show --lines 60
python3 tools/cases.py --addr 0x49ab18 --show --lines 40
python3 tools/cases.py --addr 0x4e2fc8 --show --lines 40
python3 tools/cases.py --addr 0x670858 --show --lines 60
python3 tools/resumes.py --query nurserie | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh` (table `19_030.bin`).

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `companion.rs`, `quest.rs`, `village.rs`,
`research/212-tuto-achat-bebe-3.md`,
`docs/progress/relais-tuto-achat-bebe-3.md`.

**Interdits** : `intro.rs`, `walkers.rs`, `level_up.rs`, `market.rs`,
`birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**` (décris le besoin dans ton relais),
`crates/reborn-render/**`, `crates/reborn-formats/**`, `crates/reborn-import/**`,
`tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`.

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; commits par responsabilité ; **ne
pousse pas, ne fusionne pas**. Termine par : SHA complet (`git rev-parse HEAD`),
résultat de `./dev check`, `git log --oneline main..HEAD`, `UNKNOWNS` à ajouter,
commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
