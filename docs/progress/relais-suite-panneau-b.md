# Relais `suite-panneau-b` — le panneau `0xb` (montée de niveau) est dessiné

**Résultat : le panneau `0xb` a sa composition sourcée et sa commande de
fermeture.** Le lot `suite-cablage` ouvrait le panneau et attendait ; il
compose maintenant les 74 fiches de `19_011` selon l'init `005e0850` cas `0xb`
et se ferme au clic dans une zone cliquable (le bouton CONTINUE). Aucune
capture, aucun jugement visuel : le propriétaire juge l'écran.

Détail et sources : [114-suite-panneau-b.md](../../research/114-suite-panneau-b.md).
Câblage précédent : [relais-suite-cablage.md](relais-suite-cablage.md).

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-app/src/loading/level_up.rs` | Composition complète : `compose()` construit la liste ordonnée des sprites (type 1 affichés) et des textes (type 7), après application de l'init (`004cbf70` pour 10, 12, 15, 19, 21 ; fiche 8 éteinte ; `004e3c54` rallume le bouton 17 ; la zone 18 est activée). Sont dessinés : fond 30_001, bandeau 36_004 frames 11/0/0/0, planche 28_002 frame 183, bouton 28_000 frame 27, onze décors 26_001, `MainContinue` centré sur la fiche 18, `MessageLevel_<niveau>` centré sur la fiche 23 avec ancrage `x * width / 960`. Échelle `1.0` comme la source (`0053f500` ne rétrécit que si l'échelle vaut 0). `hit()` teste **toutes** les zones de type 7 dont `word[7] != 0` (`00553e64`), pas seulement le bouton. Une frame sans bornes (fiche 14, sprite 28_002 frame 85) est écartée au chargement. |
| `crates/reborn-app/src/loading/hud.rs` | Appel de `panel.draw(..)` et `panel.hit(..)` avec la hauteur logique 640 (`005536bc` en a besoin pour le bit 1). Commentaire de `release_exit` corrigé : la commande est la zone cliquable `00553e64` → `005540c4` cas `0xb`, pas un rappel posé sur le bouton. |
| `crates/reborn-app/src/loading.rs` | Trace de débogage `DBG release_at` retirée (ajoutée par l'état intermédiaire du lot). |

## Commandes exactes

```bash
cargo test --locked -p reborn-app level_up
cargo test --locked -p reborn-app exit_clock
# parcours complet (display privé ou Xvnc), depuis le logo :
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

Vérification hors dépôt des sprites (`REBORN_CACHE=<cache>` + sonde
temporaire, retirée) : les quatre identifiants et leurs frames passent
`load_header` et la garde de modules de `Sprite::load` ; `28_002` frame 85 a
des bornes nulles et est écartée comme le fait le jeu (rien à peindre).
La table `19_011` du cache donne les 74 fiches attendues et la composition
`[0, 4, 5, 6, 7, 9, 14, 17, 62..72]` + textes 18 et 23.

## Ce qui reste non vérifié et limites

- **Aucun essai à l'écran** dans ce lot : ni capture, ni clic réel. Le
  propriétaire doit juger la pose et la lisibilité (l'échelle 1.0 peut faire
  déborder `MainContinue` hors de sa boîte de 168 px, comme dans le jeu).
- Les **cases de déblocage** (fiches 47 à 60) et leur bandeau (fiche 61) ne
  sont pas dessinées : contenu non décodé. Elles restent cliquables côté
  client (la règle `00553e64` est générale), donc un clic dans cette zone
  ferme le panneau sans qu'on sache ce que le jeu aurait fait.
- `MessageLevelUpUnlock` (fiche 14) n'est jamais dessiné : sa condition est la
  liste `UI+0x1d40`, vide au tutoriel.
- `MessageLevel_Generic_%i` (niveau ≥ 0x6f), `UI+0xb34`, `UI+0xb18`,
  `UI+0x11fff`, `UI+0x17f2`, `UI+0x11ff7`, `UI+0xcd1` bit 1 : non établis.
- `0050b734` est la demande de **notation du magasin** (aucun appelant dans le
  dump) : hors panneau, non modélisée. Elle compte aussi les montées de niveau
  dans `player+0x2e4/+0x2e8`, d'où la confusion.
- La police employée est celle du client (`screen.font_atlas`) : la source
  distingue trois ressources (`UI+0x1cf8` + `0x28d0`, `0x28e0`, `0x28e8`)
  selon la fiche.
