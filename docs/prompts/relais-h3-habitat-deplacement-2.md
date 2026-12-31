# Consigne · lot `h3-habitat-deplacement-2` — appliquer H3 (le binaire ne restreint rien)

Travaille en français. Lis `AGENTS.md` et
`docs/progress/relais-h3-habitat-deplacement.md` (25 lignes, lot **intégré**) —
l'investigation est faite, **il ne reste qu'à coder**.

## Ce que le lot précédent a établi

- Le geste est un **panoramique de caméra** (`0052ef18` ← `006e4084`), pas un
  glisser de l'habitat.
- **Le binaire ne restreint aucune case** : ni `004d68c0`, ni `00498d84`, ni
  `004da8c4`, ni `0065d4f0` ne comparent la case à une case imposée.
- La restriction est **la nôtre** : `crates/reborn-app/src/loading/village.rs`
  (~l. 1075) calcule `first_habitat_anchor(GRID.cell(CENTER))` **une seule fois
  au chargement** ; `update_camera` ne rejoue jamais l'ancrage, donc la
  proposition reste figée sur `(8, 3)`.

## Ce qu'il faut faire, dans l'ordre

1. **Vérifier** que `004d1da8` → `004d5a1c` est bien appelé **à chaque image**
   (sinon le binaire restreindrait lui aussi la proposition → ce serait un
   `UNKNOWNS`, et pas de correction).
2. **Dans `village.rs`** : **re-dériver l'ancre depuis `GRID.cell(centre
   écran)` à chaque image** (au lieu de la calculer une fois), et **accepter la
   pose sur la case obtenue** — l'habitat se pose donc là où le joueur a fait
   défiler la caméra.
3. **Test déterministe** : pose possible sur une case autre que `(8, 3)`, et la
   case proposée suit le panoramique (deux positions de caméra → deux cases).
4. Si une partie du chemin manque : `UNKNOWNS` chiffré, rien d'inventé.

⚠️ Ne casse pas : les acteurs (Sid / Manny), la croix H2 (validée), la case
proposée comme **emplacement de départ**, le pan `guide_to_habitat`, la marche,
le HUD, la nurserie.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/246-h3-habitat-deplacement-2.md` et **commite
  après chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "first_habitat_anchor\|first_habitat\|candidate" crates/reborn-app/src/loading/village.rs | head -20
python3 tools/cases.py --addr 0x4d1da8 --show --lines 40
python3 tools/cases.py --addr 0x4d5a1c --show --lines 40
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `hud.rs`,
`research/246-h3-habitat-deplacement-2.md`,
`docs/progress/relais-h3-habitat-deplacement-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app` pendant le travail ; **`./dev check`** une
seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
