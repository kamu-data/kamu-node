"""Claude PreToolUse(Bash): deny commands that discard uncommitted work, ask before ones that
alter history or publish."""

from __future__ import annotations

from scripts.agents.command_policy import decide
from scripts.agents.common import emit, pre_tool_decision, read_payload, run_safely


def main() -> int:
    payload = read_payload()
    command = (payload.get("tool_input") or {}).get("command")
    if not isinstance(command, str):
        return 0
    if verdict := decide(command):
        emit(pre_tool_decision(verdict.decision))
    return 0


if __name__ == "__main__":
    run_safely(main)
