# C66 — Messagerie et connexion sociale (P=28, 45, 82, 83)

- **Branch** : `agent/ui-lot-c60-c69` — **base** :
  `bdc80975bfdcb7a7863b254fca6d4e08b3fec800`.
- **Prérequis C65 vérifié** : `docs/progress/ui-c65.md` et
  `crates/reborn-app/src/scene_ui.rs` (accès communauté en lecture seule)
  présents sur la base ; aucun écart de dépendance.
- **Chemins** : `crates/reborn-app/src/ui_menu.rs` (module `messaging`) et
  cette note. Aucun autre fichier, aucun manifeste, aucune CI, aucun `main.rs`.
- **Sources** : `research/64-ui-panneaux.md` (lignes 28, 45, 82, 83), code des
  modules, clés `.LANG` vérifiées en lecture seule dans
  `~/iav-cache/lang/22.pak_000.bin` (`MessageMessagesTitle`,
  `SNS_Login_Button_Text`, `MessageCashConfirmCancel`, `MessageConnect`,
  `MessageSend`). Confiance élevée sur la présence des clés, moyenne sur le
  rôle des panneaux. Aucun identifiant, aucun réseau, aucune donnée
  propriétaire dans Git.

## Décisions

1. **Doublures locales uniquement** : `messaging::Social` remplace le service
   social par un état local (`Disconnected`/`Connected`/`Expired`), une boîte
   de réception et un brouillon. Aucun jeton, aucun identifiant, aucun appel
   réseau : `send(transport_ok: bool)` simule l’échec de transport.
2. **Notification répétée** : `Inbox::receive(id, key)` refuse un identifiant
   déjà reçu (aucun doublon, compteur de non-lus inchangé).
3. **Brouillon jamais perdu sans confirmation** : `Composer::cancel(confirmed)`
   rend `NeedsConfirmation` et conserve le texte ; `Composer::leave()` (sortie
   en cours de rédaction) ne touche à rien. Seul `cancel(true)` efface.
4. **Refus distincts** : `Refusal::{Empty, Disconnected, SessionExpired,
   Transport}`. Dans tous les cas, le brouillon reste intact et `sent()` n’est
   pas modifié.
5. **Interfaces existantes préservées** : le module est isolé, en lecture
   seule vis-à-vis du reste de `ui_menu.rs` ; aucun symbole existant n’est
   modifié.

## Tableau des cas

| Accès et état | Action | Attendu | Observé | Verdict et reproduction |
|---|---|---|---|---|
| P=28 boîte vide | recevoir 2 messages | 2 non-lus | `len 2`, `unread 2` | vérifié `inbox_counts_unread_and_ignores_repeated_notification` |
| P=28 notification répétée | même `id` deux fois | aucun doublon | `receive` rend `false`, compteurs inchangés | vérifié, même test |
| P=28 message lu | ouvrir | non-lus −1 une seule fois | `unread 1` après deux ouvertures | vérifié, même test |
| P=28 tout effacer | `dismiss_all` | boîte vide | `len 0` | vérifié, même test |
| P=83 composition | sortie en cours de rédaction | brouillon conservé | texte intact | vérifié `composition_never_loses_the_draft_without_confirmation` |
| P=83 annulation | sans confirmation | refus, brouillon intact | `NeedsConfirmation`, texte intact | vérifié, même test |
| P=83 annulation | confirmée | brouillon effacé | `Discarded`, texte vide | vérifié, même test |
| P=83 envoi hors session | `send` | refus | `Err(Disconnected)` | vérifié `send_refuses_offline_expired_or_failed_transport_and_keeps_draft` |
| P=83 échec de transport | `send(false)` | refus, aucun envoi | `Err(Transport)` | vérifié, même test |
| P=83 session expirée | `send` | refus distinct | `Err(SessionExpired)` | vérifié, même test |
| P=83 message vide | `send` | refus | `Err(Empty)` | vérifié, même test |
| P=83 envoi valide | `send(true)` | un seul envoi | `sent == ["salut"]`, brouillon vidé | vérifié, même test |
| P=83 double activation | second envoi sans saisie | aucun second envoi | `Err(Empty)` | vérifié, même test |
| P=45/P=82 déconnexion | `disconnect` | boîte et brouillon conservés | `unread 1`, brouillon intact | vérifié `disconnect_keeps_inbox_and_draft_and_blocks_sending` |
| P=45 reconnexion | `connect` puis envoi | envoi unique | `sent == ["en cours"]` | vérifié, même test |
| P=28/45/82/83 clés `.LANG` | résolution | 5 clés résolues, 0 clé brute sans cache | `localized` rend `Some` avec cache, `None` sans | vérifié `social_panels_reference_localized_lang_keys` |

Exclusions justifiées : aucune comparaison visuelle (captures d’inventaire
`—`), aucun réseau réel ni envoi externe (interdit par la fiche), aucun
panneau P=28/45/82/83 n’est encore branché dans `main.rs` → **à intégrer**.

## Branchement attendu (à intégrer par le coordinateur)

- `messaging::Social` détient l’état (session, boîte, brouillon).
- P=28 : `Inbox::receive(key)` à la réception d’un événement, `open(id)` au
  clic, `dismiss_all()` au bouton « tout effacer » (`SNS_DismissAll`).
- P=83 : `Composer::edit(&str)` à la saisie, `cancel(false)` sur retour,
  `cancel(true)` sur `MessageCashConfirmCancel`, `send(transport_ok)` sur
  `MessageSend` (le refus affiche le message local, sans inventer de texte).
- P=45/P=82 : `connect()` après confirmation (`MessageConnect`), `disconnect()`
  à la sortie, `expire()` à la perte de session.
- Signature : `Social::send(&mut self, transport_ok: bool) -> Result<&str,
  Refusal>` ; gestion d’erreur : `Refusal` rendue à l’appelant, brouillon
  jamais effacé par un refus.
- Test de bout en bout attendu : ouvrir P=28 → P=83 → saisir → retour →
  rouvrir (brouillon conservé) → envoyer hors ligne (refus) → reconnecter →
  envoyer (1 seul message).

## Commandes réellement lancées

```bash
rustfmt --edition 2021 crates/reborn-app/src/ui_menu.rs
bash tools/agent.sh env cargo test --locked -p reborn-app ui_menu::messaging
# test result: ok. 5 passed; 0 failed; 0 ignored
bash tools/agent.sh env cargo test --locked -p reborn-app
# test result: ok. 350 passed; 0 failed; 1 ignored
python3 tools/infra/links.py     # aucun lien local manquant
./dev guard                      # exit 0
./dev agent check                # voir note de lot
```

Échecs : aucun. Limites : identité visuelle, position des boutons, sons et
comportement original **non vérifiés** ; le branchement `main.rs` reste **à
intégrer**. Prochaine vérification : après intégration, rejouer le parcours
P=28 → P=83 hors ligne avec profil privé, puis comparer si une capture est
attribuée.
