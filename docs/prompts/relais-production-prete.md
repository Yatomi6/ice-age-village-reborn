# Consigne · lot `production-prete` — l'icône « production prête » au-dessus de l'habitat

Worktree `agent/production-prete`. Tranche 1 ouverte. **Un seul point.**

Travaille en français. Lis `AGENTS.md` (règles absolues),
`docs/progress/relais-compagnon-p6.md` (le temps de production de P6 est déjà
livré : `production_remaining_ms`, `p6_clock.rs`, `MessageReady`), puis
`research/98-compagnon-p6.md`.

**Aucune vérification visuelle** : pas de capture. Toutes les valeurs viennent
de l'APK. Le propriétaire juge l'écran.

## Le retour du propriétaire (essai du 30 décembre)

> « Après le temps de production, il y a normalement **l'icône de pièce
> au-dessus de l'habitat ou de l'attraction** qui indique que la production est
> prête — **là elle n'y est pas** dans notre copie. »

Autrement dit : quand `production_remaining_ms` tombe à zéro, l'original
affiche une **pastille/icône au-dessus du bâtiment** dans le village. Notre
client ne l'affiche pas.

## Ce qui est déjà en place

- Le décompte : `reborn_core::breeding::production_remaining_ms(duration, start,
  now_ms)` (fonction pure, testée), l'origine posée au placement
  (`loading/p6_clock.rs`), et le texte `MessageReady` dans P6 quand il reste
  moins d'une seconde.
- Le dessin des bâtiments : `crates/reborn-app/src/loading/village.rs`
  (placements triés par `draw_order`, clé `+0x274`).
- La table des icônes de gabarits : `24_000` (l'icône 182 est la pièce du
  rendement de P6, `0059f608`).

## Ce qu'il faut établir

1. **Quelle icône** : sprite, asset, frame. Est-ce l'icône 182 de `24_000`, une
   pastille dédiée, ou un sprite du bâtiment lui-même ?
2. **Quelle condition** : production terminée (`production_remaining_ms <= 0`),
   et rien d'autre ? (attendre un clic ? un état de jeu ?)
3. **Où** : ancrage au-dessus du bâtiment (décalage en pixels monde ou écran,
   hauteur du module ?). Cherche la constante de décalage dans le binaire.
4. **La superposition** : la pastille est-elle dessinée dans la liste triée
   (donc soumise à `draw_order`) ou par-dessus, hors tri ?
5. **L'état inverse** : pendant la production, l'icône ne doit pas être là.

## Outils

```bash
python3 tools/resumes.py --query production
python3 tools/resumes.py --query icône
python3 tools/cases.py --addr 0x61a748 --show      # 0061a748 (temps de production)
python3 tools/cases.py --dossier 0x182
python3 tools/correspondance.py --lookup 0x61a748
```

Dump : `~/tmp/reborn-exports/all.txt`. Ghidra seulement s'il ne répond pas —
commandes exactes dans `AGENTS.md` (`-noanalysis` obligatoire, `-readOnly` sur
`/home/yatomi/tmp/ghidra_proj_shop`, `DecompNew.java` exige une copie jetable).
⚠️ `/tmp` est un tmpfs de 7,5 Go : vérifie l'espace, supprime ta copie après.

## Fichiers que tu peux écrire

`crates/reborn-app/src/loading/village.rs`,
`crates/reborn-core/src/breeding.rs`,
`research/130-production-prete.md`, `docs/progress/relais-production-prete.md`.

**Interdits** : `loading/hud.rs`, `intro.rs`, `market.rs`, `coin_price.rs`,
`companion.rs`, `level_up.rs`, `walkers.rs`,
`crates/reborn-core/src/{tutorial,quests,village,anim,progression,shop,audio}.rs`,
`tools/**`.

⚠️ Le lot `v1-positions` (autre agent) touche aussi `village.rs` : garde ton
diff **minimal**.

**Partagés réservés à l'intégrateur** : `Cargo.toml`/`Cargo.lock` racine,
`.github/`, `tools/check.sh`, `AGENTS.md`, `PROGRESS.md`, `UNKNOWNS.md`,
`docs/progress/board.md`, `main.rs`.

## Méthode et livrables

Reproduis avec `REBORN_HUD_PREVIEW=market REBORN_P55_LANG=1 ./dev run /var/tmp/reborn-p55.qVWSpREh`.
Pendant le travail : `cargo test --locked -p reborn-app <filtre>`.
**`./dev check` seulement à la fin.**

Correctif + tests déterministes (icône présente quand la production est prête,
absente avant), note `research/130-production-prete.md`, fichier de progression.
Une valeur sans source = pas de code + entrée `UNKNOWNS`. Commits par
responsabilité. **Ne pousse pas, ne fusionne pas** : termine par le **SHA
complet** (`git rev-parse HEAD`), le résultat de `./dev check`,
`git log --oneline main..HEAD` et la **commande de lancement du jeu** avec ce
que le propriétaire doit voir.
