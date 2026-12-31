# Relais — `profil-neuf` : lancement « première fois », deux options seulement

## Fait

- **Plus de mode de diagnostic** : `REBORN_HUD_PREVIEW` n'est plus lu.
  `crates/reborn-app/src/loading.rs` construit toujours le parcours complet —
  `Projection::load(cache, true)` — donc la **première famille** et l'**habitat
  candidat** viennent des tables du profil neuf (`21_002`), comme le faisait le
  mode `market`. Les cinq messages du tutoriel sont chargés
  (`loading/hud.rs`), le panneau d'achat, le marché et la nurserie aussi.
  Saint des branches retirées : `story2`, `1` (P0 isolé), `market`.
- **Deux options de lancement** :
  - **langue** : `REBORN_P55_LANG` (inchangé) ;
  - **sauvegarde on/off** : `REBORN_SAVE_ON` — défaut **off**. Quand elle vaut
    0, rien n'est lu ni écrit : chaque lancement est une première ouverture
    (journal `Lancement : profil neuf, langue N, sauvegarde off.`).
- `AGENTS.md`, `docs/progress/captures-ecran.md`, `docs/progress/problemes-codex.md`
  et `tools/infra/ecran-virtuel.sh` : commandes de lancement sans
  `REBORN_HUD_PREVIEW`.

## Vérifié

- `cargo test --locked -p reborn-app` : 189 réussis, 0 échec.
- Lancement réel sur écran virtuel (`Xvnc`), sans aucune variable sauf la
  langue : le journal donne `Lancement : profil neuf, langue 1, sauvegarde off.`
  et `P30 : 19_030 chargé` — la première famille est construite sans mode de
  diagnostic. Capture 1280 × 720 prise.
- `./dev check` : OK.

## Reste ouvert

- La **sauvegarde** elle-même (format `IceAge*`) n'est ni lue ni écrite à ce
  stade ; `REBORN_SAVE_ON=1` ne fait que déclarer l'option (le journal la
  reflète). Le jour où la sauvegarde sera branchée, elle suivra ce drapeau.
- `U038` : « aucune offre unique au niveau 1 » reste normal au profil neuf.
