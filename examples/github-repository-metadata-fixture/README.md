# GitHub Repository Metadata Fixture

This example is the first public fixture-backed provider execution path. It
selects only `github.repository.metadata`, requires an authored approval, and
uses the repository fixture at `fixtures/github/repository.json`.

It does not read a token, open a network connection, call GitHub.com, or enable
provider writes.

In a disposable copy of this example directory, set `WORKFLOW_OS` to the
absolute path of your installed CLI. Keep this project and state for all steps:

```sh
export WORKFLOW_OS="$HOME/.local/bin/workflow-os"
"$WORKFLOW_OS" validate
"$WORKFLOW_OS" run example/github-repository-metadata-fixture
```

Stop at `WaitingForApproval`. In another process in the same directory,
restore the binary path and replace `YOUR_RUN_ID` and `YOUR_APPROVAL_ID`
with the printed values. Inspect the request. Do not start a new run.

```sh
"$WORKFLOW_OS" inspect YOUR_RUN_ID
```

Only after approving that exact offline read in this synthetic exercise:

```sh
"$WORKFLOW_OS" approve YOUR_RUN_ID YOUR_APPROVAL_ID --actor user/reviewer --reason fixture-reviewed
"$WORKFLOW_OS" status YOUR_RUN_ID
"$WORKFLOW_OS" next-action YOUR_RUN_ID
```

Approval leaves this run `Running`. The preview is not authority. If the
read remains permitted, continue the **same ID** and inspect completion:

```sh
"$WORKFLOW_OS" run example/github-repository-metadata-fixture --run-id YOUR_RUN_ID
"$WORKFLOW_OS" inspect YOUR_RUN_ID
```

The approval presentation binds the exact immutable workflow and fixture
content. Changing either before approval or execution fails closed.

The same state directory may hold multiple distinct runs. Event sequence
identity is scoped to each run, and terminal replay does not require the
fixture to remain present. The current report posture is a bounded terminal
event reference plus adapter audit, observability, and authority-receipt
references; this example does not persist a WorkReport artifact.
