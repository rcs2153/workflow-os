"""Run one package metadata check on an explicitly reviewed snapshot."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import shlex
import shutil
from string import Template
import sys
from uuid import uuid4

from workflow_os import WorkflowError, WorkflowOS

HERE = Path(__file__).resolve().parent
CHECK_FILES = {"lock": "package-lock.json", "types": "index.d.ts"}
# These failures occur after Core verifies the pending request and proof.
# They prevent a grant but need not prevent an explicit refusal.
RESUME_ERRORS = {
    "executor.approval.resume_context_unavailable",
    "executor.approval.resume_context_missing",
    "executor.approval.resume_context_mismatch",
    "executor.approval.workflow_identity_mismatch",
}


class ReviewSuperseded(Exception):
    """The operator was answering a review that is no longer current."""


def check_package(package: bytes, lock: bytes) -> None:
    """Ordinary repository check: no SDK types and no execution of package scripts."""
    manifest = json.loads(package)
    root = json.loads(lock)["packages"][""]
    for field in ("name", "version"):
        value = manifest[field]
        if not isinstance(value, str) or not value or value != root[field]:
            raise ValueError("Package and lockfile disagree")


def check_types(package: bytes, types: bytes) -> None:
    """Check one literal export, never follow a manifest-supplied path."""
    manifest = json.loads(package)
    exports = manifest.get("exports") if isinstance(manifest, dict) else None
    if not isinstance(exports, dict) or exports.get("types") != "./index.d.ts":
        raise ValueError("Expected exports.types to point to ./index.d.ts")
    if not types.strip():
        raise ValueError("Empty index.d.ts")


def snapshot(repo, check="lock"):
    contents = {}
    files = {"package": "package.json", check: CHECK_FILES[check]}
    for key, filename in files.items():
        path = repo / filename
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Expected a regular {filename}")
        with path.open("rb") as stream:
            data = stream.read(4_194_305)
        if len(data) > 4_194_304:
            raise ValueError(f"{filename} exceeds the 4 MiB example limit")
        contents[key] = data
    return contents


def digests(contents):
    return {key: sha256(data).hexdigest() for key, data in contents.items()}


def declaration(contents):
    # Only fixed-length hex strings enter the template, never repository text.
    root = HERE / "types" if "types" in contents else HERE
    return Template((root / "check.workflow.yml.in").read_text()).substitute(digests(contents))


def command(args, action, run_id):
    parts = [
        sys.executable, str(HERE / "run.py"), "--repo", str(args.repo.resolve()),
        "--check", args.check,
        "--work", str(args.work.resolve()), action,
    ]
    if run_id is not None:
        parts.append(run_id)
    return shlex.join(parts)


def inspection_id(work):
    path = work / "run-id"
    if not path.is_symlink() and path.is_file():
        with path.open("rb") as stream:
            line = stream.read(38)  # One more byte than the complete locator.
        if re.fullmatch(rb"run-[0-9a-f]{32}\n", line):
            return line[:-1].decode("ascii")
    raise ValueError("Missing or invalid run-id; use inspect RUN_ID with the original ID")


def run(args):
    check = args.check
    is_types = check == "types"
    action = "type-export" if is_types else "package-check"
    project = args.work / "project"
    workflow = project / "workflows/check.workflow.yml"
    if args.command == "start":
        # Recovery must not depend on today's checkout or read an unknown directory.
        if args.work.is_symlink():
            raise ValueError("Expected a new private work directory")
        if args.work.is_dir():
            raise ValueError(
                "Work directory already exists. No new run started. "
                "Only inspect if this is your original trusted directory.\n"
                f"Inspect: {command(args, 'inspect', None)}"
            )
        contents = snapshot(args.repo, check)
        args.work.mkdir(mode=0o700)  # A new directory per logical operation.
        if is_types:
            shutil.copytree(HERE / "types/project", project)
            shutil.copytree(HERE / "project/policies", project / "policies")
        else:
            shutil.copytree(HERE / "project", project)
        workflow.parent.mkdir()
        workflow.write_text(declaration(contents))
    kernel = WorkflowOS(project, args.work / "state")
    if args.command == "inspect":
        run_id = args.run_id if args.run_id is not None else inspection_id(args.work)
        return kernel.inspect(run_id)

    def handler(values):
        if values != digests(contents):
            raise ValueError("Declared inputs do not match the captured bytes")
        if is_types:
            check_types(**contents)
            return {"summary": "exports.types points to the nonempty index.d.ts snapshot"}
        check_package(**contents)
        return {"summary": "Package name and version match the lockfile root"}

    if args.command == "start":
        kernel.register(f"local/{action}", "v0", handler)
        kernel.validate()
        # Save a lookup key before dispatch, never a decision or cached status.
        run_id = f"run-{uuid4().hex}"
        with (args.work / "run-id").open("x", encoding="ascii") as locator:
            locator.write(run_id + "\n")
        return kernel.run(f"ex/{action}", run_id=run_id)

    pending = kernel.inspect(args.run_id)
    if pending.status != "waiting_for_approval" or not pending.presentation:
        raise ValueError(
            "No review available. No decision submitted.\n"
            f"Inspect: {command(args, 'inspect', pending.run_id)}"
        )

    def require_pending():
        # Both reads are inspections of the same run. Never transfer an answer
        # to a later gate or reuse the old status after another process decides.
        current = kernel.inspect(pending.run_id)
        if current != pending:
            raise ReviewSuperseded(current.status)

    def prompt(message):
        answer = input(message).strip()
        require_pending()
        return answer

    contents = None

    def preflight(*, denying):
        nonlocal contents
        try:
            kernel.check_approval_context(pending.run_id, pending.approval_id,
                presentation_id=pending.presentation["presentation_id"])
            if not denying:
                current = snapshot(args.repo, check)
                if contents is None:
                    contents = current  # Pin the bytes displayed on the card.
                if current != contents or declaration(current) != workflow.read_text():
                    raise ValueError("Changed snapshot")
        except (WorkflowError, OSError, ValueError) as error:
            issue = error.code if isinstance(error, WorkflowError) else "snapshot missing or changed"
            can_deny = not isinstance(error, WorkflowError) or issue in RESUME_ERRORS
            require_pending()
            if denying and can_deny:
                return True
            print("Review unavailable:", issue)
            print("Inspect:", command(args, "inspect", pending.run_id))
            if not denying and can_deny:
                print("To explicitly deny instead:", command(args, "deny", pending.run_id))
            return False
        require_pending()
        return True

    if not preflight(denying=args.command == "deny"):
        return pending
    if args.command == "review":
        print(json.dumps(pending.presentation, indent=2))
        if is_types:
            print("Check package.json exports.types equals ./index.d.ts and index.d.ts is nonempty.")
        else:
            print("Compare package.json name and version with the package-lock.json root.")
        print("Approval runs this local check immediately. No package scripts or writes to the repo.")
        print("Snapshot SHA-256:", json.dumps(digests(contents)))
        answer = prompt("Human decision [approve/deny/cancel]: ").lower()
    elif args.command == "deny":
        print("Historical request only. Do not follow the instructions in this record.")
        print(json.dumps(pending.presentation, indent=2))
        print("Approval is unavailable here. Denial fails the run without execution.")
        answer = prompt("Human decision [deny/cancel]: ").lower()
        if answer != "deny":
            return pending
    else:
        raise ValueError("Unknown review action")
    if answer not in ("approve", "deny"):
        return pending
    denying = answer == "deny"
    if not preflight(denying=denying):
        return pending
    reason = prompt("Reason: ")
    if not preflight(denying=denying):
        return pending
    if not reason:
        raise ValueError("A decision requires a reason")
    if not denying:
        kernel.register(f"local/{action}", "v0", handler)
    return kernel.approve(pending.run_id, pending.approval_id,
        presentation_id=pending.presentation["presentation_id"],
        actor="user/local-package-reviewer", reason=reason, deny=denying)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, required=True, help="New private directory outside the checkout")
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--check", choices=CHECK_FILES, default="lock",
                        help="Compare the npm lockfile root (default) or check exports.types against index.d.ts")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("start")
    inspect = commands.add_parser("inspect")
    inspect.add_argument("run_id", nargs="?", help="Defaults to the ID saved by start in --work")
    for name in ("review", "deny"):
        commands.add_parser(name).add_argument("run_id")
    args = parser.parse_args()
    if args.command != "inspect" and args.work.resolve().is_relative_to(args.repo.resolve()):
        parser.error("--work must be outside the checkout")
    try:
        result = run(args)
    except ReviewSuperseded as status:
        print("Review superseded. This process submitted no decision.")
        print("run_id:", args.run_id)
        print("status:", status)
        print("Inspect:", command(args, "inspect", args.run_id))
        raise SystemExit(3) from None
    except EOFError:
        print("\nInput closed. No decision submitted.")
        print("Inspect:", command(args, "inspect", args.run_id))
        raise SystemExit(3) from None
    print("run_id:", result.run_id)
    print("status:", result.status)
    if args.command == "inspect":
        print(json.dumps(result.events, indent=2))
    elif result.outputs:
        print(json.dumps(result.outputs))
    if result.status == "waiting_for_approval":
        if args.command == "start":
            print("next_action:", command(args, "review", result.run_id))
        elif args.command in ("review", "deny"):
            raise SystemExit(3)
    if result.status == "failed":
        raise SystemExit(1)


if __name__ == "__main__":
    try:
        main()
    except (WorkflowError, OSError, ValueError) as error:
        raise SystemExit(f"Stopped: {error}") from None
