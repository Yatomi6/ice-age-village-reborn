# C69 — Cinéma et contenus optionnels (P=56, 84)

- **Branch** : `agent/ui-lot-c60-c69` — **base** :
  `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis C59 vérifié** : `docs/progress/ui-c59.md` présent sur la base ;
  aucun écart de dépendance.
- **Chemins** : `crates/reborn-app/src/ui_menu.rs` (module `cinema`) et cette
  note. Aucun autre fichier.
- **Sources** : `research/64-ui-panneaux.md` (lignes 56 et 84), code des
  modules, traductions vérifiées en lecture seule dans
  `~/iav-cache/lang/22.pak_000.bin` : `MessageMovieTheater_Intro`,
  `ElementName_Spe_Movie`, `MessagePlayNow` (présentes). Confiance élevée sur
  la présence des clés, moyenne sur le rôle (C21).
- **Contenu lu** : uniquement une chaîne synthétique fournie par le test
  (`clip-de-test`). Aucun média propriétaire, aucun fournisseur publicitaire
  réel, aucun réseau.

## Décisions

1. **Offre, lecture, interruption, retour** séparés par `cinema::Stage` :
   `Offered` → `Playing` → `Finished` | `Cancelled` ; `Unavailable` quand le
   lecteur est absent. `leave()` (retour) remet l’offre sans toucher au total
   déjà accordé.
2. **Absence de lecteur** : `play()` rend `Err(PlaybackError::NoPlayer)` et
   l’état reste `Unavailable` ; `finish()` rend `End::NotPlaying` et n’accorde
   rien.
3. **Interruption** : `interrupt()` ne fait passer que `Playing` →
   `Cancelled` ; aucune récompense, et une fin tardive après annulation rend
   `End::NotPlaying`.
4. **Fin normale unique** : `finish()` accorde `reward_acorns` **une seule
   fois** (`End::Rewarded`) ; la notification de fin en double rend
   `End::Duplicate` sans crédit supplémentaire (`claimed()` inchangé).
5. **Aucune récompense injustifiée** : le total `claimed()` ne peut augmenter
   que lors d’un `finish()` depuis `Playing`. Un retour, une interruption, un
   refus ou un lancement sans fin n’ajoutent rien.
6. **Interfaces existantes préservées** : module isolé, aucun symbole de
   `ui_menu.rs` modifié.

## Tableau des cas

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P=84 sans lecteur | `play()` | refus | `Err(NoPlayer)`, état `Unavailable` | vérifié `no_player_refuses_playback_and_grants_nothing` |
| P=84 sans lecteur | `finish()` | aucune récompense | `End::NotPlaying`, `claimed 0` | vérifié, même test |
| P=84 sans lecteur | retour `leave()` | offre indisponible, rien accordé | `Unavailable`, `claimed 0` | vérifié, même test |
| P=84 avec lecteur | `play()` | lecture | `Playing` | vérifié, même test |
| P=56 lecture en cours | interruption | annulation sans gain | `Cancelled`, `claimed 0` | vérifié `interruption_returns_without_reward` |
| P=56 fin tardive après annulation | `finish()` | ignorée | `End::NotPlaying`, `claimed 0` | vérifié, même test |
| P=56 retour après annulation | `leave()` | offre de nouveau disponible | `Offered`, `claimed 0` | vérifié, même test |
| P=56 double interruption | `interrupt()` | sans effet | état inchangé | vérifié, même test |
| P=56 fin normale | `finish()` | une récompense | `End::Rewarded`, `claimed 5` | vérifié `normal_end_rewards_once_and_duplicate_end_is_ignored` |
| P=56 notification de fin en double | `finish()` ×2 | ignorée | `End::Duplicate`, `claimed 5` | vérifié, même test |
| P=56 retour après fin | `leave()` | total conservé | `Offered`, `claimed 5` | vérifié, même test |
| P=84 relance sans fin | `play()` puis interruption | aucun ajout | `claimed 5` | vérifié, même test |
| P=56 seconde lecture complète | `finish()` | une seule récompense par lecture | `claimed 10`, puis `Duplicate` | vérifié, même test |
| P=56/84 clés `.LANG` | résolution | 3 clés résolues | `localized` rend `Some` avec cache, `None` sans | vérifié `cinema_panels_reference_localized_lang_keys` |

Exclusions justifiées : aucune comparaison visuelle (captures d’inventaire
`—`) ; aucun média ni annonceur réel (interdit par la fiche) ; panneaux non
branchés dans `main.rs` → **à intégrer**.

## Branchement attendu (à intégrer par le coordinateur)

- Instancier `cinema::Cinema::new(clip_synthétique, récompense, lecteur_dispo)`
  quand P=84 est affiché ; `play()` sur `MessagePlayNow`.
- P=56 affiche `MessageMovieTheater_Intro` / `ElementName_Spe_Movie`.
- `interrupt()` sur retour, Échap ou perte de focus pendant la lecture ;
  `finish()` sur l’événement de fin du lecteur ; `leave()` au retour.
- Créditer le cœur uniquement quand `finish()` rend `End::Rewarded` (jamais
  sur `Duplicate` ni `NotPlaying`).
- Gestion d’erreur : `Result<(), PlaybackError>` rendue à l’appelant ; en
  `NoPlayer`, aucun texte de récompense n’est affiché.
- Test de bout en bout attendu : P=84 → lecture → fin (1 récompense) → fin en
  double (0) → retour → P=84 indisponible (0).

## Commandes réellement lancées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_menu.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_menu::cinema
# test result: ok. 4 passed; 0 failed; 0 ignored
bash tools/agent.sh env cargo test --locked -p reborn-app
# test result: ok. 363 passed; 0 failed; 1 ignored
python3 tools/infra/links.py     # aucun lien local manquant
./dev guard                      # exit 0
./dev agent check                # voir note de lot
```

Échecs : aucun. Limites : identité visuelle, durée, sons et comportement
original **non vérifiés** ; le montant réel de la récompense n’est pas décodé
(il est injecté par l’appelant, aucune valeur codée en dur). Prochaine
vérification : après intégration, rejouer le parcours avec un lecteur simulé
indisponible puis disponible.
