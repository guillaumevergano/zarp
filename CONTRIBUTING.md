# Contributing to Zarp

Thanks for helping make Zarp better! Code, bug reports, testing on your machine, translations and
docs all count.

**Talk to us first on [Discord](https://discord.gg/4tJeRGuyx5)**: questions in 🙋 support, bugs in
🐞 bugs, ideas in 💡 ideas, code in 🛠️ contributing. GitHub issues work too.

## Report a bug

Open an [issue](../../issues/new/choose) or a thread in the Discord bugs forum, with:

- your system and version (macOS 15.2, Windows 11…) and your Zarp version (*Zarp › About Zarp*);
- the agent and its version (`claude --version`, `codex --version`) if it is involved;
- the steps to reproduce, what you expected and what happened;
- a screenshot, or the end of the log: `~/Library/Logs/zarp.log` on macOS,
  `%LOCALAPPDATA%\guillaumevergano\Zarp\data\logs\zarp.log` on Windows. Remove anything private.

Security issues stay private: see [SECURITY.md](SECURITY.md).

## Suggest a feature

Say what problem it solves for you, not only what to build. Search the existing ideas first and
vote with 👍 on the ones you want.

## Send a change

1. **Build Zarp** (see [Build from source](README.md#build-from-source)):
   ```sh
   ./script/bootstrap   # once
   ./script/run         # builds and opens Zarp
   ```
2. **Pick an issue** or start a thread to agree on the approach, especially for anything larger
   than a fix.
3. **One feature per branch.** Keep the change focused; follow the style of the code around it.
   Labels in the app are in English.
4. **Check it:** `./script/presubmit` runs format, clippy and the tests. Some upstream checks fail
   on a clean checkout (listed in [CLAUDE.md](CLAUDE.md)); only new failures count.
5. **Open a pull request** that says what changes for the user and how you tested it, with a
   screenshot for anything visible.

Engineering details (crates, commands, tests) are in [AGENTS.md](AGENTS.md). The design reference
for the sidebar and the theme is [docs/design/DESIGN.md](docs/design/DESIGN.md).

## Where Zarp lives in the code

Zarp is a fork of [HARP](https://github.com/dominikmartn/harp), itself a fork of
[Warp](https://github.com/warpdotdev/warp). Most of the code is upstream Warp; Zarp's own parts are
listed under *Details for contributors* in the [README](README.md). Internal names stay Warp's
(`warp-oss`, `WARPOSS_*`): do not rename them.

## License

By contributing, you agree that your contribution is licensed under the same terms as the project:
[AGPL-3.0](LICENSE-AGPL), or [MIT](LICENSE-MIT) for the `warpui` and `warpui_core` crates.

## Code of conduct

Be kind and constructive; see [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
