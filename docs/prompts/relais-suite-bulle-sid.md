# Consigne · lot `suite-bulle-sid` — la bulle de dialogue de Sid, la caméra et le clic

Worktree `agent/suite-bulle-sid`. Tranche 1 ouverte. **Un seul point : la suite
du tutoriel après le second dialogue.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-suite-apres-dialogue-3.md` et
`research/137-suite-apres-dialogue-3.md` (le lot précédent, fusionné : la bulle
de quête est identifiée et ancrée sur l'acteur), puis
`docs/progress/relais-suite-quete.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « La **bulle de texte où Sid parle n'apparaît pas**. La caméra est censée
> **aller sur Sid** et **Sid est censé arrêter de bouger**. Et quand on clique
> sur la bulle de quête, il devrait y avoir **l'interface de la quête qui
> s'ouvre**. »

Trois choses, dans cet ordre :

1. **la caméra va sur Sid** (mouvement automatique vers l'acteur porteur) ;
2. **Sid s'arrête de marcher** (et reste immobile pendant le dialogue) ;
3. **la bulle de texte de Sid s'affiche** (le dialogue de la quête), puis **le
   clic sur la bulle de quête ouvre l'interface de la quête**.

## Ce qui est déjà en place

- La **bulle de quête** est ancrée sur l'acteur (`24_004` entrée 4, animation
  48, échelle 1,0, `0071eae8` / `+0x2a6`, `0073cb08` pour le rectangle,
  `carries_marker`), dessinée au-dessus de l'acteur QuestNPC 0.
- Le second dialogue et le panneau de niveau `0xb` sont validés.
- Le circuit des acteurs : `006cc45c`, `0071e1f8`, `006cc798`, `01934c40`,
  et la machine d'état `0071ee64` (voir [le digest V1](../evidence/V1-marcheurs.md)
  et `research/118-v1-superposition.md`).

## Ce qu'il faut établir par le binaire

1. **La caméra sur l'acteur** : la demande passe par `008697e0` (seule porte
   d'entrée des mouvements de caméra, voir la démonstration du 30 décembre) —
   qui l'appelle lors de l'ouverture de la bulle de quête ? Quelle durée, quel
   cadrage ?
2. **L'arrêt de l'acteur** : quel champ gèle le marcheur pendant le dialogue
   (`+0x310` ? `+0x2b8` remis à 0 ? l'horloge sociale `+0x2c8` ?). Le lot
   `v1-superposition` a décrit `0071ee64` : réutilise ses résultats plutôt que
   de redécoder.
3. **La bulle de texte** : quelle surface (celle du HUD P0, fiche 107/109/113 ?
   une bulle au-dessus de l'acteur ?), quelles clés `.LANG`, avec quel
   déclencheur (clic sur la bulle de quête) et quelle fermeture.
4. **Le clic sur la bulle de quête → interface de quête** : quel panneau
   s'ouvre (`006ce860`, feuille 8 = `blobs/19_008.bin` = 23 fiches, 13 sprites —
   **jamais décodé à ce jour**) et par quelle fonction.

## Ce que le propriétaire attend à l'écran

1. la caméra se déplace jusqu'à Sid ;
2. Sid s'arrête ;
3. une bulle de texte s'affiche avec ce qu'il dit ;
4. au clic sur la bulle de quête, le panneau de quête s'ouvre.

Livre le maximum de ces quatre étapes, chacune sourcée. **Aucun élément peint
sans la fonction et la branche qui l'affichent** — si un maillon manque, dis
lequel et propose `UNKNOWNS`.

## Outils

```bash
python3 tools/cases.py --addr 0x8697e0 --show
python3 tools/cases.py --addr 0x6ce860 --show
python3 tools/cases.py --addr 0x71ee64 --show --lines 100
python3 tools/resumes.py --query quête
python3 tools/correspondance.py --lookup 0x8697e0
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`, `loading/walkers.rs`,
`loading/hud.rs`, `loading/quest.rs`, `loading/intro.rs`,
`crates/reborn-core/src/tutorial.rs`, `crates/reborn-core/src/quests.rs`,
`research/144-suite-bulle-sid.md`, `docs/progress/relais-suite-bulle-sid.md`.

**Interdits** : `loading/market.rs`, `coin_price.rs`, `companion.rs`,
`level_up.rs`, `birds.rs`,
`crates/reborn-core/src/{village,anim,progression,breeding,shop,audio}.rs`,
`tools/**`.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`
jusqu'au second dialogue et après.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Note `research/144-suite-bulle-sid.md`, fichier de progression. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** recopiée en
clair, avec ce que le propriétaire doit voir.
