# Rapport de validation des écrans — passe V5

Passe V5 du 26 décembre 2026, branche `agent/validation-ecrans`, base
`52de9a960cb59da842a73621e9b37bcf09f34a4d` (client après R3/N4). Méthode,
mesures H2, provenance et limites détaillées :
[research/45-validation-ecrans.md](../../../research/45-validation-ecrans.md).
Captures, manifeste, rapport JSON, diffs et journaux restent locaux hors Git
(`~/iav-validation/`). Aucun texte `.LANG`, asset ou capture n'est versionné
ici.

## Synthèse

- **Captures** : 13 états du client courant à 1280×720 (écrans/panneaux
  accessibles) et 5 états à 938×522 (résolution des références originales).
- **H2** : 4 scénarios de référence `fail` à résolution égale (99,97 % à 100 %
  de pixels divergents, MAE 67 à 92, PSNR 6,4 à 8,2), 2 contrôles d'identité
  `pass` ; code de sortie 1.
- **Régressions P0 introduites après V3** : glyphes texte corrompus en magenta
  (clé d'alpha `0x4444` non convertie par R3) et menu mini-jeux `M` qui
  s'ouvre puis se ferme dans la même image.
- **Écarts V3 toujours ouverts** : rendu de remplacement (pas d'assets
  d'origine), écrans absents (nurserie, quêtes complètes, boutique à onglets,
  menu/options/aide, VIP/IAP, statut village, Dino World/loterie), débordements
  de mise en page, libellés techniques, prix de boutique à `0` pour certaines
  entrées.

## Écarts priorisés par écran

### 01 — Titre et chargement

- [ ] Rendu original : fond en bandes dégradées et logo absent ; texte corrompu
  en magenta (P0). Preuve : `client/01-titre.png`.
- [ ] Glyphes texte : teinte demandée `(255,244,214)`, pixels observés jusqu'à
  `(255,0,214)` ; cause `load_font_source` (`main.rs` l. 477-496) qui charge la
  texture `1_000` brute sans `magenta_key_to_alpha` (P0).
- [ ] Écrans de chargement/téléchargement (`MainMiscLoading`,
  `MainMiscTapToCont`, `MainDownload`, `MainRetry`) absents.
- [ ] Reprise de sauvegarde (« Continuer ») non démontrée par capture ; clés
  `SNS_Game_Title` et `MainContinue` utilisées, `m_title`/`0x22` et sortie
  `0x0c` câblées (N4) mais non écoutées.
- [ ] Transition : durée 0,22 s provisoire (confiance basse), non mesurée.

### 02 — HUD village, placement et popups

- [ ] Écart 1:1 global : H2 `reference_village_full` 99,983 % de pixels
  divergents, MAE 67,6 ; `hud_top` 99,974 %, MAE 90,5 ; `hud_bottom` 100 %,
  MAE 91,7 (P0).
- [ ] Barre haute, VIP, avatar, social, boutons hexagonaux GOALS/STUFF,
  pastilles et bulles : formes vectorielles de remplacement ; sol et carte
  d'origine absents (P0).
- [ ] Recouvrement barre basse (58 px) / GOALS/STUFF et troncature des lignes à
  1280×720 et 938×522 ; chevauchement pastilles/badge et libellé
  `MessageHUD_Quest` hors de la boîte à 938×522 (P1). Preuves :
  `client/02-village.png`, `client/09-village-938x522.png`.
- [ ] Ligne basse : identifiant brut `ani_aardvark2` et libellés techniques
  `[P]`, `[O]`, `[K]`, aide clavier visibles (P2).
- [ ] Collecte `C` sans objet prêt dans le profil vide : aucun changement
  observé ; `X` vente et placement souris non exercés.
- [ ] Glyphes accentués : teinte corrompue (P0, cf. 01).

### 03 — Boutique / Stuff

- [ ] Panneau latéral seul via `P` : pas d'onglets `Mainstore_category_*`, pas
  de fiche objet, pas de confirmation d'achat, pas de verrou ni de vente UI
  (P0). Preuves : `client/03-boutique.png`, `client/10-boutique-938x522.png`.
- [ ] Prix `0` pour les entrées non disponibles au niveau 1 :
  `ani_aardvark` (table 140000), `ani_armadillo` (11000), `ani_beaver` (3000),
  alors que V3 affichait ces prix. Cause probable : `is_available`
  (`crates/reborn-formats/src/shop.rs` l. 118-136) compare `category` au niveau
  et le panneau fait `unwrap_or(0)` (`main.rs` l. 2866 et 3099) (P1, confiance
  moyenne sur la sémantique de `category`).
- [ ] Débordement/texte coupé du panneau et de la barre basse (P1).
- [ ] Textes corrompus en magenta (P0).

### 04 — Quêtes, objectifs et tutoriels

- [ ] Bandeau quête active seulement (1 tâche) ; pas de liste, détail, boutons
  `Quest_AcceptBTN`/`GoToBTN`/`SkipBTN`, tutoriels ni popups (P0).
- [ ] Repli `Quest_Task_<t>` affiché ; vérifier la correspondance avec `21_004`
  (à confirmer).
- [ ] Bandeau recouvert par les superposés collections/succès (P1).

### 05 — Nurserie, élevage et familles

- [ ] Écran absent : aucune touche, aucun panneau dans `main.rs` (P0).
- [ ] Aucune capture possible ; typographie magenta générale (P0).

### 06 — Collections

- [ ] Superposé `O` : 32 entrées avec compteurs et récompense, libellés
  `.LANG` (preuve `client/04-collections.png`,
  `client/11-collections-938x522.png`).
- [ ] Recouvre le bandeau quête et passe sous la barre basse ; pas de défilement
  ni de détail de collection, pas de popup de complétion ni de partage (P1/P0).
- [ ] Sfx `sfx_ui_open`/`sfx_ui_close` câblés (code), non écoutés ; transition
  `Transition::PANEL` 220 ms provisoire.
- [ ] Glyphes corrompus en magenta (P0).

### 07 — Succès

- [ ] Superposé `K` : 37 entrées (preuve `client/05-succes.png`,
  `client/12-succes-938x522.png`).
- [ ] Recouvre le bandeau quête et passe sous la barre basse ; pas de popup de
  succès (P0/P1).
- [ ] Libellé « SUCCES » sans accent et glyphes corrompus (P2/P0).

### 08 — Menu, options, aide, crédits, contact

- [ ] Écran absent : seul le titre existe (P0). Aucune capture possible.

### 09 — VIP, IAP, bonus quotidien, événements

- [ ] Écrans absents (P0). Aucune capture possible.

### 10 — Statut et nom du village, social

- [ ] Écrans absents (P0). Aucune capture possible.

### 11 — Mini-jeux, Dino World, loterie

- [ ] **Menu `M` injoignable** : appui `M` sans effet visible, capture identique
  à l'état village/boutique (P0). Cause : `arcade_open = true` (`main.rs`
  l. 2186) puis fermeture dans la même image par la branche
  `is_key_pressed(KeyCode::M)` (`main.rs` l. 2358) tant qu'aucune partie n'est
  lancée. Preuves : `client/06-minijeux-touche-m.png`,
  `client/13-minijeux-touche-m-938x522.png`.
