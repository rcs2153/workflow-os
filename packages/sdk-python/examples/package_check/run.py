"""Run one package metadata check on an explicitly reviewed snapshot."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import shlex
import shutil
from string import Template
import sys

from workflow_os import WorkflowError, WorkflowOS

HERE = Path(__file__).resolve().parent
WORKFLOW = "ex/package-check"
FILES = {"package": "package.json", "lock": "package-lock.json"}


def check_package(package: bytes, lock: bytes) -> None:
    """Ordinary repository check: no SDK types and no execution of package scripts."""
    manifest = json.loads(package)
    root = json.loads(lock)["packages"][""]
    for field in ("name", "version"):
        value = manifest[field]
        if not isinstance(value, str) or not value or value != root[field]:
            raise ValueError("Package and lockfile disagree")


def snapshot(repo):
    contents = {}
    for key, filename in FILES.items():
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
    return Template((HERE / "check.workflow.yml.in").read_text()).substitute(digests(contents))


def run(args):
    project = args.work / "project"
    workflow = project / "workflows/check.workflow.yml"
    if args.command == "start":
        contents = snapshot(args.repo)
        args.work.mkdir(mode=0o700)  # A new directory per logical operation.
        shutil.copytree(HERE / "project", project)
        workflow.parent.mkdir()
        workflow.write_text(declaration(contents))
    kernel = WorkflowOS(project, args.work / "state")
    if args.command == "inspect":
        return kernel.inspect(args.run_id)

    def handler(values):
        if values != digests(contents):
            raise ValueError("Declared inputs do not match the captured bytes")
        check_package(**contents)
        return {"summary": "Package name and version match the lockfile root"}

    if args.command == "start":
        kernel.register("local/package-check", "v0", handler)
        kernel.validate()
        return kernel.run(WORKFLOW)

    pending = kernel.inspect(args.run_id)
    if pending.status != "waiting_for_approval" or not pending.presentation:
        raise ValueError("Not waiting for review; inspect the run instead")
    print(json.dumps(pending.presentation, indent=2))
    print("Compare package.json name and version with the package-lock.json root.")
    print("Approval runs this local check immediately. No package scripts or writes to the repo.")
    try:
        contents = snapshot(args.repo)
        matches = declaration(contents) == workflow.read_text()
    except (OSError, ValueError):
        matches = False
    if matches:
        print("Snapshot SHA-256:", json.dumps(digests(contents)))
    else:
        print("Snapshot missing or changed. Only deny or cancel is available.")
    choices = "approve/deny/cancel" if matches else "deny/cancel"
    answer = input(f"Human decision [{choices}]: ").strip().lower()
    if answer not in ("approve", "deny"):
        return pending
    if answer == "approve" and not matches:
        raise ValueError("Cannot approve changed inputs")
    reason = input("Reason: ").strip()
    if not reason:
        raise ValueError("A decision requires a reason")
    if answer == "approve":
        if snapshot(args.repo) != contents:
            raise ValueError("Inputs changed during review")
        kernel.register("local/package-check", "v0", handler)
    return kernel.approve(pending.run_id, pending.approval_id,
        presentation_id=pending.presentation["presentation_id"],
        actor="user/local-package-reviewer", reason=reason, deny=answer == "deny")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, required=True, help="New private directory outside the checkout")
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("start")
    for name in ("review", "inspect"):
        commands.add_parser(name).add_argument("run_id")
    args = parser.parse_args()
    if args.work.resolve().is_relative_to(args.repo.resolve()):
        parser.error("--work must be outside the checkout")
    result = run(args)
    print("run_id:", result.run_id)
    print("status:", result.status)
    if args.command == "inspect":
        print(json.dumps(result.events, indent=2))
    elif result.outputs:
        print(json.dumps(result.outputs))
    if result.status == "waiting_for_approval":
        print("next_action:", shlex.join([
            sys.executable, str(HERE / "run.py"), "--repo", str(args.repo.resolve()),
            "--work", str(args.work.resolve()), "review", result.run_id,
        ]))
    if result.status == "failed":
        raise SystemExit(1)


if __name__ == "__main__":
    try:
        main()
    except (WorkflowError, OSError, ValueError) as error:
        raise SystemExit(f"Stopped: {error}") from None
