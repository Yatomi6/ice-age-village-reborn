# 112 — Câblage de la sortie du tutoriel dans le client

Suite de [99](99-suite-niveau2.md). La machine à états existe depuis le lot
`suite-niveau2` (`crates/reborn-core/src/tutorial.rs`) ; ce lot la branche
dans `crates/reborn-app`. Aucune capture : le parcours est vérifié par les
journaux du client, sans jugement visuel.

## 1. Ce que le client appelle maintenant

| Adresse | Rôle | Où |
|---|---|---|
| `006f6aac` + `004cc21c` | P3 vidée arme `UI+0x11ff6` si le niveau < 2 | `hud.rs`, `drive_exit` : `TutorialExit::at_queue_exhausted(true, level)` dès `Stage::Exhausted` |
| `004aca24` | P0 au sommet + `UI+0xcd1` bit 1 → `00510318(UI, 1, 1)` | `hud.rs`, `drive_exit` : `award_exit_xp(Some(0), cd1_bit1(..), game)` à chaque image |
| `00526f88` | niveau 2, panneau `0xb` ouvert | `TutorialExit::LevelUpPanel` ; journal `Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640)` |
| `004bcc38(UI, 0xb, 0)` | fermeture du panneau | `hud.rs`, `release_exit` : `close_panel(LEVEL_UP_PANEL)` au relâchement |
| `004d1858` → `004e7784` cas 2 | attente 1000 ms puis sept répliques | `intro.rs`, `SecondScreen` : `after_level_panel_close` puis `SecondStory::update` / `activate_line` |
| `003f6a98` | `0050b734(UI, 2, 0)` si `UI+0x17f2 == 0` | `SecondScreen::update`, seulement à `done()` |
| `0073cdfc`, `0071ed54`, `0071ed8c` | acteur 0 en `(8, 7)`, directions 3 et 2 | `village.rs`, `Projection::place_second_story` |

Le panneau `0xb` reste ouvert tant qu'un relâchement ne le ferme pas : sa
composition visuelle n'est pas décodée, donc rien n'est dessiné pour lui.

## 2. Ce que valent les quatre champs non établis

- **`UI+0xcd1` bit 1** — le dump n'a **qu'une** lecture de cet octet
  (`0054313c`, ligne 292022 du dump : `(*(byte *)(param_1 + 0xcd1) >> 1 & 1)`),
  et **aucune écriture** de l'octet. En revanche `0054313c` et `004aca24`
  lisent la même moitié de champ que l'entier `UI+0xcd0`, écrit par un seul
  site, `FUN_00492a4c` :

  ```
  iVar2 = (now - *(int *)(UI+0xcc8)) * *(int *)(UI+0x11f18);
  iVar5 = max(iVar2, 0);          /* delta de l'image */
  *(int *)(UI+0xcc0) = iVar5;     /* delta, borné à 200 ms */
  if (200 < iVar5) { iVar5 = 200; *(int *)(UI+0xcc0) = 200; }
  *(int *)(UI+0xcd0) += iVar5;    /* cumul, ligne 227808 */
  ```

  `UI+0xcd0` est donc un **compteur de temps cumulé**, et le bit 1 de
  l'octet `+0xcd1` est son bit 9 : un battement de 512 ms (actif 512 ms,
  inactif 512 ms). Le client le recalcule (`exit_clock_add`, `cd1_bit1`
  dans `hud.rs`) à partir des deltas d'image bornés à 200 ms. C'est la seule
  lecture sourcée disponible ; l'intention d'origine (battement ou état
  temporaire) reste ouverte.

- **`UI+0xb34`** — trois seuls écrivains non nuls dans le dump :
  `005269b8` (ligne 279907), `006a3608` (419348), `006a4980` (419582) ;
  effacé par `004878e8` (221466). Aucun n'appartient au parcours du client.
  Valeur retenue : **0** (valeur d'allocation), passée en paramètre
  (`EXIT_SKIP_B34`).

- **`UI+0x17f2`** — aucune écriture dans le dump, une seule lecture
  (`004878e8`, ligne 230135, dans la conjonction qui autorise une action).
  Valeur retenue : **0** (`EXIT_UI_17F2`), passée en paramètre.

- **`UI+0x11ff7`** — écrit par `00526f88` seulement ; sa lecture et son
  effet visuel ne sont pas établis. Le client ne le modélise pas.

Les quatre restent des paramètres : `award_exit_xp(top_panel, cd1_bit1, game)`,
`after_level_panel_close(now, skip_flag_b34, ui_17f2)`.

## 3. Parcours rejoué (journaux, sans capture)

```
Tutoriel Habitat Shop (006faf54), UI+a27=1
Tutoriel Habitat Market (006faf54), UI+a27=0
Tutoriel Habitat Placement (006faf54), UI+a27=0
Tutoriel HabitatDelay(81880), solde local 4000
Tutoriel Animal, solde local 4000
Tutoriel Habitat AnimalPanel (006faf54), UI+a27=0
Tutoriel AnimalUpdate, solde local 3000
Tutoriel AnimalDelay(271734), solde local 3000
Tutoriel Exhausted, solde local 3000
Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640)
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms
… huit relâchements (un pour fermer 0xb, sept pour les répliques) …
Second dialogue terminé : 0050b734(UI, 2, 0) attendu (U038)
```

Commandes, display privé `:121` (`Xvnc`), fenêtre 1280 × 720 :

```bash
DISPLAY=:121 REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
```

Clics XTest : six relâchements au centre (P55), `(1267,655)` pour le tiroir,
`(1217,155)` pour la boutique, la bande de carte du marché, le bouton de
confirmation de pose, puis le bouton vert de P6. Les coordonnées logiques
sont celles des boîtes déjà codées (`STUFF_BOX`, `SHOP_BOX`, `market::hit`,
`panel::hit`) ; aucune n'est ajoutée par ce lot.

## 4. Limites

- **Panneau `0xb`** : ouvert puis refermé par un relâchement, sans dessin
  (composition non décodée). La commande native de fermeture (quel bouton de
  P0xb) n'est pas établie : le client prend le relâchement comme P55.
- **Queue `0050b734`** : seul le journal est produit ; les compteurs
  `player+0x2e4/+0x2e8` et le bit 0 de `UI+0x8e0` ne sont pas modélisés.
- **Acteurs du second dialogue** : `Projection::place_second_story` pose la
  position monde et l'index d'animation. Les champs privés de
  `walkers::Walker` (`cell`, `direction`, `target`) ne sont pas accessibles
  depuis `village.rs` (fichier interdit à ce lot) : la direction 3 de
  l'acteur 0 n'est donc pas inscrite dans son état de marche.
- **Sauvegarde** : `004b5114` n'est pas exécuté ; le client ne sauvegarde
  toujours rien.
- **Niveau du profil** : le client construit un `reborn_core::Game` neuf
  (`Game::new(start.data)`, niveau 1, XP 0) avec les seuils `21_011` du
  cache ; le seuil 1 → 2 vaut bien 1, donc l'XP de sortie suffit.
- Aucune comparaison visuelle : les glyphes, la carte et le panneau restent
  à juger par le propriétaire.

## 5. Entrée `UNKNOWNS` proposée

**U038 — Tutoriel / sortie** : drapeaux `UI+0xb34`, `UI+0x17f2`,
`UI+0x11ff7`, sens réel du battement `UI+0xcd1` bit 1, composition et
commande de fermeture du panneau `0xb`, effets de `0050b734`. Sources :
`research/99` §6–7 et cette note §2–4. Ouvert.
