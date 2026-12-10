# CLAUDE.md

Read [`AGENTS.md`](AGENTS.md) — it is the canonical source for the rules, git safety first. This
file only adds what is specific to Claude Code.

## Hooks

[`.claude/settings.json`](.claude/settings.json) wires a command guard from `scripts/agents/`:
destructive git forms are denied; `git commit`/`push`/`merge`/`rebase`/`tag` and other
history-altering forms ask for approval. A refusal names the rule and the fix. How the guard is
built and tested: [`scripts/agents/README.md`](scripts/agents/README.md).
