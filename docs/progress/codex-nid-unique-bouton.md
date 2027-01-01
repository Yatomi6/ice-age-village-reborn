# Un seul œuf par habitat, bouton « Breeding In Progress » et temps restant

La [recherche 271](../../research/273-nid-unique-bouton.md) donne les
adresses : le libellé de la fiche 12 (00573104), le compte à rebours de la
fiche 13 (00572d74 → 006717d8 → 0072cb8c) et le refus d'achat (004e1838 →
004e2368).

## Ce qui change

- Fiche 12 de P6, états 2 et 3 : `MessageContextButtonBabyReady`,
  `MessageContextButtonBabyBreedInProg`, `MessageContextButtonBabyRecover`
  ou `MessageContextButtonComplete` selon l'état du nid de l'espèce
  (`00670618`, `006704f8`, `00670738`). États 1 et 4 inchangés.
- Fiche 13 : quand le nid de l'espèce est en incubation, le prix laisse la
  place au temps restant du nid, formaté par `0072cb8c`, dans la **police
  0x51a** (`1_000`) du prix et du libellé.
- Clic de la fiche 3 : sur un œuf en incubation ou expiré, aucun achat ni
  débit ; P30 s'ouvre et, pour l'incubation, la demande d'accélération
  (`MessageBreedingMenu_AskInstant`, 00671f6c) est posée sur le nid de
  l'espèce. La nurserie garde un seul œuf. L'habitat est désélectionné au
  clic (comme après un achat) : en revenant au village, la fiche P6 n'est
  pas rouverte.

## Vérifications

`cargo test --locked -p reborn-app` : 259 réussites, 26 ignorés. Nouveaux
tests déterministes : `action_label_follows_habitat_state` (les quatre
libellés d'état 2/3), `incubation_shows_the_remaining_nest_time`
(`nest_remaining` + `format_timer`).

Parcours graphiques en Xvnc privé, `REBORN_P55_LANG=1`,
`REBORN_TEST_CACHE=/var/tmp/reborn-p55.qVWSpREh`,
`REBORN_TEST_CAPTURE=/tmp/oeuf.jV2uM1vN` :

- `market_repurchase_with_three_members` : après l'achat du quatrième
  paresseux, la fiche 3 de P6 n'achète plus rien (soldes et octets de la
  nurserie inchangés), ouvre P30 sur le nid de l'espèce avec
  `Dialog::Instant`, puis l'achat redevient possible après l'éclosion.
  Capture `p6-oeuf.png` : « Élevage en cours » puis « 29 s » sous le
  libellé, dans la police du panneau.
- `probe_nursery_opens_with_first_egg_and_charges_once`,
  `market_tabs_capture`, `village_egg_lifecycle` : inchangés, réussis.

## Limites

- Le minuteur de la fiche 13 est peint sans l'icône `\[183]` : la clé
  `MessageContextButtonTimer` n'est référencée dans aucune des deux
  fonctions d'origine.
- Comparaison à une capture de l'original et essai du propriétaire à faire.
- Aucune nouvelle inconnue.

Après intégration, depuis la racine du dépôt principal, lancer
`REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
