# Consigne · lot `levelup-etoiles-6` — peindre ce que la mesure a établi (fond bleu, étoiles)

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-levelup-etoiles-5.md` (42 lignes, lot **intégré**) et
`research/208-levelup-etoiles-5.md` (68 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `d91b55c`)

> « Le panneau ne prend toujours pas toute la place de la fenêtre, et **on ne
> voit toujours pas les étoiles bleues animées**. »

La capture du propriétaire (hors dépôt, 30 décembre) sert de référence :
celle qui a donné les mesures ci-dessous (`research/208`).

## Ce que la mesure a établi (à peindre)

| Élément | Mesure |
|---|---|
| panneau (bordure blanche comprise) | `x 230..1684`, `y 364..1016` → **78,05 % × 62,21 %**, **ancré en bas**, haut à 34,73 % |
| intérieur | **bleu `(65,162,223)`** sur 1424 × 605 |
| titre `LEVEL` + chiffre | `x 565..1127` / `x 1248..1349`, `y 217..335` |
| bouton `CONTINUE` | vert, 396 × 105, centré à 49,89 % |
| cartes de déblocage | **5** cartes blanches 178 × 166, pas 202 px |
| étincelles blanches | **2**, pas les 11 fiches 62–72 |

Le modèle actuel (81,56 % × 92,34 % centré, fond `30_001`, 11 étincelles) est
**contredit** : c'est lui qu'il faut remplacer.

## Et le pas décisif déjà trouvé

Le commit de tête du lot -5 annonce : **« émetteur du bleu (41,172,255) trouvé —
`FUN_0073de04` / `FUN_00721d20` »**. C'est la piste pour :
1. le **fond bleu** intérieur du panneau (1424 × 605) — peins-le ;
2. les **étoiles bleues animées** que le propriétaire réclame depuis trois
   lots (candidats inventoriés : `36_004` anims **9, 10, 11** (19 frames),
   `24_001` anims **7–19**) : cherche dans `FUN_0073de04` / `FUN_00721d20` (et
   leurs appelants) qui appelle cet émetteur et **quelle planche/animation** il
   joue. Donne l'adresse, la planche, l'animation, la position.

## Ce qu'il faut faire

1. **Remplacer la géométrie** du panneau par la mesure (ancrage bas, 78,05 % ×
   62,21 %, positions du titre/bouton/cartes/étincelles) et **peindre le fond
   bleu**.
2. **Brancher les étoiles bleues animées** si l'émetteur les donne — avec le
   test déterministe (frame, position). Sinon `UNKNOWNS` chiffré, rien d'inventé.
3. Mettre à jour ou retirer les tests de mesure du lot -5 qui figeaient
   l'ancienne géométrie.
4. Ce qui reste non établi : `UNKNOWNS`.

⚠️ Ne casse pas : le panneau 0xb par-dessus P0, la barre du HUD, la réplique de
Sid, la marche, la caméra, l'achat du bébé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/214-levelup-etoiles-6.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
python3 tools/cases.py --addr 0x73de04 --show --lines 60
python3 tools/cases.py --addr 0x721d20 --show --lines 60
grep -n "MEASURED_" crates/reborn-app/src/loading/level_up.rs | head
```

Dump : `~/tmp/reborn-exports/all.txt`. Cache du propriétaire (hors dépôt) :
`/var/tmp/reborn-p55.qVWSpREh`.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/level_up.rs`, `research/214-levelup-etoiles-6.md`,
`docs/progress/relais-levelup-etoiles-6.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app level_up` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
