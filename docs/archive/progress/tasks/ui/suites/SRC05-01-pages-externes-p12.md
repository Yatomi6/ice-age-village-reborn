# SRC05-01 — Pages externes de P=12 (fiches 4, 6, 11, 12, 13) et échec silencieux de `Reading::open`

Fiche fille de [SRC05](../../../ui-src05.md), issue de l’enquête SRC05
(28 décembre 2026, base `eef9dadb6af65e957d2b1f542e014eee8331f4d7`). Aucun
titulaire : ces pages ne sont ni des identifiants `P` de la carte 64, ni le
périmètre d’une fiche active.

## Contexte autonome

Dépôt Rust *Ice Age Village Reborn*, base à fixer par le coordinateur.
Références : `research/66-panneau-ui.md` §8/§9/§12, `research/64-ui-panneaux.md`
§2/§3, `docs/progress/ui-src05.md` §6 et §8, `research/75-audit-dossiers-ui.md`
(lecture des dossiers). Travail **sans Ghidra** et **sans capture**.

Faits établis par C23 (note 66, confiance élevée) :

- les callbacks des fiches **4, 6, 11, 12, 13** de `P=12` ouvrent des pages
  web par `3b2520` / `6f36cc` : aide/support (`customer_care_*`), suppression
  de compte (URL avec paramètres), confidentialité, conditions, cookies ;
- ces callbacks sont conditionnés par la disponibilité réseau
  (`749c88(1)`) et par des drapeaux d’état (`UI+12030…UI+12034`) ;
- en cas d’échec, le son décodé est `sfx_ui_denied` ; en cas de succès
  `sfx_ui_select` ;
- le reste du panneau (fiches 0, 2, 3, 10) ouvre des écrans internes.

Comportement mesuré du client (base ci-dessus, lecture seule) :

- `main.rs` `menu_action` (l. 1717–1755) mappe seulement `Guide` (fiche 4),
  `Credits` (fiche 10), `Contact` (fiche 3) et `Privacy` (fiche 11) vers
  `ui_menu::Page` ; les fiches 5, 6, 7, 12, 13 retombent sur
  `ui_menu::activate` qui n’écrit qu’un `event!` de journal et joue un son ;
- `Reading::open` (l. 1661) rend `false` quand la table ou la clé `.LANG`
  manque ; dans ce cas `menu_action` ne produit **ni panneau, ni son, ni
  journal** : l’appui est sans effet visible ;
- `Page::content` lit `21_021.bin` (crédits), `21_027.bin` (contact) et la
  clé `.LANG` de politique (`Android_IAPL_GameloftPolicy_Pub`).

## Résultat demandé

1. Donner une issue visible et testable à chacune des cinq fiches web :
   page locale si le cache la fournit, sinon **message d’indisponibilité
   localisé** (clé `.LANG` existante, jamais de chaîne en dur) et son
   `sfx_ui_denied`.
2. Rendre l’échec de `Reading::open` observable (bandeau ou journal) et
   couvrir ce chemin par un test.
3. Trancher le sort des fiches 12 et 13 (conditions, cookies) : aucune clé
   `.LANG` ni table ne les porte aujourd’hui ; si la source manque, laisser
   le point ouvert et l’écrire dans la note, sans inventer de texte.
4. Ne créer aucune requête réseau ni ouverture de navigateur.

## Périmètre et chemins réservés (à confirmer par le coordinateur)

- `crates/reborn-app/src/ui_menu.rs` (`MenuOutcome`, `Page`, `activate`) —
  fiche active [EXT02](../../ui-ext02.md) déjà titulaire de ce fichier.
- `crates/reborn-app/src/main.rs` (`menu_action`, `Reading`) — intégrateur
  seulement.
- Aucune clé `.LANG`, aucun texte de page, aucune table du cache dans Git :
  données synthétiques en test, cache local en lecture seule en essai.

## Cas de recette obligatoires

| Cas | Chemin | État initial | Action | Attendu | Test |
|---|---|---|---|---|---|
| Fiche 4 (aide web) | `Panel::Help` | cache complet | clic fiche 4 | page d’aide locale, son décodé | test `ui_menu` + intégration |
| Fiche 6 (compte) | `Panel::Help` | cache complet | clic fiche 6 | indisponibilité visible, `sfx_ui_denied` | test unitaire |
| Fiche 11 (confidentialité) | `Panel::Help` | clé `.LANG` absente | clic fiche 11 | bandeau/journal, pas de silence | test unitaire |
| Fiches 12/13 | `Panel::Help` | cache complet | clic | issue explicite ou point ouvert consigné | test unitaire |
| Crédits/Contact | `Panel::Help` | table `21_021`/`21_027` absente | clic fiche 10/3 | indisponibilité visible, aucun retour silencieux | test unitaire |
| Retour | page ouverte | — | Échap | retour à `P=12`, `sfx_ui_back` | test de pile |
| Double action | `Panel::Help` | transition en cours | double clic | une seule activation | test `transition_locked` |
| Hors ligne | tout chemin | pas de réseau | clic fiche web | aucun appel réseau, sortie locale | inspection + test |

Tester souris et clavier : appui, relâchement hors cible, double activation,
Échap, `Entrée`.

## Vérification et remise

- `bash tools/agent.sh env cargo test --locked -p reborn-app`
- `./dev agent check`, `python3 tools/infra/links.py`
- Si `main.rs` change : `./dev build`, `./dev smoke`, puis scénario ciblé sur
  profil temporaire (captures hors dépôt strictement interdites ici).
- Note `docs/progress/<tache>.md` : base, chemins, symboles, signatures,
  erreurs, tests, limites, prochaine vérification. Indexer par chemin,
  relire, `./dev guard`, puis `./dev agent finish`.
