<p align="center">
  <a href="https://zarp-app.com">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="images/zarp/hero-dark.png">
      <img src="images/zarp/hero-light.png" width="820" alt="Zarp: the app icon, a cream retro computer with a pink prompt on a lavender grid, next to the line “Your agents code. You get ahead.”">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://zarp-app.com"><img alt="Download for macOS" src="https://img.shields.io/badge/macOS-signed%20%26%20notarized-6035c1?logo=apple&logoColor=white"></a>
  <a href="https://zarp-app.com"><img alt="Download for Windows" src="https://img.shields.io/badge/Windows-10%20%26%2011-6035c1?logo=windows&logoColor=white"></a>
  <a href="https://discord.gg/4tJeRGuyx5"><img alt="Discord" src="https://img.shields.io/badge/Discord-join%20us-ff0082?logo=discord&logoColor=white"></a>
  <a href="LICENSE-AGPL"><img alt="License: AGPL-3.0" src="https://img.shields.io/badge/license-AGPL--3.0-2b194c"></a>
</p>

<p align="center">
  <b><a href="https://zarp-app.com">Download</a></b> ·
  <a href="https://discord.gg/4tJeRGuyx5">Discord</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

**Zarp is the terminal for your coding agents.** Run Claude Code, Codex or any CLI agent on several
projects and worktrees at once, and always see which one needs you, what each one costs and which
branch it is on. Free and open source, for macOS and Windows.

<p align="center">
  <img src="images/zarp/window.png" width="900" alt="A Zarp window: the lavender sidebar lists two projects and their sessions, a pink ring marks the one that needs you; on the right, Claude Code adds a search feature, with the folder, branch, model, context and cost in the header">
</p>

## What Zarp gives you

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="images/zarp/needs-you.png" width="100%" alt="Claude Code asks for permission to run the tests; the session is marked “Needs you” in pink in the sidebar and in the header">
    </td>
    <td width="50%" valign="top">
      <h3>🩷 See who needs you</h3>
      <p>Every Claude Code and Codex session shows its state in the sidebar, and rows are sorted by
      it: <b>needs you</b>, <b>working</b>, <b>done</b>. Start several agents, do something else,
      and come back exactly where you are needed.</p>
      <h3>💸 Model, context and cost</h3>
      <p>Each Claude session shows its model and the context it uses, pink above 80 %. The terminal
      header gives the folder, the branch, the model, the cost and the state. The sidebar footer
      keeps your 5-hour and weekly usage in sight.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>📁 Your projects first</h3>
      <p>Pin your projects at the top of the sidebar with an emoji, their apps and a local dev URL.
      Click a project for a terminal, an app for a terminal with Claude already running.</p>
      <h3>⌘T: your recent repositories</h3>
      <p>The pink <b>+</b> or <b>⌘T</b> lists your last 12 repositories. Enter opens a terminal,
      ⌘Enter opens it with Claude, Esc gives you a plain shell.</p>
      <h3>🌿 One worktree per task</h3>
      <p><i>New worktree with Claude</i> creates a git worktree under
      <code>~/.zarp/worktrees/&lt;repo&gt;/&lt;branch&gt;</code> and starts Claude in it, so two
      agents never share a branch.</p>
    </td>
    <td width="50%" valign="top">
      <img src="images/zarp/recent-projects.png" width="100%" alt="The recent projects page in the terminal card: a filter field and eight repositories, the first one highlighted with a pink “Claude” button">
    </td>
  </tr>
</table>

And the small things: a pink bar in the margin next to each of your messages, trash (⌘⇧⌫) and stop
(⌘.) icons on Claude Code's input line, the *Céramique nuit* theme with DM Sans and JetBrains Mono.

<sub>Screenshots show the demo on <a href="https://zarp-app.com">zarp-app.com</a>, a replica of the
app with made-up projects.</sub>

## Download

