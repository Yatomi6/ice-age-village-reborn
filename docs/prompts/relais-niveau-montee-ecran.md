# Consigne · lot `niveau-montee-ecran` — le panneau de montée de niveau plein écran et ses étoiles bleues

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-levelup-etoiles-5.md` (42 lignes),
`relais-levelup-etoiles-6.md` (54 lignes) et `research/218` s'il existe.

## Le retour du propriétaire (essai du 30 décembre)

> « L'écran de montée de niveau **ne couvre pas toute la fenêtre** et il
> n'y a pas les **étoiles bleues d'XP qui sont animées**. »

Référence de l'original (hors dépôt, 30 décembre) : la capture fournie
précédemment (elle a donné les mesures de `research/208` : panneau
`x 230..1684`, `y 364..1016`, intérieur bleu `(65,162,223)` sur 1424 × 605,
titre, bouton `CONTINUE` 396 × 105, 5 cartes 178 × 166, 2 étincelles).

⚠️ **Le lot `levelup-etoiles-7` a été intégré puis jugé « pire qu'avant » par
le propriétaire** : commence par **comparer** l'état actuel de l'écran à la
référence (capture ou mesures) avant de modifier quoi que ce soit, et dis ce qui
a régressé.

## Ce qu'il faut faire

1. **Couverture** : mesurer la boîte réelle du panneau telle que le client la
   peint (code + `unit` de conversion) et la comparer à la référence. Corrige
   pour que le panneau couvre la fenêtre comme l'original le fait (au choix :
   plein écran si la capture le montre, sinon la boîte mesurée sans marge
   parasite). Donne les chiffres obtenu / attendu.
2. **Les étoiles bleues d'XP animées** : l'émetteur `FUN_0073de04` (appelé par
   `FUN_00721d20`) est identifié — couleur `0x29ACFF`, 6 quads, centre
   `(int[param_1+0x264], int[param_1+0x268])`, décalage
   `f = (DAT_019ac320 × f32[UI+0x11e50]) × 2`. Il manque `f`, la **taille des
   quads** et la **fiche porteuse** (seuil `0x23` de `FUN_00721d20`). Lis
   `FUN_00721d20` en entier et les appelants pour trancher ; si l'animation
   existe dans une planche (`36_004` anims 9/10/11 ? `24_001` anims 7–19 ?),
   donne planche + animation + position et dessine-la.
3. Tests déterministes : boîte du panneau ; position/animation des étoiles si
   établies.

⚠️ Ne casse pas : le panneau 0xb par-dessus P0, la barre du HUD, la réplique de
Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/226-niveau-montee-ecran.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x721d20 --show --lines 60
python3 tools/cases.py --addr 0x73de04 --show --lines 60
grep -n "MEASURED_\|measured_px\|paint_measured_backdrop" crates/reborn-app/src/loading/level_up.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/226-niveau-montee-ecran.md`,
`docs/progress/relais-niveau-montee-ecran.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
