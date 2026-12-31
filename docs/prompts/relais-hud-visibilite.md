# Consigne · lot `hud-visibilite` — le HUD apparaît aux mauvais moments

Travaille en français. Lis `AGENTS.md` et
`docs/progress/relais-hud-barre-haut-4.md` (52 lignes).

## Le retour du propriétaire (essai du 30 décembre)

> « Il ne faut pas l'HUD **avant l'ouverture de la boutique** au début du tuto,
> et il ne faut pas non plus le voir **quand Sid demande d'appuyer sur
> l'habitat** avant l'achat de l'ami du paresseux. »

La barre est peinte dès le niveau 1 (`BAR_FIRST_LEVEL = 1`) depuis le lot
`hud-barre-haut-4` — la visibilité suit en réalité **l'étape du tutoriel**, pas
le niveau.

## Ce qu'il faut faire

1. **Trouver la condition réelle** : dans le binaire, qu'est-ce qui fait
   apparaître la barre (et P0 en général) ? Cherche dans la boucle de peinture
   `FUN_0055e500` et ses appelants (`005f68d0`, `005f4b2c`) **et** dans les
   drapeaux de P0 (`word[7]`, `word[10]` des fiches de `19_000`), sans oublier
   que les lots 3/4 ont montré que `004b4e48`/`004b4ba0` ne la masquent pas.
2. **Relier à l'étape** : la barre doit être absente avant `Stage::Market`
   (ouverture de la boutique) et pendant l'étape « cliquer l'habitat » avant
   l'achat du paresseux ; présente ensuite. Cite l'étape ou le drapeau exact.
3. **Corriger** : `bar_visible` doit prendre l'état du tutoriel (pas/plus le
   niveau), avec un test déterministe pour 4 étapes : avant la boutique →
   absente ; pendant la demande d'habitat → absente ; après l'achat → présente ;
   niveau 2 → présente.

⚠️ Ne casse pas : l'agencement de la barre, le panneau 0xb par-dessus P0, la
réplique de Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/221-hud-visibilite.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x55e500 --show --lines 60
python3 tools/cases.py --addr 0x5f68d0 --show --lines 60
grep -n "bar_visible\|BAR_FIRST_LEVEL" crates/reborn-app/src/loading/hud.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/hud.rs`, `research/221-hud-visibilite.md`,
`docs/progress/relais-hud-visibilite.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app hud` pendant le travail ; **`./dev check`**
une seule fois à la fin ; **ne pousse pas, ne fusionne pas**. Termine par : SHA
complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