- [ ] Kung Fu Scrat et Sid's Egg Rescue non atteignables : aucune capture HUD,
  pause ou résultats ; `1`/`2`/`Espace`/`P`/`Entrée`/`Échap` inutilisables.
- [ ] Dino World et loterie absents ; barèmes de récompense non décodés
  (`RewardScale::default`), à documenter sans valeur inventée.
- [ ] Glyphes corrompus en magenta (P0).

## Corrections à faire (ordre recommandé)

1. **Texte magenta** : convertir la clé magenta (`0x4444`) en alpha au
   chargement des atlas de police avant `reborn_render::Font` ; test de
   composition sur un glyphe teinté.
2. **Entrée `M`** : ne traiter la touche que dans une branche par image ; test
   manuel du menu puis des deux mini-jeux.
3. **Prix boutique `0`** : confirmer la sémantique de `category` (`21_002`) ;
   afficher le prix effectif et un verrou plutôt que `0`.
4. **Mise en page** : réserver la barre basse, limiter/tronquer les lignes,
   corriger le recouvrement des panneaux et le débordement à 938×522.
5. **Rendu 1:1 et écrans absents** : exécuter les chantiers de rendu et
   d'interface prévus, puis capturer l'original à la même résolution et avec la
   même sauvegarde pour rejouer H2 avec `threshold = 0`.

