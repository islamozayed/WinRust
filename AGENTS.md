# WinRust: notes for coding agents

`plugin-launcher.exe` installs and removes plugins that replace parts of Windows. User docs: `README.md`, plans: `ROADMAP.md`.

## Before starting a feature or bug fix

When the user suggests a feature or reports a bug, check for existing work **before creating a branch or worktree or editing code**.

1. Search open issues and open PRs (including drafts) in `HuhDept/WinRust`. Try the component name, symptoms,
   expected behavior and alternative terms in English and Russian. Follow linked issues and PRs, including recent
   merges that may already cover the request.
2. Read relevant discussions, recent activity and the actual PR diffs and tests. Check who is working on what.
   A bug report alone doesn't establish that a fix is underway. Compare the problem and the proposed solution
   separately, including the root cause, affected cases and any gaps. Flag uncertainty if the approach is unclear.
3. Give the user a brief recommendation with links to relevant issues and PRs before implementation.
   - **Same problem and same solution** — recommend using or testing the existing work. Pause before duplicating it
     unless the user specifically wants an independent implementation.
   - **Partial overlap or a different solution** — explain what remains uncovered, the trade-offs and whether a
     separate change adds value. Recommend contributing to the existing effort or pursuing a specific gap.
   - **Issue only or no relevant match** — report what you found and proceed if implementation was requested.

If the search is incomplete or unavailable, say what you couldn't verify. Don't claim there's no related work.

## Fork and pull request workflow

- Start with `git status -sb`, `git remote -v` and `git worktree list`. Here `origin` is upstream
  (`HuhDept/WinRust`) and `fork` is `islamozayed/WinRust`. Push branches only to `fork`.
- Keep the primary checkout on `personal`, tracking `fork/personal`. Keep personal changes and these instructions there.
  Local `main` and `fork/main` mirror `origin/main`. When syncing them, fetch both remotes and only fast-forward.
  Stop and inspect any divergence. Preserve existing worktrees, uncommitted work and stashes.
- For an existing PR, use its branch and worktree. For a new upstream PR, fetch fresh upstream code and create
  a separate worktree from `origin/main`. Choose a unique `fix/<topic>` or `feature/<topic>` and path. For example,

  ```powershell
  git fetch origin main
  git worktree add --no-track -b fix/example .agent-notes/worktrees/example origin/main
  ```

- Work and test inside that worktree. Follow its own `AGENTS.md` files and carry these workflow rules into the session.
  Never branch a PR from `personal` or merge `personal` into it. Port only the requested changes. Cherry-pick a commit
  only if the entire commit belongs in the PR. Keep unrelated edits and fork-specific instructions out of the diff.
- Before publishing, refresh `origin/main`, inspect `git status -sb`, `git log --oneline origin/main..HEAD` and
  `git diff origin/main...HEAD`, and run `git diff --check origin/main...HEAD` plus the relevant tests below.
  When requested, push with `git push -u fork HEAD` and open the PR from the fork's topic branch to `HuhDept/WinRust:main`.
- Bring completed contributions into `personal` from the topic branch, checking first for changes already present.
  Test the combined result and verify the PR diff stays isolated. Leave the primary checkout on `personal`.

## Read first, by task

Nested `AGENTS.md` files are loaded by most tools when you work in that folder; if yours does not, open the file yourself.

| If you work on | Read |
|---|---|
| anything that touches the registry, services, files outside the repo, or UAC | `docs/agents/gotchas.md` |
| how the parts fit (installer, payload, journal, updates) | `docs/agents/architecture.md` |
| build, tests, updating an installed plugin, adding a plugin | `docs/agents/build-and-test.md` |
| `src/install/` | `src/install/AGENTS.md` |
| adding or changing keyboard shortcuts | `docs/agents/shortcuts.md` |
| shell windows, DWM, undocumented COM, UCPD on Windows 11 24H2+, or disk I/O on HDDs | `docs/agents/windows-internals-and-hdd.md` |
| `common/` (texts, style, registry, MFT) | `common/AGENTS.md` |
| `plugins/topbar`, `plugins/rust-explorer`, `plugins/rust-search`, `plugins/rtaskmgr-win32`, `plugins/rust-settings`, `plugins/wintools` | the `AGENTS.md` in that folder |
| `mods/` | `mods/README.md` |

