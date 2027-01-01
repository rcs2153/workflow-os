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
        def stale_decision(prompt):
            self.assertEqual(prompt, "Human decision [deny/cancel]: ")
            return "approve"

        with self.assertRaisesRegex(ValueError, "changed inputs"):
            self.review(stale_decision)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.package.unlink()
        denied = self.review(["deny", "Package is gone"])
        self.assertEqual(denied.status, "failed")
        self.assertIn("ApprovalDenied", json.dumps(denied.events))
        self.calls.assert_not_called()

    def test_cancel_preserves_pending_decision(self):
        pending = self.begin()
        self.assertEqual(self.review(["cancel"]).events, pending.events)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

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
                                  text=True, capture_output=True, timeout=30, check=True)
        self.assertIn("Snapshot SHA-256:", reviewed.stdout)
        self.assertIn("status: waiting_for_approval", reviewed.stdout)

    def test_change_during_review_does_not_grant(self):
        pending = self.begin()

        def answer(prompt):
            if prompt.startswith("Human"):
                self.lock.write_text("{}")
                return "approve"
            return "Synthetic review"

        with self.assertRaisesRegex(ValueError, "during review"):
            self.review(answer)
        self.assertEqual(self.client.inspect(pending.run_id).events, pending.events)
        self.calls.assert_not_called()

    def test_substituting_both_declaration_and_file_is_rejected_by_core(self):
        pending = self.begin()
        self.lock.write_text("{}")
        path = self.work / "project/workflows/check.workflow.yml"
        path.write_text(example.declaration(example.snapshot(self.repo)))
        with self.assertRaises(WorkflowError) as caught:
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