## Annexe — extension V6 (scénarios reproductibles et CI)

Extension du harnais H2 (`tools/playthrough_scenarios.py`, branche
`agent/scenarios-comparaison`) à partir des constats V5. Aucun asset ni
capture n'est versionné ; les images de référence et archives restent locales
hors Git (ex. `~/iav-validation/`).

- **Écrans** : champ optionnel `screen` par scénario (ex. "02 — HUD village"),
  repris dans le rapport JSON et regroupé en sections dans le résumé Markdown.
- **Seuils par profil** : objet `profiles` au manifeste (mêmes clés que
  `defaults` : `threshold`, `max_diff_ratio`, `crop`) ; un scénario choisit
  `"profile": "<nom>"`, sinon `--profile <nom>` s'applique. Ordre de
  résolution : valeurs internes < `defaults` < profil < champs du scénario.
- **Résumé Markdown** : `--markdown <fichier>` écrit un tableau par écran
  (statut, pixels et ratio divergents, MAE, PSNR, seuils effectifs, recadrage,
  erreur) exploitable en CI. Le JSON sur stdout et `--report` restent
déterministes et inchangés (schéma 1).
- **Non-régression** : `--baseline <rapport.json>` compare les statuts au
  rapport précédent ; toute aggravation (`pass` → `fail`/`error`, `fail` →
  `error`) est listée dans `baseline.regressions` et fait passer le code de
  sortie à 1 (2 reste prioritaire si une erreur existe). Les scénarios ajoutés
  ou retirés sont signalés sans échouer.
- **Captures de référence locales** : `--archive <dossier>` copie le manifeste
  et les captures `original`/`reborn` avec un index `archive.json` (SHA-256 par
  fichier), refuse un dossier situé dans un dépôt Git et refuse d'écraser un
  contenu différent. Relancer avec les mêmes entrées est idempotent.
- **Tests** : `tools/test_infra_scenarios_comparaison.py`, sur PNG synthétiques
  temporaires (profils, Markdown, baseline, archive, protections d'entrées).

Exemple local :

```bash
bash tools/agent.sh env python3 tools/playthrough_scenarios.py \
  ~/iav-validation/suite.json \
  --report ~/iav-validation/rapport.json \
  --markdown ~/iav-validation/rapport.md \
  --baseline ~/iav-validation/rapport-v5.json \
  --diff-dir ~/iav-validation/diffs
```

Limites : l'archive ne produit pas de capture (elle copie des fichiers locaux
existants) ; le baseline ne compare que les statuts, pas les métriques ; aucun
scénario original/Reborn n'est fourni dans le dépôt.

## Limites

- Références originales limitées à deux captures HUD 938×522, avec un état de
  jeu différent du profil vide client.
- Aucun émulateur lancé pour capturer l'original à 1280×720 ; aucun son écouté
  ni mesuré ; captures statiques uniquement ; actions souris non injectées.
- Détails complets, mesures H2 et provenance : `research/45-validation-ecrans.md`.
