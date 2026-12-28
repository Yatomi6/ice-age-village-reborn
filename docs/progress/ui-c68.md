# C68 — Consentement et restrictions (P=14, 98, 99, 113)

- **Branch** : `agent/ui-lot-c60-c69` — **base** :
  `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis vérifiés** : C56 (`docs/progress/ui-c56.md`) et C59
  (`docs/progress/ui-c59.md`) présents sur la base ; aucun écart de dépendance.
- **Chemins** : `crates/reborn-app/src/ui_menu.rs` (module `consent`) et cette
  note. Aucun autre fichier.
- **Sources** : `research/64-ui-panneaux.md` (lignes 14, 98, 99, 113), code des
  modules, traductions vérifiées en lecture seule dans
  `~/iav-cache/lang/22.pak_000.bin` : `MessageCoppa_invalid`,
  `MessageCoppa_Begin`, `MessageDisclaimer_Accept`, `MessageDisclaimer_Text3`,
  `Android_Italy_Disclaimer_ANMP`, `Android_Disclaimer_Text_ANMP` présentes.
  **`MessageDisclaimer_AcceptContinue` (seule chaîne du bras `w25=4` de
  P=113) est absente des seize blocs `22.pak_*.bin` du cache local** : constat
  de ressource, aucun libellé de repli n’est inventé.
- **Profils** : aucune donnée personnelle ; les tests n’utilisent que des
  saisies fictives.

## Décisions

1. **L’absence de réponse n’est jamais un accord** : `consent::Gate` démarre
   `Consent::Undecided`. Seul `answer(Some(true))` rend `Granted` ;
   `answer(None)` (fenêtre fermée, délai), `abandon()` et `open_prompt()`
   laissent l’état inchangé.
2. **Refus explicite conservé** : `answer(Some(false))` rend `Refused` ;
   rouvrir la fenêtre (reprise) conserve `Refused` jusqu’à une nouvelle
   réponse.
3. **Restrictions appliquées** : `Gate::allows(Action)` n’autorise que si
   `consent == Granted` **et** `service_enabled`. Un service désactivé
   (`set_service(false)`) bloque `Play`, `AccountDeletion` et `OnlineFeatures`
   même si l’accord est déjà donné ; l’accord n’est pas perdu pour autant.
4. **Saisie invalide** : `parse_age(input, min, max)` refuse vide, non-numérique
   et hors bornes (`AgeError::{Empty, NotANumber, OutOfRange}`), sans jamais
   accorder de consentement. **Les bornes d’âge réelles ne sont pas décodées** :
   elles restent des paramètres (règle inconnue isolée pour revue).
5. **Interfaces existantes préservées** : module isolé ; `MenuState::consent_visible`
   (P=12 fiche 5) reste inchangé, aucun symbole modifié.

## Règles encore inconnues (isolées pour revue)

| Règle | Statut | Impact | Destinataire |
|---|---|---|---|
| Bornes d’âge COPPA (min/max) | non décodée | affichage P=14 et acceptation | coordinateur (recherche données) |
| Libellé de P=113 (`MessageDisclaimer_AcceptContinue`) | absent du cache `.LANG` (16 blocs) | P=113 sans texte | coordinateur (VAL02/ressources) |
| Conditions d’ouverture de P=98 (mention Italie ANMP) | non tracée | panneau sans déclencheur | suite C60/C68 |
| Actions réellement bloquées par le consentement dans l’original | hypothèse (jeu en ligne, achat, suppression de compte) | périmètre des restrictions | coordinateur |

## Tableau des cas

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P=99 initial | consulter | aucun accord | `Undecided`, `allows(Play) == false` | vérifié `absence_of_answer_never_grants_consent` |
| P=99 fenêtre ouverte | abandon | rester indécis | `Undecided`, `pending == false` | vérifié, même test |
| P=99 fenêtre fermée sans réponse | `answer(None)` | ne pas accorder | `Undecided`, actions bloquées | vérifié, même test |
| P=99 accepter | `answer(Some(true))` | accorder | `Granted`, 3 actions autorisées | vérifié, même test |
| P=99 refuser | `answer(Some(false))` | refuser | `Refused`, 3 actions bloquées | vérifié `refusal_and_resume_keep_blocked_actions_blocked` |
| P=99 refus puis reprise | rouvrir | refus conservé | `pending`, `Refused` | vérifié, même test |
| P=99 accord après refus | accepter | débloquer | `Granted`, `allows(Play)` | vérifié, même test |
| Service désactivé | `set_service(false)` | actions bloquées | 3 actions `false`, accord conservé | vérifié `disabled_service_keeps_actions_blocked_even_when_granted` |
| Service réactivé | `set_service(true)` | actions rendues | `allows(Play)` | vérifié, même test |
| Portail né hors service | accepter | rester bloqué | `allows(Play) == false` | vérifié, même test |
| P=99 saisie vide | `parse_age("")` | refus | `Empty` | vérifié `invalid_age_is_rejected_and_never_grants_consent` |
| P=99 saisie non numérique | `parse_age("abc")` | refus | `NotANumber` | vérifié, même test |
| P=99 saisie hors bornes | `parse_age("12", 13, 120)` | refus | `OutOfRange` | vérifié, même test |
| P=99 saisie valide | `parse_age(" 13 ", 13, 120)` | accepter | `Ok(13)` | vérifié, même test |
| P=14 saisie invalide | après refus | aucun accord créé | `Undecided`, actions bloquées | vérifié, même test |
| P=14/98/99 clés `.LANG` | résolution | 6 clés résolues | `localized` rend `Some` avec cache, `None` sans | vérifié `consent_panels_reference_localized_lang_keys` |
| P=113 clé unique | résolution | absente du cache | `localized` rend `None`, aucun repli inventé | vérifié, même test |

Exclusions justifiées : aucune comparaison visuelle (captures `—`) ; pas de
profil réel ni de donnée personnelle ; les panneaux ne sont pas branchés dans
`main.rs` → **à intégrer**.

## Branchement attendu (à intégrer par le coordinateur)

- Instancier `consent::Gate::new(service_disponible)` ; `open_prompt()` à
  l’ouverture de P=99, `answer(Some(true))` sur `MessageDisclaimer_Accept`,
  `answer(Some(false))` sur le refus, `abandon()` sur fermeture ou Échap,
  `answer(None)` à l’expiration de la fenêtre.
- P=14 : afficher `MessageCoppa_invalid` quand `parse_age` échoue
  (`min`/`max` injectés depuis la règle validée, jamais codés en dur).
- P=113 : n’afficher aucun texte tant que la clé est absente du cache
  (`consent::ACCEPT_CONTINUE_KEY`).
- Actions : appeler `gate.allows(action)` avant `Play`, `AccountDeletion` et
  `OnlineFeatures` ; ne jamais déduire un accord d’une fenêtre fermée.
- Gestion d’erreur : `Result<u32, AgeError>` rendue à l’appelant.
- Test de bout en bout attendu : P=99 → refus → retour → reprise → accord →
  P=12 fiche 6 (suppression de compte) débloquée.

## Commandes réellement lancées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_menu.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_menu::consent
# test result: ok. 5 passed; 0 failed; 0 ignored
bash tools/agent.sh env cargo test --locked -p reborn-app
# test result: ok. 359 passed; 0 failed; 1 ignored
python3 tools/infra/links.py     # aucun lien local manquant
./dev guard                      # exit 0
./dev agent check                # voir note de lot
```

Échecs : aucun. Limites : identité visuelle, sons, comportement original et
bornes d’âge réelles **non vérifiés**. Prochaine vérification : après
intégration, rejouer refus → abandon → reprise → service désactivé sur un
profil privé.
