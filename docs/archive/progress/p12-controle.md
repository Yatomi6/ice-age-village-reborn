# C30 — Contrôle et finition du panneau P=12 (C24)

Branche `agent/p12-controle`, base `main` après C24 (`e3964e1`).
Aucune session Ghidra ouverte. Source unique : `research/66-panneau-ui.md`.

## Captures locales (hors dépôt)

Dossier `/home/yatomi/tmp/c30/` :

- `capture938-panel3.png` — 938×522, panneau P=12 ouvert (tutoriel désactivé pour
  la capture, profil isolé).
- `capture1280-panel2.png` — 1280×720, même panneau.
- `capture938-menu.png` — village avec dialogue de tutoriel (référence d'état
  initial).

Conditions : `~/iav-cache` en lecture seule, profil isolé
`/home/yatomi/tmp/c30/profile`, `REBORN_NO_AUDIO=1`, `LIBGL_ALWAYS_SOFTWARE=1`,
Xvfb sur `:99`, rendu logiciel.

## Vérification fiche par fiche

- Fiches bouton `0…13` : boîtes dans le panneau de repli, hitboxes
  `[a−2, a+w+2] × [b−2, b+h+2]` (marges 5,5) conformes à C23 §8.
- Libellés `27…37` : 10 clés `.LANG` + littéral `DLC` (fiche 32), polices
  `0x51a/0x51b/0x51c/0x51f`, conditions de 34 (`0x51a` si coefficient `== 3`)
  et 36 (`0x51f` si coefficient `== 2`) conformes.
- 3 clés absentes du cache local (`MessageDidomigate_Title`, `MainAccount_Deletion`,
  `MessageDisclaimer_CookiesPolicy`) : aucun texte brut, bouton conservé avec
  libellé masqué.
- Visibilités consent (fiche 5/27) et DLC (fiche 7/32) masquées par défaut ;
  fiches 14, 15, 16, 17, 19 jamais dessinées ; 1, 8, 9 sans liaison masquées.
- Ordre de dessin : boutons `0…13` puis libellés `27…37` par indice croissant
  (C23 §2).
- États survol/appui/focus distingués ; navigation clavier saute les fiches
  masquées.
- `activate` par cible : 0 ferme, 2 → Options, 4 → Guide, autres cibles sans
  écran Reborn journalisées avec son décodé ; aucune invention de contenu.
- Aucune chaîne brute ni marqueur `[...]` dans les libellés.

## Écarts constatés

Aucun défaut visible supplémentaire par rapport à C24. Les rectangles absolus
de `UI+1190[12]` restent non décodés ; la disposition de repli client est
conservée (confiance basse), conformément à C23 §12.1 et à l'interdit
d'inventer des positions.

## Correctifs

Aucun correctif de disposition. Ajout d'un test ciblé
`localized_labels_never_expose_raw_keys_or_markers` dans `ui_menu.rs`.

## Tests exécutés

- `bash tools/agent.sh env cargo test -p reborn-app --locked` : 112 réussis,
  0 échec (dont 8 tests `ui_menu`).
- `bash tools/agent.sh env ./dev agent check` : vert (142 tests Python +
  build + Clippy).

## Limites

- Captures prises avec le tutoriel désactivé temporairement pour isoler le
  panneau ; le client normal affiche le tutoriel par-dessus au premier
  lancement.
- Disposition de repli non remplacée (données de panneau absentes).
- Polices/sprites d'origine non appariés (C23 §10/§12.7).
- Durée du fondu non mesurée.

## À vérifier par le propriétaire à l'écran

1. Disposition réelle des fiches P=12 (relever `UI+1190[12]`) et remplacement
   de la disposition de repli.
2. Libellés manquants après complément du cache `.LANG`, et appariement exact
   bouton ↔ libellé.
3. Apparence des boutons/sprites d'origine et police interne `0x51a…0x51f`.
4. Comportement réseau des pages web (4, 6, 11, 12, 13) et cibles P=25/34/41.
5. Durée du fondu d'ouverture.
