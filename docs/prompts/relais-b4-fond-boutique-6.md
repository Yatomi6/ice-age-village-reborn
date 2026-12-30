# Consigne · lot `b4-fond-boutique-6` — trouver l'asset du décor de la boutique par comparaison

Travaille en français. Lis `AGENTS.md`,
`docs/progress/relais-b4-fond-boutique-5.md` (34 lignes) et
`research/198-b4-fond-boutique-mesure.md` (10 lignes).

## Ce qui est acquis (et ce qui bloque depuis six lots)

- Le **panneau P19** est juste (924 × 555 à (14, 57) → cohérent à ±15 px avec la
  capture), l'**eau** `58_006` anim 2 est juste, l'**origine** de l'eau `y=327`
  est cohérente.
- Bloqué : le **ciel dégradé** (capture : (42,163,229) en haut → (103,204,237)
  à y=250, alors que le client efface en `(41,173,255)` uniforme), le **nuage**
  (x≈1800, y≈400) et la **bordure neige/rochers** dès y≈990.
- Les lots 4 et 5 ont conclu « aucune source » après avoir lu
  `00494228`, `004cff30`, `004d0208`, `00497640`, `0051ad10` et `0052adb0`.
  **Ne relis pas ces fonctions.**

## Nouvelle méthode : comparer des images, pas du code

1. **Capture ton client** en boutique à la même taille que l'original
   (1280 × 720 ou la taille qui reproduit le rapport d'aspect de la capture
   1863 × 1048 ≈ 16:9) :
   `xvfb-run -a -s "-screen 0 1280x720x24" bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
   puis une capture (`magick import -window root`, ou `xwd`), **hors dépôt**.
2. **Compare** avec la capture du propriétaire
   `/home/yatomi/Pictures/Screenshots/screenshot-2026-12-30_17-29-27-waydroid.png`
   (hors dépôt) : pour chacune des trois zones (ciel en haut, marges latérales,
   bas), dis ce que le client affiche et ce que l'original affiche.
3. **Trouve l'asset** qui donne ces pixels : balaie les textures du cache
   (`textures/*.png`, 275 fichiers) en cherchant celle dont la **couleur
   moyenne** correspond au ciel dégradé, au nuage, à la neige/rochers.
   `magick identify` + moyenne par bandes suffisent. Donne les candidats
   (`id`, taille, moyenne).
4. **Relie l'asset à une passe** : une fois un asset candidat identifié, cherche
   son identifiant dans le code (`grep -rn "<id>" crates/`) et dans le binaire
   (qui charge cette planche ?) — c'est la source qui manquait. Si tu la trouves,
   peins la passe dans `Stage::Market` avec un test déterministe.
5. Si la comparaison montre que **le client affiche déjà la même chose** que la
   capture dans ces zones, dis-le nettement : le litige B4 serait alors ailleurs
   (et il faudra demander au propriétaire ce qu'il voit de différent).

⚠️ Ne casse pas : P19, l'eau animée, la croix, les soldes, la barre du HUD, le
village hors boutique. Aucun calque inventé.

## Budget

- **20 appels d'outils maximum**, sorties bornées (`| head -40`, `--lines 40`,
  `grep -m 5`).
- Écris 5 lignes dans `research/210-b4-fond-boutique-6.md` et **commite après
  chaque étape**.
- À la moitié de ta fenêtre : arrête, écris, commite, rends le relais.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `research/210-b4-fond-boutique-6.md`,
`docs/progress/relais-b4-fond-boutique-6.md`.

**Interdits** : tout le reste.

## Livrables

`cargo test --locked -p reborn-app loading::village` pendant le travail ;
**`./dev check`** une seule fois à la fin ; **ne pousse pas, ne fusionne pas**.
Termine par : SHA complet (`git rev-parse HEAD`), résultat de `./dev check`,
`git log --oneline main..HEAD`, `UNKNOWNS` à ajouter, commande de lancement :

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
