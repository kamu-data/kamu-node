# AGENTS.md

Project guidance for coding agents working in this repository. Claude-specific notes are in
[`CLAUDE.md`](CLAUDE.md).

## Git safety

These hold without exception unless the user lifts one for a named case. A hook in
`scripts/agents/` checks common violations when enabled; agents must follow the rules on every
tool path. A blocked command is the rule speaking — fix the command, never route around it through
another tool. Hook setup and limitations are in [`scripts/agents/README.md`](scripts/agents/README.md).

- **Never commit without explicit approval.** Do not run `git commit`, `git push`, `git merge`,
  `git rebase`, or any other history-altering command unless the user asks for it in that specific
  instance. Approval to commit once is not standing approval; commit steps in a plan are
  checkpoints, not permission. Leave finished work in the working tree, report, and stop.
- **Never discard uncommitted work.** `git checkout <path>`, `git restore <path>`,
  `git reset --hard`, `git stash` and `git clean` destroy working-tree changes irreversibly. Do not
  run them on a file with uncommitted changes unless the user explicitly asked to throw those
  changes away — and say which changes will be lost before you do. The guard cannot tell a branch
  from a path, so `git checkout <path>` may pass it and is still forbidden.
  - A bad edit is fixed forward (`Edit`, or rewrite with `Write`), never by resetting the file: a
    reset also reverts every unrelated edit already made to it.
  - To compare against the committed version, read it without touching the working tree:
    `git show HEAD:<path> > <scratch>/orig`.
  - In scripted multi-edit passes, anchor on exact strings and assert every anchor matches before
    writing. Line numbers go stale as soon as an earlier edit lands — re-read the file to
    recompute them.
- **Two instructions that cannot both be followed are a bug in one of them.** Name both and ask;
  do not silently pick one. When you break a rule, say which one, what it says, and what it cost.
