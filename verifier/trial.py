import datetime
import hashlib
import json
import os
import pathlib
import platform
import re
import shlex
import sqlite3
import socket
import subprocess
import tempfile
import time

ROOT = pathlib.Path(__file__).parent / "out"
ARTIFACTS = ROOT
SOURCE = "7c5e58012c5861637f0527716ecb358e83e7288b"
VERSION = "0.4.0-preview.1"
TARGET = "x86_64-unknown-linux-musl"
ARTIFACT = 15306920286
LOG = ROOT / "commands.jsonl"
RESULT = ROOT / "result.json"
ACTOR = "user/maintainer-native-adoption"
REASON = "reviewed-disposable-native-adoption-fixture"


def require(condition, label):
    if not condition:
        raise RuntimeError(label)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def snapshot(path):
    return {str(p.relative_to(path)): sha(p) for p in sorted(path.rglob("*")) if p.is_file()}


def trial():
    require(platform.system() == "Linux" and platform.machine() == "x86_64", "native_x86_64")
    require(os.getuid() != 0 and {name for _, name in socket.if_nameindex()} == {"lo"}, "namespace_isolation")
    require(not any("TOKEN" in key or "SECRET" in key for key in os.environ), "clean_environment")
    verified = json.loads((ARTIFACTS / "verified-pair.json").read_text())
    require(verified["version"] == VERSION and verified["source"] == SOURCE, "pair_identity")
    match = [item for item in verified["verified"] if item["artifact"] == ARTIFACT and item["target"] == TARGET]
    require(len(match) == 1 and match[0]["publication_authorized"] is False, "artifact_identity")
    item = match[0]
    require(datetime.datetime.fromisoformat(item["expires_at"].replace("Z", "+00:00")) >
            datetime.datetime.now(datetime.timezone.utc), "artifact_expiry")
    archive = ARTIFACTS / TARGET / item["archive_name"]
    require(sha(archive) == item["archive_sha256"], "archive_digest")

    started = time.monotonic()
    work = pathlib.Path(tempfile.mkdtemp(prefix="wos-replacement-native-", dir="/tmp"))
    repo, home, cleanup, empty = [work / n for n in ("repo", "home", "tmp", "missing-companion")]
    for path in (repo, home, cleanup, empty):
        path.mkdir(mode=0o700)
    install = home / ".local/bin"
    cli_path = install / "workflow-os"
    env = {
        "PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "HOME": str(home), "TMPDIR": str(cleanup),
        "LANG": "C", "WORKFLOW_OS_INSTALL_DIR": str(install), "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_TERMINAL_PROMPT": "0",
    }
    commands = 0
    controls = []

    def run(label, args, allowed=(0,)):
        nonlocal commands
        result = subprocess.run([str(x) for x in args], cwd=repo, env=env, stdin=subprocess.DEVNULL,
                                capture_output=True, text=True, timeout=90)
        commands += 1
        with LOG.open("a") as stream:
            stream.write(json.dumps({"label": label, "exit": result.returncode, "argv": [str(x) for x in args],
                                     "stdout": result.stdout, "stderr": result.stderr}) + "\n")
        require((result.returncode in allowed) if allowed else result.returncode != 0, label)
        return result

    def w(label, *args, allowed=(0,)):
        return run(label, [cli_path, *args], allowed)

    def guided(label, output, prefix, dryrun=None):
        matches = [line.strip()[len(prefix):] for line in output.splitlines()
                   if line.strip().startswith(prefix)]
        require(len(matches) == 1, label + "_handoff")
        argv = shlex.split(matches[0])
        require(argv[:3] == ["workflow-os", "author", "workflow"] and "--output" in argv,
                label + "_command_shape")
        path = argv[argv.index("--output") + 1]
        require(re.fullmatch(r"workflows/drafts/[a-z0-9-]+\.workflow\.yml", path) is not None, label + "_draft_path")
        require(("--dry-run" in argv) == dryrun, label + "_dryrun")
        return w(label, *argv[1:]), (repo / path)

    def approval_argv(output, expected_run):
        approval = re.search(r"^approval_id: ([a-zA-Z0-9./_-]+)$", output, re.M)
        emitted = re.search(r"^  next_action: workflow-os (.+)$", output, re.M)
        require(approval and emitted and "presentation_content_hash:" in output, "approval_handoff")
        args = emitted.group(1).split()
        require(args == ["--mock-all-local-skills", "approve", expected_run, approval.group(1),
                         "--actor", "user/<approver>", "--reason", "<bounded-reason>"], "approval_argv")
        return approval.group(1), [*args[:5], ACTOR, "--reason", REASON]

    run("extract_verified_archive", ["/usr/bin/tar", "-xzf", archive, "-C", work])
    pack = work / f"workflow-os-v{VERSION}-{TARGET}"
    require(sha(pack / "workflow-os") == item["binary_sha256"], "binary_digest_before_execute")
    readme = (pack / "README.md").read_text()
    require("./install.sh" in readme and "--write-report-artifact" in readme, "binary_first_guide")
    run("install_from_package", [pack / "install.sh"])
    require(sha(cli_path) == item["binary_sha256"], "installed_binary_digest")
    require(w("version", "--version").stdout.strip() == f"workflow-os {VERSION}", "installed_version")
    run("overwrite_refused", [pack / "install.sh"], ())
    controls.append("native_install_version_and_overwrite_refusal")

    run("initialize_disposable_git", ["/usr/bin/git", "init", "-q"])
    sentinel = "Keep this existing downstream instruction.\n"
    (repo / "AGENTS.md").write_text(sentinel)
    w("preview_scaffold", "init-repo-governance", "--agent", "codex", "--dry-run")
    require(not (repo / "workflow-os.yml").exists() and (repo / "AGENTS.md").read_text() == sentinel,
            "scaffold_preview_nonmutation")
    w("write_scaffold", "init-repo-governance", "--agent", "codex")
    require((repo / "AGENTS.md").read_text().startswith(sentinel), "existing_agents_preserved")
    w("validate_project", "validate")
    initial = w("first_run", "first-run").stdout
    require("first_run.repo_implementation" in initial and not (repo / ".workflow-os/state").exists(),
            "first_run_read_only")
    detail = w("read_recommendation", "first-run", "--recommendation", "first_run.repo_implementation").stdout
    preview, draft = guided("preview_exact_draft_path", detail, "preview_draft_command: ", True)
    require(not draft.exists(), "draft_preview_nonmutation")
    written, created = guided("write_explicit_inactive_draft", preview.stdout, "explicit_draft_write_command: ", False)
    require(created == draft and draft.is_file() and "draft_inactive: true" in written.stdout, "inactive_draft")
    require(not (repo / "workflows" / draft.name).exists(), "no_promotion")
    preflight = w("incomplete_draft_blocked", "author", "workflow", "preflight", "--draft", str(draft.relative_to(repo)), allowed=())
    require("blockers:" in preflight.stdout, "incomplete_draft_preflight")
    controls.append("source_guidance_scaffold_first_run_and_inactive_authoring")

    first_id = "native-first-run"
    report = w("durable_first_run", "--json", "first-run", "--write-report-artifact", "--run-id", first_id)
    report_json = json.loads(report.stdout)
    require(report_json["report_id"] == "report/" + first_id, "first_run_report_id")
    first_trace = json.loads(w("inspect_first_run", "--json", "inspect", first_id).stdout)
    w("replay_first_run", "first-run", "--write-report-artifact", "--run-id", first_id)
    require(json.loads(w("inspect_first_run_replay", "--json", "inspect", first_id).stdout)["events"] ==
            first_trace["events"], "first_run_replay_event_parity")
    state = repo / ".workflow-os/state"

    def migration(label, database, receipt, run_label):
        return w(label, "state", "migrate-sqlite", "--destination", database,
                 "--receipt-output", receipt, "--migration-id", "migration/" + run_label,
                 "--destination-id", "sqlite/" + run_label, "--verified-by", ACTOR,
                 "--incompatible-older-writers-stopped")

    pre_db, pre_receipt = work / "pre.sqlite3", work / "pre-receipt.json"
    require("verified_inactive" in migration("stage_before_approval", pre_db, pre_receipt, "before").stdout,
            "receipt_free_migration")
    run_id = "native-two-approvals"
    start = ["--mock-all-local-skills", "run", "local/first-run-governance", "--run-id", run_id]
    waiting = w("wait_for_aggregate", *start).stdout
    aggregate, grant = approval_argv(waiting, run_id)
    resumed = w("approve_aggregate", *grant).stdout
    authored, grant_step = approval_argv(resumed, run_id)
    require(aggregate != authored, "distinct_approval_ids")
    completed = w("approve_authored_step", *grant_step).stdout
    require("status: Completed" in completed and "artifact: persisted" in completed, "terminal_report")
    trace = json.loads(w("inspect_approved_run", "--json", "inspect", run_id).stdout)
    require(trace["status"] == "Completed" and sum(x["kind"] == "ApprovalGranted" for x in trace["events"]) == 2,
            "two_approval_events")
    w("replay_approved_run", *start)
    require(json.loads(w("inspect_approved_replay", "--json", "inspect", run_id).stdout)["events"] ==
            trace["events"], "approval_replay_event_parity")
    receipts = list((state / "governance-decision-authority-receipts/records").glob("*.json"))
    require(len(receipts) == 1, "one_authority_receipt")
    original_receipt = sha(receipts[0])
    w("doctor_state", "doctor", "state")
    controls.append("real_first_run_and_two_copy_safe_mock_approvals")

    database, receipt_path = work / "approved.sqlite3", work / "approved-receipt.json"
    require("verified_inactive" in migration("stage_after_both_approvals", database, receipt_path, "approved").stdout,
            "receipt_bearing_migration")
    migration_receipt = json.loads(receipt_path.read_text())
    families = [x for x in migration_receipt["record_counts"] if x["family"] == "governance_decision_authority_receipts"]
    require(len(families) == 1 and families[0]["count"] == 1 and re.fullmatch(r"[a-f0-9]{64}", families[0]["digest"]),
            "companion_family_bound")
    activate = ["state", "activate-sqlite", "--destination", database, "--receipt", receipt_path]
    wrong = w("wrong_companion_denied", "--state-dir", empty, *activate, allowed=())
    require("companion.changed" in wrong.stderr, "wrong_companion_failure")
    require("migration_status: ready" in w("activate_bound_companion", *activate).stdout, "sqlite_ready")
    require(sha(receipts[0]) == original_receipt, "original_receipt_preserved")
    require(not pathlib.Path(str(database) + "-wal").exists() and
            not pathlib.Path(str(database) + "-shm").exists(), "sqlite_checkpoint_complete")
    with sqlite3.connect(database.as_uri() + "?mode=ro&immutable=1", uri=True) as db:
        require(db.execute("PRAGMA quick_check").fetchone()[0] == "ok", "sqlite_integrity")
        require(db.execute("SELECT migration_state FROM schema_metadata").fetchone()[0] == "ready", "sqlite_state")
        for table, directory in (("events", "events"), ("work_report_artifacts", "work_reports")):
            local = [json.loads(p.read_text()) for p in (state / directory).rglob("*.json")]
            migrated = [json.loads(row[0]) for row in db.execute(f"SELECT payload FROM {table}")]
            canonical = lambda values: sorted(json.dumps(x, sort_keys=True) for x in values)
            require(local and canonical(local) == canonical(migrated), table + "_payload_parity")
    controls.append("receipt_bearing_migration_companion_denial_activation_and_payload_parity")

    denied_id = "native-denied-aggregate"
    deny_start = ["--mock-all-local-skills", "run", "local/first-run-governance", "--run-id", denied_id]
    _, deny_args = approval_argv(w("wait_for_denial_control", *deny_start).stdout, denied_id)
    require("decision: denied" in w("deny_aggregate", *deny_args, "--deny").stdout, "deny_decision")
    deny_trace = json.loads(w("inspect_denied_run", "--json", "inspect", denied_id).stdout)
    require(deny_trace["status"] == "Failed" and not any(x["kind"] == "SkillInvocationStarted" for x in deny_trace["events"]),
            "denial_prevents_skill")
    before_uninstall = snapshot(state)
    run("uninstall_package", [pack / "uninstall.sh"])
    run("repeat_uninstall", [pack / "uninstall.sh"])
    require(not cli_path.exists() and snapshot(state) == before_uninstall, "uninstall_preserves_state")
    controls.append("explicit_denial_and_state_preserving_uninstall")
    return {
        "source": SOURCE, "artifact": ARTIFACT, "target": TARGET, "archive_sha256": item["archive_sha256"],
        "binary_sha256": item["binary_sha256"], "workdir": str(work), "commands": commands,
        "elapsed_seconds": round(time.monotonic() - started, 2), "controls": controls,
        "governed_event_count": len(trace["events"]), "companion_receipt_sha256": original_receipt,
        "migration_receipt_sha256": sha(receipt_path), "transcript_sha256": sha(LOG),
        "participant": "maintainer-engineering", "independent_acceptance": False, "human_first_use": "unmeasured",
        "extra_network_sandbox": "non-root loopback-only Linux namespace", "publication_authorized": False,
    }


if __name__ == "__main__":
    require(not LOG.exists() and not RESULT.exists(), "evidence_is_create_only")
    result = trial()
    with RESULT.open("x") as stream:
        json.dump(result, stream, indent=2)
        stream.write("\n")
    print(json.dumps(result))
