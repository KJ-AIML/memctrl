# MemCtrl 2.10.0: work that follows you to your other machine

memctrl kept memory per machine. You could share `memory.md` through git, but on your second machine every entry waited for a review at a terminal, so the agent there knew nothing until you sat down and accepted them. And the checkpoint, where work on a branch left off, never left the machine it was saved on. This release lets both travel: your own exports arrive active on your other machines, and a checkpoint can be carried to another branch or machine.

This release includes 2.9.0, which was never published.

## What's new

- **Your sync key.** `memctrl sync-key init` makes a key on one machine. `memctrl sync-key show` prints it there, and `memctrl sync-key set` on each of your other machines takes it. From then on, export signs each entry (HMAC-SHA256 over its metadata), and import accepts the entries your key signed without `--accept` and without the terminal prompt: you reviewed them when you gave the machine the key. Teammates' entries, edited entries and entries signed with another key still arrive as candidates. The guard still holds what it flags, an entry's source travels with it (an agent's note stays a note), and verification is still capped at `unverified`. The key lives beside your user config, readable by you only; a repository can't name it, bring it or turn it off. `show` and `set` work only at a terminal.
- **Carry a checkpoint.** `memctrl checkpoint show --format json --branch B` prints a branch's checkpoint, and `memctrl checkpoint import <file|-> [--branch B]` takes it over on another branch or machine. It is rebuilt as the hooks build one: redacted, clipped and counted again, and without your requests when `[continuity] prompts = false`. The next session there gets "Where work on `B` left off", with one line saying it was carried over. A newer checkpoint already saved for that branch is kept unless you pass `--force`.
- **`--branch` on `checkpoint show`, `note` and `clear`**, for a branch that isn't checked out.

## Included from 2.9.0

- **A checkpoint per branch**, saved by the hooks from what the host hands them: the last three requests, the agent's last message, the last compaction summary (Claude Code), the uncommitted files, and notes. A fresh session or `/clear` gets "Where work on `<branch>` left off" next to the brief, within 900 tokens, if it is under 7 days old.
- **New hooks** for Claude Code, Codex and Gemini CLI (`Stop`, `PreCompact`, `PostCompact`, `AfterAgent` and a second `SessionStart`). Run `memctrl install --tool <host> --hook` again.
- **Worktrees share the main worktree's store.**
- **`memctrl add` without `--layer` saves to `project`**, not `session`.
- **The hook brief stays under Claude Code's 10,000-character cap.**

The full 2.9.0 notes are in [docs/history/RELEASE_NOTES-2.9.0.md](docs/history/RELEASE_NOTES-2.9.0.md).

## Not measured

No agent benchmark was run. The two-machine flow (sign on one, import on the other, carry a checkpoint to a new branch) was run with the release binary in two clones with separate configs, not on two physical machines.

## Upgrading

See the 2.8.0 → 2.10.0 section of [MIGRATION.md](MIGRATION.md). In short:

- **Upgrade your machines together.** A signed export is still readable by 2.9 and 2.8, which ignore the signature; but they re-export your entries without it.
- **Run `memctrl install --tool <host> --hook` again** if you come from 2.8, for the checkpoint hooks.
- **No schema change.**

## Install

```bash
curl -fsSL https://raw.githubusercontent.com/KJ-AIML/memctrl/main/install.sh | sh
```

Windows: download `memctrl-x86_64-pc-windows-msvc.zip` from the release and put `memctrl.exe` on your `PATH`.

Previous release notes live in [docs/history](docs/history).
