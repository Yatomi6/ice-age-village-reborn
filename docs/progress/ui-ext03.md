# EXT03 — Réglages et langues

Base fca2305f5644895d267887532e9fce4677b396e7, branche
agent/ui-lot-ext02-ext03-ext09. Fichiers de cette fiche :
`crates/reborn-app/src/menu.rs` et cette note.

## Parcours vérifié

- `Menu::load_checked` ne remplace langue, rubriques et sélection qu'après
  validation de `MainContinue`, du support des glyphes et de la lecture du
  fichier. Un échec (langue absente ou glyphes non supportés) retourne `None`
  et conserve l'état précédent (défaut client, confiance élevée par lecture et
  test ; entrée `main.rs` `Panel::Options` touche R, lignes 4939-4957).
- `Preferences::restore` valide bornes et champs inconnus ; `stage` valide
  avant sérialisation. En cas de publication refusée, `main.rs`
  `publish_preferences` n'affecte pas `current` et joue `sfx_ui_denied` :
  aucun état perdu n'est présenté comme enregistré (confiance élevée).
- État audio indisponible : `Preferences::toggle(false)` ne modifie pas
  `muted` et retourne `false` ; l'hôte n'appelle pas `mix_key` sans moteur
  audio. `Menu::audio = None` affiche le libellé `MainOffLabel`.
- Le changement de langue échoue sans perte si le fichier ou les glyphes
  manquent ; en cas de succès il conserve la rubrique d'aide courante
  (borne à la longueur de la nouvelle liste).

## Tests ajoutés / cités

- `missing_font_preserves_selection` (étendu) : langue refusée par `supports`,
  fichier de langue supprimé, rubriques et numéro de rubrique conservés.
- `refused_write_preserves_saved_preferences` : publication refusée (résidu
  invalide dans le répertoire de préparation, profil synthétique) ; le fichier
  relu reste l'ancien état.
- `invalid_saved_options_are_never_accepted` : valeurs hors bornes, champ
  inconnu et JSON invalide rejetés par `restore`.
- `options_restart` (existant) : redémarrage, interruption de lot, audio
  indisponible (`toggle(false)`), NaN refusé.

## Commandes et limites

- `bash tools/agent.sh env cargo test --locked -p reborn-app` : 316 réussis,
  0 échec, 1 ignoré (suite complète de la crate après les trois fiches).
- Tests synthétiques sans cache, dans `std::env::temp_dir()` avec nettoyage.
- Limites : aucune capture, aucun profil réel. Le branchement `main.rs`
  n'est pas modifié (déjà présent : `publish_preferences`, `Panel::Options`,
  `supports`). Le libellé de volume hors audio reste celui du client.
- Prochain contrôle : essai interactif Options → langue (R) → fermeture, puis
  relance avec un profil privé en lecture seule.