Get it from **[zarp-app.com](https://zarp-app.com)**.

- **macOS** (Apple Silicon, macOS 11 or later): signed and notarized by Apple. Open the DMG, drag
  Zarp to Applications, open it.
- **Windows** (10 and 11, 64-bit): run `ZarpSetup.exe`, installed for your user only, no admin
  rights. The installer is not code-signed yet: if SmartScreen warns you, click *More info*, then
  *Run anyway*.

Then run `claude` or `codex` in a tab: the sidebar picks the session up on its own. Zarp runs the
CLIs you already have, with your own plan; it adds no account and no server.

Zarp keeps to itself: its own bundle id (`com.guillaumevergano.Zarp`), URL scheme (`zarp://`) and
settings folder (`~/.zarp`), so it runs next to Warp or Harp without sharing anything.

## Community and help

Join the **[Zarp Discord](https://discord.gg/4tJeRGuyx5)**:

- 🙋 **support** — questions, install problems, something that does not work
- 🐞 **bugs** — one thread per bug, with your OS and Zarp version
- 💡 **ideas** — suggest a feature and vote for others with 👍
- 🛠️ **contributing** — build Zarp, discuss your pull request

GitHub issues work too. Security issues stay private: see [SECURITY.md](SECURITY.md).

## Settings

Zarp reads `~/.zarp/settings.toml` (on Windows, `%LOCALAPPDATA%\guillaumevergano\Zarp\config`) and
reloads it when it changes. The ones specific to Zarp:

| Setting | Default | Effect |
|---|---|---|
| `appearance.vertical_tabs.favourite_projects` | `[]` | Your pinned projects: name, folder, `emoji`, `dev_url`, `apps`, `collapsed`. Easier from the **+** of the *Projects* header. |
| `appearance.vertical_tabs.session_badge` | `model_context` | Badge after Claude sessions: `model_context`, `model`, `model_cost` or `off`. |
| `appearance.vertical_tabs.sidebar_scheme` | `light` | Sidebar palette: `light`, `dark`, or `theme` to follow the terminal theme. |
| `integrations.limit_rings.provider` | `claude` | Which provider's usage the footer gauges show. |
| `integrations.claude_command` | `claude --dangerously-skip-permissions` | Command used by app rows, *Open with Claude* and worktrees. |
| `integrations.tmux.enabled` | `false` | macOS: tmux sync of names, groups and order, and agent detection inside tmux. |

**Usage and badges:** Claude Code hands its model, context, cost and plan limits only to its status
line. Zarp installs its own status line script (`~/.zarp/claude-statusline.sh`) unless you already
have a personal one, which it never replaces. The numbers appear after Claude Code's next answer.

## Build from source

macOS, with the Rust toolchain pinned in `rust-toolchain.toml` and [Git LFS](https://git-lfs.com):

```sh
git clone https://github.com/guillaumevergano/zarp.git && cd zarp
./script/bootstrap   # once: toolchain and build dependencies
./script/run         # builds target/debug/bundle/osx/Zarp.app and opens it
```

`./script/install_local` builds a release and copies it to `/Applications/Zarp.app`.
`./script/release_macos --self-signed` (or `--notarize` with a Developer ID) makes a DMG.

**Windows:** install Git for Windows with Git LFS, then in PowerShell at the repository root run
`$env:WARP_SKIP_GCLOUD_AUTH='1'; .\script\windows\bootstrap.ps1` once. `./script/run` from Git Bash
builds and starts Zarp; `.\script\windows\install_local.ps1` builds the installer and installs it.

**Linux and Intel Macs** build from source the same way; there is no package yet.

Run `./script/presubmit` (format, clippy, tests) before sending a change. See
[CONTRIBUTING.md](CONTRIBUTING.md).

<details>
<summary>Details for contributors</summary>

**Internal names stay Warp's:** the `warp-oss` binary, the crates, the `WARPOSS_*` switches and the
`@warp_*` tmux options. The display name comes from `app_display_name!()` in `app/src/lib.rs`.

**Where the Zarp parts live:** the sidebar (projects, rows, footer gauges, card header) in
`app/src/workspace/view/vertical_tabs.rs`, the recent projects page in
`app/src/workspace/view/new_tab_launcher.rs`, the Claude input icons in
`app/src/terminal/view/claude_input_actions.rs`, the message marks in
`app/src/terminal/view/user_message_marks.rs`. The design reference is
[docs/design/DESIGN.md](docs/design/DESIGN.md).

**Development switches** (environment, at launch): `WARPOSS_STATUS_TRACE=1` logs every change of a
row's shown status to `~/Library/Logs/zarp.log`. `WARPOSS_SKIP_LOGIN=1` starts with a test user,
for automated runs. `WARP_DATA_PROFILE=<name>` (debug builds) keeps settings and data apart.

</details>

## Based on HARP and Warp

Zarp is a fork of [HARP](https://github.com/dominikmartn/harp) by Dominik Martin, itself an
unofficial fork of the open-source [Warp](https://github.com/warpdotdev/warp) terminal. Zarp is an
independent project, not made, endorsed or supported by Warp (Denver Technologies, Inc.) or by
HARP's author. Please report issues with Zarp here or on the Discord, not to them.

## Credits

- [Warp](https://github.com/warpdotdev/warp), the terminal Zarp is built on, and the open-source
  projects it depends on ([list](https://docs.warp.dev/help/licenses)).
- [HARP](https://github.com/dominikmartn/harp), for the agent sidebar Zarp grew from.
- Sidebar icons from [Hugeicons](https://hugeicons.com) (MIT) and [Phosphor](https://phosphoricons.com)
  (MIT); fonts [DM Sans](https://fonts.google.com/specimen/DM+Sans) and
  [JetBrains Mono](https://www.jetbrains.com/lp/mono/) (SIL Open Font License).

## License

Like upstream, the code is under the [GNU AGPL v3](LICENSE-AGPL), except the `warpui` and
`warpui_core` crates, which are [MIT](LICENSE-MIT). If you run a modified version for others over a
network, the AGPL asks you to offer them its source.

<p align="center"><sub>Vibe coded with 🫶 by Guillaume from Paris 🇫🇷</sub></p>
