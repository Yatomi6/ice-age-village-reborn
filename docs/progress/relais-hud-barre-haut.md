# Relais — lot `hud-barre-haut` (écart V5)

Branche `agent/hud-barre-haut`, base `main` = `2cfb9fde`. Travail en français.
Détail : [183](../../research/183-hud-barre-haut.md).

## Fait

1. **Condition trouvée** — `FUN_004b4e48` (0x4b4e48, dump l. 241181) décide du
   retrait des éléments du HUD (`FUN_004b4ba0`, bits de `UI+0x8e0`). Sa
   comparaison est `*(int *)(FUN_006430a0() + 0x954) < 1` (l. 241194) : champ
   **0-basé**, donc HUD retiré au niveau 1 affiché et présent au **niveau 2**
   — ce que le propriétaire observe après l'achat du paresseux.
2. **Contenu relevé** — 19_000 fiches 0..4, parent 103 : fond `24_004`
   frame 539 en (441, 0), deux champs `28_001` frame 35 en (619, 35) et
   (802, 35), deux zones tactiles 149×20 sous eux.
3. **Dessin** — `hud.rs` : `bar_visible(level)`, `bar_position` (racine 0,
   X glissant `x·w/960 − x`), sprites chargés dans `Habitat::load`, peints
   avant le reste de P0 (0055e500 parcourt par indice croissant).
4. **Test déterministe** — `the_top_bar_shows_from_level_two` : niveau 1
   absente / niveau 2 présente, positions des fiches à 960 et à 1280.

## Zones de `hud.rs` touchées

- constantes `BAR_FIRST_LEVEL`, `BAR_ROOT`, `BAR_ROWS` et les deux fonctions
  `bar_visible` / `bar_position`, juste après `draws_p0_layer` (l. 75–100) ;
- deux champs `bar_back`, `bar_fields` dans `struct Habitat` ;
- chargement des deux sprites dans `Habitat::load` (après `portrait`) ;
- bloc de dessin dans `Habitat::draw`, avant `self.labels.font()`
  (donc avant le tiroir et les actions : pas de collision avec les lots
  quête/objectifs, qui touchent `quest.rs` et la fin de `draw`) ;
- test ajouté dans le `mod tests` existant, après
  `level_up_panel_keeps_the_p0_layer_after_queue_exhausted`.

## Limites

- Les **lecteurs de montants** des fiches 1 et 3 ne sont pas établis : la
  barre est peinte sans nombre (fond et deux champs seulement).
- Le terme `UI+0xa33 == 0` du prédicat (drapeau du tutoriel) n'est pas
  modélisé ; `UI+0xa36` n'a aucune écriture à 0 dans le dump.
- `cargo fmt` reformatait `level_up.rs`, `market.rs` et `walkers.rs`
  (pré-existants non formatés) : diff annulé, aucun de ces fichiers modifié.
- Non vérifié visuellement (pas de capture) : seul le rendu du test et
  `./dev check` font foi ici.

## Entrées UNKNOWNS à ajouter (fichier partagé, non modifié par ce lot)

| id | Sujet | Contenu | Suite |
|---|---|---|---|
| U041 | HUD / barre supérieure, montants | Les lecteurs de texte des fiches 1 et 3 de 19_000 (`28_001` frame 35 en (619, 35) et (802, 35)) ne sont pas identifiés : `00730534` est prouvé pour 19_019 fiches 150..152 seulement (`research/98`). | Chercher qui écrit ces deux tampons ; ne dessiner aucun montant d'ici là. |
| U042 | HUD / barre supérieure, drapeau tutoriel | Terme `UI+0xa33 == 0` du prédicat `FUN_004b4e48` : `a33` est posé à 1 par `FUN_0048c6b4` (l. 223850) et remis à 0 par `FUN_00499b44` (0x499b44) seulement si `(param_2 & 1) != 0` ; quelle étape du tutoriel passe 1 n'est pas établie. `UI+0xa36` n'a aucune écriture à 0 dans le dump. | Modéliser le drapeau si un écart est observé après le niveau 2. |
| U043 | HUD / barre supérieure, contenu | XP, niveau, nom, VIP et avatar annoncés par le propriétaire ne sont reliés à aucune fiche ni à aucune clé `.LANG` : la barre se limite au fond et aux deux champs de montant. | Relever les fiches visibles sur la capture de profil niveau 2. |
| U044 | HUD / barre supérieure, appui | Les zones tactiles 2 et 4 (19_000, 149×20) n'ont aucun traitement dans le client : l'ouverture de la boutique depuis le HUD n'est pas branchée. | Identifier le gestionnaire d'appui de ces fiches. |

## Commande de lancement

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
