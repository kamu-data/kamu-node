# Agent Harness

Coding agents working in this repository are held to the git safety rules in
[`AGENTS.md`](../../AGENTS.md) by a command guard. This page is for whoever maintains it. The guard
is ported from kamu-cli's `scripts/agents/command_policy.py`, keeping only its git rules.

| What | Where |
|---|---|
| Canonical agent rules | [`AGENTS.md`](../../AGENTS.md) |
| Claude Code specifics | [`CLAUDE.md`](../../CLAUDE.md) |
| Hook wiring | [`.claude/settings.json`](../../.claude/settings.json) |
| Hook code and its tests | this directory (Python standard library only), `tests/` |

* **Command guard** (`claude_pre_bash.py`, `command_policy.py`) — denies commands that discard
  uncommitted work (`git reset --hard`, `git checkout -- <path>`, `git restore`, `git stash`,
  `git clean -f`, ...); asks for approval on `git commit`/`push`/`merge`/`rebase`/`tag`/
  `cherry-pick`/`revert`/`am`, history-moving `git reset` and branch deletion or renaming. The
  command line is lexed like a shell would, launchers (`env`, `timeout`, `bash -c`, `eval`, ...)
  are seen through, and a deny anywhere on the line wins over an ask.

Limitations — the rules in `AGENTS.md` still apply where the guard cannot see:
* `git checkout <path>` without `--` is indistinguishable from a branch switch and passes the guard.
* Commands assembled at runtime (variables, generated scripts) are not inspected.
* Other tools that publish (`gh pr create`, `gh release`, ...) are not guarded.

To change a rule, edit `command_policy.py` and add a case to its test, then run:
```sh
make lint-harness
```
