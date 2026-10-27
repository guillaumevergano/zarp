# VARP

VARP est le fork personnel de Guillaume Vergano (`guillaumevergano` sur GitHub) de
[HARP](https://github.com/dominikmartn/harp), lui-même fork de [Warp](https://github.com/warpdotdev/warp)
avec un panneau latéral pour les agents Claude Code et Codex. Le dépôt est
`guillaumevergano/varp` ; le remote `upstream` pointe vers `dominikmartn/harp` pour récupérer
ses évolutions.

Le reste de la documentation de travail est dans `AGENTS.md` (commandes, structure des crates,
tests) et dans le README de HARP (section « Details for contributors »).

## Identité

- Nom affiché : **Varp** (`app_display_name!()` dans `app/src/lib.rs`).
- Bundle id : `com.guillaumevergano.Varp`. Schéma d'URL : `varp://`. Réglages : `~/.varp`.
  Log : `~/Library/Logs/varp.log`. Bundle de dev : `target/debug/bundle/osx/Varp.app`.
- Les noms internes restent ceux de Warp : binaire `warp-oss`, noms des crates, variables
  `WARPOSS_*`, options tmux `@warp_*`. Ne pas les renommer.
- L'auto-updater lit les releases de `guillaumevergano/varp` (asset `Varp-<version>.dmg`).
  Sans release publiée, il ne propose rien.
- Varp cohabite avec Harp et Warp : rien n'est partagé (bundle id, dossier de réglages, log).

## Environnement de build

- Toolchain Rust épinglée par `rust-toolchain.toml` (installée via rustup). `./script/bootstrap`
  une fois, puis `./script/run` (ou `./script/run --dont-open` puis `open target/debug/bundle/osx/Varp.app`).
- Git LFS est requis (modèles ONNX, fichiers `.pdb`). Les objets sont poussés sur le LFS du
  dépôt `varp`. Si un `git lfs pull` échoue, ils sont aussi sur Warp :
  `git lfs fetch https://github.com/warpdotdev/warp.git main && git lfs checkout`.
- PowerShell (`pwsh`) est facultatif : presubmit saute le lint PowerShell s'il est absent.
- État connu au fork (HARP 0.1.6, toolchain 1.92.0) : `cargo fmt --check` signale des écarts
  dans 14 fichiers upstream et 3 tests de `warp_core::paths` échouent (ils attendent encore
  `dev.warp.WarpOss`). Ces écarts viennent de HARP, pas de VARP ; ne pas les « corriger » dans
  une branche de fonctionnalité.

## Feuille de route

1. **Projets favoris dans le panneau latéral.** Une liste de dossiers favoris avec, pour chacun :
   ouvrir un onglet dans le dossier ; créer un git worktree et y lancer Claude ; lancer le serveur
   de développement local du projet.
2. **Modèle et crédits par session.** Afficher le modèle LLM de chaque session d'agent et les
   crédits / limites restants, en s'appuyant sur les anneaux de limites existants de HARP
   (module `limit_rings` dans `app/src/workspace/view/vertical_tabs.rs`, qui lit `~/.varp/claude-statusline.json` et les
   logs de session Codex).
3. **Coffre à clés d'environnement.** Variables d'environnement secrètes stockées dans le
   Trousseau macOS (Keychain), jamais en clair sur disque ni dans les réglages.

## Règles de travail

- Une fonctionnalité par branche git ; `main` reste synchronisable avec `upstream/main`.
- Plan validé avant de coder : proposer le plan (fichiers touchés, approche) et attendre l'accord
  avant toute modification.
- `./script/presubmit` (format, clippy, tests) doit passer avant chaque fusion dans `main`.
