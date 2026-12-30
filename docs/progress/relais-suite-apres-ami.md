# Relais `suite-apres-ami` — le panneau `0xb` est peint après l'achat de l'ami

**Résultat : le déclenchement de la sortie du tutoriel était bon ; le panneau
`0xb` n'était jamais peint parce que `Habitat::draw` sortait avant sa couche.**
Le panneau s'ouvre, se peint et se ferme, puis le second dialogue se déroule.
Aucune capture, aucun jugement visuel : le propriétaire juge l'écran.

Détail et sources : [121-suite-apres-ami.md](../../research/121-suite-apres-ami.md).
Câblage : [112](../../research/112-suite-cablage.md), panneau : [114](../../research/114-suite-panneau-b.md).

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/hud.rs` | `draw()` ne sort plus en `Stage::Exhausted` quand le panneau `0xb` est ouvert : nouvelle garde pure `draws_p0_layer(stage, level_up)` (00497640 empile `0xb` **au-dessus** de P0 dans `UI+0x240`). L'ouverture et le dessin du panneau passent par `Habitat::level_up_open()`. Le second dialogue est désormais ouvert **et** dessiné sur l'horloge de la scène (`elapsed`) : `SecondScreen::open(…, elapsed)` au lieu de `get_time() * 1000`, qui décalait la fin de l'attente de 1000 ms d'un écart arbitraire entre deux bases de temps. Deux tests ajoutés : `exit_award_follows_the_cd0_pulse_after_queue_exhausted`, `level_up_panel_keeps_the_p0_layer_after_queue_exhausted`. |

Aucun autre fichier du dépôt n'est modifié.

## Les quatre points de la consigne, établis

1. **`Stage::Exhausted` est atteint** ~1001 ms après `AnimalDelay`, sans clic
   intermédiaire (journal du client, parcours réel depuis le logo).
2. **`cd1_bit1` devient vrai** : `tick_exit_clock` (`00492a4c`) tourne à
   chaque image dans `Habitat::update` (pas seulement sur événement) et
   `elapsed` est monotone ; le premier battement tombe à 512 ms cumulées.
3. **`game.level` vaut 1** avant l'octroi et **2** après `00510318(UI, 1, 1)`
   (seuil 1 → 2 de `21_011` = 1 XP) : journal « niveau 2 ».
4. **P0 est au sommet** : la pile `UI+0x240` ne porte que P0 (`19_000`) à cet
   instant ; `0xb` n'est empilé qu'ensuite par `00497640`.

## Commandes exactes

```bash
cargo test --locked -p reborn-app exit_award
cargo test --locked -p reborn-app level_up
cargo test --locked -p reborn-core --lib tutorial
# parcours complet sur un affichage privé, sans capture
Xvnc :122 -geometry 1280x720 -depth 24 -SecurityTypes None -AlwaysShared &
DISPLAY=:122 REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 \
  ./target/debug/reborn-app /var/tmp/reborn-p55.qVWSpREh
./dev check
```

## Journaux du parcours rejoué

```
Tutoriel Exhausted, solde local 3000.
Sortie du tutoriel : niveau 2 (00526f88), panneau 0xb ouvert (00497640).
Panneau 0xb : composition chargée (19_011, P=11).
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
Second dialogue terminé : 0050b734(UI, 2, 0) attendu (U038).
```

Après le second achat, le panneau `0xb` est **peint** (vérifié par une trace
temporaire, retirée depuis) ; un clic dans une zone cliquable de `19_011` le
ferme et ouvre le second dialogue.

## Non vérifié et limites

- **Aspect du panneau** : composition, échelle 1.0, débord possible de
  `MainContinue` — jugement du propriétaire.
- **Pendant l'attente de 1000 ms** du second dialogue, la scène reste visible
  (aucun autre panneau n'est peint à cet instant).
- `UI+0xb34`, `UI+0x17f2`, `UI+0x11ff7`, le sens réel du battement
  `UI+0xcd1` bit 1, la commande native de fermeture du panneau `0xb` et les
  effets de `0050b734` restent ouverts : **U038** inchangée.
- La sauvegarde `004b5114` n'est toujours pas exécutée par le client.

## Commande de lancement pour le propriétaire

```bash
./dev run ~/iav-cache
```

Depuis le logo : six répliques P55 → zoom → tiroir → boutique → carte →
pose → animal → P6 (second achat) → **le panneau de niveau (`0xb`) doit
s'afficher** ; un clic dessus le ferme, puis le second dialogue (sept
répliques) se déroule.
