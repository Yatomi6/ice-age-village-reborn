# Consigne · lot `enlever-objet` — le bouton « Enlever » et l'inventaire

Travaille en français. Lis `AGENTS.md`, puis le problème **A** de
`docs/progress/problemes-2027-01-01.md`.

## Le retour du propriétaire (1er janvier 2027)

> « Le bouton **enlever** ne fonctionne pas et ne met rien dans l'inventaire. »

## Ce qu'il faut établir

1. **Le bouton « Enlever »** : quelle fiche de P7 (panneau de l'objet posé), sa
   clé `.LANG`, le message/la confirmation éventuels, et **l'action** qu'il
   déclenche dans le binaire (cherche les appels qui **libèrent** l'occupation
   de la grille `0065cf68`, retirent l'objet de la liste `004bba68`, et
   **ajoutent** une entrée à l'inventaire).
2. **L'inventaire** (P13, onglet Collections, `research/258-tiroir.md`,
   U067) : où doit atterrir l'objet retiré (collection, compteur, onglet), et
   sous quelle forme (`19_013`, `19_021`).
3. **Ce que fait l'objet retiré** : conservation du niveau/bonus, retour possible,
   occupation des parcelles libérée, effet sur les animaux de l'habitat.
4. Si l'action exacte n'est pas établie : `UNKNOWNS` chiffré — **aucune valeur
   inventée**.

## À implémenter

Le bouton **Enlever** retire l'objet du village (grille libérée, objet
retiré), l'**ajoute à l'inventaire** et met à jour les compteurs ; tests
déterministes (objet posé → Enlever → village sans l'objet, inventaire avec
l'objet) et une capture avant/après.

## Capturer ton écran (écran virtuel, invisible)

```bash
eval "$(bash tools/infra/ecran-virtuel.sh start 1280x720)"   # DISPLAY=:97
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh &
sleep 10
import -window root /tmp/shot.png
bash tools/infra/ecran-virtuel.sh stop
```

Voir `docs/progress/captures-ecran.md`.

⚠️ Ne casse pas : village et déplacement des bâtiments (`codex-deplacement-batiments`),
HUD et barre du haut, P19 et son fond, menu P12/P16/P25/P34, tuto complet.

## Règles

- Provenance pour chaque constante (adresse, table, clé `.LANG`) ; `UNKNOWNS` sinon.
- Lancement : `REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
  (+ `REBORN_SAVE_ON=1`). Aucune autre variable.
- Captures **hors dépôt**. `cargo test --locked -p reborn-app` en cours,
  `./dev check` une fois à la fin, commits par responsabilité, **ne pousse pas**.
- Livrable : SHA complet, résultat de `./dev check`, `git log --oneline main..HEAD`,
  les `UNKNOWNS` ajoutées, la commande de lancement recopiée.
