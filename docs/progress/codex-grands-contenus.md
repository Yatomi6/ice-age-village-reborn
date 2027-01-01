# Lot « grands contenus » — onglet Amis, bateau pirate, Dino World

Consigne : [`docs/prompts/codex-grands-contenus.md`](../prompts/codex-grands-contenus.md).
Travail dans le worktree `codex-grands-contenus`, sans pousser.

## Résultat par volet

| Volet | Décodé | Implémenté | Blocage |
|---|---|---|---|
| 1 · onglet Amis | chaîne `00493de0` → `004e590c` → `004a5b58(ui, 10)`, drapeau social, clés `Network_WorldMap_*`, boutons | le cadenas de l'entrée Amis suit le **niveau courant** comparé au palier `SOCIAL` de `21_018` | U098 (ressource du mode `0x0a`), U099 (message de refus) |
| 2 · bateau pirate / Sid's Egg Rescue | **aucune** cinématique : les 20 clés `Dialog_Pirate_*` n'ont aucune référence ; panneaux P88 (règles) et P89 (fin) identifiés, blobs présents dans le cache | rien de plus que le palier de niveau 11 déjà livré | U100 (placement du bateau, entrée du mini-jeu), U101 (fonction qui renseigne P88/P89) |
| 3 · Dino World | `start_dino.data` se lit avec `parse_village` ; décor `58_007` / `60_000..60_008` ; échelles de `006e21f8` ; gardes des dialogues de Buck | rien de nouveau (catalogue filtré et parcelles par monde inchangés) | U091 (écriture `UI+0x11fe8 = 1` dans le trou `0x523f1c–0x5250d4`), U102 (échelle par défaut des planches `/60`), U103 (P55 à deux boutons) |

Notes : [279](../../research/279-onglet-amis.md),
[280](../../research/280-bateau-pirate-sid.md),
[281](../../research/281-dino-scene-et-dialogues.md).

## Commandes

```bash
cargo test --locked -p reborn-app le_cadenas        # 2 tests, dont le nouveau
cargo test --locked -p reborn-app                   # 309 passed, 29 ignored
cargo build --locked -p reborn-app
```

Capture (écran virtuel `:97`, hors dépôt) : `/tmp/amis-3.png` — tiroir ouvert
avec les six entrées, cadenas sur **AMIS** ; `/tmp/amis-4.png` après un clic
sur l'entrée : le tiroir reste, aucun panneau n'est inventé.

## Ce que le propriétaire doit voir

Le village et le tiroir sont inchangés. Une seule différence visible : après
une montée de niveau 6 (menu `F1`, champ **Niveau**), le cadenas de l'entrée
**AMIS** disparaît, comme `FUN_00526f88` le fait sur le drapeau social.

## Limites

- Aucune comparaison à l'original pour ces trois volets (pas de capture de
  l'original du Friends Map, de Sid's Egg Rescue ni du Dino World).
- Les trois déclencheurs restants (panneau du mode `0x0a`, mini-jeu du
  bateau, bascule de monde) ne sont pas décodables en l'état : rien n'est
  affiché à leur place.
