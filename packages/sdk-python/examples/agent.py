#!/usr/bin/env python3
"""The fixture agent, now using Rust Core in process instead of subprocesses."""
import argparse
from dataclasses import asdict
import json
from pathlib import Path
import shlex
import sys

from workflow_os import WorkflowOS, WorkflowError

WORKFLOW = "example/github-repository-metadata-fixture"


def governed_read(kernel: WorkflowOS, run_id: str | None = None):
    """Expose this function to the model; keep approve in the human interface."""
    return kernel.run(WORKFLOW, run_id=run_id)


def print_summary(result):
    print(f"run_id: {result.run_id}")
    print(f"status: {result.status}")
    if result.provider_posture is not None:
        print(f"provider_posture: {result.provider_posture}")
    if result.status == "waiting_for_approval" and result.approval_id is not None:
        print(f"approval_id: {result.approval_id}")
        print(f"next_action: review {result.run_id} to check current eligibility")
    elif result.status == "running":
        print(f"next_action: resume {result.run_id} for the approved fixture read")
    elif result.status in {"completed", "failed", "cancelled"}:
        print("next_action: none (terminal)")


def review(kernel, args):
    pending = kernel.inspect(args.run_id)
    if pending.approval_id is None or not pending.presentation:
        raise ValueError("This run is not waiting for approval")
    proof = pending.presentation["presentation_id"]
    denying = args.command == "deny"
    base = [sys.executable, str(Path(__file__).resolve()), "--project", kernel.project_dir,
            "--state", kernel.state_dir]

    def check(deny):
        kernel.check_fixture_approval_context(pending.run_id, pending.approval_id,
                                              presentation_id=proof, deny=deny)

    def preflight(deny):
        try:
            check(deny)
        except WorkflowError as error:
            print("Review unavailable:", error.code)
            print("Inspect:", shlex.join([*base, "inspect", pending.run_id, "--json"]))
            if not deny:
                try:
                    check(True)
                except WorkflowError:
                    pass
                else:
                    print("To explicitly deny instead:", shlex.join([*base, "deny", pending.run_id]))
            raise SystemExit(3) from None

    preflight(denying)
    if denying:
        print("Historical request only. Its approval instructions do not apply.")
    print(json.dumps(pending.presentation, indent=2))
    choices = ("deny",) if denying else ("approve", "deny")
    try:
        answer = input(f"Human decision [{'/'.join(choices)}/cancel]: ").strip().lower()
        if answer not in choices:
            raise SystemExit(3)
        preflight(answer == "deny")
        reason = input("Reason: ").strip()
    except EOFError:
        print("\nInput closed. No decision submitted.")
        raise SystemExit(3) from None
    return kernel.approve(pending.run_id, pending.approval_id, presentation_id=proof,
                          actor="user/local-demo-reviewer", reason=reason, deny=answer == "deny")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--project", type=Path, required=True)
    parser.add_argument("--state", type=Path, default=Path(".workflow-agent-state"))
    commands = parser.add_subparsers(dest="command", required=True)
    start = commands.add_parser("start")
    start.add_argument("--json", action="store_true", help="Print the full SDK result")
    for name in ("resume", "inspect", "review", "deny"):
        command = commands.add_parser(name)
        command.add_argument("run_id")
        if name in ("resume", "inspect"):
            command.add_argument("--json", action="store_true", help="Print the full SDK result")
    args = parser.parse_args()
    kernel = WorkflowOS(args.project, args.state,
                        mode="github_repository_metadata_fixture")
    if args.command == "start":
        kernel.validate()
        result = governed_read(kernel)
    elif args.command == "resume":
        result = governed_read(kernel, args.run_id)
    elif args.command == "inspect":
        result = kernel.inspect(args.run_id)
    else:
        result = review(kernel, args)
    if args.command not in ("review", "deny") and args.json:
        print(json.dumps(asdict(result), indent=2))
    else:
        print_summary(result)


if __name__ == "__main__":
    try:
        main()
    except (WorkflowError, ValueError) as error:
        raise SystemExit(f"Stopped: {error}") from None
