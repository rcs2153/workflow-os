"""A1: exercise the example with synthetic decisions and a real local checker."""
from contextlib import redirect_stdout
import importlib.util
import io
import json
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from workflow_os import WorkflowOS, WorkflowError

EXAMPLE = Path(__file__).resolve().parents[1] / "examples/package_check"
spec = importlib.util.spec_from_file_location("package_check", EXAMPLE / "run.py")
example = importlib.util.module_from_spec(spec)
spec.loader.exec_module(example)


class PackageCheckTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.work = Path(temp.name) / "trial"
        self.repo = Path(temp.name) / "repo"
        self.repo.mkdir()
        package = {"name": "local-sample", "version": "1.0.0"}
        self.package = self.repo / "package.json"
        self.package.write_text(json.dumps(package))
        self.lock = self.repo / "package-lock.json"
        self.lock.write_text(json.dumps({"packages": {"": package}}))
        wrapped = patch.object(example, "check_package", wraps=example.check_package)
        self.calls = wrapped.start()
        self.addCleanup(wrapped.stop)

    def begin(self):
        pending = example.run(SimpleNamespace(command="start", repo=self.repo, work=self.work))
        self.assertEqual(pending.status, "waiting_for_approval")
        self.calls.assert_not_called()
        self.args = SimpleNamespace(command="review", repo=self.repo, work=self.work,
                                    run_id=pending.run_id)
        self.client = WorkflowOS(self.work / "project", self.work / "state")
        return pending

    def review(self, answers):
        self.output = io.StringIO()
        with patch("builtins.input", side_effect=answers), redirect_stdout(self.output):
            return example.run(self.args)

    def test_lost_start_output_can_be_inspected_without_restarting_or_deciding(self):
        cmd = [sys.executable, str(EXAMPLE / "run.py"), "--repo", str(self.repo),
               "--work", str(self.work)]
        subprocess.run([*cmd, "start"], stdout=subprocess.DEVNULL, timeout=30, check=True)
        self.package.unlink()

        def inspect(expected_exit=0):
            result = subprocess.run([*cmd, "inspect"], text=True, capture_output=True,
                                    timeout=30)
            self.assertEqual(result.returncode, expected_exit, result.stderr)
            identity, status, events = result.stdout.split("\n", 2)
            return identity, status, json.loads(events)

        identity, status, events = inspect()
        self.assertEqual(status, "status: waiting_for_approval")
        run_id = identity.removeprefix("run_id: ")
        client = WorkflowOS(self.work / "project", self.work / "state")
        self.assertEqual(events, list(client.inspect(run_id).events))
        self.assertNotIn("SkillInvocationRequested", json.dumps(events))
        for command in ("review", "deny"):
            result = subprocess.run([*cmd, command], input="deny\nSynthetic refusal\n",
                                    text=True, capture_output=True, timeout=30)
            self.assertEqual(result.returncode, 2)
            self.assertIn("run_id", result.stderr)
        self.assertEqual(inspect(), (identity, status, events))
        denied = subprocess.run([*cmd, "deny", run_id], input="deny\nSynthetic refusal\n",
                                text=True, capture_output=True, timeout=30)
        self.assertEqual(denied.returncode, 1)
        terminal = client.inspect(run_id)
        self.assertIn("ApprovalDenied", json.dumps(terminal.events))
        self.assertEqual(inspect(expected_exit=1), (identity, "status: failed", list(terminal.events)))

    def test_locator_before_dispatch_is_not_evidence_of_a_run(self):
        args = SimpleNamespace(command="start", repo=self.repo, work=self.work)
        with patch.object(WorkflowOS, "run", side_effect=InterruptedError) as dispatch:
            with self.assertRaises(InterruptedError):
                example.run(args)
        self.assertEqual(example.inspection_id(self.work), dispatch.call_args.kwargs["run_id"])
        args.command, args.run_id = "inspect", None
        with self.assertRaises(WorkflowError):
            example.run(args)
        self.assertFalse((self.work / "state").exists())
        self.calls.assert_not_called()

    def test_inspect_never_guesses_the_run_or_repairs_a_bad_locator(self):
        pending = self.begin()
        path = self.work / "run-id"
        saved = path.read_bytes()
        self.assertEqual(saved, (pending.run_id + "\n").encode("ascii"))
        self.args.command = "inspect"
        self.args.run_id = None
        path.unlink()
        with self.assertRaisesRegex(ValueError, "inspect RUN_ID"):
            example.run(self.args)
        for invalid in (saved[:-1], saved + b"extra", b"../other\n"):
            path.write_bytes(invalid)
            with self.assertRaisesRegex(ValueError, "inspect RUN_ID"):
                example.run(self.args)
            self.assertEqual(path.read_bytes(), invalid)
        path.write_bytes(b"run-" + b"0" * 32 + b"\n")
        with self.assertRaises(WorkflowError):
            example.run(self.args)
        sibling = self.work / "other"
        sibling.write_bytes(saved)
        path.unlink()
        path.symlink_to(sibling)
        with self.assertRaisesRegex(ValueError, "inspect RUN_ID"):
            example.run(self.args)
        self.args.run_id = pending.run_id
        self.assertEqual(example.run(self.args), pending)  # Old work directories still work.
        self.calls.assert_not_called()

    def test_one_real_invocation_then_inspect_and_replay_in_new_process(self):
        pending = self.begin()
        done = self.review(["approve", "Compare the two input snapshots"])
        self.assertEqual(done.status, "completed")
        self.assertEqual(json.JSONDecoder().raw_decode(self.output.getvalue())[0],
                         pending.presentation)
        self.calls.assert_called_once_with(package=self.package.read_bytes(),
                                           lock=self.lock.read_bytes())
        self.package.unlink()
        inspect = subprocess.run([sys.executable, str(EXAMPLE / "run.py"),
            "--repo", str(self.repo), "--work", str(self.work), "inspect", pending.run_id],
            text=True, capture_output=True, timeout=30, check=True)
        self.assertIn("status: completed", inspect.stdout)
        self.assertIn("SkillInvocationSucceeded", inspect.stdout)
        code = """
import json, sys
from workflow_os import WorkflowOS
kernel = WorkflowOS(sys.argv[1], sys.argv[2])
calls = []
kernel.register("local/package-check", "v0", lambda values: calls.append(values))
replay = kernel.run("ex/package-check", run_id=sys.argv[3])
print(json.dumps([replay.status, replay.events, replay.outputs, len(calls)]))
"""
        replay = subprocess.run([sys.executable, "-c", code, str(self.work / "project"),
            str(self.work / "state"), pending.run_id], text=True, capture_output=True,
            timeout=30, check=True)
        self.assertEqual(json.loads(replay.stdout), ["completed", list(done.events), [], 0])

    def test_changed_bytes_cannot_be_approved_but_missing_file_can_be_denied(self):
        pending = self.begin()
        self.package.write_bytes(self.package.read_bytes() + b"\n")
        self.assert_unavailable(pending, "snapshot missing or changed")
        self.package.unlink()
        self.assert_unavailable(pending, "snapshot missing or changed")
        self.args.command = "deny"
        self.assertEqual(self.review(["approve"]).events, pending.events)
        denied = self.review(["deny", "Package is gone"])
        self.assertEqual(denied.status, "failed")
        self.assertIn("ApprovalDenied", json.dumps(denied.events))
        self.calls.assert_not_called()

    def assert_unavailable(self, pending, cause):
        self.assertEqual(self.review([]).events, pending.events)  # Any prompt fails.
        self.assertIn(cause, self.output.getvalue())
        self.assertIn("To explicitly deny instead:", self.output.getvalue())
        self.assertNotIn("next_action", self.output.getvalue())
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

    def test_policy_drift_does_not_prompt(self):
        pending = self.begin()
        policy = self.work / "project/policies/approval.policy.yml"
        policy.write_text(policy.read_text().replace("description: ", "description: Updated "))
        self.assert_unavailable(pending, "executor.approval.resume_context_mismatch")

    def test_preflight_is_read_only_and_cannot_be_reused_after_denial(self):
        pending = self.begin()
        db = self.work / "state/local.sqlite3"
        before = db.read_bytes()
        def check(presentation_id):
            self.client.check_approval_context(pending.run_id, pending.approval_id,
                                               presentation_id=presentation_id)
        proof = pending.presentation["presentation_id"]
        self.assertIsNone(check(proof))
        with self.assertRaises(WorkflowError) as missing:
            check("presentation/not-on-file")
        self.assertEqual(missing.exception.code, "approval_presentation_enforcement.proof_missing")
        self.assertEqual(db.read_bytes(), before)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.review(["deny", "Stop the check"])
        with self.assertRaises(WorkflowError) as terminal:
            check(proof)
        self.assertEqual(terminal.exception.code, "executor.approval.not_waiting")
        self.calls.assert_not_called()

    def test_cancel_preserves_pending_decision(self):
        pending = self.begin()
        self.assertEqual(self.review(["cancel"]).events, pending.events)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

    def test_denial_before_preflight_does_not_report_cached_pending_status(self):
        pending = self.begin()
        check = WorkflowOS.check_approval_context

        def deny_first(client, *args, **kwargs):
            self.client.approve(pending.run_id, pending.approval_id, deny=True,
                                presentation_id=pending.presentation["presentation_id"],
                                actor="user/second", reason="Other review")
            return check(client, *args, **kwargs)

        with patch.object(WorkflowOS, "check_approval_context", deny_first):
            with self.assertRaisesRegex(example.ReviewSuperseded, "failed"):
                self.review([])
        self.assertNotIn("waiting_for_approval", self.output.getvalue())
        self.assertEqual(self.client.inspect(pending.run_id).status, "failed")
        self.calls.assert_not_called()

    def assert_superseded(self, action, answers, winner):
        pending = self.begin()
        cmd = shlex.split(example.command(self.args, action, pending.run_id))
        competing = shlex.split(example.command(self.args, "review", pending.run_id))
        resolved = None
        remaining = iter(answers)

        def respond(prompt):
            nonlocal resolved
            self.assertIsNone(resolved, "Unnecessary prompt after decision")
            answer = next(remaining)
            if len(answers) == 1 or prompt == "Reason: ":
                other = subprocess.run(competing, input=winner + "\nOther review\n",
                                       text=True, capture_output=True, timeout=30)
                self.assertEqual(other.returncode, 0 if winner == "approve" else 1, other.stderr)
                resolved = self.client.inspect(pending.run_id)
            return answer

        output = io.StringIO()
        with patch.object(sys, "argv", cmd[1:]), patch("builtins.input", side_effect=respond), \
                redirect_stdout(output), self.assertRaises(SystemExit) as exited:
            example.main()
        self.assertEqual(exited.exception.code, 3)
        self.assertIn("Review superseded", output.getvalue())
        self.assertIsNotNone(resolved)
        self.assertIn("status: " + resolved.status, output.getvalue())
        self.assertNotIn("status: waiting_for_approval", output.getvalue())
        final = self.client.inspect(pending.run_id)
        self.assertEqual(final.events, resolved.events)
        self.assertEqual(final.events[:len(pending.events)], pending.events)
        self.assertEqual(json.dumps(final.events).count("SkillInvocationStarted"),
                         int(winner == "approve"))
        self.calls.assert_not_called()

    def test_competing_denial_stops_before_reason(self):
        self.assert_superseded("review", ["approve"], "deny")

    def test_cancel_cannot_report_pending_after_competing_approval(self):
        self.assert_superseded("review", ["cancel"], "approve")

    def test_deny_only_cannot_replace_a_decision_during_reason(self):
        self.assert_superseded("deny", ["deny", "Original review"], "approve")

    def test_printed_review_command_works_from_another_directory(self):
        work = self.work.with_name("trial with 'quotes'")
        started = subprocess.run(
            [sys.executable, str(EXAMPLE / "run.py"), "--work", str(work),
             "--repo", str(self.repo), "start"],
            text=True, capture_output=True, timeout=30, check=True,
        )
        command = shlex.split(started.stdout.split("next_action: ", 1)[1])
        self.assertEqual(command[:2], [sys.executable, str(EXAMPLE / "run.py")])
        reviewed = subprocess.run(command, cwd=self.repo, input="cancel\n",
                                  text=True, capture_output=True, timeout=30)
        self.assertEqual(reviewed.returncode, 3)
        self.assertIn("Snapshot SHA-256:", reviewed.stdout)
        self.assertIn("status: waiting_for_approval", reviewed.stdout)

    def test_closed_input_never_decides_or_reports_success(self):
        pending = self.begin()
        for action, answers in (("review", ""), ("review", "approve\n"), ("deny", "deny\n")):
            with self.subTest(action=action, answers=answers):
                cmd = shlex.split(example.command(self.args, action, pending.run_id))
                result = subprocess.run(cmd, input=answers, text=True,
                                        capture_output=True, timeout=30)
                self.assertEqual(result.returncode, 3)
                self.assertIn("No decision submitted", result.stdout)
                self.assertNotIn("Traceback", result.stderr)
                self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)

    def test_blocked_review_commands_inspect_then_deny_without_grant_prompt(self):
        pending = self.begin()
        (self.work / "project/workflows/check.workflow.yml").unlink()

        def invoke(line, answers=""):
            return subprocess.run(shlex.split(line), input=answers, cwd=self.repo,
                                  text=True, capture_output=True, timeout=30)

        blocked = invoke(example.command(self.args, "review", pending.run_id))
        self.assertEqual(blocked.returncode, 3)
        self.assertNotIn("Human decision", blocked.stdout)
        self.assertNotIn("next_action", blocked.stdout)
        commands = dict(line.split(": ", 1) for line in blocked.stdout.splitlines()
                        if ": " in line)
        self.assertIn("status: waiting_for_approval", invoke(commands["Inspect"]).stdout)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        deny = commands["To explicitly deny instead"]
        for answer in ("approve", "cancel"):
            stopped = invoke(deny, answer + "\n")
            self.assertEqual(stopped.returncode, 3)
            self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        refused = invoke(deny, "deny\nInput gone\n")
        self.assertEqual(refused.returncode, 1)
        self.assertIn("status: failed", refused.stdout)
        header, body = refused.stdout.split("\n", 1)
        self.assertIn("Historical", header)
        record, end = json.JSONDecoder().raw_decode(body)
        self.assertEqual(record, pending.presentation)
        self.assertIn("Approval is unavailable", body[end:].split("Human decision")[0])
        self.assertIn("Human decision [deny/cancel]", body[end:])
        self.assertNotIn("[approve/deny/cancel]", refused.stdout)
        actual = self.client.inspect(pending.run_id)
        self.assertEqual(actual.presentation, None)
        self.assertIn("ApprovalDenied", json.dumps(actual.events))
        self.assertNotIn("SkillInvocationRequested", json.dumps(actual.events))

    def assert_interrupted(self, change, expected_issue, *, during_reason=False):
        pending = self.begin()
        prompts = []

        def answer(prompt):
            prompts.append(prompt)
            if len(prompts) == (2 if during_reason else 1):
                change()
            return "approve" if prompt.startswith("Human") else "Synthetic review"

        cmd = shlex.split(example.command(self.args, "review", pending.run_id))
        output = io.StringIO()
        with patch.object(sys, "argv", cmd[1:]), patch("builtins.input", side_effect=answer), \
                redirect_stdout(output), self.assertRaises(SystemExit) as exited:
            example.main()
        self.assertEqual(exited.exception.code, 3)
        self.assertEqual(prompts, ["Human decision [approve/deny/cancel]: "] +
                         (["Reason: "] if during_reason else []))
        self.assertIn("Review unavailable: " + expected_issue, output.getvalue())
        self.assertIn("Inspect: " + example.command(self.args, "inspect", pending.run_id),
                      output.getvalue())
        self.assertIn("To explicitly deny instead:", output.getvalue())
        self.assertNotIn("next_action:", output.getvalue())
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

    def test_changed_input_stops_before_reason(self):
        self.assert_interrupted(lambda: self.lock.write_text("{}"), "snapshot missing or changed")

    def test_missing_input_stops_before_reason(self):
        self.assert_interrupted(self.lock.unlink, "snapshot missing or changed")

    def test_changed_policy_stops_before_reason(self):
        policy = self.work / "project/policies/approval.policy.yml"
        self.assert_interrupted(
            lambda: policy.write_text(policy.read_text().replace("description: ", "description: New ")),
            "executor.approval.resume_context_mismatch")

    def test_changed_input_during_reason_does_not_grant(self):
        self.assert_interrupted(lambda: self.lock.write_text("{}"), "snapshot missing or changed",
                                during_reason=True)

    def test_missing_input_while_reading_card_does_not_prevent_refusal(self):
        self.begin()

        def answer(prompt):
            if prompt.startswith("Human"):
                self.lock.unlink()
                return "deny"
            return "Input removed"

        denied = self.review(answer)
        self.assertIn("ApprovalDenied", json.dumps(denied.events))
        self.calls.assert_not_called()

    def test_substituting_both_declaration_and_file_is_rejected_by_core(self):
        pending = self.begin()
        self.lock.write_text("{}")
        path = self.work / "project/workflows/check.workflow.yml"
        path.write_text(example.declaration(example.snapshot(self.repo)))
        self.assert_unavailable(pending, "executor.approval.workflow_identity_mismatch")

    def test_core_rechecks_after_successful_preflight(self):
        pending = self.begin()
        approve = WorkflowOS.approve

        def change_before_submission(client, *args, **kwargs):
            path = self.work / "project/workflows/check.workflow.yml"
            path.write_text(path.read_text().replace("Check package", "Inspect package"))
            return approve(client, *args, **kwargs)

        with patch.object(WorkflowOS, "approve", change_before_submission), \
                self.assertRaises(WorkflowError) as caught:
            self.review(["approve", "Exercise Core drift check"])
        self.assertEqual(caught.exception.code, "executor.approval.workflow_identity_mismatch")
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

    def test_inconsistent_lockfile_is_not_a_successful_check(self):
        self.lock.write_text('{"packages":{"":{"name":"local-sample","version":"2.0.0"}}}')
        self.begin()
        failed = self.review(["approve", "Check for mismatch"])
        self.assertEqual(failed.status, "failed")
        self.assertNotIn("SkillInvocationSucceeded", json.dumps(failed.events))
        self.calls.assert_called_once()
