# Relais — P : attractions et bâtiments affichés à 50 %

Base `eb57b1e`. Le propriétaire signale : « hier et jusqu'à un certain moment
la paroi peinte avait la bonne taille mais elle ne l'a plus là ».

## Cause : le cache local, pas le code

Le 1er janvier à 23:23–23:35, l'import des blocs **CDN** (groupes `50`, `52`,
`56`, `58`, `60`) a **écrasé 34 feuilles déjà présentes** dans le cache du
propriétaire (`/var/tmp/reborn-p55.qVWSpREh`) par les versions 2015, dont les
rectangles de frame sont deux fois plus petits. Les 80 autres feuilles du même
import sont, elles, de vraies nouveautés DLC et restent.

Mesure sur la paroi peinte (`fun_stonedrawingwall`, feuille 200 = archive
`50.pak_000`), anim 0, zoom 1, `Placement.scale = 0,5`, `Sheet::factor = 1,33`
(échelle sourcée : `004c786c` écrit 0,5 dans `UI+0x11e50`, `006e21f8` donne
1,33 en profil HD) :

| Cache | frame `bounds` | largeur peinte |
|---|---|---|
| `~/iav-cache` (APK, 26 déc.) | `x:-94 y:-172 w:180 h:170` | 180 × 0,665 ≈ 120 px |
| après import CDN (1er janv. 23:35) | `x:-50 y:-91 w:96 h:91` | 96 × 0,665 ≈ 64 px |
| après restauration | `x:-94 y:-172 w:180 h:170` | idem APK |

C'est exactement le rapport « réduit de 50 % » signalé (1,875 ×). L'échelle
du code n'est donc pas en cause : le rendu de `6e0fef9` (1er janvier) et celui
d'aujourd'hui sont identiques à octet près pour la même feuille.

## Correction

Restauration, depuis `~/iav-cache` (cache APK du 26 décembre), des 34 feuilles
existantes touchées par l'import :

```bash
cd /var/tmp/reborn-p55.qVWSpREh
for f in $(find meta textures -newermt "2027-01-01 20:00" -type f); do
  [ -f ~/iav-cache/$f ] && cp ~/iav-cache/$f $f
done
```

Aucun code modifié. Vérifié par le test ignoré `batiments_echelle_journey`
(worktree `batiments-echelle`, branche `agent/batiments-echelle`) : la paroi
repasse de 96 × 91 à 180 × 170.

## Limite

C'est le **cache hors dépôt** qui est en cause : une réinstallation ou un
`./dev prepare` remet le cache APK d'aplomb, mais tout import DLC doit désormais
**ne pas écraser** une feuille déjà présente. Le point de vigilance est noté
dans `UNKNOWNS.md` (U098).
