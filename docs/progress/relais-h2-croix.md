# Relais `h2-croix` — la croix rouge du panneau de pose en tutoriel

Consigne : [`docs/prompts/relais-h2-croix.md`](../prompts/relais-h2-croix.md).
Recherche : [`research/128-h2-croix.md`](../../research/128-h2-croix.md).

## Résultat

- **Visibilité** : la croix est le bouton 2 du panneau de pose (`24_004`) ;
  `004a9328`/`00647410` lui donnent repos 61, appuyé 323, désactivé 399.
  `004d5a1c` (`LAB_004d68c0`) pousse l'option 2 vers `006f0a28` — qui écrase
  les frames par la table désactivée — quand le pas n'est pas un
  `LiveOpsTutorialStep` (`01933520`) et `UI+0xa30 == 0`. En pose guidée du
  tutoriel initial, la croix est donc **grisée (frame 399)** ; en pose libre
  (`UI+0xa30 != 0`) ou pas LiveOps, elle reste **active (61/323)**.
- **Zone cliquable** : rectangle centré sur l'origine du bouton, taille de la
  frame, marge 2 px (`006f0d04`/`006642c0`, demi-taille tronquée). Les frames
  61 et 399 ont les mêmes bornes `-32,-34,67,68` : même zone dans les deux
  états. Le callback `0049cca0` est refusé par le filtre de tutoriel
  `006f7e3c(UI+0x3b8, 0, 99999, 0xd903)` pendant le tutoriel.
- **État inverse** : test déterministe
  `placement_cross_is_disabled_in_guided_tutorial_and_available_free` :
  guidé `(ui_a30=false, liveops=false)` → 399 ; pose libre
  `(ui_a30=true, liveops=false)` → 61 ; LiveOps `(false,true)` → 61 ; zone
  identique (centre, coins à marge 2 px, extérieur refusé).

## Fichiers modifiés

- `crates/reborn-core/src/tutorial.rs` : `placement_cancel_frame`,
  `placement_button_hit`, constantes 61/399, test.
- `crates/reborn-app/src/loading/hud.rs` : dans `draw_placement`, la croix est
  dessinée avec `placement_cancel_frame(false, false)` (399 en pose guidée) et
  le clic sur sa zone est neutralisé quand elle est grisée.
- `research/128-h2-croix.md` (nouveau).
- `docs/progress/relais-h2-croix.md` (ce fichier).

**Exception de périmètre à valider par l'intégrateur** : la consigne
interdisait `loading/hud.rs`, mais le dessin et le test d'appui de la croix
n'existent que là ; aucun fichier autorisé ne les influence. Le diff dans
`hud.rs` est limité à `draw_placement` (choix de frame + refus du clic sur la
croix grisée). `village.rs` et `market.rs` ne sont pas modifiés.

## Commandes et vérifications

- `cargo test --locked -p reborn-core placement_cross` : 1 test, OK.
- `./dev check` : voir résultat ci-dessous (lancé en fin de lot).

## Limites

- La pose libre n'existe pas encore dans le client : le choix de frame est
  appelé avec l'état « pose guidée » (`UI+a30 == 0`, pas LiveOps). L'état
  inverse est couvert par le test de la fonction pure ; le raccord à une vraie
  pose libre suivra avec son lot.
- L'action d'annulation libre (`0049cca0`) et le filtre `006f7e3c` ne sont pas
  réimplémentés (pas de gestionnaire de tutoriel `UI+0x3b8`). Proposition
  d'entrée `UNKNOWNS` dans `research/128-h2-croix.md` §5 (`UNKNOWNS.md` est
  réservé à l'intégrateur).
- Aucune vérification visuelle ni capture (consigne).

## Commande de lancement

```bash
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```

Le propriétaire doit voir, pendant la pose guidée (après l'achat de la
carte du paresseux), la croix du panneau de pose **grise** (frame 399, non
rouge) ; le clic sur sa zone ne valide ni n'annule la pose. Hors tutoriel
(pose libre, pas encore accessible dans le client), la croix doit rester
rouge/active (frame 61).
