# Consigne · lot `boutique-verrous` — les objets non débloqués en boutique

Travaille en français. Lis `AGENTS.md`, `docs/progress/problemes-2027-01-01.md`
(problème **G**), `research/83-p19.md`, `research/259-boutique-libre.md`.

## Le retour du propriétaire (1er janvier 2027)

> « Les **bâtiments, décos etc. non débloqués** n'ont pas la même interface dans
> la boutique : ils ont comme un **truc bleu sur leur interface avec un
> cadenas**. »

Capture de référence (hors dépôt) : `/tmp/ref-serre-boutique.png`
(original : `/tmp/pi-clipboard-1c2592e9-1a33-4c2c-904c-b49bcc84b20f.png`).

## Ce qu'il faut établir

1. **L'habillage d'un article verrouillé** dans la boutique (P19 et P7) :
   - le **voile bleu** (couleur, opacité, découpe, où il se pose : sur la
     vignette ? sur la carte ?) ;
   - le **cadenas** : fiche (planche + frame), taille, position, ImageFrame ;
   - les autres marques éventuelles : prix barré, mention « débloqué au
     niveau N », etc.
   Le lot `hud-habitat`/`P0` connaît déjà le cadenas **70x80 @1133:439** de la
   fiche 102 (`PADLOCK_FRAME`, module 263, frame 280) — vérifie si c'est le
   même ici.
2. **Ce qui déclenche l'habillage** : quel champ/condition (niveau, quête,
   collection, achat) rend un article « non débloqué ».
3. **Les articles concernés** : bâtiments, décorations, animaux ? Lesquels de
   P19 sont verrouillés aujourd'hui dans notre client, et lesquels le sont
   dans l'original pour un profil neuf (niveau 1).
4. Si la couleur/l'opacité ou l'origine du cadenas ne sont pas sourcés :
   `UNKNOWNS` chiffré — **aucune valeur inventée**.

## À implémenter

- l'habillage **voile bleu + cadenas** sur les articles verrouillés, et son
  absence sur les articles disponibles ;
- le comportement au clic (l'article verrouillé se consulte-t-il ? s'achète-t-il ?) ;
- tests déterministes (article verrouillé → habillé ; article disponible → non)
  et une capture comparée à la référence.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : catalogue et catégories de P19, fond de boutique, croix de
fermeture, cartes et retournement, HUD, menu, tuto.

## Règles

- Provenance pour chaque constante (adresse, table, clé `.LANG`, asset) ; `UNKNOWNS` sinon.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours,
  `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable : SHA complet, résultat de `./dev check`, `git log --oneline main..HEAD`,
  les `UNKNOWNS` ajoutées, la commande de lancement recopiée.