## Check every change

```powershell
powershell -ExecutionPolicy Bypass -File scripts\check.ps1            # clippy (warnings are errors) + tests, both projects
powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -p topbar  # one workspace package
powershell -ExecutionPolicy Bypass -File scripts\shot-window.ps1 rust-settings out.png   # look at a window
```

- Do **not** run `cargo fmt` expecting anything: the code is hand-formatted and `rustfmt.toml` disables it. Match the lines around yours.
- `cargo test` alone tests only the installer's test targets. Use `--workspace`, or `check.ps1`.
- `python -X utf8 scripts/check-adr-lines.py --base origin/main` (CI) checks the ADR-0001 file length: it warns over 300 lines
  and fails when your change takes a file over 500 or makes one already over 500 longer.
- The installer has `test = false` (its manifest demands admin). A testable installer module gets its own `[[test]]` in `Cargo.toml`.
- In unit tests texts are always Russian: use `lang!()` / `en!()` there, not `lang()`.

## Never without a person asking

These change the live system: `plugin-launcher install | uninstall | update | rollback`, `scripts\update-plugin.ps1`, starting `topbar`
(hides the taskbar), `rs` (replaces Windows Search) or `rust-explorer --desktop`. Do not bypass UAC.

To see what installing a plugin touches, read the source: `scripts\install-touches.ps1 topbar`, or `plugin-launcher install topbar --dry-run --json`
for the component list. Before changing system state in `src/install/`, save the old value so that uninstall restores it.

If your shell runs inside a packaged (MSIX) app, its HKCU writes and reads go to a private copy of the registry, not the real one:
start the installer through `explorer.exe` (details in `docs/agents/gotchas.md`).

## Map

| Path | What |
|---|---|
| `src/main.rs` | the `PLUGINS` table and shared state |
| `src/install/` | what each plugin changes and how it is undone, a file per plugin |
| `src/cli.rs`, `src/ui.rs`, `src/update/` | command line, window (`ui/desk.rs` draws the desktop of components, `ui/layout.rs` places them), self update |
| `common/` | `winrust-common`: `t!`/`tf!` translations, style, registry, services, processes, MFT. Look here before writing a helper |
| `plugins/*`, `ReShell/` | the programs; the big ones have their own `AGENTS.md` (see the table above) |
| `vendor/rust-glass/` | glass renderer, an own Cargo project |
| `mods/` | rust-search mods and the signed list of reviewed ones |
| `docs/agents/` | architecture, gotchas, build and test notes for agents |
| `scripts/` | build, check, update and screenshot scripts (PowerShell) |
| `payload.txt` | the only list of embedded exes |

One Cargo workspace (`target\`), except `plugins/rust-search` and `vendor/rust-glass`: they need `panic = "unwind"`
or are separate projects. More in `docs/agents/gotchas.md`.

Full build: `scripts\build-all.ps1`. Adding a plugin: `docs/agents/build-and-test.md`.

## Code shape

- Follow `docs/adr/0001-module-size-and-structure.md` (ADR-0001): aim for 300 lines or fewer in new and refactored Rust source files, never over 500 (excluding `#[cfg(test)]`, static/generated data tables, and necessary cohesive tables or FFI/Win32 glue), and group multi-file features into submodules rather than flat files in `src/`.
- A large program is `main.rs` (types, shared state, entry point) plus modules by feature (using `use super::*;` or `use crate::*;` in nested submodules).
  Put a new function in the module of its feature, not in `main.rs`. State used by one module lives in that module.
- A long `match` arm of a window procedure or painter becomes its own function (`handlers.rs`, `pages.rs`).
- Keep logic that needs no Windows call in small pure modules with tests (see `plugins/topbar/src/pinmatch.rs`, `fit.rs`).
- User-visible texts go through `t!` / `tf!` (12 languages, see `common/AGENTS.md`).
- Configurable shortcuts go through `common::shortcuts` (see `docs/agents/shortcuts.md`), not hardcoded VK checks.
- `README*.md` and `ROADMAP*.md` exist in several languages: change them together.
- Rust 1.95 or later (edition 2024): the locked dependencies need it (`sysinfo`).
