# 121 — Le panneau `0xb` n'était jamais peint après l'achat de l'ami

Suite de [99](99-suite-niveau2.md), [112](112-suite-cablage.md) et
[114](114-suite-panneau-b.md). Aucune capture : le parcours est rejoué sur un
affichage privé (`Xvnc :122`, 1280 × 720) et vérifié par les journaux.

## 1. Le déclenchement est bon : les quatre conditions sont établies

Le parcours réel (logo → six répliques P55 → zoom → tiroir → boutique → carte
→ pose confirmée → animal → P6 → second achat), sans achat scripté, produit
les journaux déjà connus, dans cet ordre et sans intervention :

```
Tutoriel Habitat Shop (006faf54), UI+a27=1.
Tutoriel Habitat Market (006faf54), UI+a27=0.
Tutoriel Habitat Placement (006faf54), UI+a27=0.
Tutoriel HabitatDelay(…), solde local 4000.
Tutoriel Animal, solde local 4000.
Tutoriel Habitat AnimalPanel (006faf54), UI+a27=0.
Tutoriel AnimalUpdate, solde local 3000.
Tutoriel AnimalDelay(…), solde local 3000.
Tutoriel Exhausted, solde local 3000.
Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640).
Panneau 0xb : composition chargée (19_011, P=11).
```

| Question de la consigne | Réponse | Preuve |
|---|---|---|
| 1. `Stage::Exhausted` atteint après le second achat ? | **oui**, ~1001 ms après `AnimalDelay` (`006fb418`) | journal ci-dessus, sans clic intermédiaire |
| 2. `cd1_bit1` devient-il vrai ? | **oui** : `tick_exit_clock` (`00492a4c`) est appelé à **chaque** image par `Habitat::update`, pas seulement sur événement ; `elapsed` y est monotone | `exit_award_follows_the_cd0_pulse_after_queue_exhausted` |
| 3. `game.level` réel | **1** avant l'octroi (`at_queue_exhausted(true, 1)` → `XpArmed`), **2** après `00510318(UI, 1, 1)` : seuil 1 → 2 de `21_011` = 1 XP | journal « niveau 2 », test core `tutorial_exit_level_up_opens_panel_then_second_story` |
| 4. P0 au sommet | **oui** : la pile `UI+0x240` ne porte que P0 (`19_000`) à cet instant ; `0xb` n'est empilé qu'**après**, par `00497640` (dans `00526f88`) | research 99 §2–3 |

Aucune condition d'étape ni d'horloge du déclencheur n'était donc fausse :
`004cc21c`, `004aca24` et `00526f88` s'exécutent comme dans l'original.

## 2. La cause : `Habitat::draw` sortait avant la couche du panneau

`draw()` commençait par :

```rust
if let Some(family) = self.family.get() {
    if family.stage == Stage::AnimalPanel && !family.busy() { …; return; }
    if family.stage != Stage::Animal { return; }   // ← Exhausted
}
```

Le pas `Animal` et l'étape `AnimalPanel` sont les seuls cas qui peignent
quelque chose, **sauf** que le panneau `0xb` (ajouté par le lot
`suite-panneau-b`) était peint **après** cette garde. En `Stage::Exhausted`,
`family.stage != Stage::Animal` renvoyait donc toujours : `level_up.draw()`
n'était jamais atteint. Le panneau était composé, ouvert, cliquable — et
invisible. C'est exactement le retour du propriétaire : « rien ne se passe
vraiment après l'achat de l'ami et l'animation ».

`00497640` empile `0xb` dans `UI+0x240` **au-dessus** de P0 : la couche P0
doit rester peinte sous lui. La garde devient donc `draws_p0_layer(stage,
level_up)` : `Stage::Animal`, ou n'importe quelle étape dès que le panneau est
ouvert.

## 3. Deuxième défaut corrigé : deux horloges mélangées

`release_exit` ouvrait le second dialogue avec `now = get_time() * 1000`
(horloge du client) alors que `Habitat::update` pousse `second.update(elapsed)`
avec le temps de la scène (ms depuis le début du passage P55 → zoom). La fin de
l'attente de 1000 ms (`006f3c24`) dépendait donc d'un écart arbitraire entre
les deux bases : les répliques ne s'activaient qu'au hasard de cet écart.

Les deux appels utilisent maintenant la même horloge (`elapsed`) :
`SecondScreen::open(…, elapsed)` et `second.draw(screen, size, elapsed)`. La
sémantique de l'attente reste celle de `SecondStory::update`
(`second_story_waits_1000_ms_and_has_seven_lines`).

## 4. Vérification (sans capture)

Affichage privé `Xvnc :122`, fenêtre 1280 × 720, coordonnées logiques des
boîtes déjà codées (`STUFF_BOX`, `SHOP_BOX`, `market::hit`, `panel::hit`,
zone CONTINUE de `19_011`) :

```bash
Xvnc :122 -geometry 1280x720 -depth 24 -SecurityTypes None -AlwaysShared &
DISPLAY=:122 REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
```

Après le second achat, la ligne **`Panneau 0xb : composition chargée`** est
suivie, dans le même parcours, de la preuve que `level_up.draw()` est atteint
(trace temporaire `DBG panneau 0xb dessiné`, retirée depuis — le dépôt n'en
garde rien). Un clic dans la zone cliquable de `19_011` ferme le panneau, le
second dialogue s'ouvre puis se termine :

```
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
Second dialogue terminé : 0050b734(UI, 2, 0) attendu (U038).
```

Tests déterministes ajoutés (`crates/reborn-app/src/loading/hud.rs`) :

- `exit_award_follows_the_cd0_pulse_after_queue_exhausted` : 31 images de
  16 ms (`UI+0xcd0` = 496) n'accordent rien ; la 32e (512) accorde l'XP de
  sortie, passe le niveau à 2 et laisse la sortie en `LevelUpPanel`.
- `level_up_panel_keeps_the_p0_layer_after_queue_exhausted` : la couche P0 est
  peinte en `Exhausted` **seulement** quand le panneau `0xb` est ouvert.

## 5. Limites

- **Le dessin lui-même** : composition, échelle 1.0 et lisibilité de
  `MainContinue` restent à juger par le propriétaire (aucune capture, aucun
  jugement visuel dans ce lot).
- La fermeture du panneau reste « n'importe quelle zone cliquable de `19_011` »
  (règle `00553e64`) : la commande native n'est pas décodée plus avant.
- `0050b734` : seul le journal est produit (`U038`).
- `UI+0xcd1` bit 1 garde son sens ouvert : la seule lecture sourcée est un
  battement de 512 ms du compteur `UI+0xcd0` (research 112 §2).
