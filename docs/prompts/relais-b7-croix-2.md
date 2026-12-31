# Consigne · lot `b7-croix-2` — la croix de fermeture : « aucun changement »

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-b7-croix.md` (57 lignes, lot **intégré**) et
`research/157-b7-croix.md` (88 lignes).

## Le retour du propriétaire (essai du 31 décembre, après `b389a3a`)

> « Je ne vois **aucun changement** pour la croix, alors que l'agent m'a dit que
> c'était bon. »

Le relais du lot précédent l'écrit lui-même : **B7 n'est pas résolu**. Ce qui
manque : la croix de l'original est un **bouton rond blanc avec une croix
rouge**, posé **en haut à droite, à cheval sur le coin du panneau**, au-dessus
de tout ; or la frame 12 de `28_000` est un **carré rouge 54 × 54** avec une
croix blanche, dont les coins restent visibles.

## Ce qui est acquis (ne pas refaire)

- la croix est la **fiche 5** de `19_019` : id 12, `x 919`, `y 52`, parent 95,
  planche **`28_000`**, frame **12** (54 × 54), animation −1, frame appuyée
  mot 20 = **32** ;
- l'ordre de dessin a été corrigé (fiche 5 peinte en dernier, frame 32 pendant
  l'appui) et la zone cliquable est le disque inscrit dans les bounds
  (`disc_hit`, `Release::Close`) ;
- pistes écartées avec mesure : fiche 185 (planche `32_001`, absente du cache →
  `Market::load` rendait `None`), fiche 184 (frame 157 de `24_004`, une bande) ;
- **candidat au masque : fiche 82** de `19_019` (id 214, `x 918`, `y 54`) — à
  vérifier : c'est peut-être l'anneau/disque qui doit passer **par-dessus** le
  carré rouge pour donné le bouton rond.

## Ce qu'il faut faire

1. **Capturer la boutique de notre client** (la recette marche maintenant) :
   ```bash
   REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
   sleep 8
   GEOM=$(bash tools/infra/fenetre-jeu.sh 1280x720)
   grim -g "$GEOM" /tmp/shop.png
   ```
   Vérifie **si la croix est peinte du tout** à cet endroit (et dans quel
   état). Si elle est absente, cherche pourquoi (ordre de dessin, `Market::load`,
   `Word`/`STATIC_ROWS`, condition d'affichage).
2. **Trancher le dessin attendu** : bouton **rond** blanc + croix **rouge** (cf.
   capture de l'original du 30 décembre, écran `SHOP` :
   `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`,
   coin haut droit du panneau). Cherche la fiche/planche qui donne ce disque
   (fiche 82 ? une frame de `28_002` ? `24_004` ?) et **prouve-le** (bounds,
   pixels). Ne dessine **rien** d'inventé : si la source manque, `UNKNOWNS`.
3. **Corrige** le dessin (masque + ordre) et la zone cliquable (le disque réel,
   qui déborde du panneau), avec un test déterministe.
4. Compare ta capture à la référence de l'original, chiffres en main (boîte du
   bouton, centre, diamètre, ± n px).

⚠️ Ne casse pas : P19 et ses cartes, les soldes, la barre du HUD, la réplique
de Sid, la marche, la caméra.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`), jamais le corps d'une fonction décompilée.
- Écris 5 lignes dans `research/240-b7-croix-2.md` et **commite après chaque
  étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "CROSS\|crosse\|fiche 5\|disc_hit" crates/reborn-app/src/loading/market.rs | head -20
python3 tools/cases.py --addr 0x55e500 --show --lines 40
magick /home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png \
  -crop 400x300+1500+0 +repage /tmp/croix-ref.png && magick identify /tmp/croix-ref.png
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/market.rs`, `research/240-b7-croix-2.md`,
`docs/progress/relais-b7-croix-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app market` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
