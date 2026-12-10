"""Shared plumbing for agent hooks: hook payload in, decision out.

Every hook must fail open on its own errors: a broken hook may lose a check, it may never
block work. Policy decisions are the only reason a hook refuses anything.
"""

from __future__ import annotations

import json
import sys

Decision = tuple[str, str]
"""A verdict (`deny` or `ask`) and the reason shown to the agent."""


def read_payload() -> dict:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        return {}
    return payload if isinstance(payload, dict) else {}


def emit(output: dict) -> None:
    print(json.dumps(output))


def pre_tool_decision(decision: Decision) -> dict:
    verdict, reason = decision
    return {
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": verdict,
            "permissionDecisionReason": reason,
        }
    }


def run_safely(main) -> None:
    """Run a hook entry point; any unexpected error exits 0 so the tool call proceeds."""
    try:
        code = main()
    except Exception as e:  # noqa: BLE001 - a hook must never break the session
        sys.stderr.write(f"agent hook error (ignored): {e!r}\n")
        code = 0
    sys.exit(code or 0)
