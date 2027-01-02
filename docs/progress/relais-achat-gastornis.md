# Lot `achat-gastornis` — Q : achat de l'oiseau à gros bec

Problème **Q** de [problemes-ouverts.md](problemes-ouverts.md) : « L'achat de
l'oiseau à gros bec (`ani_gastornis`, 3 000 pièces) ne fonctionne pas en
boutique, alors que tous les autres animaux s'achètent correctement. »

## Ce qui bloquait

Le clic sur la carte n'était pas en cause : au niveau 4, le bouton de prix
s'anime, `Market::release` rend bien `Release::Animal`, `buy_animal` arme la
commande à 3 000 pièces et le solde est suffisant. L'échec se produit juste
après, dans `begin_purchase` → `preview_order` : `prepare_building` rend
`None`, la commande est abandonnée et rien ne s'affiche.

Cause : `prepare_building` (`village.rs`) refusait tout module ou AFrame dont
`flags & 0x3c != 0`. Or l'animation de pose de `ani_gastornis` est
`model.anim = 9` sur la planche `46_008`, dont les modules `Image` portent
`flags = 0x20` (bit 5) :

- `ani_gastornis` (`21_001`) : type 0, `sprite_id = 8`, `anim = 9`,
  `v12c = 101`, `v12e = 84`, `list_a = [0]` ;
- offre `21_002` : 3 000 pièces (`0xbb8`), `flags = 0`, `category = 3`,
  `tag = 17` ;
- `46_008`, animation 9, frame(s) de pose : module `Image` (1002, 342, 15, 9)
  avec `flags = 0x20`.

Le filtre acceptait déjà `0x20` sur un module `Marker` (exemption ajoutée pour
l'aperçu du paresseux, animation 4 frame 215, research/81), mais refusait les
modules `Image`. Les bits 4 et 5 de `flags` ne participent pourtant ni à
l'index compact (`fmodule_index`, `aframe_index` : seuls les bits 6-7 servent
d'extension d'index) ni à l'orientation (quartet bas XORé, research/32
§Transformations) ; le compositeur `reborn-render` les ignore explicitement.

Animaux également concernés par le même filtre (même planche `46_008`) :

| Animal | Animation | Palier `21_002` | Module fautif |
|---|---|---|---|
| `ani_gastornis` | 9 | 3 | Image `0x20` |
| `ani_vulture` | 9 | 10 | Image `0x20` |
| `ani_chipmunk` (Tamia) | 0 | 0 | Image `0x20` |
| `ani_opossum` | 0 | 8 | Image `0x20` |
| `ani_dungbeetle` | 0 | 9 | Image `0x20` |
| `ani_dlc1skunk` | 0 | 33 | Image `0x20` |
| `ani_up15opossum_stpatricks` | 0 | 0 | Image `0x20` |

## Le correctif

Dans `prepare_building` (`crates/reborn-app/src/loading/village.rs`), la
validation passe par `orientation_supported(flags) = flags & 0x0c == 0` :
les bits 2 et 3 sont toujours refusés comme avant, les bits 4 et 5 (`0x10`,
`0x20`) sont ignorés. L'exemption limitée aux `Marker` devient inutile et est
retirée. Aucun autre filtre de pose n'est modifié.

Remarque de source : le refus des bits 2-3 est un garde-fou historique du
client (`6cc55ac`) ; aucune fonction native ne le reproduit telle quelle. Les
animations offertes du cache n'utilisent aucun bit 2-3 dans leur pose ; le
maintenir limite le diff à la cause mesurée.

## Vérifications

- `cargo test --locked -p reborn-app` (sans cache) : **343 réussis, 0 échec,
  37 ignorés** (dont le nouveau test unitaire
  `placement_flags_ignore_the_palette_bits`).
- Nouveau test ignoré `achat_gastornis_apres_palaeotherium` (cache privé,
  écran virtuel) : reproduit le parcours exact du propriétaire — niveau 4,
  achat et pose du paléothère (palier 4), puis achat de l'oiseau à gros bec.
  Il vérifie le verrouillage au niveau 2, l'armement de la commande, l'aperçu
  de pose, le débit de 3 000 pièces et la pose de l'habitat.
  - Avant correctif : `P19 : aperçu de pose impossible pour ani_gastornis
    (aucune case libre ou espèce déjà au village) — commande abandonnée.`
  - Après correctif : aperçu `moving=true`, solde `99255 → 96255`, village
    `["ani_sloth", "ani_palaeotherium", "ani_gastornis"]`.
- Tests P19 existants repassés sur le cache : `market_tabs_capture` OK,
  `market_funds_and_social_family` OK, `market_locked_capture` OK (avec
  `REBORN_TEST_CAPTURE=<chemin>/locked.png`).

Commandes utilisées (écran virtuel privé ; le cache reste en lecture seule) :

```bash
REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh \
  cargo test --locked -p reborn-app achat_gastornis_apres_palaeotherium -- --ignored --nocapture
```

Preuves hors dépôt (copie dans `target/gastornis-evidence/`, non suivi) :
`niveau2-animaux.png` (carte verrouillée « Niveau 3 »), `niveau3-animaux.png`
(carte débloquée à 3 000 pièces), `probe6.log` (échec avant correctif),
`probe7.log` et `test-gastornis.log` (succès après correctif),
`scan_place.txt` (inventaire des modèles touchés par le filtre),
`tests-full.log`, `tests-p19.log`, `test-locked.log`.

## Sourcé / incertain

- **Sourcé** : données `21_001`/`21_002` ; verrouillage `006ae098`
  (`niveau < +0x64`) qui laisse `ani_gastornis` verrouillé au niveau 2 ;
  animation 9 de `46_008` avec modules `Image` `flags = 0x20` ; bits 4-5
  ignorés par l'index compact et l'orientation (research/32,
  `reborn-formats/src/bsprite.rs`, test `reborn-render`).
- **Incertain / à inscrire éventuellement en UNKNOWN** : le refus des bits
  2-3 de `flags` à la pose n'a pas de fonction native identifiée ; il est
  conservé par prudence. Les 34 décorations `deco_up17*`/`deco_up18*` qui
  échouent aussi à l'aperçu le font pour une autre raison : la ressource
  `66_005` du cache est un tampon de 75 octets (une seule animation), hors
  périmètre de Q.

## Ce que le propriétaire doit voir

Au niveau ≥ 4 (menu debug `F1` → onglet Progression → Niveau, ou jeu normal)
dans **Boutique → Animaux**, cliquer le bouton vert **3 000** de **Oiseau à
gros bec** : l'aperçu de pose doit apparaître, la validation doit poser
l'habitat et débiter 3 000 pièces. Au niveau 2, la carte reste verrouillée
avec le voile bleu, le cadenas et « Niveau 3 ».

```bash
cd /home/yatomi/code/perso/ice-age-village-reborn
REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
