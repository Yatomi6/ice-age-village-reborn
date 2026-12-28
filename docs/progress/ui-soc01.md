# SOC01 — Destination du bouton Amis

Audit et correction, base `d92041646b259b4899af4d2ed879adee6eb711cc`, branche
`agent/ui-lot-geo02-soc01`, worktree `ui-lot-geo02-soc01` (28 décembre 2026).

**Périmètre d'écriture** — `crates/reborn-app/src/scene_ui.rs` et cette note.
Aucun autre chemin modifié. Lectures sans écriture : `crates/reborn-app/src/main.rs`,
`ui_hud.rs`, `ui_achievements.rs`, `crates/reborn-render/src/scenes/catalog.rs`,
`research/64-ui-panneaux.md`, `research/65-ui-socle.md`, `research/75-audit-dossiers-ui.md`,
`docs/progress/ui-src08.md`, `docs/progress/ui-src01.md`. Aucune session Ghidra,
aucune capture, aucune comparaison d'image.

---

## 1. Décision

- **D1 — Route sociale indisponible, pas de fausse équivalence.** SRC08 établit
  qu'il n'existe ni écran ni service social dans le client (`IceAgeFriends` non
  lu, aucun réseau) et que la cible réelle du callback `493de0` reste inconnue
  (note 64 §4, note 75). L'entrée HUD qui présentait « Amis » pour ouvrir les
  succès est donc remplacée par une entrée **explicitement libellée Succès**
  (`Achievement_Popup_Complete`, clé `.LANG` existante) vers
  `Screen::Achievements`. Plus aucun contrôle n'affiche « Amis » avec une
  destination sans rapport.
- **D2 — Entrée Succès préservée.** Elle reste disponible au clic HUD, au focus
  clavier et par la touche `K` (`Panel::Achievements`), et le lien « Succes »
  de la page Aide subsiste.
- **D3 — Amis reporté.** La liste et les visites d'amis relèvent de SOC02/C65 ;
  tant qu'elles ne sont pas livrées, les quêtes sociales restent inertes
  (documenté par SRC08), sans contrôle trompeur.

Constat (entrée, appelant, fonction, origine, attendu, mesuré avant, confiance) :

| # | Entrée | Appelant | Fonction | Origine | Attendu | Avant | Confiance |
|---|---|---|---|---|---|---|---|
| S1 | bouton HUD i=99, 4e action du tiroir STUFF | `scene_ui::village_controls` (`HUD_ACTIONS[3]`) | `Action::Open(Screen::Achievements)` | `HUD_ACTIONS` (`scene_ui.rs`), clé `MessageHUD_Tools_Social` | libellé = écran ouvert | libellé « Amis », panneau Succès | élevée (code) ; destination d'origine inconnue |
| S2 | raccourci `K`, clic, focus | `scene_ui::key`/`panel_target`, `Controls::draw` | `Panel::Achievements` | table `SHORTCUTS`, `scene_ui::layout` | clic, focus et touche désignent le même écran | déjà cohérents (tous Succès) | élevée (code + test) |

**Correction (S1)** — `HUD_ACTIONS[3]` devient
`("Achievement_Popup_Complete", Screen::Achievements)`, avec commentaire de
provenance. Clé `.LANG` vérifiée dans le cache local en lecture seule
(`22.pak_000/001`, `Achievement_Popup_Complete`), aucune donnée recopiée dans
Git. Confiance élevée sur la correction.

---

## 2. Vérification par résolution

La géométrie du HUD n'est pas modifiée (seule la cible/libellé de la 4e
entrée change). Les tests de clic/focus/touche existants couvrent 938×522
(`hud_action_keys_click_margins_and_keyboard_agree`), et `ui_hud` couvre
938×522 et 1280×720 pour les centres de hitbox. Aucun test de dimension
supplémentaire n'est requis pour ce changement de route.

---

## 3. Tests ajoutés / modifiés (`crates/reborn-app/src/scene_ui.rs`)

| Test | Contenu |
|---|---|
| `hud_action_keys_click_margins_and_keyboard_agree` (modifié) | les cinq entrées HUD portent leurs libellés exacts ; clic, focus et touche produisent la même `Panel` cible |
| `social_label_never_opens_achievements_and_success_stays_explicit` (nouveau) | aucune paire `MessageHUD_Tools_Social → Achievements` ; entrée Succès explicite au HUD ; touche `K` → `Panel::Achievements` ; lien Succès conservé dans `layout(Screen::Help)` |

---

## 4. Commandes réellement exécutées

| Commande | Résultat |
|---|---|
| `git status -sb` / `./dev agent conflicts --mine` | branche propre, `0 shared path(s)` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app scene_ui::tests` | `13 passed; 0 failed` |
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `269 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env rustfmt --edition 2021 --check crates/reborn-app/src/scene_ui.rs` | formaté |
| `./dev agent check` | voir §5 |

---

## 5. Vérification finale

| Commande | Résultat |
|---|---|
| `bash tools/agent.sh env cargo test --locked -p reborn-app` | `269 passed; 0 failed; 1 ignored` |
| `bash tools/agent.sh env ./dev build` | build dev OK |
| `bash tools/agent.sh env ./dev smoke` / `xvfb-run` | non exécuté : `xvfb-run` absent, session sans affichage |
| `./dev agent check` | exécuté avant remise |

---

## 6. Branchement `main.rs` attendu

Aucun branchement `main.rs` n'est nécessaire : la destination reste
`Screen::Achievements` → `Panel::Achievements` (touche `K` déjà mappée) et le
libellé vient de `HUD_ACTIONS` lu par `ui_hud::draw_hud`. Si `main.rs` ajoute
un jour un écran social, il faudra une entrée dédiée et un test clic/focus/
touche ; ce n'est pas fait ici.

---

## 7. Limites

- Aucun écran social n'existe encore : la route est honnêtement retirée du HUD,
  pas remplacée par un bandeau d'indisponibilité (impossible sans nouvel écran
  ou modification de `main.rs`, hors périmètre).
- Le libellé `Achievement_Popup_Complete` est une chaîne de popup
  (« Achievement obtained! ») employée faute de clé `.LANG` générique
  « Achievements » vérifiée ; le sens reste explicitement lié aux succès.
- Aucun essai graphique avec cache/profil : tests synthétiques sans cache.

---

## 8. Prochain contrôle

1. Rejouer dans un profil isolé le tiroir STUFF → 4e action, puis `K` et le
   lien Succès de l'Aide, pour confirmer le libellé et la destination.
2. SOC02/C65 : définir un écran Amis local à partir de `IceAgeFriends` (lecture
   seule, sans réseau) puis rétablir l'entrée sociale avec un test dédié.
