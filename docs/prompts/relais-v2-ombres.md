# Consigne · lot `v2-ombres` — l'ombre des oiseaux (V4)

Travaille en français. Lis `AGENTS.md` et `docs/evidence/V2-oiseaux.md`
(20 lignes). Détail : `research/112-v2-oiseaux.md` (numéro à vérifier dans
`research/`).

## Le retour du propriétaire (essai du 30 décembre)

> « Il faut **ajouter l'ombre des oiseaux**. »

Les oiseaux **volent** (lot V2 validé), mais **aucune ombre** ne les suit au
sol. Écart **V4** de `docs/progress/ecarts-tutoriel.md`.

## Ce qui est établi pour V2

- **Critter** : vtable `01933f40`, RTTI `7Critter` ;
- `00713788` = déplacement, `00713e40` = clé, **`00713b44` = dessin** ;
- planche `602`, échelle `0,5`.

## Ce qu'il faut établir

1. **L'ombre existe-t-elle dans le binaire ?** Cherche dans `00713b44` (et son
   voisinage, `00713788`) un **second dessin** — souvent un sprite à plat posé
   sur la grille sous l'oiseau, projeté puis décalé.
2. **La planche et la frame** de l'ombre (probablement une frame de la même
   planche `602`, ou une planche d'ombre générique type `45_0xx`).
3. **Sa position** : la projection de la case de l'oiseau au sol, l'écart
   vertical avec l'oiseau (l'ombre suit-elle l'altitude du vol ou reste-t-elle
   au sol ?), et son échelle / opacité.
4. **Son ordre de dessin** : sous l'oiseau, au-dessus du terrain.
5. Si le binaire **ne dessine aucune ombre** : dis-le et ne code rien.

## Livrables

Le correctif sourcé + un test déterministe (position de l'ombre pour deux
altitudes / deux positions de caméra). Ce qui n'est pas établi : `UNKNOWNS`
chiffré, aucune valeur inventée.

⚠️ Ne casse pas : le vol des oiseaux, la marche, la caméra, le HUD, le fond de
la boutique.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée en entier.
- Écris 5 lignes dans `research/159-v2-ombres.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x713b44 --show --lines 60
python3 tools/cases.py --addr 0x713788 --show --lines 40
grep -n "fn draw\|shadow\|ombre" crates/reborn-app/src/loading/birds.rs | head
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/birds.rs`, `research/159-v2-ombres.md`,
`docs/progress/relais-v2-ombres.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app birds` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
