# Consigne · lot `h3-habitat-deplacement` — déplacer l'habitat pendant le tutoriel (H3)

Travaille en français. Lis `AGENTS.md`, `docs/evidence/H1-pose.md`,
`docs/evidence/H2-croix.md` et `research/97-pose-habitat.md`.

## Le retour du propriétaire (essai du 30 décembre)

> « Il devrait être possible de **déplacer la position de l'habitat dans le
> tutoriel pour le mettre où l'on veut**. »

Écart **H3**. Aujourd'hui, en pose guidée, l'habitat n'est posable qu'à la case
imposée. Le propriétaire veut pouvoir **choisir la case**, comme en pose libre.

## Ce qu'il faut établir

1. **Le geste** : dans la pose guidée, le binaire accepte-t-il un **glisser**
   (drag) ou un **clic** sur une autre case ? Cherche la boucle de la pose
   (`0073b768`, `0070f130`, `0070bdd0`, `004b78b8`) et la condition qui restreint
   la case.
2. **La restriction** : est-elle réellement dans le binaire, ou est-ce notre
   client qui l'a ajoutée ? Cherche le test qui compare la case à la case
   proposée. **Si le binaire ne restreint rien**, retire la restriction chez nous
   et documente-le.
3. **La confirmation** : la case proposée reste-t-elle l'emplacement **initial**
   (l'aperçu au centre de l'écran), le joueur pouvant ensuite la déplacer ? Où se
   place l'aperçu (fantôme / croix) quand on bouge ?
4. **Le cas du tutoriel** : la quête attend une pose sur une case précise — que
   se passe-t-il si le joueur pose ailleurs (validation acceptée, quête
   avancée) ? Vérifie par le code.

## Livrables

Le déplacement possible pendant la pose guidée, avec la source qui le justifie
(ou la preuve que le binaire l'empêchait déjà — dans ce cas, dis-le et ne change
rien). Test déterministe : pose possible sur une case autre que la case
imposée.

⚠️ Ne casse pas : les acteurs (Sid / Manny), la croix H2 (validée) et la case
initiale comme **emplacement de départ**.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/242-h3-habitat-deplacement.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x73b768 --show --lines 40
python3 tools/cases.py --addr 0x70f130 --show --lines 60
python3 tools/resumes.py --query pose | head -20
```

Dump : `~/tmp/reborn-exports/all.txt`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `village.rs`,
`crates/reborn-core/src/tutorial.rs`, `research/242-h3-habitat-deplacement.md`,
`docs/progress/relais-h3-habitat-deplacement.md`.

**Interdits** : le reste. Aucune valeur inventée ; `UNKNOWNS` si la source manque.

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
