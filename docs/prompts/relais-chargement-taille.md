# Consigne · lot `chargement-taille` — barre de chargement et texte trop petits

Travaille en français. Lis `AGENTS.md`,
`docs/progress/problemes-2026-12-30.md` (point 25) et
`crates/reborn-app/src/loading/ecran_demarrage.rs` (les constantes de la barre
et du texte).

## Le retour du propriétaire (essai du 30 décembre)

> « La **barre de chargement et son texte** au début du lancement du jeu ne sont
> **pas assez gros**. » (point 25 de la liste des problèmes)

## Ce qui est en place

Dans `ecran_demarrage.rs` :

- `BAR_WIDTH = 200.0`, `BAR_RADIUS = 2.0`, `BAR_HEIGHT = BAR_RADIUS * 2.0`,
  `BAR_BOTTOM_MARGIN = 16.0` — tirés de `loadingbg.xml` (**200 dp**, marge
  basse 16 dp) et de `progress_bar_blue.xml` (coins 2 dp, hauteur
  `wrap_content`) ;
- `TEXT_SIZE = 12`, `TEXT_PADDING = 8.0`, `TEXT_MARGIN_BOTTOM = 8.0` — tirés de
  `loadingbg.xml` (« texte blanc 12 sp, padding et marge basse de 8 dp »).

Ces valeurs sont en **dp/sp Android** ; le client les dessine telles quelles en
**pixels**. L'écran de l'original les affiche visiblement plus grands.

## Ce qu'il faut faire

1. **Trouver la densité** : quel est le `dp`/`sp` → pixels du jeu original ?
   Cherche dans le binaire le facteur de densité (par exemple la valeur
   `DAT_019860d0` = 1.0, ou une constante de `UI+0x11e50`, ou le rapport
   largeur logique / largeur dp). `loadingbg.xml` donne aussi le layout : lit
   ses dimensions (largeur du `ProgressBar`, taille du texte) et compare-les à la
   taille logique du canevas (960 × 640).
2. **Appliquer la conversion** : la barre et le texte doivent être dessinés à la
   taille de l'original. Chaque valeur retenue porte sa provenance (adresse,
   XML, ou « mesure ± n px » sur une capture de l'original si le propriétaire en
   fournit une).
3. **Prouver par un test déterministe** : largeur de la barre et hauteur du texte
   pour deux tailles d'écran (960 × 600 et 955 × 522).
4. Si la valeur exacte n'est pas sourçable : `UNKNOWNS` chiffré, **aucune
   valeur inventée**.

⚠️ Ne casse pas : les phases Gameloft → studios → chargement → P55, les durées
minimales, l'image studios (`splash/studios.png`), la progression de la barre.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/233-chargement-taille.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "BAR_WIDTH\|TEXT_SIZE\|BAR_BOTTOM_MARGIN" crates/reborn-app/src/loading/ecran_demarrage.rs
unzip -p ~/apks/iav-orig-resign.apk res/layout/loadingbg.xml | strings | head -30
python3 tools/resumes.py --query chargement | head -20
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/ecran_demarrage.rs`,
`research/233-chargement-taille.md`,
`docs/progress/relais-chargement-taille.md`.

**Interdits** : tout le reste (`main.rs`, `loading.rs`, les autres modules de
`loading/`, `crates/reborn-core/**`, `crates/reborn-render/**`,
`crates/reborn-formats/**`, `crates/reborn-import/**`, `tools/**`,
`Cargo.toml`/`Cargo.lock`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app demarrage` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
