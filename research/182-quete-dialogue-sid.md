# 182 · Fenêtre de dialogue de quête de Sid au retour au village

Écart **V6** et point 2 de `ecarts-tutoriel.md` (essai du 30 décembre) :

> « Sid est immobile quand il faut cliquer sur la quête, après le niveau 2. »
> « Il manque la fenêtre de dialogue de Sid pour dire de cliquer sur cette
> quête. »

**Séquence donnée par le propriétaire (30 décembre)** : niveau 2 → retour au
village → dialogue (file P55) → retour au village, caméra sur Sid qui a la
bulle de quête → fenêtre de dialogue de Sid qui dit de cliquer sur la quête.

Sources : dump `~/tmp/reborn-exports/all.txt`, hors dépôt.

## Ce que dit le binaire

1. `006c9af0` pose `*(char *)(définition + 0x52) = 1` sur la quête qu'elle
   ouvre (dump l. 447552, dans son corps). C'est ce que fait `open_quests`
   côté client à la fermeture du panneau de niveau (`004d1858`).
2. `006c6dbc` (tick du gestionnaire de quêtes, appelée par `0052e4cc`) appelle
   `006c750c` → `006c7be0`. Celui-ci, si `+0x52` est posé sur la définition,
   entre dans `FUN_006c89b0(gestionnaire, +0x344, 0, 0)` et **retourne** : la
   présentation s'ouvre avec l'argument de phase `0`.
3. `0071f160` (clic sur la bulle) entre dans `006c89b0(gestionnaire, +0x344,
   1, 0)` : autre phase (`1`).
4. `006c89b0` n'efface que `+0x52` de la **définition** (dump l. 364 et 407 de
   son corps) ; `+0x344`, la définition offerte qui porte la bulle, est gardée.
   La bulle reste donc posée pendant la présentation.
5. Le tick du village n'avance pas pendant la file P55 : `006f56ac` déroule
   les sept répliques, `006f611c` → `00499958` ancre ensuite la caméra sur
   Sid (`008699d4`). C'est le `focus_story_actor` déjà en place au `Done` de
   `SecondScreen` (`hud.rs`), pas un mouvement nouveau.
6. `006f611c` → `00499958` arrête le porteur. `006cc798` → `006cd254` ne le
   réactive que sur un passage de `+310` de nul à non nul, donc **une fois**,
   pas à chaque image.

## Modifications

- `loading/hud.rs` : `quest_panel` passe en `RefCell` pour que `show_quest`
  (`&self`) puisse être appelée depuis `draw` ; dans `draw`, quand la file P55
  est finie (`second.actor() == Some(0)`), après l'ancrage caméra, et une
  seule fois (`quest_intro`), `show_quest(quest::OFFER_PHASE)` ouvre la
  présentation. `show_quest` ne remet plus `quest_offer` à zéro (bulle
  conservée). Le clic sur la bulle passe `quest::CLICK_PHASE`.
- `loading/quest.rs` : `OFFER_PHASE = Phase::Intro` (`006c7be0`, argument `0`)
  et `CLICK_PHASE = Phase::Tasks` (`0071f160`, argument `1`).
- `loading/village.rs` : `resumed_actor` — le porteur n'est réactivé que sur
  la transition de l'offre (`offer_posed`). Bulle posée, Sid reste arrêté.

## Texte affiché

`Panel::load` (`Phase::Intro`) prend le titre `21_003` de `def.loc_title`
(`Quest_Title_Breeding1`), le corps de `def.loc_intro`
(`Quest_Intro_Breeding1`) et le bouton de `Quest_AcceptBTN`, tous via
`lang.get`, donc dans la langue du profil. Lu dans le cache du propriétaire :
« A den is not a home until it's filled with the sounds of a screaming child.
So let's get a baby sloth! ». Rien en dur.

## Vérification

`cargo test --locked -p reborn-app quest` : 9 passés.
`cargo test --locked -p reborn-app village` : 60 passés (dont
`the_carrier_is_resumed_once_and_stays_stopped_under_the_bubble`).
`cargo test --locked -p reborn-app story` : 3 passés.
Aucun essai graphique : pas de Xvfb ici, la séquence (caméra sur Sid puis
fenêtre) ne se juge qu'à l'écran par le propriétaire.

## Encore ouverts (UNKNOWNS, U038)

- La reprise de marche après fermeture (`01984190`) n'est pas datée : le
  porteur reste arrêté tant que l'offre est posée, comme `006cc798`.
- L'instant exact où `0052e4cc` reprend son tick après la file P55 (lié à
  l'attente de 1000 ms et au zoom de 1000 ms, `00504e98`) n'a pas été mesuré.
