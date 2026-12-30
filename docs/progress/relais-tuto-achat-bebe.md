# Relais · tuto-achat-bebe (suite après recentrage sur l'habitat)

[Sources et branches](../../research/190-tuto-achat-bebe.md). Tranche 1 ouverte.
Après P8 (GO ou croix), le pan vers l'habitat des paresseux reste inchangé.
Le clic sur l'habitat cible (+0x68) est maintenant reconnu : il avance le
tutoriel 6 de l'état 1 à l'état 2 (006fad2c → 006fa8d4). Rien d'autre n'est
modifié.

## Ce qui est établi et implémenté

- Cible = habitat accessible retenu par 006fa474/006faa3c (objet identique,
  pas une case ni un bouton). Empreinte écran 0073c548/007399fc.
- Transition état 1 → 2 = 006fa8d4 : masque la bulle, flèche sur P6 fiche 3
  (écran 6, fiche 3, décalage 232×36, animation 51), UI+964/968 = (6,3).
- `hud.rs` : champs `guide6` et `guide_polygon` ; `release_at` teste le clic
  dans le polygone de l'empreinte, journalise et passe à l'état 2.
- `village.rs` : `guide_target_polygon` (mêmes coins et caméra que hit_animal).
- Test : `tutorial6_target_click_requires_the_habitat_footprint`.

## Zones touchées (fichiers partagés)

- `crates/reborn-app/src/loading/hud.rs` : champs guide6/guide_polygon,
  contrôle dans `draw`, `release_at` après la fermeture de P8, helpers
  GUIDE6_TARGET/PANEL et `guide6_target_hit`, test.
- `crates/reborn-app/src/loading/village.rs` : `guide_target_polygon` après
  `guide_to_habitat`. Aucun changement de `guide_to_habitat`, de
  `focus_story_actor`, de FOCUS_LIFT ni du pan.
- `quest.rs`, `companion.rs` : non modifiés.

## Pourquoi le lot s'arrête ici

- P6 (écran 6) n'est aujourd'hui rendu que dans l'étape `AnimalPanel` du
  tutoriel 1, avec `FRESH_SELECTION_STATE = 1` (libellé `Buy`, validé).
  Le tutoriel 6 arrive après deux adultes : 00709b84 incrémente `+0xec`
  (max 4) en fin d'effet d'arrivée, soit 3 (ou 2). Le libellé de la fiche 12
  pour `+0xec` 2/3 (00573104 → 0x589bd4) et le rendu P6 associé ne sont pas
  encore décodés : ouvrir P6 avec l'état 1 afficherait un contenu faux.
- Le clic P6/3 (005e0850 cas 6 → 006f7e3c(…, 6, 3) → 004e1838 → 004e2368),
  le panneau P30 (0x1e, fiche 5), la confirmation 004e2fc8 et l'appel à
  l'adoption 00670858 ne sont pas branchés : P30 et le prix ne sont pas
  rendus par le client.

## Entrées UNKNOWNS pour l'intégrateur

- U038 · Tutoriel 6 : état 1 (clic sur l'habitat cible +0x68) implémenté ;
  état 2 attend P6 fiche 3 (écran 6, fiche 3). L'ouverture de P6 par le clic
  sur l'habitat, le rendu P6 à `+0xec` 2/3 (libellé fiche 12 00573104 →
  0x589bd4, `+0xec` incrémenté par 00709b84 à la fin de chaque effet
  d'arrivée, max 4) restent à décoder avant affichage. Le client garde
  `FRESH_SELECTION_STATE = 1` pour le profil market.
- U010 · Chaîne d'achat du bébé établie statiquement : 004e1838 (filtre
  006f7e3c(UI+3b8,0,6,3)) → 004e2368 (ferme P6 ; `+0xec` 1 → 004e2bd0 achat
  d'un membre, 2/3 → comparaison des nids puis 004cc148 → P30 `0x1e`,
  gardes 006704f8/00670738, 004e2fc8 confirmation) ; état 5 → 006fad18
  attend P30 fiche 5. Non implémentés : P6 fiche 3, P30 et son prix,
  004e2fc8, 00670858 (adoption) et installation de `Baby`. Vérifier la
  condition `uVar5` de 004e2368 (006704f8/00670738) et l'appel via 006f36cc
  (MessageCashConfirmYes/Cancel) avant de brancher l'achat.

## Besoin dans reborn-core

Exposer l'état de l'habitat (`+0xec` 1..4, nul sur le profil actuel), l'état
des nids (espèce + état 2/3/4), le prix de l'adoption et le résultat de
l'adoption (Baby, emplacement, journal du HUD) ; le client ne peut pas
écrire `crates/reborn-core/**`.

## Contrôles et essai

- `bash tools/agent.sh env cargo test --locked -p reborn-app loading::` :
  129 réussis, 1 ignoré.
- `./dev check` lancé une fois en fin de lot (voir réponse).
- Essai propriétaire : après P24 et le pan sur l'habitat, cliquer sur
  l'habitat des paresseux ; journal
  `Tutoriel 6 : clic sur l'habitat (006fad2c), flèche P6 fiche 3 (006fad40).`
  Aucun achat ni changement de compteur, P6 non ouvert à ce stade.

```bash
bash tools/agent.sh env env REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh
```
