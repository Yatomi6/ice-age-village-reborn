# Consigne · lot `manny-sid-placement` — Manny et Sid : côté de l'écran et taille

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-niveau2-dialogue-manny-sid.md` (lot **intégré**, qui a
conclu « le client est fidèle ») et `research/222-niveau2-dialogue-manny-sid.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Dans le dialogue après le niveau 2, **Manny et Sid sont du mauvais côté de
> l'écran** et ils ne sont **pas assez gros**. » (point 20)

Le lot précédent a établi que `0073cdfc` n'est appelé que pour l'acteur 0 (case
`(8, 7)`), que Manny ne reçoit que la marche, la cible et l'arrêt
(`place_second_story` fait déjà cela), et qu'**aucune écriture de zoom** n'existe
dans ce bloc — d'où sa conclusion « le client est fidèle », sans correction.

## Ce qu'il faut faire — avec l'image

1. **Capturer notre écran** au moment du dialogue Manny ↔ Sid (écran virtuel,
   invisible) :
   ```bash
   eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
   REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 10
   import -window root /tmp/shot.png
   bash tools/infra/ecran-virtuel.sh stop
   ```
   Si l'étape est longue à atteindre, utilise le repli hors écran
   (`docs/progress/captures-ecran.md`) ou le test de capture existant.
2. **Décrire la position et la taille attendues** : où sont Manny et Sid sur
   l'écran de l'original (côté gauche/droite, hauteur), à quelle échelle, et où
   ils sont chez nous. Si tu n'as pas de capture de l'original pour ce dialogue,
   dis-le et demande-la dans le relais (le propriétaire en fournira une).
3. **Chercher la source du cadrage** : le zoom de scène à ce moment
   (`UI+0x11e50`, `004c78b8`, `DAT_019ac320`), l'échelle des acteurs
   (`0071c050` : zoom × 0,75), la position de la caméra pendant la file
   (`00869bcc`, `004e7784` cas 2, `0073cdfc`). Est-ce que l'original rapproche la
   caméra (zoom plus grand → les acteurs plus gros) ou change l'échelle des
   acteurs ?
4. **Corrige** ce qui est sourcé, avec un test déterministe (position et échelle
   des deux acteurs pendant la file). Sinon `UNKNOWNS` chiffré — **aucune valeur
   inventée**.

⚠️ Ne casse pas : la caméra du dialogue (validée), la réplique de Sid, P24 au
clic sur la bulle, la barre du HUD, la marche, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/253-manny-sid-placement.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "SECOND_STORY_POSITION_ACTOR0\|SECOND_STORY_DIRECTIONS\|place_second_story" crates/reborn-app/src/loading/village.rs
python3 tools/cases.py --addr 0x4e7784 --show --lines 40
python3 tools/resumes.py --query dialogue | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `walkers.rs`, `intro.rs`,
`research/253-manny-sid-placement.md`,
`docs/progress/relais-manny-sid-placement.md`.

**Interdits** : le reste (`hud.rs`, `quest.rs`, `level_up.rs`, `market.rs`,
`companion.rs`, `birds.rs`, `ecran_demarrage.rs`, `loading.rs`, `main.rs`,
`crates/reborn-core/**`, `crates/reborn-render/**`, `crates/reborn-formats/**`,
`crates/reborn-import/**`, `tools/**`, `Cargo.toml`/`Cargo.lock`, `AGENTS.md`,
`PROGRESS.md`, `UNKNOWNS.md`, `docs/progress/board.md`, `docs/prompts/**`).

## Livrables

`cargo test --locked -p reborn-app loading::` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
