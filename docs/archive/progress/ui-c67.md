# C67 — Conflits de sauvegarde et restauration (P=59, 60, 61, 63, 64)

- **Branch** : `agent/ui-lot-c60-c69` — **base** :
  `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis vérifiés** : C56 (`docs/progress/ui-c56.md`) et C59
  (`docs/progress/ui-c59.md`) présents sur la base ; `transaction.rs` relu
  (`Session::open`, `Batch::stage/commit`, journal + CRC32, récupération après
  interruption).
- **Chemins** : `crates/reborn-app/src/ui_menu.rs` (module `cloud`) et cette
  note. Aucun autre fichier.
- **Sources** : `research/64-ui-panneaux.md` (lignes 59, 60, 61, 63, 64), code
  `transaction.rs`, clés `.LANG` vérifiées en lecture seule dans
  `~/iav-cache/lang/22.pak_000.bin` (`Cloud_ConnectToFacebook`,
  `Cloud_ProblemConnectingFacebook`, `Cloud_ProblemConnectingCloud`,
  `Cloud_NoMoreSaves`, `Cloud_KeepCurrent`, `Cloud_DownloadAndOverwrite`,
  `Cloud_ExpansionsNotSupported`, `Cloud_SaveCorrupted`). Confiance élevée sur
  la présence des clés, élevée sur le rôle des panneaux (C21).
- **Aucun compte connecté**, aucun appel réseau : la copie « distante » est un
  jeu de données synthétique fourni par le test.

## Décisions

1. **Copies et empreintes** : `cloud::Copy { bytes, version, saved_at }` et
   `cloud::fingerprint(bytes) -> String` (CRC32, même algorithme que le journal
   de `transaction.rs`). Deux copies divergentes ont des empreintes distinctes ;
   les tests comparent les empreintes avant/après pour prouver l’absence
   d’effet d’une annulation ou d’un refus.
2. **Métadonnée manquante ≠ valeur par défaut** : `version`/`saved_at` sont
   `Option`. `Copy::has_metadata()` et `CloudConflict::check` refusent le
   conflit (`CloudError::MissingMetadata`) au lieu de supposer une version.
3. **Version incompatible** : la version supportée est un **paramètre**
   (`supported_version: u32`), pas une constante de jeu (aucune version réelle
   n’est décodée). Une version supérieure donne `ExpansionsNotSupported`
   (P=63 bras 3), sans écriture.
4. **Fichier invalide** : copie vide → `SaveCorrupted` (P=63 bras 4), sans
   écriture.
5. **Restauration par le journal** : `CloudConflict::apply(save, choice,
   supported_version)` valide d’abord (`decide`), puis écrit via
   `transaction::Session::open` + `Batch::stage` + `Batch::commit`. Un refus
   n’ouvre pas de lot ; une erreur d’écriture est remontée en
   `CloudError::Connect` (P=60) et la copie locale reste intacte.
6. **Interruption avant validation** : `CloudConflict::decide` ne touche pas au
   disque ; un `Batch` préparé puis abandonné (jamais validé) ne remplace rien
   (vérifié par le test avec `transaction::Batch`).
7. **Récupération (P=64)** : `cloud::Recovery` porte l’état d’attente
   (`Attempting`/`Succeeded`/`Failed`) ; un échec renvoie `CloudError::Connect`.
8. **Interfaces existantes préservées** : module isolé, aucun symbole de
   `ui_menu.rs` modifié.

## Tableau des cas

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P=63 deux copies divergentes | `decide(KeepCurrent)` | garder la locale | `KeptLocal`, empreintes inchangées | vérifié `two_divergent_copies_keep_or_overwrite_with_traceable_digests` |
| P=63 deux copies divergentes | `apply(KeepCurrent)` | copie locale identique | octets et empreinte inchangés | vérifié, même test |
| P=63 deux copies divergentes | `apply(DownloadAndOverwrite)` | copie locale = distante | empreinte locale == empreinte distante | vérifié, même test |
| P=63 fichier invalide (vide) | `apply` | refus, aucune écriture | `Err(SaveCorrupted)`, fichier inchangé | vérifié `invalid_or_incompatible_copies_are_refused_without_writing` |
| P=63 version incompatible | `decide`/`apply` | refus | `Err(ExpansionsNotSupported)`, fichier inchangé | vérifié, même test |
| P=63 métadonnée manquante | `apply(KeepCurrent)` | conflit non tranchable | `Err(MissingMetadata)`, fichier inchangé | vérifié, même test |
| P=63 interruption avant validation | `decide` sans `apply` | aucun effet | copie locale inchangée | vérifié `interruption_before_validation_and_cancel_leave_copies_untouched` |
| P=63 annulation (annuler l’écran) | ne pas appeler `apply` | aucune écriture | empreintes identiques | vérifié, même test |
| Journal interrompu avant validation | `Batch` abandonné | aucune écriture | fichier inchangé | vérifié, même test |
| P=60 erreur de connexion | `Recovery::finish(false)` | erreur, aucune écriture | `Err(CloudError::Connect)`, fichier inchangé | vérifié, même test |
| P=64 récupération réussie | `Recovery::finish(true)` | état terminé | `Succeeded` | vérifié, même test |
| P=59/60/61/63/64 clés `.LANG` | résolution | 8 clés résolues, aucune clé brute sans cache | `localized` rend `Some` avec cache, `None` sans | vérifié `cloud_panels_reference_localized_lang_keys` |

Exclusions justifiées : aucun test de connexion réelle (interdit par la fiche),
aucune comparaison visuelle (captures d’inventaire `—`), panneaux non branchés
dans `main.rs` → **à intégrer**.

## Branchement attendu (à intégrer par le coordinateur)

- `CloudConflict` est construit avec la copie locale lue sur disque et la
  copie distante fournie par le service (absent ; doublure en test).
- P=63 : `decide(choice, supported_version)` pour l’aperçu, `apply(save,
  choice, supported_version)` à la validation ; `CloudError` choisit le texte
  (`keep_current`, `overwrite`, `expansions`, `corrupted`).
- P=60/P=61 : afficher le texte localisé correspondant à `CloudError::Connect`
  / `NoMoreSaves` ; aucune écriture.
- P=64 : `Recovery::default()` puis `finish(ok)`.
- Gestion d’erreur : `Result<Resolution, CloudError>` rendue à l’appelant,
  jamais de `unwrap` côté rendu.
- Test de bout en bout attendu : conflit → choisir « télécharger » → confirmer
  → relire la copie locale et comparer les empreintes.

## Commandes réellement lancées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_menu.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_menu::cloud
# test result: ok. 4 passed; 0 failed; 0 ignored
bash tools/agent.sh env cargo test --locked -p reborn-app
# test result: ok. 354 passed; 0 failed; 1 ignored
python3 tools/infra/links.py     # aucun lien local manquant
./dev guard                      # exit 0
./dev agent check                # voir note de lot
```

Échecs : aucun. Limites : identité visuelle, textes à l’écran, sons et
comportement original **non vérifiés** ; la copie distante réelle et la
version de format supportée par l’original restent **inconnues** (aucune
valeur inventée). Prochaine vérification : après intégration, exercer
P=63 sur deux copies de test locales et comparer les empreintes.
