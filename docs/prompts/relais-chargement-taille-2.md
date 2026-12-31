# Consigne · lot `chargement-taille-2` — barre et texte du chargement : passer par un rapport à l'écran

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-chargement-taille.md` (35 lignes, lot **intégré**) et
`research/233-chargement-taille.md` (21 lignes).

## Le retour du propriétaire (essai du 30 décembre, après `92a042c`)

> « Ce n'est **toujours pas bon du tout** niveau **taille de barre et de
> texte**. »

## Ce que le lot -1 a fait, et sa propre limite

- Il a trouvé la densité de l'appareil : **180 ppp** (`adb shell wm density`,
  `research/58`) → `DENSITY_PX_PER_DP = 1,125` ;
- il a multiplié les dp/sp de `loadingbg.xml` par ce facteur : `BAR_WIDTH`
  200 → **225 px**, `TEXT_SIZE` 12 → **14 px**, marges 16 → 18 px, etc.
- **Sa limite écrite** : « la conversion est en **pixels de l'appareil**
  (180 ppp, écran 1918 px) alors que la fenêtre du client fait ~960–1280 px : si
  le propriétaire juge encore la barre trop petite, la prochaine étape est un
  **rapport à la largeur d'écran** plutôt qu'une taille absolue ».

## Ce qu'il faut faire

1. **Convertir en fraction d'écran** : sur l'appareil d'origine, l'écran fait
   **1918 px de large** ; la barre de 200 dp y mesure **225 px**, soit
   `225 / 1918 = 11,73 %` de la largeur. Le texte de 12 sp y fait 13,5 px, soit
   `0,70 %` de la largeur. Applique ces **fractions** à la largeur de notre
   fenêtre (960, 955, 1280) au lieu des pixels absolus.
2. **Vérifie les autres grandeurs** de la même façon : hauteur de la barre
   (`wrap_content`, non sourcée — `UNKNOWNS` U065), coins (2 dp), marges
   (16 dp bas, 8 dp padding). Chacune en fraction de la largeur.
3. **Compare à une capture** : si le propriétaire fournit une capture de
   l'écran de chargement de l'original, mesure-la et applique le rapport mesuré
   (± n px) ; sinon dis-le clairement et reste sur la fraction calculée.
4. **Test déterministe** : largeur de la barre et taille du texte en **% de la
   largeur** pour 960 × 600, 955 × 522 et 1280 × 720.
5. Rien d'inventé : ce qui n'est pas établi va en `UNKNOWNS`.

⚠️ Ne casse pas : les phases Gameloft → studios → chargement → P55, les durées
minimales, l'image studios, la progression de la barre.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/234-chargement-taille-2.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Outils

```bash
grep -n "DENSITY_PX_PER_DP\|BAR_WIDTH\|TEXT_SIZE\|BAR_BOTTOM_MARGIN" crates/reborn-app/src/loading/ecran_demarrage.rs | head
unzip -p ~/apks/iav-orig-resign.apk res/layout/loadingbg.xml | strings | head -30
```

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/ecran_demarrage.rs`,
`research/234-chargement-taille-2.md`,
`docs/progress/relais-chargement-taille-2.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app demarrage` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
