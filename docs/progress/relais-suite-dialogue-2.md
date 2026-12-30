# Relais `suite-dialogue-2` — la suite après le second dialogue

Branche `agent/suite-dialogue-2`. Détail et preuves :
[131-suite-dialogue-2.md](../../research/131-suite-dialogue-2.md).

## Résultat

- **`0050b734(UI, niveau, 0)` n'est pas la suite** : c'est la relance « notez
  le jeu » (`IOS_RateGame_Rate_MSG`, `MessageCashConfirmCancel/Yes`), appelée
  par la queue commune de `004e7784`. Avec les réglages livrés
  (`21_000` : `0x142 = 6`, `0x143 = 1`), le niveau 2 sort à la garde
  `niveau <= 0x142` : **aucun effet**. Rien n'était donc « attendu » de ce
  côté.
- `player+0x2e4` / `player+0x2e8` : compteurs **privés** de `0050b734`
  (aucune autre lecture dans le dump) ; `+0x2e8` borne les relances à 5.
- Bit 0 de `UI+0x8e0` : champ d'actions différées lu par `004b4ba0` ; le bit 0
  appelle `0048d4fc` = **sauvegarde du profil** (`IceAgePlayerVO`).
- **La vraie suite** : `004d1858` appelle `006c57b8` **avant** `004e7784` ;
  `006c57b8` → `006c9af0` → `006ca0c0` (prérequis) → `006ca48c` ouvre la
  quête dont les conditions sont réunies et émet `Quest_NewQuest`. À niveau 2,
  la seule quête de `21_003` qui passe est **`Breeding1`** (nurserie) ;
  `Placement1` attend en plus `Breeding1` terminée.
- La suite réelle est donc la **tranche quêtes / nurserie** (panneau
  `006ce860`, bulles `TutorialsTutorial_Quest_*`), hors tranche 1.

## Ce qui a changé

| Fichier | Contenu |
|---|---|
| `crates/reborn-core/src/tutorial.rs` | `RatePrompt` + `fires` (0050b734, branche `param_3 == 0`), `quest_prereqs_met` (006ca0c0, modes 0/1/2, refus par défaut), `unlocked_quests` (006c9af0 + 006ca48c) ; deux tests. |
| `crates/reborn-app/src/loading/hud.rs` | chargement de `21_003` et des réglages `0x142`/`0x143` ; dans `release_exit`, rafraîchissement des quêtes entre `close_panel(0xb)` et l'ouverture du second dialogue, avec journal de la quête ouverte ; `update` journalise le verdict de `0050b734`. |
| `crates/reborn-app/src/loading/intro.rs` | `SecondScreen::update` rend `Option<bool>` (queue commune franchie) au lieu du message `U038`. |

Aucun autre fichier du dépôt n'est modifié.

## Commandes exactes

```bash
cargo test --locked -p reborn-core --lib tutorial
cargo build --locked -p reborn-app
REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
./dev check
```

## Journaux attendus après la fermeture du panneau `0xb`

```
006c9af0 : quête « Breeding1 » ouverte au niveau 2 (006ca48c, message Quest_NewQuest).
Second dialogue ouvert (004e7784 cas 2), attente 1000 ms.
0050b734(UI, 2, 0) : niveau 2 sous le palier 6 (21_000 0x142), sortie sans effet.
```

## Non vérifié et limites

- Aucune capture, aucun clic : le parcours complet jusqu'à `Exhausted` n'a pas
  été rejoué dans ce lot (seul le chargement du client a été lancé, sans
  erreur). Le propriétaire juge l'écran.
- Le panneau de quête et les bulles `TutorialsTutorial_Quest_*` ne sont pas
  peints : aucune composition n'est décodée pour eux dans cette tranche.
- Les gardes de `006ca0c0` autres que les prérequis (blocage `+0x52`, drapeau
  `+0x11d`, exclusivité de `quest_id`, progression bloquée) ne sont pas
  modélisées.
- **U038** reste ouverte pour `player+0x274`, `UI+0x12048`, `player+0x353`,
  `player+0x208` (`3.6.9a`) et le rôle exact de `player+0x35b`/`+0x360`.

## Commande de lancement pour le propriétaire

```bash
./dev run ~/iav-cache
```

Depuis le logo : six répliques P55 → zoom → tiroir → boutique → carte →
pose → animal → P6 → panneau de niveau (`0xb`) → **un clic ouvre le second
dialogue (sept répliques)**. Ce qui doit continuer après ce dialogue est la
quête `Breeding1` : elle est journalisée à la fermeture du panneau `0xb`, mais
son affichage (panneau de quête) appartient au lot suivant.
