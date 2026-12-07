# ZARP

ZARP est le fork personnel de Guillaume Vergano (`guillaumevergano` sur GitHub) de
[HARP](https://github.com/dominikmartn/harp), lui-même fork de [Warp](https://github.com/warpdotdev/warp)
avec un panneau latéral pour les agents Claude Code et Codex. Le dépôt est
`guillaumevergano/zarp` ; le remote `upstream` pointe vers `dominikmartn/harp` pour récupérer
ses évolutions.

Le reste de la documentation de travail est dans `AGENTS.md` (commandes, structure des crates,
tests) et dans le README de HARP (section « Details for contributors »).

## Identité

- Nom affiché : **Zarp** (`app_display_name!()` dans `app/src/lib.rs`).
- Bundle id : `com.guillaumevergano.Zarp`. Schéma d'URL : `zarp://`. Réglages : `~/.zarp`
  (sur macOS ; sous Windows voir « Windows » plus bas).
  Données (base SQLite, index) : `~/Library/Application Support/com.guillaumevergano.Zarp`,
  jamais le conteneur de groupe de Warp (`secure_state_dir` renvoie `None`), sinon macOS
  demande à chaque lancement l'accès « aux données d'autres apps ».
  Log : `~/Library/Logs/zarp.log`. Bundle de dev : `target/debug/bundle/osx/Zarp.app`.
- Les noms internes restent ceux de Warp : binaire `warp-oss`, noms des crates, variables
  `WARPOSS_*`, options tmux `@warp_*`. Ne pas les renommer.
- L'auto-updater lit les releases de `guillaumevergano/zarp` (asset `Zarp-<version>.dmg`).
  Sans release publiée, il ne propose rien. macOS seulement (`bin/oss.rs`) : ailleurs, ni
  mise à jour ni entrées de menu.
- Zarp cohabite avec Harp et Warp : rien n'est partagé (bundle id, dossier de réglages, log).
- Le site zarp-app.com (page, blog, back office, bot Discord, `deploy_website`) vit dans le dépôt
  privé `guillaumevergano/zarp-site`, cloné à côté (`../zarp-site`), depuis le 2026-12-07. Ce dépôt
  est public : n'y remettre aucun fichier du site ni rien qui décrive le serveur.
- Ancien nom : **Varp** (jusqu'au 2026-11-24). Au premier lancement, Zarp copie `~/.varp`
  (sauf `worktrees`), le dossier Application Support et les préférences de
  `com.guillaumevergano.Varp` (`app/src/varp_migration.rs`), sans rien supprimer. La ligne de
  statut et le thème Claude Code de Varp sont reconnus et repointés vers Zarp. Le certificat
  de signature « Varp Dev » reste accepté.

## Design « Céramique violet nuit »

Référence : `docs/design/DESIGN.md`, maquette `docs/design/maquette-a3.html`. Décisions prises :

- Thème intégré `ThemeKind::CeramiqueNuit` (`app/src/themes/default_themes.rs`), par défaut.
  Noir et gris ANSI relevés et `appearance.text.enforce_minimum_contrast` à `always` pour que
  tout reste lisible sur `#2A1850`.
- Le panneau latéral a sa propre palette, indépendante du thème : table de jetons dans
  `vertical_tabs::sidebar::colors` (`app/src/workspace/view/vertical_tabs.rs`), jeu clair par
  défaut via `appearance.vertical_tabs.sidebar_scheme` (`light` / `dark` / `theme`).
- Fenêtre : teinte lavande translucide + grille 48 px (`sidebar::grid`) ; panneau et terminal
  sont deux cartes arrondies (rayon 18, marges 12) ; pas d'ombre AppKit en disposition encadrée
  (`window.m`, `hasShadow`) ; feux tricolores à 26 px.
- Pied du panneau : bouton « + » rose (⌘T) et jauges d'usage d'un seul fournisseur, toujours
  visibles (`integrations.limit_rings.provider`, `claude` par défaut). Le survol ouvre la carte
  avec les chiffres.
- Polices embarquées (OFL) dans `app/assets/bundled/fonts/` : DM Sans pour le panneau
  (`sidebar::load_font`), JetBrains Mono comme police terminal par défaut (Hack reste disponible).
- Libellés en anglais, comme le reste de l'interface.
- Dans chaque section, les lignes sont triées par état (needs you, working, done, pending,
  shell, inactive), à ordre stable ; les groupes nommés de Harp sont conservés.

## Environnement de build

- Toolchain Rust épinglée par `rust-toolchain.toml` (installée via rustup). `./script/bootstrap`
  une fois, puis `./script/run` (ou `./script/run --dont-open` puis `open target/debug/bundle/osx/Zarp.app`).
- Git LFS est requis (modèles ONNX, fichiers `.pdb`). Les objets sont poussés sur le LFS du
  dépôt `zarp`. Si un `git lfs pull` échoue, ils sont aussi sur Warp :
  `git lfs fetch https://github.com/warpdotdev/warp.git main && git lfs checkout`.
- PowerShell (`pwsh`) est facultatif : presubmit saute le lint PowerShell s'il est absent.
- État connu au fork (HARP 0.1.6, toolchain 1.92.0) : `cargo fmt --check` signale des écarts
  dans 14 fichiers upstream et 3 tests de `warp_core::paths` échouent (ils attendent encore
  `dev.warp.WarpOss`). Six tests de `workspace::view::tests` échouent aussi sur HARP (ils
  supposent le panneau vertical désactivé par défaut, ou des menus que HARP a retirés) :
  `test_active_tab_bar_position_id_tracks_layout`, `test_vertical_tabs_panel_auto_shows_when_setting_enabled`,
  `test_open_cloud_agent_setup_guide_action_opens_management_view_and_is_idempotent`,
  `test_selecting_rename_from_{tab_group,pane}_context_menu_preserves_editor_focus`,
  `test_toggle_tab_configs_menu_opens_vertical_tabs_panel_and_menu`, ainsi que
  `one_time_modal_model::tests::feature_intro_triggers_for_unseen_feature`. Ces écarts viennent de
  HARP, pas de ZARP ; ne pas les « corriger » dans une branche de fonctionnalité. De même,
  `script/check_no_inline_test_modules` (première étape de presubmit) échoue sur 12 modules de
  tests inline hérités de HARP (`vertical_tabs.rs`, `tab_grouping.rs`, `haptics.rs`), et
  `cargo clippy -p warp --all-targets --tests -- -D warnings` signale six éléments jamais utilisés
  dans `vertical_tabs.rs` et deux lints (`question_mark`, `nonminimal_bool`) dans
  `terminal/cli_agent_sessions/mod.rs`, tous présents à l'identique dans `upstream/main`. Lancer
  les étapes (clippy, nextest) à la main et ne compter que les écarts nouveaux.

## Windows

Zarp tourne aussi sous Windows (branche `windows`, 2026-11-24), en s'appuyant sur le support
Windows de Warp. La CI Windows de Warp ne tourne pas sur ce dépôt (elle est réservée à
`warpdotdev`) : seule une compilation locale le vérifie.

- Préparer la machine : Git for Windows (avec Git LFS), puis, dans PowerShell à la racine,
  `$env:WARP_SKIP_GCLOUD_AUTH='1'; .\script\windows\bootstrap.ps1` (Rust, Visual Studio Build
  Tools, LLVM, CMake, Protobuf, Inno Setup ; sans Google Cloud, propre à Warp). Développement :
  `./script/run` depuis Git Bash. Installation : `.\script\windows\install_local.ps1`
  (`-NoOpen`, `-SkipBuild`) compile en release avec l'installeur Inno Setup (`bundle.ps1 -CHANNEL
  oss`, `script\windows\Output\ZarpSetup.exe`) et installe pour l'utilisateur dans
  `%LOCALAPPDATA%\Programs\Zarp`, sans signature.
- Emplacements : réglages `%LOCALAPPDATA%\guillaumevergano\Zarp\config`, base SQLite
  `%LOCALAPPDATA%\guillaumevergano\Zarp\data`, thèmes et worktrees
  `%APPDATA%\guillaumevergano\Zarp\data`, log `…\Zarp\data\logs\zarp.log`, préférences dans le
  registre `HKCU\Software\Warp.dev\Zarp` (nom interne de Warp). `%USERPROFILE%\.zarp` ne garde
  que la ligne de statut Claude et la config skills/MCP.
- Ligne de statut Claude : `~/.zarp/claude-statusline.ps1`, lancée par
  `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "<chemin>"` (chemin
  complet, barres obliques), sans dépendre de Git Bash. Elle remplace la commande `sh` de macOS
  si elle est là.
- Noms propres à Zarp sous Windows (canal `oss`) : verrou d'instance `Local\ZarpOss_SingleInstance`
  et tube `ZarpOss_URI_CHANNEL` (`single_instance_manager.rs`, à garder en phase avec
  `AppMutexName` de `windows-installer.iss`), AppUserModelID `com.guillaumevergano.Zarp`
  (sans lui, pas de notifications), installeur `AppId=com.guillaumevergano.Zarp`.
- Raccourcis : Ctrl à la place de ⌘ (corbeille Ctrl+Maj+⌫, stop Ctrl+., « Open with Claude »
  Ctrl+Maj+Entrée). Boutons de fenêtre : avec le panneau encadré, Zarp dessine trois pastilles
  rouge/jaune/vert en haut à gauche, comme les feux de macOS (26 px, centrées sur 54 px ;
  `render_framed_traffic_lights` dans `util/traffic_lights/windows/renderer.rs`, placées par
  `maybe_render_traffic_lights`). Sans lui (onglets horizontaux), les boutons Windows de Warp
  restent à droite.
- Une instance de Zarp lancée depuis une session Claude Code hérite de `NO_COLOR=1` et de
  `CLAUDE_CODE_CHILD_SESSION` : Claude Code s'y affiche sans couleurs. Lancer les essais par
  `explorer.exe <chemin du .exe>` (ou le menu Démarrer).
- Inactif sous Windows : les fonctions tmux de Harp (synchro, détection des processus, dialogue
  Allow/Deny), la migration Varp, l'auto-updater, la signature. Les sessions WSL ne voient pas
  les variables d'environnement passées par Zarp.
- Images de l'assistant d'installation : encore celles de Warp (`installer-images/`).

## Feuille de route

1. **Favoris dans le panneau latéral** (fait) : section « Favorites » en tête du panneau,
   réglage `appearance.vertical_tabs.favourite_projects` (clé gardée) : une liste de projets
   (nom, dossier, `emoji`, `dev_url`) et de dossiers de favoris (`folder = true`, nom, `emoji`,
   `collapsed`, `projects` : des projets, un seul niveau). Décision du 2026-12-07 : les dossiers
   remplacent les « apps » d'un projet ; un projet avec `apps` d'une version antérieure est lu
   comme un dossier du même nom et du même emoji, le projet lui-même en premier (sauf si une app
   a son chemin) puis ses apps (`FavouriteProjects::items`), et réécrit ainsi au premier
   changement. Le « + » de l'en-tête ouvre un menu : « Add project… » (sélecteur de dossier puis
   fenêtre « Edit project » : nom, emoji, adresse locale ; Tab passe d'un champ à l'autre,
   `project_edit_modal.rs`) et « New folder… » (fenêtre « Edit folder » : nom, emoji). Clic sur
   un projet, dans un dossier ou non = onglet dans le dossier + Claude (choix de l'utilisateur ;
   `integrations.claude_command`, `claude --dangerously-skip-permissions` par défaut, aussi pour
   les worktrees). Clic sur un dossier ou son chevron = replier ; replié, il affiche son nombre de
   projets. Emoji devant le nom à la place de l'icône dossier ; chips au survol d'un projet :
   worktree, et ▶ qui ouvre `dev_url` dans le navigateur par défaut, sans lancer aucune commande
   (sans adresse : la fenêtre d'édition). Décision du 2026-10-28 : Zarp ne lance pas les serveurs
   de dev, l'utilisateur les démarre lui-même (via Claude dans chaque projet) ; l'ancien champ
   `dev_command` est lu puis ignoré. Menu clic droit d'un projet : « Open in a new tab » (terminal
   sans Claude, `open_project_folder`, sans l'assistant « init project » de Warp), « New worktree
   with Claude » (fenêtre « New worktree » de Warp, worktree sous
   `~/.zarp/worktrees/<repo>/<branche>`, puis la commande Claude enfilée après `cd`, drapeau
   `pending_worktree_claude`), « Open <adresse> », une entrée « Move to <dossier> » par dossier
   (pas de sous-menu : ceux de Warp ne sont pas prêts), « Move to a new folder… », « Move out of
   the folder », « Edit project… », « Remove from favorites ». Menu d'un dossier : « Add
   project… », « Edit folder… », « Remove folder » (ses projets remontent au premier niveau).
   « Add to favorites » dans le menu clic droit d'un onglet du panneau
   (`add_sidebar_project_menu_item` dans `tab_grouping.rs`). Code : `ProjectRef` (élément, enfant
   dans un dossier) dans `action.rs` ; modèle, migration et éditions de la liste
   (`move_favourite_project`, `remove_favourite`, testées dans `tab_settings_tests.rs`) dans
   `tab_settings.rs` ; `render_framed_projects_section`, `sidebar::favourite_folder_row` et
   `sidebar::project_row` dans `vertical_tabs.rs` ; handlers `favourite_*` dans `view.rs`.
   Page des derniers dépôts (fait) : ⌘T et le « + » ouvrent dans la carte du terminal les 12
   derniers dépôts git (`view/new_tab_launcher.rs`), lus dans le `ProjectManagementModel` de Warp,
   que chaque dépôt visité remonte en tête (`record_recent_repository`, sur `RepoChanged`).
   Filtre, ↑↓, Entrée = terminal, ⌘Entrée ou puce = Claude, Échap = shell vide. Un onglet sans
   nom donné à la main prend le nom de la racine de son dépôt, sinon de son dossier
   (`sidebar::folder_title`), même quand Claude tourne.
2. **Modèle et crédits par session** (fait, Claude Code seulement) : la ligne de statut de
   Claude Code est le script `~/.zarp/claude-statusline.sh` (`CLAUDE_STATUS_LINE_SCRIPT` dans
   `limit_sources`, `vertical_tabs.rs`), posé par Zarp qui remplace la commande absente, celle de
   Harp ou l'ancienne de Zarp (jamais une ligne de statut personnelle ; marqueur
   `~/.zarp/claude-statusline.installed` = version). Il écrit `~/.zarp/claude-statusline/<session_id>.json`
   et le fichier partagé de Zarp (plus rien pour Harp : l'utilisateur n'utilise que Zarp). `limit_rings::State::sessions`
   lit les fichiers par session (`SessionReading` : modèle, effort, contexte, coût, durée,
   limites ; périmé après 15 min). Badge après le titre des sessions Claude (lien par le
   `session_id` du plugin de hooks) selon `appearance.vertical_tabs.session_badge`
   (`model_context` par défaut, `model`, `model_cost`, `off`) ; contexte ≥ 80 % en rose. Le survol
   du badge ouvre la carte du pied du panneau avec les détails de la session (`Card::details`).
   L'en-tête de la carte du terminal (`sidebar::card_info`) montre nom, « dossier · branche ·
   modèle » en monospace, et l'état.
   Codex : pas de badge (choix de l'utilisateur). Pas d'API publique pour l'usage d'un abonnement
   Claude : la ligne de statut reste la seule source, décision prise le 2026-10-27.
   Saisie de Claude (fait) : au bout de la ligne `❯` de Claude Code, deux icônes posées par Zarp
   (`terminal/view/claude_input_actions.rs`) : corbeille (⌘⇧⌫) qui vide tout le message en
   envoyant Ctrl+K, Ctrl+U, Suppr, ⌫ par ligne (sans interrompre Claude, contrairement à Ctrl+C
   ou Échap-Échap), et stop (⌘.) qui envoie Échap, affiché seulement pendant que Claude
   travaille. La boîte de saisie est repérée dans la sortie du bloc en cours (deux règles `────`,
   ligne `❯ ` sous la première) ; sa ligne est mise en cache à l'affichage
   (`block_list_element.rs`). Thème Claude Code : Zarp réécrit `~/.claude/themes/harp-ceramique.json`
   en sombre (`CLAUDE_THEME`, prompts sur bande violette `#4F3290`, bordure rose), une fois par
   version (`~/.zarp/claude-theme.installed`), seulement si le fichier manque ou porte le nom
   « Harp Céramique » ou « Zarp Céramique nuit ».
3. **Coffre à clés d'environnement.** Variables d'environnement secrètes stockées dans le
   Trousseau macOS (Keychain), jamais en clair sur disque ni dans les réglages.
4. **Livraison locale** (fait) : `./script/install_local` compile Zarp en release (signature
   ad hoc) et le copie dans `/Applications/Zarp.app` (`--skip-build`, `--no-open`,
   `ZARP_INSTALL_DIR`). Choix de l'utilisateur : pas de DMG ni de notarisation tant qu'il n'y a
   pas de certificat Developer ID ; `script/release_macos` reste là pour ce jour-là.
   Signature : `script/macos/run` (donc aussi `install_local`) signe avec `ZARP_SIGN_IDENTITY`,
   sinon un certificat « Apple Development », sinon le certificat auto-signé « Zarp Dev » du
   Trousseau de session (créé le 2026-10-28, non approuvé, ce dont `codesign` n'a pas besoin),
   sinon ad hoc. Une identité stable évite que macOS redemande ses autorisations (« accéder aux
   données d'autres apps », Trousseau) à chaque compilation.

## Règles de travail

- Une fonctionnalité par branche git ; `main` reste synchronisable avec `upstream/main`.
- Plan validé avant de coder : proposer le plan (fichiers touchés, approche) et attendre l'accord
  avant toute modification.
- `./script/presubmit` (format, clippy, tests) doit passer avant chaque fusion dans `main`.
