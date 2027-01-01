#![allow(clippy::expect_used)]
//! CLI integration tests.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use workflow_core::{
    ApprovalPresentationRecordStore, AuditEvent, EventLogStore, LocalStateBackend,
    SqliteStateBackend, StateBackend, WorkReportArtifactStore, WorkReportCitationKind,
    WorkReportCitationTarget, WorkReportId, WorkReportSectionKind, WorkflowRunEventKind,
    WorkflowRunId, WorkflowRunStatus,
};

static NEXT_TEST_PROJECT: AtomicU64 = AtomicU64::new(1);

#[test]
fn launch_preflight_rejects_extra_options_and_does_not_initialize_state() {
    let project = TestProject::new("launch-preflight");
    let manifest = project.path().join("not-a-manifest.json");
    let digest = "0".repeat(64);
    let invoke = |command, extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_workflow-os"))
            .current_dir(project.path())
            .args([command, "--manifest"])
            .arg(&manifest)
            .args(["--sha256", &digest])
            .args(extra)
            .output()
            .expect("invoke local preflight")
    };
    for command in ["launch-preflight", "launch-peer-preflight"] {
        let extra = invoke(command, &["--state-dir", "unexpected-state"]);
        assert_eq!(extra.status.code(), Some(2));
        assert_eq!(extra.stdout, [] as [u8; 0]);
        assert!(String::from_utf8_lossy(&extra.stderr).contains("error[cli.usage]"));
        let denied = invoke(command, &[]);
        assert_eq!(denied.status.code(), Some(3));
        assert_eq!(denied.stdout, [] as [u8; 0]);
        let error = String::from_utf8_lossy(&denied.stderr);
        assert!(error.contains("error[protected_launch."));
        assert!(!error.contains("not-a-manifest.json"));
        #[cfg(not(target_os = "linux"))]
        assert!(error.contains("protected_launch.platform.unsupported"));
    }
    let unexpected = invoke("launch-preflight", &["--named-endpoint"]);
    assert_eq!(unexpected.status.code(), Some(2));
    let endpoint = invoke("launch-peer-preflight", &["--named-endpoint"]);
    assert_eq!(endpoint.status.code(), Some(3));
    assert_eq!(endpoint.stdout, [] as [u8; 0]);
    let receiver = invoke("launch-preflight", &["--receiver-descriptors"]);
    assert_eq!(receiver.status.code(), Some(3));
    assert_eq!(receiver.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&receiver.stderr).contains("error[protected_launch."));
    let receiver_as_peer = invoke("launch-peer-preflight", &["--receiver-descriptors"]);
    assert_eq!(receiver_as_peer.status.code(), Some(2));
    let recovery_without_digest = invoke("launch-recovery-preflight", &[]);
    assert_eq!(recovery_without_digest.status.code(), Some(2));
    let recovery = invoke("launch-recovery-preflight", &["--recovery-sha256", &digest]);
    assert_eq!(recovery.status.code(), Some(3));
    assert_eq!(recovery.stdout, [] as [u8; 0]);
    let error = String::from_utf8_lossy(&recovery.stderr);
    assert!(error.contains("error[protected_launch."));
    assert!(!error.contains("not-a-manifest.json"));
    assert!(!project.path().join("unexpected-state").exists());
    assert!(!project.path().join(".workflow-os").exists());
}

struct TestProject {
    root: PathBuf,
}

impl TestProject {
    fn new(name: &str) -> Self {
        let id = NEXT_TEST_PROJECT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "workflow-os-cli-{name}-{}-{id}",
            std::process::id()
        ));
        if root.exists() {
            fs::remove_dir_all(&root).expect("stale test project cleanup succeeds");
        }
        fs::create_dir_all(&root).expect("test project root is created");
        Self { root }
    }

    fn path(&self) -> &Path {
        &self.root
    }

    fn state_root(&self) -> PathBuf {
        self.root.join(".workflow-os").join("state")
    }

    fn write(&self, relative_path: &str, content: &str) {
        let path = self.root.join(relative_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent directory is created");
        }
        fs::write(path, content).expect("test file is written");
    }

    #[allow(clippy::too_many_lines)]
    fn write_valid_project(&self, approval: bool, secret_literal: bool) {
        fs::create_dir_all(self.root.join("tests")).expect("tests directory is created");
        self.write(
            "workflow-os.yml",
            r"
schema_version: workflowos.dev/v0
project:
  id: acme/cli
  name: CLI Test
layout:
  workflows: workflows
  skills: skills
  policies: policies
  tests: tests
",
        );
        self.write(
            "policies/local.policy.yml",
            r"
schema_version: workflowos.dev/v0
id: local/allow
name: Local Allow
rules:
  - id: local-only
    effect: allow_local
",
        );
        self.write(
            "policies/approval.policy.yml",
            r"
schema_version: workflowos.dev/v0
id: approval/required
name: Required Approval
rules:
  - id: approve
    effect: require_approval
",
        );
        self.write(
            "skills/echo.skill.yml",
            r"
schema_version: workflowos.dev/v0
id: local/echo
version: v0
display_name: Echo
owner:
  lifecycle_status: stable
input_contract:
  fields:
    - name: request
      field_type: string
  required:
    - request
output_contract:
  fields:
    - name: summary
      field_type: string
  required:
    - summary
failure_modes:
  - code: failed
    description: Handler failed.
evaluation_criteria:
  - name: deterministic
    description: Local deterministic handler.
audit_requirements:
  required: true
  events:
    - SkillInvocationRequested
observability_requirements:
  metrics:
    - skill_latency
",
        );
        let approval_policy = if approval {
            r"
    approval_policy:
      policy:
        id: approval/required"
        } else {
            ""
        };
        let approval_requirements = if approval {
            r"
approval_requirements:
  - id: local-human-approval
    reason: Human approval required before local execution.
    expires_after:
      duration: 30m"
        } else {
            ""
        };
        let literal = if secret_literal {
            "secret-token-should-not-print"
        } else {
            "hello"
        };
        self.write(
            "workflows/main.workflow.yml",
            &format!(
                r"
schema_version: workflowos.dev/v0
id: local/main
version: v0
display_name: Local Main
owner:
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual
    kind: manual
steps:
  - id: echo
    skill_ref:
      id: local/echo
      version: v0
    input_mapping:
      - from:
          type: literal
          value: {literal}
        to: request
    policy_requirements:
      - id: local/allow
{approval_policy}
    terminal_behavior: fail_workflow
{approval_requirements}
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  metrics:
    - workflow_latency
"
            ),
        );
    }

    fn write_invalid_project(&self) {
        self.write(
            "workflow-os.yml",
            r"
schema_version: workflowos.dev/v0
project:
  id: acme/cli
  name: CLI Test
layout:
  workflows: workflows
  skills: skills
  policies: policies
  tests: tests
",
        );
        self.write(
            "workflows/main.workflow.yml",
            r"
schema_version: workflowos.dev/v0
id: local/main
version: v0
display_name: Invalid
owner:
  lifecycle_status: stable
cancellation_behavior: stop
audit_requirements:
  required: true
observability_requirements:
  metrics:
    - workflow_latency
",
        );
    }

    fn add_authoritative_project_validation_check(&self) {
        let skill_path = self.root.join("skills/echo.skill.yml");
        let skill = fs::read_to_string(&skill_path)
            .expect("skill fixture exists")
            .replace(
                "failure_modes:\n",
                "allowed_capabilities:\n  - name: local.read\nfailure_modes:\n",
            );
        fs::write(skill_path, skill).expect("read-only skill posture is written");
        let workflow_path = self.root.join("workflows/main.workflow.yml");
        let workflow = fs::read_to_string(&workflow_path)
            .expect("workflow fixture exists")
            .replace(
                "    policy_requirements:\n      - id: local/allow\n",
                r"    policy_requirements:
      - id: local/allow
    local_check_requirements:
      - id: project-validation
        command_id: local-check/workflow-os-validate
        requirement_level: required
        minimum_assurance: kernel_observed_local_process
        accepted_statuses: [passed]
        freshness:
          mode: no_reuse
        exact_immutable_run_binding_required: true
        truncation_allowed: false
        network_maximum: disabled
        side_effect_maximum: no_source_writes
",
            );
        fs::write(workflow_path, workflow).expect("authoritative check fixture is written");
    }

    fn declare_authoritative_governance(&self) {
        let manifest_path = self.root.join("workflow-os.yml");
        let manifest = fs::read_to_string(&manifest_path)
            .expect("project manifest exists")
            .replace(
                "  tests: tests\n",
                "  tests: tests\ngovernance:\n  authoritative_execution:\n    profile: observe_and_report\n    local_check_profile: workflow_os_project_validation\n",
            );
        fs::write(manifest_path, manifest)
            .expect("authoritative governance declaration is written");
    }

    fn remove_authoritative_governance_declaration(&self) {
        let manifest_path = self.root.join("workflow-os.yml");
        let manifest = fs::read_to_string(&manifest_path)
            .expect("project manifest exists")
            .replace(
                "governance:\n  authoritative_execution:\n    profile: observe_and_report\n    local_check_profile: workflow_os_project_validation\n",
                "",
            );
        fs::write(manifest_path, manifest)
            .expect("authoritative governance declaration is removed");
    }

    fn change_project_manifest_name(&self) {
        let manifest_path = self.root.join("workflow-os.yml");
        let manifest = fs::read_to_string(&manifest_path)
            .expect("project manifest exists")
            .replace("  name: CLI Test\n", "  name: Changed CLI Test\n");
        fs::write(manifest_path, manifest).expect("project manifest name is changed");
    }

    fn make_authoritative_governance_visible(&self) {
        self.write(
            "policies/escalation.policy.yml",
            r"
schema_version: workflowos.dev/v0
id: escalation/default
name: Default Escalation
rules:
  - id: escalate
    effect: escalate
",
        );
        let workflow_path = self.root.join("workflows/main.workflow.yml");
        let workflow = fs::read_to_string(&workflow_path)
            .expect("workflow fixture exists")
            .replace(
                "    terminal_behavior: fail_workflow\n",
                "    escalation_policy:\n      policy:\n        id: escalation/default\n    terminal_behavior: fail_workflow\n",
            );
        fs::write(workflow_path, workflow).expect("visible workflow fixture is written");
    }

    fn make_authoritative_governance_denied(&self) {
        let workflow_path = self.root.join("workflows/main.workflow.yml");
        let workflow = fs::read_to_string(&workflow_path)
            .expect("workflow fixture exists")
            .replace(
                "autonomy_level: level_1\n",
                "autonomy_level: level_1\ndisabled_by_default: true\n",
            );
        fs::write(workflow_path, workflow).expect("denied workflow fixture is written");
    }

    fn remove_workflow_approval_requirement(&self) {
        let workflow_path = self.root.join("workflows/main.workflow.yml");
        let workflow = fs::read_to_string(&workflow_path)
            .expect("workflow fixture exists")
            .replace(
                "approval_requirements:\n  - id: local-human-approval\n    reason: Human approval required before local execution.\n    expires_after:\n      duration: 30m\n",
                "",
            );
        fs::write(workflow_path, workflow).expect("single approval fixture is written");
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn workflow_os(project: &TestProject, args: &[&str]) -> Output {
    workflow_os_with_paths(project.path(), &project.state_root(), args)
}

fn workflow_os_with_paths(project_dir: &Path, state_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--project-dir")
        .arg(project_dir)
        .arg("--state-dir")
        .arg(state_dir)
        .args(args)
        .output()
        .expect("workflow-os command runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is utf8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is utf8")
}

fn write_promotable_workflow_draft(project: &TestProject) {
    project.write(
        "workflows/drafts/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/repo-implementation
version: v0
display_name: Repo Implementation
description: Governed implementation workflow candidate for review.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: bounded-governed-implementation
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
  latency_tracking: true
",
    );
}

fn write_updated_promotable_workflow_draft(project: &TestProject) {
    project.write(
        "workflows/drafts/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/repo-implementation
version: v0
display_name: Repo Implementation Updated
description: Updated governed implementation workflow candidate.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: bounded-updated-implementation
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
  latency_tracking: true
",
    );
}

fn run_id(output: &Output) -> String {
    stdout(output)
        .lines()
        .find_map(|line| line.strip_prefix("run_id: "))
        .expect("run id is printed")
        .to_owned()
}

fn approval_id(output: &Output) -> String {
    stdout(output)
        .lines()
        .find_map(|line| line.strip_prefix("approval_id: "))
        .expect("approval id is printed")
        .to_owned()
}

fn presentation_id(output: &Output) -> String {
    stdout(output)
        .lines()
        .find_map(|line| line.strip_prefix("presentation_id: "))
        .expect("presentation id is printed")
        .to_owned()
}

fn stewardship_decision_id(output: &Output) -> String {
    stdout(output)
        .lines()
        .find_map(|line| line.strip_prefix("stewardship_decision_id: "))
        .expect("stewardship decision id is printed")
        .to_owned()
}

fn run_events(project: &TestProject, run_id: &str) -> Vec<workflow_core::WorkflowRunEvent> {
    run_events_from_state(&project.state_root(), run_id)
}

fn assert_authoritative_terminal_retry_is_idempotent(
    project: &TestProject,
    run_id: &str,
    expected_events: &[workflow_core::WorkflowRunEvent],
) {
    let retry = workflow_os(
        project,
        &[
            "--json",
            "--mock-all-local-skills",
            "run",
            "local/main",
            "--run-id",
            run_id,
        ],
    );
    assert!(retry.status.success(), "{}", stderr(&retry));
    let retry_value: serde_json::Value =
        serde_json::from_str(stdout(&retry).trim()).expect("retry result is JSON");
    assert_eq!(retry_value["status"], "completed");
    assert_eq!(retry_value["route"], "existing_terminal");
    assert_eq!(retry_value["report_artifact_posture"], "already_persisted");
    assert_eq!(retry_value["report_id"], format!("report/{run_id}"));
    assert_eq!(run_events(project, run_id), expected_events);
}

fn assert_authoritative_artifact_approval_handoff(output: &str) {
    assert!(output.contains("status: WaitingForApproval"));
    assert!(output.contains("route: approval_required"));
    assert!(output.contains("approval_handoff_required: true"));
    assert!(output.contains("presentation_content_hash: "));
    assert!(output.contains(
        "requested_action: approve the aggregate governance boundary for the exact authoritative workflow run"
    ));
    assert!(output.contains("work_summary: Authorize this immutable run"));
    assert!(output.contains(
        "approved_scope: Resume only this immutable workflow run through the closed project-validation profile and aggregate governance boundary"
    ));
    assert!(output.contains("strict_non_goals: No arbitrary commands"));
    assert!(output.contains(
        "expected_touched_surfaces: Durable local run state, immutable run-bundle state, approval presentation and proof-marker projection state, and the exact governed terminal WorkReport artifact"
    ));
    assert!(output.contains(
        "approval_allows: Resume only the exact waiting run after fresh validation and proof enforcement, then persist its exact governed terminal WorkReport artifact"
    ));
    assert!(output.contains(
        "approval_does_not_allow: New commands, broader runtime authority, provider writes, arbitrary artifacts, report export or publication, hosted persistence, or scope expansion."
    ));
    assert!(!output.contains(
        "approval_does_not_allow: New commands, broader runtime authority, provider writes, artifacts, persistence"
    ));
    assert!(output.contains(
        "validation_required: The canonical workflow-os project validation check must pass again"
    ));
    assert!(!output.contains("--authoritative-governance"));
}

fn run_events_from_state(state_root: &Path, run_id: &str) -> Vec<workflow_core::WorkflowRunEvent> {
    let backend = LocalStateBackend::new(state_root).expect("state backend");
    backend
        .read_events(&WorkflowRunId::new(run_id).expect("valid run id"))
        .expect("run events are readable")
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("repository root")
        .to_path_buf()
}

fn dogfood_project_root() -> PathBuf {
    repository_root().join("dogfood/workflow-os-self-governance")
}

fn event_step_ids<'a>(
    events: &'a [workflow_core::WorkflowRunEvent],
    predicate: impl Fn(&'a WorkflowRunEventKind) -> Option<&'a str>,
) -> Vec<&'a str> {
    events
        .iter()
        .filter_map(|event| predicate(&event.kind))
        .collect()
}

fn first_json_file_under(root: &Path) -> Option<PathBuf> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        for entry in fs::read_dir(&path).expect("test directory is readable") {
            let path = entry.expect("test directory entry").path();
            if path.is_dir() {
                stack.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                return Some(path);
            }
        }
    }
    None
}

fn encode_key(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    digest.iter().fold(
        String::with_capacity(digest.len() * 2),
        |mut output, byte| {
            let _ = write!(output, "{byte:02x}");
            output
        },
    )
}

fn provider_recovery_summary_json() -> &'static str {
    r#"{
  "lookup_posture": "remote_comment_observed",
  "recovery_posture": "event_proof_missing",
  "observed_match_count": 1,
  "observed_provider_reference": "present",
  "provider_error_code": "absent",
  "retry_gate": "blocked",
  "artifact_write_gate": "blocked",
  "operator_action": "required",
  "next_actions": [
    "plan_manual_state_repair",
    "inspect_reconciliation_candidate",
    "block_report_artifact_write"
  ],
  "sensitivity": "confidential",
  "redaction": {
    "redacted_fields": [],
    "field_states": []
  }
}"#
}

#[test]
fn validate_valid_project() {
    let project = TestProject::new("validate-valid");
    project.write_valid_project(false, false);

    let output = workflow_os(&project, &["validate"]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("Project is valid."));
}

#[test]
fn validate_invalid_project_exits_non_zero() {
    let project = TestProject::new("validate-invalid");
    project.write_invalid_project();

    let output = workflow_os(&project, &["validate"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("validation.workflow.triggers_missing"));
}

#[test]
fn undeclared_invalid_project_keeps_ordinary_run_validation_path() {
    let project = TestProject::new("run-invalid-undeclared");
    project.write_invalid_project();

    let output = workflow_os(&project, &["run", "local/main"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("executor.project.invalid"));
    assert!(!stderr(&output).contains("cli.authoritative_governance"));
}

#[test]
fn validate_missing_manifest_suggests_repo_governance_scaffold() {
    let project = TestProject::new("validate-missing-manifest");

    let output = workflow_os(&project, &["validate"]);
    let combined_output = format!("{}{}", stdout(&output), stderr(&output));

    assert!(!output.status.success());
    assert_eq!(
        combined_output.matches("loader.manifest_missing").count(),
        1,
        "the rendered diagnostic must not be reattached and printed twice"
    );
    assert!(stdout(&output).contains("next_step: workflow-os init-repo-governance"));
    assert!(!project.state_root().exists());
}

#[test]
fn help_explains_explicit_mock_local_skill_flag() {
    let project = TestProject::new("help");

    let output = workflow_os(&project, &["help"]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("experimental preview JSON"));
    assert!(stdout(&output).contains("--mock-all-local-skills"));
    assert!(stdout(&output).contains("deterministic mock handlers"));
    assert!(stdout(&output).contains("doctor state"));
    assert!(stdout(&output).contains("init-agent-harness"));
    assert!(stdout(&output).contains("documentation scaffold"));
    assert!(stdout(&output).contains("init-repo-governance"));
    assert!(stdout(&output).contains("existing-repo governance scaffold"));
    assert!(stdout(&output).contains("first-run"));
    assert!(stdout(&output).contains("report-ready first-run context"));
    assert!(stdout(&output).contains("workflow-os help operator"));
    for command in [
        "launch-preflight",
        "continue-sandbox",
        "fixture-authority",
        "inspect-synthetic-recovery",
    ] {
        assert!(!stdout(&output).contains(command), "{command}");
    }
    assert!(!project.state_root().exists());
}

#[test]
fn operator_help_keeps_explicit_command_discovery_without_state_changes() {
    let project = TestProject::new("operator-help");
    for args in [
        &["help", "operator"][..],
        &["provider", "--help"],
        &["author", "--help"],
        &["state", "--help"],
    ] {
        let output = workflow_os(&project, args);
        assert!(output.status.success(), "{}", stderr(&output));
        let text = stdout(&output);
        for command in [
            "launch-preflight",
            "launch-peer-preflight",
            "launch-recovery-preflight",
            "provider github-pr-comment continue-sandbox --request <path>",
            "inspect-synthetic-recovery",
            "fixture-authority",
            "author workflow preflight",
            "state migrate-sqlite",
        ] {
            assert!(text.contains(command), "{command}");
        }
    }
    assert!(!project.state_root().exists());
}

#[test]
fn command_local_help_does_not_become_positional_workflow_id() {
    let project = TestProject::new("run-help");

    let output = workflow_os(&project, &["run", "--help"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Workflow OS CLI"));
    assert!(stdout(&output).contains("run <workflow-id>"));
    assert!(!stdout(&output).contains("executor.workflow.not_found"));
    assert_eq!(stderr(&output), "");
}

#[test]
fn provider_lookup_operator_recovery_summary_renders_bounded_card() {
    let project = TestProject::new("provider-recovery-summary");
    project.write("summary.json", provider_recovery_summary_json());

    let output = workflow_os(
        &project,
        &[
            "provider",
            "github-pr-comment",
            "recovery-summary",
            "--summary",
            "summary.json",
        ],
    );

    let stdout = stdout(&output);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout.contains("Provider lookup recovery posture"));
    assert!(stdout.contains("remote_lookup: remote_comment_observed"));
    assert!(stdout.contains("local_event_proof: event_proof_missing"));
    assert!(stdout.contains("retry: blocked"));
    assert!(stdout.contains("artifact_write: blocked"));
    assert!(stdout.contains("operator_action: required"));
    assert!(stdout.contains("next_action: plan_manual_state_repair"));
    assert!(stdout.contains("Provider lookup observations cannot replace workflow event proof."));
    assert!(stdout.contains("did not call GitHub"));
    assert!(stdout.contains("did not write report artifacts"));
    assert!(!stdout.contains("ghp_secret"));
    assert!(!stdout.contains("raw-provider-payload"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_lookup_operator_recovery_summary_json_is_bounded() {
    let project = TestProject::new("provider-recovery-summary-json");
    project.write("summary.json", provider_recovery_summary_json());

    let output = workflow_os(
        &project,
        &[
            "--json",
            "provider",
            "github-pr-comment",
            "recovery-summary",
            "--summary",
            "summary.json",
        ],
    );

    let stdout = stdout(&output);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout.contains("\"lookup_posture\":\"remote_comment_observed\""));
    assert!(stdout.contains("\"recovery_posture\":\"event_proof_missing\""));
    assert!(stdout.contains("\"artifact_write_gate\":\"blocked\""));
    assert!(!stdout.contains("raw-provider-payload"));
    assert!(!stdout.contains("comment body"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_lookup_operator_recovery_summary_rejects_secret_like_redaction_without_leakage() {
    let project = TestProject::new("provider-recovery-summary-secret");
    project.write(
        "summary.json",
        &provider_recovery_summary_json()
            .replace(
                "\"field_states\": []",
                "\"field_states\": [{\"field\":\"provider_payload\",\"disposition\":\"redacted\",\"reason\":\"ghp_secret_token\"}]",
            ),
    );

    let output = workflow_os(
        &project,
        &[
            "provider",
            "github-pr-comment",
            "recovery-summary",
            "--summary",
            "summary.json",
        ],
    );

    let stderr = stderr(&output);
    assert!(!output.status.success());
    assert!(stderr.contains("provider_lookup_operator_recovery_cli.input.invalid"));
    assert!(stderr.contains("summary input was rejected"));
    assert!(!stderr.contains("ghp_secret_token"));
    assert!(!stdout(&output).contains("ghp_secret_token"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_lookup_operator_recovery_summary_missing_input_is_non_leaking() {
    let project = TestProject::new("provider-recovery-summary-missing");

    let output = workflow_os(
        &project,
        &[
            "provider",
            "github-pr-comment",
            "recovery-summary",
            "--summary",
            "missing-secret-token.json",
        ],
    );

    let stderr = stderr(&output);
    assert!(!output.status.success());
    assert!(stderr.contains("provider_lookup_operator_recovery_cli.input.missing"));
    assert!(!stderr.contains("missing-secret-token.json"));
    assert!(!project.state_root().exists());
}

#[test]
fn synthetic_recovery_inspection_rejects_extra_inputs_without_creating_state() {
    let project = TestProject::new("synthetic-recovery-inspection");
    let args = [
        "provider",
        "github-pr-comment",
        "inspect-synthetic-recovery",
        "--run-id",
        "run/example",
        "--operation-id",
        "dispatch/example",
        "--side-effect-id",
        "effect/example",
    ];
    let output = workflow_os(&project, &args);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.provider.synthetic_recovery_unverified"));
    assert!(!stderr(&output).contains("dispatch/example"));
    assert_eq!(stdout(&output), "");
    let mut extra = args.to_vec();
    extra.extend(["--body", "not-a-permitted-input"]);
    let output = workflow_os(&project, &extra);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("requires exactly"));
    assert!(!stderr(&output).contains("not-a-permitted-input"));
    let mut duplicate = args;
    duplicate[7] = "--run-id";
    let output = workflow_os(&project, &duplicate);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("requires exactly"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_fixture_continuation_requires_explicit_request_path() {
    let project = TestProject::new("provider-fixture-continuation-request-required");

    let output = workflow_os(
        &project,
        &["provider", "github-pr-comment", "continue-sandbox"],
    );

    assert!(!output.status.success());
    assert!(stderr(&output)
        .contains("provider github-pr-comment continue-sandbox requires --request <path>"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_fixture_continuation_missing_input_is_non_leaking() {
    let project = TestProject::new("provider-fixture-continuation-missing");

    let output = workflow_os(
        &project,
        &[
            "provider",
            "github-pr-comment",
            "continue-sandbox",
            "--request",
            "missing-sensitive-continuation.json",
        ],
    );

    let stderr = stderr(&output);
    assert!(!output.status.success());
    assert!(stderr.contains("github_pr_comment_fixture_continuation_cli.input.missing"));
    assert!(!stderr.contains("missing-sensitive-continuation.json"));
    assert!(!project.state_root().exists());
}

#[test]
fn provider_fixture_continuation_rejects_malformed_fixture_reference() {
    let project = TestProject::new("provider-fixture-continuation-reference-invalid");
    let request = project.path().join("continuation.json");
    fs::write(
        &request,
        r#"{
          "request": {},
          "replacement_actor": "operator/reviewer",
          "fixture": {"fixture_reference": 42}
        }"#,
    )
    .expect("write continuation request");

    let output = workflow_os(
        &project,
        &[
            "provider",
            "github-pr-comment",
            "continue-sandbox",
            "--request",
            request.to_str().expect("request path"),
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains(
        "github_pr_comment_fixture_continuation_cli.input.fixture.fixture_reference_invalid"
    ));
    assert!(!project.state_root().exists());
}

#[test]
fn init_agent_harness_creates_scaffold_files() {
    let project = TestProject::new("agent-harness-create");

    let output = workflow_os(&project, &["init-agent-harness"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    let prompt = fs::read_to_string(
        project
            .path()
            .join(".workflow-os")
            .join("agent-harness-prompt.md"),
    )
    .expect("prompt exists");
    assert!(agents.contains("Agent executes. Workflow OS governs."));
    assert!(agents.contains("approval checkpoints"));
    assert!(agents.contains("automatic local check execution or handler registration"));
    assert!(agents.contains("engineering standard or contribution guide if one exists"));
    assert!(!agents.contains(".workflow-os/README.md"));
    assert!(agents.contains(".workflow-os/agent-harness-prompt.md"));
    assert!(!agents.contains("docs/user-guide/agent-harness-quickstart.md"));
    assert!(project
        .path()
        .join(".workflow-os")
        .join("agent-harness-prompt.md")
        .is_file());
    assert!(!project
        .path()
        .join(".workflow-os")
        .join("README.md")
        .exists());
    assert!(!agents.contains("docs/ENGINEERING_STANDARD.md"));
    assert!(prompt.contains("Agent executes. Workflow OS governs."));
    assert!(prompt.contains("Use Workflow OS as the governing layer"));
    assert!(prompt.contains("do not bypass validation, policy, approvals, or failed checks"));
    assert!(stdout(&output).contains("paste .workflow-os/agent-harness-prompt.md"));
    assert!(!agents.to_ascii_lowercase().contains("agent swarm"));
    assert!(!agents.to_ascii_lowercase().contains("recursive agent"));
    assert!(!prompt.to_ascii_lowercase().contains("agent swarm"));
    assert!(!prompt.to_ascii_lowercase().contains("recursive agent"));
}

#[test]
fn init_agent_harness_reports_unchanged_targets_without_rewriting_them() {
    assert_scaffold_repeat_is_noop("init-agent-harness");
}

#[test]
fn init_repo_governance_reports_unchanged_targets_without_rewriting_them() {
    assert_scaffold_repeat_is_noop("init-repo-governance");
}

fn assert_scaffold_repeat_is_noop(command: &str) {
    let project = TestProject::new(command);
    project.write("AGENTS.md", "Keep this repository guidance.\n");
    let initial = workflow_os(&project, &[command]);
    assert!(initial.status.success(), "{}", stderr(&initial));
    let initial_stdout = stdout(&initial);
    let targets: Vec<_> = initial_stdout
        .lines()
        .filter_map(|line| line.strip_prefix("created_or_updated: "))
        .collect();
    assert!(targets.contains(&"AGENTS.md"));
    assert!(targets.contains(&".workflow-os/agent-harness-prompt.md"));
    if command == "init-repo-governance" {
        assert!(targets.contains(&"workflow-os.yml"));
    }

    let modified = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    for target in &targets {
        fs::OpenOptions::new()
            .write(true)
            .open(project.path().join(target))
            .expect("open generated file")
            .set_times(fs::FileTimes::new().set_modified(modified))
            .expect("set sentinel modification time");
    }
    for args in [[command, "--dry-run"].as_slice(), [command].as_slice()] {
        let repeat = workflow_os(&project, args);
        assert!(repeat.status.success(), "{}", stderr(&repeat));
        let output = stdout(&repeat);
        assert!(!output.contains("created_or_updated: "));
        assert!(!output.contains("would_write: "));
        assert!(!output.contains("managed_agent_guidance: "));
        assert_eq!(
            output
                .lines()
                .filter_map(|line| line.strip_prefix("unchanged: "))
                .collect::<Vec<_>>(),
            targets,
        );
        for target in &targets {
            let path = project.path().join(target);
            let actual = fs::metadata(path)
                .expect("generated file still exists")
                .modified()
                .expect("generated file has a modification time");
            assert_eq!(actual, modified, "{target} was rewritten");
        }
        assert!(!project.state_root().exists());
    }
}

#[test]
fn init_agent_harness_unmanaged_agents_file_is_preserved_without_force() {
    let project = TestProject::new("agent-harness-unmanaged");
    project.write(
        "AGENTS.md",
        "user maintained instructions with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-agent-harness"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("preserved_unmanaged_agent_guidance: AGENTS.md"));
    assert!(stdout(&output).contains("appended_managed_agent_guidance: AGENTS.md"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains("user maintained instructions with secret-token-marker"));
    assert!(agents.contains("Agent executes. Workflow OS governs."));
    assert_eq!(
        agents
            .matches("<!-- BEGIN WORKFLOW OS AGENT HARNESS -->")
            .count(),
        1
    );
}

#[test]
fn init_agent_harness_unmanaged_prompt_file_fails_without_force() {
    let project = TestProject::new("agent-harness-unmanaged-prompt");
    project.write(
        "AGENTS.md",
        r"# Managed Agents

<!-- BEGIN WORKFLOW OS AGENT HARNESS -->
old managed text
<!-- END WORKFLOW OS AGENT HARNESS -->
",
    );
    project.write(
        ".workflow-os/agent-harness-prompt.md",
        "private prompt instructions with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-agent-harness"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.init_agent_harness.unmanaged_file"));
    assert!(stderr(&output).contains(".workflow-os/agent-harness-prompt.md"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let prompt = fs::read_to_string(
        project
            .path()
            .join(".workflow-os")
            .join("agent-harness-prompt.md"),
    )
    .expect("prompt file exists");
    assert_eq!(
        prompt,
        "private prompt instructions with secret-token-marker"
    );
}

#[test]
fn init_agent_harness_force_replaces_unmanaged_files_without_leaking_content() {
    let project = TestProject::new("agent-harness-force");
    project.write(
        "AGENTS.md",
        "private unmanaged instructions with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-agent-harness", "--force"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains("Agent executes. Workflow OS governs."));
    assert!(!agents.contains("secret-token-marker"));
}

#[test]
fn init_agent_harness_managed_block_update_preserves_surrounding_content() {
    let project = TestProject::new("agent-harness-update");
    project.write(
        "AGENTS.md",
        r"# User Notes

Keep this line.

<!-- BEGIN WORKFLOW OS AGENT HARNESS -->
old generated text
<!-- END WORKFLOW OS AGENT HARNESS -->

Keep this footer.
",
    );
    project.write(
        ".workflow-os/agent-harness-prompt.md",
        r"# Existing Prompt

<!-- BEGIN WORKFLOW OS AGENT HARNESS -->
old prompt
<!-- END WORKFLOW OS AGENT HARNESS -->
",
    );

    let output = workflow_os(&project, &["init-agent-harness", "--agent", "codex"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("updated_managed_agent_guidance: AGENTS.md"));
    assert!(stdout(&output).contains("created_or_updated: AGENTS.md"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains("Keep this line."));
    assert!(agents.contains("Keep this footer."));
    assert!(agents.contains("Codex"));
    assert!(!agents.contains("old generated text"));
}

#[test]
fn init_agent_harness_dry_run_writes_no_files_or_state() {
    let project = TestProject::new("agent-harness-dry-run");

    let output = workflow_os(&project, &["init-agent-harness", "--dry-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("dry_run: true"));
    assert!(!project.path().join("AGENTS.md").exists());
    assert!(!project.path().join(".workflow-os").exists());
}

#[test]
fn init_agent_harness_dry_run_preserves_unmanaged_agents_file() {
    let project = TestProject::new("agent-harness-dry-run-unmanaged");
    project.write(
        "AGENTS.md",
        "existing repo guidance with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-agent-harness", "--dry-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("dry_run: true"));
    assert!(stdout(&output).contains("would_preserve_unmanaged_agent_guidance: AGENTS.md"));
    assert!(stdout(&output).contains("would_append_managed_agent_guidance: AGENTS.md"));
    assert!(!stdout(&output).contains("secret-token-marker"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert_eq!(agents, "existing repo guidance with secret-token-marker");
    assert!(!project.path().join(".workflow-os").exists());
}

#[test]
fn init_agent_harness_is_scaffold_only_and_does_not_touch_runtime_state() {
    let project = TestProject::new("agent-harness-no-runtime");

    let output = workflow_os(&project, &["init-agent-harness"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!project.state_root().exists());
    assert!(!stdout(&output).contains("run_id:"));
    assert!(!stdout(&output).contains("approval_id:"));
    assert!(!stdout(&output).contains("status:"));
}

#[test]
fn init_agent_harness_rejects_invalid_agent_without_file_writes() {
    let project = TestProject::new("agent-harness-invalid-agent");

    let output = workflow_os(
        &project,
        &["init-agent-harness", "--agent", "secret-token-agent"],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("agent must be one of"));
    assert!(!stderr(&output).contains("secret-token-agent"));
    assert!(!project.path().join("AGENTS.md").exists());
}

#[test]
fn init_repo_governance_creates_valid_local_project() {
    let project = TestProject::new("repo-governance-create");

    let output = workflow_os(&project, &["init-repo-governance"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(project.path().join("workflow-os.yml").exists());
    assert!(project
        .path()
        .join("workflows")
        .join("first-run-governance.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("skills")
        .join("first-run-report.skill.yml")
        .exists());
    assert!(project
        .path()
        .join("policies")
        .join("default-governance.policy.yml")
        .exists());
    assert!(project
        .path()
        .join("tests")
        .join("first-run-governance.test.yml")
        .exists());
    assert!(project
        .path()
        .join(".workflow-os")
        .join("README.md")
        .exists());
    assert!(project.path().join("AGENTS.md").exists());
    assert!(project
        .path()
        .join(".workflow-os")
        .join("agent-harness-prompt.md")
        .exists());
    assert!(stdout(&output).contains("workflow-os validate"));
    assert!(stdout(&output).contains("workflow-os first-run"));
    assert!(stdout(&output)
        .lines()
        .any(|line| line == "next_step: workflow-os first-run --write-report-artifact"));
    assert!(stdout(&output).contains("local/first-run-governance"));
    assert!(stdout(&output).contains("authoritative_execution: enabled"));
    let manifest =
        fs::read_to_string(project.path().join("workflow-os.yml")).expect("manifest exists");
    assert!(manifest.contains(
        "governance:\n  authoritative_execution:\n    profile: observe_and_report\n    local_check_profile: workflow_os_project_validation"
    ));
    let workflow = fs::read_to_string(
        project
            .path()
            .join("workflows")
            .join("first-run-governance.workflow.yml"),
    )
    .expect("workflow exists");
    assert!(workflow.contains(
        "local_check_requirements:\n      - id: project-validation\n        command_id: local-check/workflow-os-validate"
    ));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains("engineering standard or contribution guide if one exists"));
    assert!(agents.contains(".workflow-os/README.md"));
    assert!(agents.contains(".workflow-os/agent-harness-prompt.md"));
    assert!(!agents.contains("docs/user-guide/agent-harness-quickstart.md"));
    assert!(project
        .path()
        .join(".workflow-os")
        .join("README.md")
        .is_file());
    assert!(project
        .path()
        .join(".workflow-os")
        .join("agent-harness-prompt.md")
        .is_file());
    assert!(!agents.contains("docs/ENGINEERING_STANDARD.md"));

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    assert!(stdout(&validate).contains("Project is valid."));
}

#[test]
fn init_repo_governance_positive_flag_preserves_closed_authoritative_execution() {
    let project = TestProject::new("repo-governance-authoritative");

    let output = workflow_os(
        &project,
        &["init-repo-governance", "--authoritative-governance"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("authoritative_execution: enabled"));
    assert!(out.contains("authoritative_execution_profile: observe_and_report"));
    assert!(
        out.contains("authoritative_execution_local_check_profile: workflow_os_project_validation")
    );
    let manifest =
        fs::read_to_string(project.path().join("workflow-os.yml")).expect("manifest exists");
    assert!(manifest.contains(
        "governance:\n  authoritative_execution:\n    profile: observe_and_report\n    local_check_profile: workflow_os_project_validation"
    ));
    let workflow = fs::read_to_string(
        project
            .path()
            .join("workflows")
            .join("first-run-governance.workflow.yml"),
    )
    .expect("workflow exists");
    assert!(workflow.contains(
        "local_check_requirements:\n      - id: project-validation\n        command_id: local-check/workflow-os-validate"
    ));
    assert!(workflow.contains("minimum_assurance: kernel_observed_local_process"));
    assert!(workflow.contains("exact_immutable_run_binding_required: true"));
    assert!(workflow.contains("network_maximum: disabled"));
    assert!(workflow.contains("side_effect_maximum: no_source_writes"));

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    assert!(stdout(&validate).contains("Project is valid."));

    let first_run = workflow_os(&project, &["first-run", "--verbose"]);
    assert!(first_run.status.success(), "{}", stderr(&first_run));
    let first_run_out = stdout(&first_run);
    assert!(first_run_out.contains("authoritative_execution: configured_for_eligible_runs"));
    assert!(first_run_out.contains("authoritative_execution_profile: observe_and_report"));
    assert!(first_run_out
        .contains("authoritative_execution_local_check_profile: workflow_os_project_validation"));
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_can_explicitly_select_legacy_scaffold() {
    let project = TestProject::new("repo-governance-legacy");

    let output = workflow_os(
        &project,
        &["init-repo-governance", "--no-authoritative-governance"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("authoritative_execution: disabled"));
    let manifest =
        fs::read_to_string(project.path().join("workflow-os.yml")).expect("manifest exists");
    assert!(!manifest.contains("authoritative_execution"));
    let workflow = fs::read_to_string(
        project
            .path()
            .join("workflows")
            .join("first-run-governance.workflow.yml"),
    )
    .expect("workflow exists");
    assert!(!workflow.contains("local_check_requirements"));

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    assert!(stdout(&validate).contains("Project is valid."));
    let first_run = workflow_os(&project, &["first-run"]);
    assert!(first_run.status.success(), "{}", stderr(&first_run));
    assert!(stdout(&first_run).contains("project_validation_path: not_configured"));
    let json = workflow_os(&project, &["--json", "first-run"]);
    assert!(json.status.success(), "{}", stderr(&json));
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).expect("legacy posture");
    assert_eq!(value["authoritative_execution"]["declared"], false);
    assert_eq!(value["authoritative_execution"]["supported"], false);
    assert_eq!(value["authoritative_execution"]["enforced"], false);
    assert!(value["authoritative_execution"]["enforcement_scope"].is_null());
    assert_eq!(
        value["authoritative_execution"]["local_check_ran_in_this_command"],
        false
    );
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_rejects_contradictory_posture_before_writing() {
    let project = TestProject::new("repo-governance-contradictory-posture");

    let output = workflow_os(
        &project,
        &[
            "init-repo-governance",
            "--authoritative-governance",
            "--no-authoritative-governance",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.init_repo_governance.authoritative_governance_conflict"));
    assert!(!project.path().join("workflow-os.yml").exists());
    assert!(!project.path().join("workflows").exists());
    assert!(!project.state_root().exists());
}

#[test]
#[allow(clippy::too_many_lines)]
fn init_repo_governance_authoritative_scaffold_runs_and_persists_report_artifact() {
    let project = TestProject::new("repo-governance-authoritative-run");
    let init = workflow_os(
        &project,
        &["init-repo-governance", "--authoritative-governance"],
    );
    assert!(init.status.success(), "{}", stderr(&init));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains(
        "automatic report artifact generation outside the explicit `workflow-os first-run --write-report-artifact` path"
    ));
    assert!(!agents.contains("\n- report artifact generation;"));

    let run = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "run",
            "local/first-run-governance",
        ],
    );

    assert!(run.status.success(), "{}", stderr(&run));
    assert!(stdout(&run).contains("status: WaitingForApproval"));
    assert!(!stderr(&run).contains("cli.authoritative_governance.check_profile_missing"));
    let run_id = run_id(&run);
    let governance_approval_id = approval_id(&run);

    let governance_approve = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &governance_approval_id,
            "--actor",
            "user/local-reviewer",
            "--reason",
            "reviewed-authoritative-first-run",
        ],
    );

    assert!(
        governance_approve.status.success(),
        "{}",
        stderr(&governance_approve)
    );
    assert!(stdout(&governance_approve).contains("decision: granted"));
    assert!(stdout(&governance_approve).contains("status: WaitingForApproval"));
    let workflow_approval_id = approval_id(&governance_approve);

    let workflow_approve = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &workflow_approval_id,
            "--actor",
            "user/local-reviewer",
            "--reason",
            "reviewed-first-run-workflow-step",
        ],
    );

    assert!(
        workflow_approve.status.success(),
        "{}",
        stderr(&workflow_approve)
    );
    assert!(stdout(&workflow_approve).contains("status: Completed"));
    let backend = LocalStateBackend::new(project.state_root()).expect("state backend");
    let run_id = WorkflowRunId::new(run_id).expect("run id");
    let presentations = backend
        .list_approval_presentation_records(&run_id)
        .expect("approval presentation records");
    assert_eq!(presentations.len(), 2);
    assert_ne!(
        presentations[0].requested_action(),
        presentations[1].requested_action()
    );
    assert!(presentations.iter().any(|record| record
        .requested_action()
        .contains("aggregate governance boundary")));
    assert!(presentations.iter().any(|record| record
        .requested_action()
        .contains("exact authored workflow step")));
    assert_eq!(
        backend
            .list_work_report_artifacts(&run_id)
            .expect("report artifacts")
            .len(),
        1
    );
    let artifact = backend
        .read_work_report_artifact(
            &run_id,
            &WorkReportId::new(format!("report/{run_id}")).expect("report id"),
        )
        .expect("report artifact read")
        .expect("report artifact persisted");
    let approvals = artifact
        .work_report()
        .sections()
        .iter()
        .find(|section| section.kind() == WorkReportSectionKind::Approvals)
        .expect("approvals section");
    assert!(approvals
        .summary()
        .is_some_and(|summary| summary.contains("2 approval requests and 2 grants")));
    assert!(artifact
        .work_report()
        .handoff_notes()
        .iter()
        .any(|note| note
            .summary()
            .contains(&format!("workflow-os inspect {run_id}"))));
    assert!(!artifact
        .work_report()
        .handoff_notes()
        .iter()
        .any(|note| note.summary().contains("workflow-os run")));
}

#[test]
fn init_repo_governance_legacy_generated_workflow_runs_to_approval_with_mock_skill() {
    let project = TestProject::new("repo-governance-run");
    let init = workflow_os(
        &project,
        &["init-repo-governance", "--no-authoritative-governance"],
    );
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "run",
            "local/first-run-governance",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("status: WaitingForApproval"));
    assert!(stdout(&output).contains("approval_id:"));
    let run_id = run_id(&output);
    let approval_id = approval_id(&output);
    let approve = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/local-reviewer",
            "--reason",
            "reviewed-first-run-governance",
        ],
    );
    assert!(approve.status.success(), "{}", stderr(&approve));
    assert!(stdout(&approve).contains("status: Completed"));
}

#[test]
fn init_repo_governance_dry_run_writes_no_project_files_or_state() {
    let project = TestProject::new("repo-governance-dry-run");

    let output = workflow_os(&project, &["init-repo-governance", "--dry-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("dry_run: true"));
    assert!(stdout(&output).contains("would_write: workflow-os.yml"));
    assert!(stdout(&output).contains("authoritative_execution: enabled"));
    assert!(!project.path().join("workflow-os.yml").exists());
    assert!(!project.path().join("workflows").exists());
    assert!(!project.path().join("skills").exists());
    assert!(!project.path().join("policies").exists());
    assert!(!project.path().join("tests").exists());
    assert!(!project.path().join("AGENTS.md").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_authoritative_dry_run_discloses_compatibility_selection_without_writing() {
    let project = TestProject::new("repo-governance-authoritative-dry-run");

    let output = workflow_os(
        &project,
        &[
            "init-repo-governance",
            "--authoritative-governance",
            "--dry-run",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("dry_run: true"));
    assert!(out.contains("would_write: workflow-os.yml"));
    assert!(out.contains("authoritative_execution: enabled"));
    assert!(out.contains("authoritative_execution_profile: observe_and_report"));
    assert!(
        out.contains("authoritative_execution_local_check_profile: workflow_os_project_validation")
    );
    assert!(!project.path().join("workflow-os.yml").exists());
    assert!(!project.path().join("workflows").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_rejects_unknown_option_without_writing() {
    let project = TestProject::new("repo-governance-unknown-option");

    let output = workflow_os(
        &project,
        &["init-repo-governance", "--authoritative-goverance"],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("unknown or unexpected option"));
    assert!(!project.path().join("workflow-os.yml").exists());
    assert!(!project.path().join("workflows").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_preserves_existing_agents_file_by_default() {
    let project = TestProject::new("repo-governance-existing-agents");
    project.write(
        "AGENTS.md",
        "repo-specific agent notes with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-repo-governance"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("preserved_unmanaged_agent_guidance: AGENTS.md"));
    assert!(stdout(&output).contains("appended_managed_agent_guidance: AGENTS.md"));
    assert!(!stdout(&output).contains("secret-token-marker"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(agents.contains("repo-specific agent notes with secret-token-marker"));
    assert!(agents.contains("Agent executes. Workflow OS governs."));
    assert_eq!(
        agents
            .matches("<!-- BEGIN WORKFLOW OS AGENT HARNESS -->")
            .count(),
        1
    );

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn init_repo_governance_dry_run_preserves_existing_agents_file() {
    let project = TestProject::new("repo-governance-dry-run-existing-agents");
    project.write(
        "AGENTS.md",
        "repo-specific agent notes with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-repo-governance", "--dry-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("would_preserve_unmanaged_agent_guidance: AGENTS.md"));
    assert!(stdout(&output).contains("would_append_managed_agent_guidance: AGENTS.md"));
    assert!(!stdout(&output).contains("secret-token-marker"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert_eq!(agents, "repo-specific agent notes with secret-token-marker");
    assert!(!project.path().join("workflow-os.yml").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn init_repo_governance_existing_project_file_fails_closed_without_leaking_content() {
    let project = TestProject::new("repo-governance-existing");
    project.write("workflow-os.yml", "secret-token-existing-manifest");

    let output = workflow_os(&project, &["init-repo-governance"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.init_repo_governance.file_exists"));
    assert!(stderr(&output).contains("workflow-os.yml already exists"));
    assert!(!stderr(&output).contains("secret-token-existing-manifest"));
    let manifest =
        fs::read_to_string(project.path().join("workflow-os.yml")).expect("manifest remains");
    assert_eq!(manifest, "secret-token-existing-manifest");
    assert!(!project.path().join("workflows").exists());
}

#[test]
fn init_repo_governance_force_replaces_existing_project_scaffold_targets() {
    let project = TestProject::new("repo-governance-force");
    project.write("workflow-os.yml", "old unmanaged manifest");

    let output = workflow_os(&project, &["init-repo-governance", "--force"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let manifest =
        fs::read_to_string(project.path().join("workflow-os.yml")).expect("manifest exists");
    assert!(manifest.contains("local/existing-repo"));
    assert!(!manifest.contains("old unmanaged manifest"));
    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn init_repo_governance_force_replaces_existing_agents_file_with_warning() {
    let project = TestProject::new("repo-governance-force-agents");
    project.write(
        "AGENTS.md",
        "repo-specific agent notes with secret-token-marker",
    );

    let output = workflow_os(&project, &["init-repo-governance", "--force"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("replaced_existing_agent_guidance: AGENTS.md"));
    assert!(!stdout(&output).contains("secret-token-marker"));
    assert!(!stderr(&output).contains("secret-token-marker"));
    let agents = fs::read_to_string(project.path().join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(!agents.contains("secret-token-marker"));
    assert!(agents.contains("Agent executes. Workflow OS governs."));
}

#[test]
fn first_run_after_repo_governance_outputs_report_ready_context() {
    let project = TestProject::new("first-run-report-ready");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("Workflow OS first-run summary"));
    assert!(out.contains("status: ready_for_review"));
    assert!(out
        .contains("what_happened: validated a bounded governance envelope without starting a run"));
    assert!(out.contains(
        "what_was_not_done: no workflow run, runtime state, artifacts, local checks, or external writes were created"
    ));
    assert!(out.contains("what_matters_now:"));
    assert!(
        out.contains("  - review the governance findings before treating the repo as configured")
    );
    assert!(out.contains("  - assign ownership, escalation, evidence, and validation obligations"));
    assert!(out.contains(
        "  - the mock first-run workflow is optional and demonstrates approval/audit mechanics only"
    ));
    assert!(out.lines().any(
        |line| line == "recommended_next_action: workflow-os first-run --write-report-artifact"
    ));
    assert!(out.contains("recommendation_next_actions:"));
    assert!(out.contains(
        "  - review_only: recommendations are not active workflows until authored and reviewed"
    ));
    assert!(out.contains("  - start_with: first_run.assign_ownership"));
    assert!(out.contains("  - workflow_candidate: first_run.repo_implementation"));
    assert!(out.contains("  - validation_candidate: first_run.evidence_check_requirements"));
    assert!(out.contains("  - safety_candidate: first_run.side_effect_posture"));
    assert!(out.contains("  - closure_candidate: first_run.report_handoff_obligations"));
    assert!(out.contains("authoring_command_guidance:"));
    assert!(out.contains(
        "  - inspect_recommendation: workflow-os first-run --recommendation first_run.repo_implementation"
    ));
    assert!(out.contains(
        "  - preview_authoring: workflow-os author workflow --from-recommendation first_run.repo_implementation --dry-run"
    ));
    assert!(out.contains("  - posture: review_only_non_mutating"));
    assert!(!out.contains("--output workflows/drafts"));
    assert!(!out.contains("author workflow promote"));
    assert!(out.contains("optional_approval_audit_demo: workflow-os --mock-all-local-skills run local/first-run-governance"));
    assert!(out.contains(
        "optional_demo_note: mock skill run demonstrates approval and event history; it is not additional repository analysis"
    ));
    assert!(
        out.contains("detail: run `workflow-os first-run --verbose` for the full posture matrix")
    );
    assert!(!out.contains("Detailed posture:"));
    assert!(!out.contains("section: work_performed"));
    assert!(!out.contains("proportional_governance_assessments:"));
    assert!(!out.contains("workflow_discovery_recommendations:"));
    assert!(!out.contains("run_id:"));
    assert!(!out.contains("approval_id:"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_printed_commands_distinguish_new_analysis_from_history() {
    let project = TestProject::new("first-run-repeat-guidance");
    project.write("package.json", r#"{"scripts":{"test":"node --test"}}"#);
    project.write(".github/workflows/ci.yml", "name: CI\n");
    let invoke = |args: &[&str]| {
        let output = workflow_os(&project, args);
        assert!(output.status.success(), "{}", stderr(&output));
        stdout(&output)
    };
    let field = |text: &str, prefix: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(prefix))
            .expect("first-run output contains the requested command or commitment")
            .to_owned()
    };
    let follow = |text: &str, prefix: &str| {
        invoke(&field(text, prefix).split_whitespace().collect::<Vec<_>>())
    };
    invoke(&["init-repo-governance"]);
    let first = follow(
        &invoke(&["first-run"]),
        "recommended_next_action: workflow-os ",
    );
    let history = follow(&first, "inspect: workflow-os ");
    assert!(history.contains("work_report_artifacts: 1"));
    for changed in [false, true] {
        if changed {
            fs::remove_file(project.path().join("package.json")).expect("remove test manifest");
        }
        let summary = invoke(&["first-run"]);
        assert!(summary.contains(if changed {
            "validation_candidate: first_run.github_actions_ci_evidence"
        } else {
            "validation_candidate: first_run.package_validation_obligations"
        }));
        let replay = follow(&first, "exact_retry: workflow-os ");
        assert!(replay.contains("route: existing_terminal"));
        assert!(replay.contains("report_artifact_posture: already_persisted"));
        assert!(replay.contains("historical run"));
        assert_eq!(
            field(&first, "analysis_commitment: "),
            field(&replay, "analysis_commitment: ")
        );
        let new_run = follow(&summary, "recommended_next_action: workflow-os ");
        assert_ne!(field(&first, "run_id: "), field(&new_run, "run_id: "));
        assert!(new_run.contains("report_artifact_posture: persisted"));
        if changed {
            assert_ne!(
                field(&first, "analysis_commitment: "),
                field(&new_run, "analysis_commitment: ")
            );
        }
        assert!(follow(&new_run, "inspect: workflow-os ").contains("work_report_artifacts: 1"));
        assert_eq!(follow(&first, "inspect: workflow-os "), history);
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn first_run_explicit_artifact_path_quietly_persists_and_replays_exactly() {
    let project = TestProject::new("first-run-governed-artifact");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run_id = "run-first-run-governed-artifact";

    let start = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(start.status.success(), "{}", stderr(&start));
    let start_out = stdout(&start);
    assert!(start_out.contains("mode: first_run_governed_report_artifact"));
    assert!(start_out.contains("status: completed"));
    assert!(start_out.contains("route: quiet_proceed"));
    assert!(start_out.contains(&format!("report_id: report/{run_id}")));
    assert!(start_out
        .lines()
        .any(|line| line == "review_recommendations: workflow-os first-run"));
    let example = start_out
        .lines()
        .find_map(|line| line.strip_prefix("review_example_recommendation: workflow-os "))
        .expect("direct recommendation command");
    let detail = workflow_os(&project, &example.split_whitespace().collect::<Vec<_>>());
    assert!(detail.status.success(), "{}", stderr(&detail));
    assert!(stdout(&detail).contains("id: first_run.repo_implementation"));
    assert!(stdout(&detail).contains("review_posture: review_only_not_active_workflow"));
    assert!(!stdout(&detail).contains("--write-report-artifact"));
    assert!(!start_out.contains("approval_handoff_required: true"));

    let backend = LocalStateBackend::new(project.state_root()).expect("state backend");
    let completed = backend
        .rehydrate_run(&WorkflowRunId::new(run_id).expect("run id"))
        .expect("completed run rehydrates");
    assert_eq!(completed.snapshot.status, WorkflowRunStatus::Completed);
    assert_eq!(completed.snapshot.approval_requests.len(), 0);
    assert!(!completed.events.iter().any(|event| matches!(
        event.kind,
        workflow_core::WorkflowRunEventKind::ApprovalRequested(..)
            | workflow_core::WorkflowRunEventKind::ApprovalGranted(..)
    )));
    assert_eq!(
        backend
            .list_approval_presentation_records(&WorkflowRunId::new(run_id).expect("run id"))
            .expect("presentation records")
            .len(),
        0
    );

    let artifact = backend
        .read_work_report_artifact(
            &WorkflowRunId::new(run_id).expect("run id"),
            &WorkReportId::new(format!("report/{run_id}")).expect("report id"),
        )
        .expect("artifact read")
        .expect("artifact persisted");
    assert_eq!(artifact.report_id().as_str(), format!("report/{run_id}"));
    let handoff = artifact
        .work_report()
        .sections()
        .iter()
        .find(|section| section.kind() == WorkReportSectionKind::OperatorHandoffNotes)
        .expect("operator handoff section");
    assert!(handoff
        .summary()
        .is_some_and(|summary| summary.contains(&format!("workflow-os inspect {run_id}"))));
    assert!(!handoff
        .summary()
        .is_some_and(|summary| summary.contains("workflow-os run")));
    let local_check_reference = artifact
        .work_report()
        .sections()
        .iter()
        .flat_map(workflow_core::WorkReportSection::citations)
        .find_map(|citation| match citation.target() {
            WorkReportCitationTarget::LocalCheckResult { reference } => {
                Some(reference.as_str().to_owned())
            }
            _ => None,
        })
        .expect("local check reference is cited");
    let local_check_citation = artifact
        .work_report()
        .sections()
        .iter()
        .flat_map(workflow_core::WorkReportSection::citations)
        .find(|citation| {
            matches!(
                citation.target(),
                WorkReportCitationTarget::LocalCheckResult { .. }
            )
        })
        .expect("local check citation");
    assert!(local_check_citation.summary().is_some_and(|summary| {
        summary.contains("producer=operator_selected_content_bound")
            && summary.contains("execution=trusted_host_observed")
            && summary.contains("attestation=unattested")
            && summary.contains("external_verifiability=unavailable")
    }));

    let inspect = workflow_os(&project, &["inspect", run_id]);
    assert!(inspect.status.success(), "{}", stderr(&inspect));
    assert!(
        stdout(&inspect).contains("citations=1 missing_citations=0 local_check_citations=1"),
        "{}",
        stdout(&inspect)
    );
    assert!(
        stdout(&inspect)
            .contains("body_commitment_read_posture=verified_persisted_envelope_anchor"),
        "{}",
        stdout(&inspect)
    );
    assert!(
        stdout(&inspect).contains(&format!("local_check_reference={local_check_reference}")),
        "{}",
        stdout(&inspect)
    );
    assert!(stdout(&inspect).contains("local_check_evidence_assurance: 1"));
    assert!(stdout(&inspect).contains("producer=operator_selected_content_bound"));
    assert!(stdout(&inspect).contains("attestation=unattested"));
    let inspect_json_output = workflow_os(&project, &["--json", "inspect", run_id]);
    assert!(
        inspect_json_output.status.success(),
        "{}",
        stderr(&inspect_json_output)
    );
    let inspect_json: serde_json::Value =
        serde_json::from_str(stdout(&inspect_json_output).trim()).expect("inspect JSON parses");
    let projected_artifact = &inspect_json["work_report_artifacts"][0];
    assert_eq!(projected_artifact["citation_count"], 1);
    assert_eq!(projected_artifact["missing_citation_count"], 0);
    assert_eq!(projected_artifact["local_check_citation_count"], 1);
    assert_eq!(
        projected_artifact["body_commitment_read_posture"],
        "verified_persisted_envelope_anchor"
    );
    assert_eq!(
        projected_artifact["local_check_references"][0],
        local_check_reference
    );
    let assurance = &inspect_json["local_check_evidence_assurance"][0];
    assert_eq!(assurance["producer"], "operator_selected_content_bound");
    assert_eq!(assurance["execution"], "trusted_host_observed");
    assert_eq!(assurance["attestation"], "unattested");
    assert_eq!(assurance["external_verifiability"], "unavailable");
    assert!(assurance["projection_fingerprint"].as_str().is_some());

    let retry = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(retry.status.success(), "{}", stderr(&retry));
    assert!(stdout(&retry).contains("report_artifact_posture: already_persisted"));
    assert!(stdout(&retry)
        .lines()
        .any(|line| line == "review_recommendations: workflow-os first-run"));
    assert!(stdout(&retry).lines().any(|line| line
        .strip_prefix("review_example_recommendation: workflow-os ")
        == Some(example)));

    let json_retry = workflow_os(
        &project,
        &[
            "--json",
            "first-run",
            "--write-report-artifact",
            "--run-id",
            run_id,
        ],
    );
    assert!(json_retry.status.success(), "{}", stderr(&json_retry));
    let json: serde_json::Value =
        serde_json::from_str(stdout(&json_retry).trim()).expect("bounded JSON output");
    assert_eq!(json["mode"], "first_run_governed_report_artifact");
    assert_eq!(json["status"], "completed");
    assert_eq!(json["report_artifact_posture"], "already_persisted");
    assert!(json.get("review_recommendations").is_none());
    assert!(json.get("review_example_recommendation").is_none());
    assert!(json.get("report_body").is_none());
    assert!(json.get("sections").is_none());

    let artifact_path = first_json_file_under(&project.state_root().join("work_reports"))
        .expect("artifact file exists");
    fs::remove_file(&artifact_path).expect("controlled crash-gap artifact removal");
    let recovered = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(recovered.status.success(), "{}", stderr(&recovered));
    assert!(stdout(&recovered).contains("report_artifact_posture: persisted"));
    let recovered_artifact = backend
        .read_work_report_artifact(
            &WorkflowRunId::new(run_id).expect("run id"),
            &WorkReportId::new(format!("report/{run_id}")).expect("report id"),
        )
        .expect("recovered artifact read")
        .expect("recovered artifact persisted");
    let validation = recovered_artifact
        .work_report()
        .sections()
        .iter()
        .find(|section| section.kind() == WorkReportSectionKind::ValidationAndQualityChecks)
        .expect("validation section");
    assert!(validation.citations().iter().any(|citation| {
        citation.citation_kind() == WorkReportCitationKind::LocalCheckResult
            && matches!(
                citation.target(),
                WorkReportCitationTarget::LocalCheckResult { .. }
            )
    }));

    let recovered_artifact_path = first_json_file_under(&project.state_root().join("work_reports"))
        .expect("recovered artifact exists");
    fs::remove_file(recovered_artifact_path).expect("second controlled crash-gap removal");
    project.write("package.json", r#"{"scripts":{"build":"tsc"}}"#);
    let drifted_recovery = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(!drifted_recovery.status.success());
    assert!(stderr(&drifted_recovery)
        .contains("cli.first_run.artifact.terminal_artifact_recovery_drift"));
}

#[test]
fn inspect_rejects_tampered_local_check_assurance_before_projection() {
    let project = TestProject::new("first-run-assurance-tamper");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run_id = "run-first-run-assurance-tamper";
    let first = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(first.status.success(), "{}", stderr(&first));

    let assurance_root = project
        .state_root()
        .join("immutable-run-bundles")
        .join("local-check-evidence-assurance-projections");
    let run_directory = fs::read_dir(&assurance_root)
        .expect("assurance root")
        .next()
        .expect("assurance run directory")
        .expect("assurance run directory entry")
        .path();
    let projection_path = fs::read_dir(run_directory)
        .expect("assurance run directory")
        .next()
        .expect("assurance projection")
        .expect("assurance projection entry")
        .path();
    let original = fs::read_to_string(&projection_path).expect("assurance projection reads");
    let tampered = original.replace("\"unattested\"", "\"kernel_accepted_local_process\"");
    assert_ne!(tampered, original);
    fs::write(&projection_path, tampered).expect("tampered projection writes");

    for args in [vec!["inspect", run_id], vec!["--json", "inspect", run_id]] {
        let inspect = workflow_os(&project, &args);
        assert!(!inspect.status.success());
        assert!(
            stderr(&inspect).contains("immutable_run_bundle_store.invalid_record"),
            "{}",
            stderr(&inspect)
        );
        assert!(!stdout(&inspect).contains("local_check_evidence_assurance"));
    }
}

#[test]
fn inspect_rejects_substituted_work_report_before_human_or_json_projection() {
    let project = TestProject::new("inspect-report-body-substitution");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run_id = "run-inspect-report-body-substitution";
    let create = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(create.status.success(), "{}", stderr(&create));

    let artifact_path = first_json_file_under(&project.state_root().join("work_reports"))
        .expect("artifact file exists");
    let mut artifact: serde_json::Value =
        serde_json::from_slice(&fs::read(&artifact_path).expect("artifact file is readable"))
            .expect("artifact JSON parses");
    artifact["work_report"]["sections"][0]["summary"] =
        serde_json::json!("substituted inspect summary sk-inspect-secret");
    fs::write(
        &artifact_path,
        serde_json::to_vec(&artifact).expect("substituted artifact serializes"),
    )
    .expect("substituted artifact is written");

    for args in [vec!["inspect", run_id], vec!["--json", "inspect", run_id]] {
        let inspect = workflow_os(&project, &args);
        assert!(!inspect.status.success());
        assert!(stderr(&inspect).contains("work_report_artifact.read.corrupt"));
        assert!(!stdout(&inspect).contains("substituted inspect summary"));
        assert!(!stderr(&inspect).contains("substituted inspect summary"));
        assert!(!stdout(&inspect).contains("sk-inspect-secret"));
        assert!(!stderr(&inspect).contains("sk-inspect-secret"));
        assert!(!stdout(&inspect).contains("work_report_artifacts"));
    }
}

#[test]
fn inspect_and_terminal_replay_reject_valid_work_report_from_another_run_slot() {
    let project = TestProject::new("inspect-report-location-substitution");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run_a = "run-inspect-location-a";
    let run_b = "run-inspect-location-b";
    for run_id in [run_a, run_b] {
        let create = workflow_os(
            &project,
            &["first-run", "--write-report-artifact", "--run-id", run_id],
        );
        assert!(create.status.success(), "{}", stderr(&create));
    }
    let artifact_root = project.state_root().join("work_reports");
    let artifact_path = |run_id: &str| {
        artifact_root
            .join(encode_key(run_id))
            .join(format!("{}.json", encode_key(&format!("report/{run_id}"))))
    };
    fs::copy(artifact_path(run_b), artifact_path(run_a))
        .expect("valid run B artifact replaces run A physical slot");

    for args in [vec!["inspect", run_a], vec!["--json", "inspect", run_a]] {
        let inspect = workflow_os(&project, &args);
        assert!(!inspect.status.success());
        assert!(stderr(&inspect).contains("work_report_artifact.read.location_mismatch"));
        assert!(!stdout(&inspect).contains(run_b));
        assert!(!stderr(&inspect).contains(run_b));
        assert!(!stdout(&inspect).contains("work_report_artifacts"));
    }

    let replay = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_a],
    );
    assert!(!replay.status.success());
    assert!(!stdout(&replay).contains("already_persisted"));
    assert!(!stdout(&replay).contains(run_b));
    assert!(!stderr(&replay).contains(run_b));
}

#[test]
fn inspect_projects_legacy_work_report_as_explicitly_unverified() {
    let project = TestProject::new("inspect-report-legacy-unverified");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run_id = "run-inspect-report-legacy-unverified";
    let create = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run_id],
    );
    assert!(create.status.success(), "{}", stderr(&create));

    let artifact_path = first_json_file_under(&project.state_root().join("work_reports"))
        .expect("artifact file exists");
    let mut artifact: serde_json::Value =
        serde_json::from_slice(&fs::read(&artifact_path).expect("artifact file is readable"))
            .expect("artifact JSON parses");
    artifact["metadata"]
        .as_object_mut()
        .expect("metadata object")
        .remove("body_commitment");
    fs::write(
        &artifact_path,
        serde_json::to_vec(&artifact).expect("legacy artifact serializes"),
    )
    .expect("legacy artifact is written");

    let inspect = workflow_os(&project, &["inspect", run_id]);
    assert!(inspect.status.success(), "{}", stderr(&inspect));
    assert!(stdout(&inspect).contains("body_commitment_read_posture=legacy_unverified"));

    let inspect_json = workflow_os(&project, &["--json", "inspect", run_id]);
    assert!(inspect_json.status.success(), "{}", stderr(&inspect_json));
    let value: serde_json::Value =
        serde_json::from_str(stdout(&inspect_json).trim()).expect("inspect JSON parses");
    assert_eq!(
        value["work_report_artifacts"][0]["body_commitment_read_posture"],
        "legacy_unverified"
    );
}

#[test]
fn first_run_artifact_requires_and_additively_installs_complete_contract() {
    let project = TestProject::new("first-run-artifact-additive-upgrade");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    for relative in [
        "workflows/first-run-report-artifact.workflow.yml",
        "skills/first-run-report-artifact.skill.yml",
        "policies/observe-and-report.policy.yml",
        "tests/first-run-report-artifact.test.yml",
    ] {
        fs::remove_file(project.path().join(relative)).expect("new contract file removed");
    }

    let missing = workflow_os(&project, &["first-run", "--write-report-artifact"]);
    assert!(!missing.status.success());
    assert!(stderr(&missing).contains("cli.first_run.artifact.contract_upgrade_required"));
    assert!(stderr(&missing).contains("workflow-os init-repo-governance"));
    assert!(!project.state_root().exists());

    let upgrade = workflow_os(&project, &["init-repo-governance"]);
    assert!(upgrade.status.success(), "{}", stderr(&upgrade));
    assert!(project
        .path()
        .join("workflows/first-run-report-artifact.workflow.yml")
        .exists());
    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
    let artifact = workflow_os(&project, &["first-run", "--write-report-artifact"]);
    assert!(artifact.status.success(), "{}", stderr(&artifact));
    assert!(stdout(&artifact).contains("route: quiet_proceed"));
}

#[test]
fn first_run_artifact_rejects_mock_mode_and_customized_generated_contract() {
    let project = TestProject::new("first-run-artifact-contract");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let mock = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "first-run",
            "--write-report-artifact",
        ],
    );
    assert!(!mock.status.success());
    assert!(stderr(&mock).contains("cli.first_run.artifact.mock_mode_rejected"));
    assert!(!project.state_root().exists());

    let legacy = TestProject::new("first-run-artifact-legacy-contract");
    let legacy_init = workflow_os(
        &legacy,
        &["init-repo-governance", "--no-authoritative-governance"],
    );
    assert!(legacy_init.status.success(), "{}", stderr(&legacy_init));
    let legacy_artifact = workflow_os(&legacy, &["first-run", "--write-report-artifact"]);
    assert!(!legacy_artifact.status.success());
    assert!(stderr(&legacy_artifact).contains("cli.first_run.artifact.unsupported_contract"));
    assert!(!legacy.state_root().exists());

    let workflow_path = project
        .path()
        .join("workflows/first-run-report-artifact.workflow.yml");
    let source = fs::read_to_string(&workflow_path).expect("workflow source");
    fs::write(
        workflow_path,
        source.replace(
            "display_name: First-Run Governed Report Artifact",
            "display_name: Customized First-Run Governed Report Artifact",
        ),
    )
    .expect("customized workflow write");
    let customized = workflow_os(&project, &["first-run", "--write-report-artifact"]);
    assert!(!customized.status.success());
    assert!(stderr(&customized).contains("cli.first_run.artifact.unsupported_contract"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_verbose_outputs_full_posture_matrix() {
    let project = TestProject::new("first-run-verbose-report-ready");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("Workflow OS first-run summary"));
    assert!(out.contains("what_matters_now:"));
    assert!(out.contains("Detailed posture:"));
    assert!(out.contains("first_run_report_ready: true"));
    assert!(out.contains("mode: report_ready_context"));
    assert!(out.contains("validation: passed"));
    assert!(out.contains("scaffold: present"));
    assert!(out.contains("sections: 11"));
    assert!(out.contains("section: work_performed"));
    assert!(out.contains("section: evidence_considered"));
    assert!(out.contains("section: operator_handoff_notes"));
    assert!(out.contains("evidence: not_available"));
    assert!(out.contains("checks: skipped"));
    assert!(out.contains("side_effects: none_skipped_unsupported"));
    assert!(out.contains("governance_profile: observe_and_report"));
    assert!(out.contains("profile_posture: disclosed_not_enforced"));
    assert!(out.contains("proportional_governance_assessments: 2"));
    assert!(out.contains(
        "proportional_governance_posture: review_only_assessed_not_enforced_not_persisted"
    ));
    assert!(out.contains("proportional_governance_assessment: workflow=local/first-run-governance step=first-run-report execution=require_approval disclosure=visible completeness=incomplete unknown_facts=[authority,evidence_and_checks]"));
    assert!(out.contains("algorithm=workflow-os/proportional-governance-workload-assessment/v1"));
    assert!(out.contains("input_fingerprint="));
    assert!(out.contains("ownership: placeholder"));
    assert!(out.contains("escalation: placeholder"));
    assert!(out.contains("approvals: configured"));
    assert!(out.contains("policy_gates: declared_not_evaluated"));
    assert!(out.contains("field_evidence: not_available"));
    assert!(out.contains("field_checks: skipped"));
    assert!(out.contains("field_side_effects: none_skipped_unsupported"));
    assert!(out.contains("audit_observability: declared_runtime_after_run"));
    assert!(out.contains("triggers_declared_not_background_executed"));
    assert!(out.contains("state_model_advisory"));
    assert!(out.contains("tests_declared_not_automatically_executed"));
    assert!(out.contains("workflow_recommendations_review_only"));
    assert!(out.contains("ownership_escalation_check: warnings"));
    assert!(out.contains("ownership_escalation_findings:"));
    assert!(out.contains("ownership_missing_owner: 0"));
    assert!(out.contains("ownership_placeholder_owner: 4"));
    assert!(out.contains("escalation_missing_contact: 0"));
    assert!(out.contains("escalation_placeholder_contact: 4"));
    assert!(out.contains("ownership_escalation_finding: target=workflow#1 code=ownership.placeholder_owner severity=warning"));
    assert!(out.contains("ownership_escalation_finding: target=skill#1 code=escalation.placeholder_contact severity=warning"));
    assert!(out.contains("spec_field_coverage_check: warnings"));
    assert!(out.contains("spec_field_coverage_enforced:"));
    assert!(out.contains("spec_field_coverage_validated:"));
    assert!(out.contains("spec_field_coverage_disclosed:"));
    assert!(out.contains("spec_field_coverage_advisory:"));
    assert!(out.contains("spec_field_coverage_deferred:"));
    assert!(out.contains("spec_field_coverage_item: surface=workflow field=triggers posture=validated_deferred_execution code=spec_field.triggers.not_background_executed"));
    assert!(out.contains("spec_field_coverage_item: surface=workflow field=state_model posture=advisory code=spec_field.workflow.state_model_advisory"));
    assert!(out.contains("spec_field_coverage_item: surface=skill field=capabilities_adapters posture=validated_writes_deferred code=spec_field.skill.capabilities_adapters_writes_deferred"));
    assert!(out.contains("spec_field_coverage_item: surface=test field=assertions posture=validated_deferred_execution code=spec_field.tests.not_automatically_executed"));
    assert!(out.contains("workflow_discovery_recommendations: 7"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.repo_implementation kind=create_workflow target=project#1 status=review_only summary=repo_implementation_workflow"));
    assert!(out.contains("next_action=review_and_author_workflow_spec"));
    assert!(out.contains("coverage=spec_field.workflow.steps_enforced_supported_local_paths|spec_field.workflow.policy_requirements_enforced_supported_local_paths|spec_field.workflow.audit_observability_disclosed"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.assign_ownership kind=assign_ownership target=project#1 status=needs_human_review summary=assign_workflow_stewardship"));
    assert!(out.contains("next_action=replace_placeholder_owner_and_escalation"));
    assert!(out.contains(
        "ownership=authority.owner_context_required|escalation.placeholder_contact|ownership.placeholder_owner"
    ));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.evidence_check_requirements kind=add_evidence_check_requirements"));
    assert!(out.contains("next_action=define_evidence_and_validation_obligations"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.side_effect_posture kind=add_side_effect_posture"));
    assert!(out.contains("next_action=define_side_effect_posture_before_writes"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.report_handoff_obligations kind=add_report_handoff_obligations"));
    assert!(out.contains("next_action=define_report_and_handoff_obligations"));
    assert!(out.contains("recommendation_next_actions:"));
    assert!(out.contains("authoring_command_guidance:"));
    assert!(out.contains("formalize a repo implementation workflow"));
    assert!(out.contains("workflow-os --mock-all-local-skills run local/first-run-governance"));
    assert!(!out.contains("run_id:"));
    assert!(!out.contains("approval_id:"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_json_is_bounded_and_report_ready() {
    let project = TestProject::new("first-run-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["--json", "first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""first_run_report_ready":true"#));
    assert!(out.contains(r#""mode":"report_ready_context""#));
    assert!(out.contains(r#""sections":["work_performed""#));
    assert!(out.contains(r#""side_effects":"none_skipped_unsupported""#));
    assert!(out.contains(r#""governance_profile":"observe_and_report""#));
    assert!(out.contains(r#""profile_posture":"disclosed_not_enforced""#));
    assert!(
        out.contains(r#""proportional_governance_assessments":{"status":"review_only","count":2"#)
    );
    assert!(out.contains(r#""workflow_id":"local/first-run-governance","step_id":"first-run-report","execution":"require_approval","disclosure":"visible","completeness":"incomplete","unknown_facts":["authority","evidence_and_checks"]"#));
    assert!(out.contains(r#""decision_posture":"assessed_not_enforced""#));
    assert!(out.contains(r#""persistence_posture":"not_persisted""#));
    assert!(out.contains(r#""ownership":"placeholder""#));
    assert!(out.contains(r#""escalation":"placeholder""#));
    assert!(out.contains(r#""approvals":"configured""#));
    assert!(out.contains(r#""policy_gates":"declared_not_evaluated""#));
    assert!(out.contains(r#""deferred_fields":["triggers_declared_not_background_executed""#));
    assert!(out.contains(r#""ownership_escalation_check":{"status":"warnings""#));
    assert!(out.contains(r#""placeholder_owner":4"#));
    assert!(out.contains(r#""placeholder_escalation":4"#));
    assert!(out.contains(r#""code":"ownership.placeholder_owner""#));
    assert!(out.contains(r#""spec_field_coverage_check":{"status":"warnings""#));
    assert!(out.contains(r#""surface":"workflow","field":"triggers","category":"validated","posture":"validated_deferred_execution","code":"spec_field.triggers.not_background_executed""#));
    assert!(out.contains(r#""surface":"test","field":"assertions","category":"deferred","posture":"validated_deferred_execution","code":"spec_field.tests.not_automatically_executed""#));
    assert!(
        out.contains(r#""workflow_discovery_recommendations":{"status":"review_only","count":7"#)
    );
    assert!(out.contains(r#""id":"first_run.repo_implementation","kind":"create_workflow""#));
    assert!(out.contains(r#""summary":"repo_implementation_workflow""#));
    assert!(out.contains(r#""rationale_codes":["first_run.report_ready_context","governed_work_pattern.implementation_boundary"]"#));
    assert!(out.contains(r#""coverage_codes":["spec_field.workflow.steps_enforced_supported_local_paths","spec_field.workflow.policy_requirements_enforced_supported_local_paths","spec_field.workflow.audit_observability_disclosed"]"#));
    assert!(out.contains(r#""next_action":"review_and_author_workflow_spec""#));
    assert!(out.contains(r#""id":"first_run.assign_ownership","kind":"assign_ownership""#));
    assert!(out.contains(r#""status":"needs_human_review""#));
    assert!(out.contains(r#""ownership_issue_codes":["authority.owner_context_required","escalation.placeholder_contact","ownership.placeholder_owner"]"#));
    assert!(out.contains(r#""next_action":"replace_placeholder_owner_and_escalation""#));
    assert!(out.contains(r#""recommendation_next_actions":["review_only: recommendations are not active workflows until authored and reviewed","start_with: first_run.assign_ownership","workflow_candidate: first_run.repo_implementation","validation_candidate: first_run.evidence_check_requirements","safety_candidate: first_run.side_effect_posture","closure_candidate: first_run.report_handoff_obligations"]"#));
    assert!(!out.contains("local-maintainer"));
    assert!(!out.contains("local-maintainers"));
    assert!(!out.contains("run_id"));
    assert!(!out.contains("approval_id"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_recommendation_detail_is_bounded_and_review_only() {
    let project = TestProject::new("first-run-recommendation-detail");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "first-run",
            "--recommendation",
            "first_run.repo_implementation",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("Workflow OS first-run recommendation detail"));
    assert!(out.contains("id: first_run.repo_implementation"));
    assert!(out.contains("kind: create_workflow"));
    assert!(out.contains("target: project#1"));
    assert!(out.contains("status: review_only"));
    assert!(out.contains("review_posture: review_only_not_active_workflow"));
    assert!(out.contains("summary: repo_implementation_workflow"));
    assert!(out.contains(
        "rationale: first_run.report_ready_context|governed_work_pattern.implementation_boundary"
    ));
    assert!(out.contains("metadata_signals: none"));
    assert!(out.contains("next_action: review_and_author_workflow_spec"));
    assert!(out.contains("draft_proposal_status: inactive_review_required"));
    assert!(out.contains("draft_proposal_kind: workflow_draft_proposal"));
    assert!(out.contains("proposed_lifecycle_status: draft"));
    assert!(out.contains("required_authoring_decisions: choose_workflow_id|assign_owner|assign_escalation_contact|define_step_boundaries|define_policy_gates|define_evidence_and_check_obligations|define_side_effect_posture|define_report_handoff_posture"));
    assert!(out.contains("draft_non_goals: no_file_written|no_workflow_registered|no_command_executed|no_provider_call|no_runtime_state_created|no_active_workflow_created"));
    assert!(out.contains("author_and_review_workflow_spec_with_owner_policy_evidence_checks_side_effects_and_report_posture"));
    assert!(out.contains(
        "what_workflow_os_did_not_do: no_workflow_generated_no_file_written_no_command_executed"
    ));
    assert!(out.contains("privacy_boundary: bounded_codes_only_no_raw_payloads"));
    assert!(!out.contains("Workflow OS first-run summary"));
    assert!(!out.contains("workflow_discovery_recommendations:"));
    assert!(!out.contains("run_id:"));
    assert!(!out.contains("approval_id:"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_recommendation_detail_uses_safe_metadata_codes_only() {
    let project = TestProject::new("first-run-recommendation-detail-package");
    project.write(
        "package.json",
        r#"{
  "scripts": {
    "test": "node test.js --token=secret-detail-script-token"
  },
  "devDependencies": {
    "typescript": "5.0.0",
    "secret-detail-dependency": "1.0.0"
  }
}"#,
    );
    project.write("tsconfig.json", "{}");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "first-run",
            "--recommendation",
            "first_run.typescript_implementation",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("id: first_run.typescript_implementation"));
    assert!(out.contains(
        "metadata_signals: repo_metadata.package_json_present|repo_metadata.typescript_detected"
    ));
    assert!(out.contains("next_action: review_and_author_workflow_spec"));
    assert!(!out.contains("secret-detail-script-token"));
    assert!(!out.contains("secret-detail-dependency"));
    assert!(!out.contains("node test.js"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_recommendation_detail_json_is_bounded() {
    let project = TestProject::new("first-run-recommendation-detail-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "--json",
            "first-run",
            "--recommendation",
            "first_run.assign_ownership",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""first_run_recommendation_detail":{"id":"first_run.assign_ownership""#));
    assert!(out.contains(r#""kind":"assign_ownership""#));
    assert!(out.contains(r#""status":"needs_human_review""#));
    assert!(out.contains(r#""review_posture":"review_only_not_active_workflow""#));
    assert!(out.contains(r#""metadata_signals":[]"#));
    assert!(out.contains(r#""ownership_issue_codes":["authority.owner_context_required","escalation.placeholder_contact","ownership.placeholder_owner"]"#));
    assert!(out.contains(r#""next_action":"replace_placeholder_owner_and_escalation""#));
    assert!(out.contains(r#""draft_proposal":{"source_recommendation_id":"first_run.assign_ownership","status":"inactive_review_required""#));
    assert!(out.contains(r#""proposal_kind":"ownership_update_proposal""#));
    assert!(out.contains(r#""required_authoring_decisions":["assign_owner","assign_escalation_contact","define_authority_context","review_local_vs_enterprise_stewardship"]"#));
    assert!(out.contains(
        r#""what_workflow_os_did_not_do":"no_rbac_no_idp_no_paging_no_escalation_notification""#
    ));
    assert!(!out.contains("local-maintainer"));
    assert!(!out.contains("run_id"));
    assert!(!out.contains("approval_id"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_unknown_recommendation_id_fails_closed_without_state() {
    let project = TestProject::new("first-run-recommendation-detail-missing");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "first-run",
            "--recommendation",
            "first_run.not_a_recommendation",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.first_run.recommendation_not_found"));
    assert!(!stderr(&output).contains("first_run.not_a_recommendation"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_requires_dry_run() {
    let project = TestProject::new("author-workflow-requires-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.dry_run_required"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_requires_recommendation() {
    let project = TestProject::new("author-workflow-requires-recommendation");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["author", "workflow", "--dry-run"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.recommendation_required"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_preview_is_bounded_and_non_mutating() {
    let project = TestProject::new("author-workflow-dry-run-preview");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--dry-run",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("Workflow OS governed workflow authoring dry-run"));
    assert!(out.contains("mode: author_workflow_dry_run"));
    assert!(out.contains("status: preview_only"));
    assert!(out.contains("source_recommendation_id: first_run.repo_implementation"));
    assert!(out.contains("source_recommendation_kind: create_workflow"));
    assert!(out.contains("draft_proposal_status: inactive_review_required"));
    assert!(out.contains("draft_proposal_kind: workflow_draft_proposal"));
    assert!(out.contains("proposed_lifecycle_status: draft"));
    assert!(out.contains("proposed_purpose_code: repo_implementation_workflow"));
    assert!(out.contains("required_authoring_decisions: choose_workflow_id|assign_owner|assign_escalation_contact|define_step_boundaries|define_policy_gates|define_evidence_and_check_obligations|define_side_effect_posture|define_report_handoff_posture"));
    assert!(out.contains(
        "missing_required_fields: workflow_id|owner|escalation|steps|policy_gates|evidence_checks|side_effects|report_handoff"
    ));
    assert!(out.contains("no_files_written: true"));
    assert!(out.contains("no_workflow_registered: true"));
    assert!(out.contains("no_commands_executed: true"));
    assert!(out.contains("no_providers_called: true"));
    assert!(out.contains("no_runtime_state_created: true"));
    assert!(out.contains("privacy_boundary: bounded_codes_only_no_raw_payloads"));
    assert!(out.contains("next_action: review_this_preview_fill_required_authoring_decisions_then_validate_before_promotion"));
    assert!(!out.contains("run_id:"));
    assert!(!out.contains("approval_id:"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_json_is_bounded() {
    let project = TestProject::new("author-workflow-dry-run-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.assign_ownership",
            "--dry-run",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""author_workflow_dry_run":{"schema_version":"workflowos.dev/v0""#));
    assert!(out.contains(r#""mode":"author_workflow_dry_run""#));
    assert!(out.contains(r#""status":"preview_only""#));
    assert!(out.contains(r#""source_recommendation_id":"first_run.assign_ownership""#));
    assert!(out.contains(r#""source_recommendation_kind":"assign_ownership""#));
    assert!(out.contains(r#""draft_proposal_status":"inactive_review_required""#));
    assert!(out.contains(r#""draft_proposal_kind":"ownership_update_proposal""#));
    assert!(out.contains(r#""required_authoring_decisions":["assign_owner","assign_escalation_contact","define_authority_context","review_local_vs_enterprise_stewardship"]"#));
    assert!(out.contains(r#""files_written":false"#));
    assert!(out.contains(r#""workflow_registered":false"#));
    assert!(out.contains(r#""commands_executed":false"#));
    assert!(out.contains(r#""providers_called":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("local-maintainer"));
    assert!(!out.contains("run_id"));
    assert!(!out.contains("approval_id"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_unknown_recommendation_fails_closed_without_leakage() {
    let project = TestProject::new("author-workflow-unknown-recommendation");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.not_a_recommendation",
            "--dry-run",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.recommendation_not_found"));
    assert!(!stderr(&output).contains("first_run.not_a_recommendation"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_dry_run_rejects_secret_like_recommendation_without_leakage() {
    let project = TestProject::new("author-workflow-secret-like-recommendation");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.secret-token-authoring",
            "--dry-run",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.unsafe_payload_rejected"));
    assert!(!stderr(&output).contains("secret-token-authoring"));
    assert!(!project.state_root().exists());
}

#[test]
#[allow(clippy::too_many_lines)]
fn first_run_authoring_handoff_connects_inactive_draft_to_catalog_review() {
    let project = TestProject::new("cold-authoring-handoff");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let first = workflow_os(&project, &["first-run"]);
    assert!(first.status.success(), "{}", stderr(&first));
    let draft = project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml");
    let active = project
        .path()
        .join("workflows/repo-implementation.workflow.yml");
    let catalog = project.path().join(".workflow-os/catalog");
    let follow = |output: &Output, label: &str, reviewed_write: bool| -> Output {
        let text = stdout(output);
        let command = text
            .lines()
            .find_map(|line| line.trim().strip_prefix(label))
            .expect("exact next command is shown")
            .strip_prefix("workflow-os ")
            .expect("command is scoped to workflow-os");
        let args = command
            .split_whitespace()
            .filter(|arg| !reviewed_write || *arg != "--dry-run")
            .map(|arg| match arg {
                "\"$DECISION\"" => "approved-for-promotion",
                "\"$REVIEWER\"" => "user/workflow-steward",
                "\"$REASON\"" => "reviewed-disposable-authoring-fixture",
                other => other,
            })
            .collect::<Vec<_>>();
        let result = workflow_os(&project, &args);
        assert!(result.status.success(), "{}", stderr(&result));
        result
    };

    let detail = follow(&first, "- inspect_recommendation: ", false);
    let preview = follow(&first, "- preview_authoring: ", false);
    let file_preview = follow(&detail, "preview_draft_command: ", false);
    assert!(stdout(&preview).contains(
        "explicit_draft_write_command: workflow-os author workflow --from-recommendation first_run.repo_implementation --output workflows/drafts/repo-implementation.workflow.yml"
    ));
    assert!(!draft.exists());
    assert!(!active.exists());
    assert!(!catalog.exists());
    let written = follow(&file_preview, "explicit_draft_write_command: ", false);
    assert!(draft.is_file());
    assert!(!active.exists());
    assert!(!catalog.exists());

    // Model the maintainer filling the explicitly unresolved draft fields.
    write_promotable_workflow_draft(&project);
    let preflight = follow(&written, "preflight_command: ", false);
    let review = follow(&preflight, "steward_review_command: ", false);
    assert!(!catalog.exists());
    assert!(!active.exists());
    let persisted = follow(&review, "explicit_stewardship_record_command: ", false);
    assert!(catalog.is_dir());
    assert!(!active.exists());
    follow(&persisted, "promotion_preview_command: ", false);
    assert!(!active.exists());
    // Only the test's explicit decision to drop --dry-run writes the active file.
    let promoted = follow(&persisted, "promotion_preview_command: ", true);
    assert!(active.is_file());
    let status = follow(&promoted, "catalog_status_command: ", false);
    follow(&status, "repair_preview_command: ", false);
    follow(&promoted, "archive_preview_command: ", false);
    assert!(draft.is_file());
    let archived = follow(&promoted, "archive_preview_command: ", true);
    assert!(stdout(&archived).contains("archive_records_written: true"));
    follow(&archived, "validate_command: ", false);
    assert!(!draft.exists());
    assert!(active.is_file());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_output_dry_run_is_non_mutating() {
    let project = TestProject::new("author-workflow-output-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--dry-run",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("mode: author_workflow_file_output_dry_run"));
    assert!(out.contains("status: preview_only"));
    assert!(out.contains("output_path: workflows/drafts/repo-implementation.workflow.yml"));
    assert!(out.contains("proposed_workflow_id: draft/repo-implementation"));
    assert!(out.contains("draft_loaded_by_current_project_loader: false"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_output_writes_inactive_draft_without_registration() {
    let project = TestProject::new("author-workflow-output-write");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("mode: author_workflow_file_output"));
    assert!(out.contains("status: inactive_draft_written"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));

    let draft_path = project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml");
    assert!(draft_path.exists());
    let draft = fs::read_to_string(draft_path).expect("draft can be read");
    assert!(draft.contains("# Workflow OS inactive draft"));
    assert!(draft.contains("# source_recommendation_id: first_run.repo_implementation"));
    assert!(draft.contains("id: draft/repo-implementation"));
    assert!(draft.contains("owner:\n  lifecycle_status: experimental"));
    assert!(draft.contains("disabled_by_default: true"));
    assert!(draft.contains("steps: []"));
    assert!(draft.contains("workflow-os-draft"));
    assert!(!draft.contains("local-maintainer"));
    assert!(!draft.contains("run_id"));
    assert!(!draft.contains("approval_id"));
    assert!(!project.state_root().exists());

    let validate = workflow_os(&project, &["validate"]);
    assert!(
        validate.status.success(),
        "drafts directory must not be loaded as active workflow: {}",
        stderr(&validate)
    );
}

#[test]
fn author_workflow_output_rejects_unsafe_paths_without_leakage() {
    let project = TestProject::new("author-workflow-output-unsafe-path");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "../secret-token.workflow.yml",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.output_path_rejected"));
    assert!(!stderr(&output).contains("secret-token"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_output_refuses_overwrite() {
    let project = TestProject::new("author-workflow-output-overwrite");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    project.write(
        "workflows/drafts/repo-implementation.workflow.yml",
        "existing unmanaged draft",
    );

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.workflow_authoring.output_exists"));
    let draft = fs::read_to_string(
        project
            .path()
            .join("workflows/drafts/repo-implementation.workflow.yml"),
    )
    .expect("existing draft can be read");
    assert_eq!(draft, "existing unmanaged draft");
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_output_rejects_duplicate_workflow_id() {
    let project = TestProject::new("author-workflow-output-duplicate-id");
    project.write_valid_project(false, false);
    project.write(
        "workflows/existing-draft-id.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: draft/repo-implementation
version: v0
display_name: Existing Draft Id
owner:
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual
    kind: manual
steps:
  - id: echo
    skill_ref:
      id: local/echo
      version: v0
    input_mapping:
      - from:
          type: literal
          value: hello
        to: request
    policy_requirements:
      - id: local/allow
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  metrics:
    - workflow_latency
",
    );

    let output = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("cli.workflow_authoring.workflow_id_conflict"),
        "{}",
        stderr(&output)
    );
    assert!(!project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_preflight_blocks_incomplete_generated_draft_without_mutation() {
    let project = TestProject::new("author-workflow-preflight-incomplete");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let write = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );
    assert!(write.status.success(), "{}", stderr(&write));
    let draft_path = "workflows/drafts/repo-implementation.workflow.yml";
    let original = fs::read(project.path().join(draft_path)).expect("generated draft bytes");

    let preflight = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "preflight",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(!preflight.status.success());
    let out = stdout(&preflight);
    assert!(out.contains("mode: author_workflow_promotion_preflight"));
    assert!(out.contains("status: promotion_blocked"));
    assert!(out.contains("candidate_workflow_id: draft/repo-implementation"));
    assert!(out.contains("workflow_id_still_draft_namespace"));
    assert!(out.contains("owner_posture_incomplete"));
    assert!(out.contains("escalation_posture_incomplete"));
    assert!(out.contains("triggers_missing"));
    assert!(out.contains("steps_missing"));
    assert!(out.contains("validation_error:validation.workflow.triggers_missing"));
    assert!(out.contains("validation_error:validation.workflow.steps_missing"));
    for field in [
        "id",
        "owner.owning_team, owner.maintainer",
        "owner.escalation_contact",
        "triggers",
        "steps",
        "owner.lifecycle_status, disabled_by_default",
        "audit_requirements",
    ] {
        assert!(
            out.contains(&format!("remediation: {field}:")),
            "missing {field}: {out}"
        );
    }
    assert!(out.contains("draft_review_boundary: Keep edits in workflows/drafts/"));
    assert_eq!(out.matches("remediation: steps:").count(), 1);
    assert!(out.contains("files_written: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(stderr(&preflight).contains("cli.workflow_authoring.preflight_blocked"));
    assert_eq!(
        fs::read(project.path().join(draft_path)).expect("unchanged draft bytes"),
        original
    );
    assert!(!project.state_root().exists());
}

#[test]
#[allow(clippy::too_many_lines)]
fn author_workflow_cold_draft_remediation_reaches_review_without_activation() {
    let project = TestProject::new("author-workflow-cold-draft-remediation");
    assert!(workflow_os(&project, &["init-repo-governance"])
        .status
        .success());
    let draft_path = "workflows/drafts/repo-implementation.workflow.yml";
    let draft = project.path().join(draft_path);
    assert!(workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            draft_path
        ]
    )
    .status
    .success());
    let generated = fs::read_to_string(&draft).expect("generated draft text");
    let with_private_value = generated.replace(
        "display_name:",
        "# Private marker: private-project-value-not-for-output\ndisplay_name:",
    );
    assert_ne!(generated, with_private_value);
    project.write(draft_path, &with_private_value);
    let preflight_args = [
        "--json",
        "author",
        "workflow",
        "preflight",
        "--draft",
        draft_path,
    ];
    let review_args = [
        "--json",
        "author",
        "workflow",
        "steward-review",
        "--draft",
        draft_path,
        "--decision",
        "needs-changes",
        "--reviewer",
        "user/workflow-steward",
        "--reason",
        "review recurring procedure only",
    ];
    let preflight = workflow_os(&project, &preflight_args);
    let review = workflow_os(&project, &review_args);
    assert!(!preflight.status.success());
    assert!(!review.status.success());
    let preflight_output = stdout(&preflight);
    let review_output = stdout(&review);
    assert!(!preflight_output.contains("private-project-value-not-for-output"));
    assert!(!review_output.contains("private-project-value-not-for-output"));
    let preflight: serde_json::Value =
        serde_json::from_str(&preflight_output).expect("blocked preflight JSON");
    let review: serde_json::Value =
        serde_json::from_str(&review_output).expect("blocked review JSON");
    let preflight = &preflight["author_workflow_promotion_preflight"];
    let review = &review["author_workflow_steward_review_preview"];
    assert_eq!(preflight["status"], "promotion_blocked");
    assert_eq!(review["status"], "review_blocked");
    assert_eq!(preflight["remediation"], review["remediation"]);
    assert_eq!(preflight["blockers"], review["blockers"]);
    assert_eq!(
        preflight["draft_review_boundary"],
        review["draft_review_boundary"]
    );
    let hints = preflight["remediation"]
        .as_array()
        .expect("remediation array");
    assert_eq!(hints.len(), 7);
    assert!(hints
        .iter()
        .any(|hint| hint["field"] == "audit_requirements"));
    assert!(hints
        .iter()
        .any(|hint| hint["field"] == "owner.lifecycle_status, disabled_by_default"));
    assert_eq!(
        fs::read_to_string(&draft).expect("unchanged draft text"),
        with_private_value
    );
    assert!(!project.state_root().exists());

    // Represents explicit author edits following the field guidance, not CLI auto-fill.
    write_promotable_workflow_draft(&project);
    let completed = fs::read(&draft).expect("completed draft bytes");
    let preflight = workflow_os(&project, &preflight_args);
    assert!(preflight.status.success(), "{}", stderr(&preflight));
    let result: serde_json::Value =
        serde_json::from_str(&stdout(&preflight)).expect("passing preflight JSON");
    assert_eq!(
        result["author_workflow_promotion_preflight"]["remediation"],
        serde_json::json!([])
    );
    let review = workflow_os(&project, &review_args);
    assert!(review.status.success(), "{}", stderr(&review));
    let result: serde_json::Value = serde_json::from_str(&stdout(&review)).expect("review JSON");
    let review = &result["author_workflow_steward_review"];
    assert_eq!(review["status"], "not_authorized");
    assert_eq!(
        review["approval_allows"],
        "none; this decision grants no future promotion authority"
    );
    assert_eq!(review["boundary"]["approval_persisted"], false);
    assert_eq!(review["boundary"]["workflow_promoted"], false);
    assert_eq!(fs::read(&draft).expect("reviewed draft bytes"), completed);
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
    assert!(workflow_os(&project, &["validate"]).status.success());
    let status = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "draft-status",
            "--draft",
            draft_path,
        ],
    );
    assert!(status.status.success());
    let status: serde_json::Value =
        serde_json::from_str(&stdout(&status)).expect("draft status JSON");
    assert_eq!(
        status["author_workflow_draft_status"]["status"],
        "active_candidate"
    );
    assert!(status["author_workflow_draft_status"]["status_meaning"]
        .as_str()
        .expect("draft status meaning")
        .contains("Inactive authoring candidate"));
}

#[test]
fn author_workflow_preflight_passes_complete_draft_without_promotion() {
    let project = TestProject::new("author-workflow-preflight-valid");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let preflight = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "preflight",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(preflight.status.success(), "{}", stderr(&preflight));
    let out = stdout(&preflight);
    assert!(out.contains("status: promotable_preflight_passed"));
    assert!(out.contains("candidate_workflow_id: local/repo-implementation"));
    assert!(out.contains("blockers: none"));
    assert!(out.contains("steward_approval_required_before_active_promotion"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_preflight_rejects_duplicate_active_workflow_id() {
    let project = TestProject::new("author-workflow-preflight-duplicate-id");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    project.write(
        "workflows/drafts/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/first-run-governance
version: v0
display_name: Duplicate Workflow
description: Duplicate active workflow id candidate.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: duplicate-id-check
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
",
    );

    let preflight = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "preflight",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(!preflight.status.success());
    let out = stdout(&preflight);
    assert!(out.contains("active_workflow_id_conflict"));
    assert!(out.contains("validation_error:validation.workflow.duplicate_id"));
    assert!(stderr(&preflight).contains("cli.workflow_authoring.preflight_blocked"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_preflight_json_is_bounded_and_non_mutating() {
    let project = TestProject::new("author-workflow-preflight-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let preflight = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "preflight",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(preflight.status.success(), "{}", stderr(&preflight));
    let out = stdout(&preflight);
    assert!(out.contains(r#""mode":"author_workflow_promotion_preflight""#));
    assert!(out.contains(r#""status":"promotable_preflight_passed""#));
    assert!(out.contains(r#""candidate_workflow_id":"local/repo-implementation""#));
    assert!(out.contains(r#""blockers":[]"#));
    assert!(out.contains(r#""workflow_registered":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_preflight_rejects_unsafe_path_without_leakage() {
    let project = TestProject::new("author-workflow-preflight-unsafe-path");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let preflight = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "preflight",
            "--draft",
            "workflows/drafts/secret-token.workflow.yml",
        ],
    );

    assert!(!preflight.status.success());
    assert!(stderr(&preflight).contains("cli.workflow_authoring.output_path_rejected"));
    assert!(!stderr(&preflight).contains("secret-token"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_draft_status_reports_unpromoted_candidate_without_mutation() {
    let project = TestProject::new("author-workflow-draft-status-candidate");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "draft-status",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains("mode: author_workflow_draft_status"));
    assert!(out.contains("status: active_candidate"));
    assert!(out.contains("status_meaning: Inactive authoring candidate"));
    assert!(out.contains("draft_path: workflows/drafts/repo-implementation.workflow.yml"));
    assert!(out.contains("active_workflow_path: workflows/repo-implementation.workflow.yml"));
    assert!(out.contains("candidate_workflow_id: local/repo-implementation"));
    assert!(out.contains("matching_active_workflow_path: not_available"));
    assert!(out.contains("active_workflow_id_conflict_status: none"));
    assert!(out.contains("next_action: run_preflight_then_steward_review_before_active_promotion"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("draft_archived: false"));
    assert!(out.contains("draft_deleted: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(out.contains("report_artifact_written: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_draft_status_reports_promoted_preserved_after_active_promotion() {
    let project = TestProject::new("author-workflow-draft-status-promoted");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "draft-status",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains("status: promoted_preserved"));
    assert!(
        out.contains("matching_active_workflow_path: workflows/repo-implementation.workflow.yml")
    );
    assert!(out.contains("active_workflow_id_conflict_status: matching_active_workflow_present"));
    assert!(out.contains("next_action: preserve_for_review_or_plan_archive_separately"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("draft_archived: false"));
    assert!(out.contains("draft_deleted: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_draft_status_json_is_bounded_and_non_mutating() {
    let project = TestProject::new("author-workflow-draft-status-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let status = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "draft-status",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains(r#""mode":"author_workflow_draft_status""#));
    assert!(out.contains(r#""status":"active_candidate""#));
    assert!(out.contains(r#""candidate_workflow_id":"local/repo-implementation""#));
    assert!(out.contains(r#""matching_active_workflow_path":"not_available""#));
    assert!(out.contains(r#""active_workflow_id_conflict_status":"none""#));
    assert!(out.contains(r#""files_written":false"#));
    assert!(out.contains(r#""draft_archived":false"#));
    assert!(out.contains(r#""draft_deleted":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_draft_status_rejects_missing_draft_without_mutation() {
    let project = TestProject::new("author-workflow-draft-status-missing");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "draft-status",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );

    assert!(!status.status.success());
    assert!(stderr(&status).contains("cli.workflow_authoring.preflight_draft_missing"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_draft_status_rejects_unsafe_path_without_leakage() {
    let project = TestProject::new("author-workflow-draft-status-unsafe-path");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "draft-status",
            "--draft",
            "workflows/drafts/secret-token.workflow.yml",
        ],
    );

    assert!(!status.status.success());
    assert!(stderr(&status).contains("cli.workflow_authoring.output_path_rejected"));
    assert!(!stdout(&status).contains("secret-token"));
    assert!(!stderr(&status).contains("secret-token"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_status_reports_inventory_without_store_or_mutation() {
    let project = TestProject::new("author-workflow-catalog-status-no-store");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let status = workflow_os(&project, &["author", "workflow", "catalog-status"]);

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains("mode: workflow_catalog_status"));
    assert!(out.contains("status: catalog_status_ready"));
    assert!(out.contains("catalog_store: not_available"));
    assert!(out.contains("active_workflows: 2"));
    assert!(out.contains("drafts: 1"));
    assert!(out.contains("catalog_records: 0"));
    assert!(out.contains("stewardship_records: 0"));
    assert!(out.contains("archive_records: 0"));
    assert!(out.contains("blocker_conflicts: 0"));
    assert!(out.contains("warning_conflicts: 2"));
    assert!(out.contains("kind=active_workflow_missing_catalog_record"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_status_json_is_bounded_and_deterministic() {
    let project = TestProject::new("author-workflow-catalog-status-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let status = workflow_os(
        &project,
        &["--json", "author", "workflow", "catalog-status"],
    );

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains(r#""mode":"workflow_catalog_status""#));
    assert!(out.contains(r#""status":"catalog_status_ready""#));
    assert!(out.contains(r#""catalog_store":"not_available""#));
    assert!(out.contains(r#""active_workflows":2"#));
    assert!(out.contains(r#""blocker_conflicts":0"#));
    assert!(out.contains(r#""warning_conflicts":2"#));
    assert!(out.contains(r#""kind":"active_workflow_missing_catalog_record""#));
    assert!(out.contains(r#""files_written":false"#));
    assert!(out.contains(r#""catalog_records_written":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("secret-token"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_status_reads_existing_empty_store_without_mutation() {
    let project = TestProject::new("author-workflow-catalog-status-empty-store");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let catalog_root = project.path().join(".workflow-os/catalog");
    fs::create_dir_all(&catalog_root).expect("create empty workflow catalog root");

    let status = workflow_os(&project, &["author", "workflow", "catalog-status"]);

    assert!(status.status.success(), "{}", stderr(&status));
    let out = stdout(&status);
    assert!(out.contains("catalog_store: loaded"));
    assert!(out.contains("catalog_records: 0"));
    assert!(out.contains("stewardship_records: 0"));
    assert!(out.contains("archive_records: 0"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(catalog_root.exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_status_strict_coverage_blocks_missing_catalog_record() {
    let project = TestProject::new("author-workflow-catalog-status-strict");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-status",
            "--strict-catalog-coverage",
        ],
    );

    assert!(!status.status.success());
    let out = stdout(&status);
    assert!(out.contains("status: catalog_status_blocked"));
    assert!(out.contains("strict_catalog_coverage: true"));
    assert!(out.contains("blocker_conflicts: 2"));
    assert!(out.contains("kind=active_workflow_missing_catalog_record"));
    assert!(stderr(&status).contains("cli.workflow_catalog.status_blocked"));
    assert!(!stderr(&status).contains("first-run-governance"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_status_rejects_unsafe_catalog_root_without_leakage() {
    let project = TestProject::new("author-workflow-catalog-status-unsafe-root");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let status = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-status",
            "--catalog-root",
            "../secret-token-catalog",
        ],
    );

    assert!(!status.status.success());
    assert!(stderr(&status).contains("cli.workflow_catalog.catalog_root_rejected"));
    assert!(!stdout(&status).contains("secret-token"));
    assert!(!stderr(&status).contains("secret-token"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_dry_run_reports_proposals_without_mutation() {
    let project = TestProject::new("author-workflow-catalog-repair-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let repair = workflow_os(
        &project,
        &["author", "workflow", "catalog-repair", "--dry-run"],
    );

    assert!(repair.status.success(), "{}", stderr(&repair));
    let out = stdout(&repair);
    assert!(out.contains("mode: workflow_catalog_repair_dry_run"));
    assert!(out.contains("status: catalog_repair_proposals_ready"));
    assert!(out.contains("catalog_store: not_available"));
    assert!(out.contains("proposals: 2"));
    assert!(out.contains("proposal: proposal_id=catalog-repair/proposal-0001"));
    assert!(out.contains("action=create_missing_catalog_record"));
    assert!(out.contains("conflict=active_workflow_missing_catalog_record"));
    assert!(out.contains("workflow_id=local/first-run-governance"));
    assert!(out.contains("safe_for_future_apply=true"));
    assert!(out.contains("human_review_required=true"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(out.contains("catalog_records_deleted: false"));
    assert!(out.contains("catalog_records_overwritten: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(out.contains("next_action: review_repair_proposals_before_any_future_apply_mode"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_json_is_bounded_and_deterministic() {
    let project = TestProject::new("author-workflow-catalog-repair-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let repair = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "catalog-repair",
            "--dry-run",
        ],
    );

    assert!(repair.status.success(), "{}", stderr(&repair));
    let out = stdout(&repair);
    assert!(out.contains(r#""mode":"workflow_catalog_repair_dry_run""#));
    assert!(out.contains(r#""status":"catalog_repair_proposals_ready""#));
    assert!(out.contains(r#""catalog_store":"not_available""#));
    assert!(out.contains(r#""proposals":[{"proposal_id":"catalog-repair/proposal-0001""#));
    assert!(out.contains(r#""action_kind":"create_missing_catalog_record""#));
    assert!(out.contains(r#""conflict_kind":"active_workflow_missing_catalog_record""#));
    assert!(out.contains(r#""workflow_id":"local/first-run-governance""#));
    assert!(out.contains(r#""safe_for_future_apply":true"#));
    assert!(out.contains(r#""human_review_required":true"#));
    assert!(out.contains(r#""files_written":false"#));
    assert!(out.contains(r#""catalog_records_written":false"#));
    assert!(out.contains(r#""catalog_records_deleted":false"#));
    assert!(out.contains(r#""catalog_records_overwritten":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("secret-token"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_requires_dry_run() {
    let project = TestProject::new("author-workflow-catalog-repair-requires-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let repair = workflow_os(&project, &["author", "workflow", "catalog-repair"]);

    assert!(!repair.status.success());
    assert!(stderr(&repair).contains("cli.usage"));
    assert!(stderr(&repair).contains("requires --dry-run"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_strict_coverage_reports_proposals_without_status_failure() {
    let project = TestProject::new("author-workflow-catalog-repair-strict");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let repair = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "--dry-run",
            "--strict-catalog-coverage",
        ],
    );

    assert!(repair.status.success(), "{}", stderr(&repair));
    let out = stdout(&repair);
    assert!(out.contains("status: catalog_repair_proposals_ready"));
    assert!(out.contains("strict_catalog_coverage: true"));
    assert!(out.contains("conflicts: 2"));
    assert!(out.contains("proposals: 2"));
    assert!(out.contains("conflict=active_workflow_missing_catalog_record"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_rejects_unsafe_catalog_root_without_leakage() {
    let project = TestProject::new("author-workflow-catalog-repair-unsafe-root");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let repair = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "--dry-run",
            "--catalog-root",
            "../secret-token-catalog",
        ],
    );

    assert!(!repair.status.success());
    assert!(stderr(&repair).contains("cli.workflow_catalog.catalog_root_rejected"));
    assert!(!stdout(&repair).contains("secret-token"));
    assert!(!stderr(&repair).contains("secret-token"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_catalog_repair_review_persists_one_sidecar_when_requested() {
    let project = TestProject::new("author-workflow-catalog-repair-review-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--dry-run",
            "--proposal-id",
            "catalog-repair/proposal-0001",
            "--review-id",
            "catalog-repair/review-0001",
            "--decision",
            "approved-for-future-apply-planning",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded repair review reason",
            "--persist-review",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains("mode: workflow_catalog_repair_review_persisted"));
    assert!(out.contains("status: repair_review_record_written"));
    assert!(out.contains("review_id: catalog-repair/review-0001"));
    assert!(out.contains("proposal_id: catalog-repair/proposal-0001"));
    assert!(out.contains("decision: approved_for_future_apply_planning"));
    assert!(out.contains("storage: local_catalog_repair_review_sidecar"));
    assert!(out.contains("files_written: true"));
    assert!(out.contains("repair_review_persisted: true"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(out.contains("repair_apply_mode_enabled: false"));
    assert!(!out.contains("bounded repair review reason"));
    assert!(!project.state_root().exists());

    let repair_reviews_dir = project.path().join(".workflow-os/catalog/repair-reviews");
    let records = fs::read_dir(&repair_reviews_dir)
        .expect("repair review directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("repair review records can be read");
    assert_eq!(records.len(), 1);
    let record = fs::read_to_string(records[0].path()).expect("repair review record is readable");
    assert!(record.contains(r#""review_id": "catalog-repair/review-0001""#));
    assert!(record.contains(r#""proposal_id": "catalog-repair/proposal-0001""#));
    assert!(record.contains(r#""decision_kind": "approved_for_future_apply_planning""#));
    assert!(!project
        .path()
        .join(".workflow-os/catalog/workflows")
        .exists());
    assert!(!project
        .path()
        .join(".workflow-os/catalog/stewardship")
        .exists());
    assert!(!project
        .path()
        .join(".workflow-os/catalog/archives")
        .exists());
}

#[test]
fn author_workflow_catalog_repair_review_json_is_bounded() {
    let project = TestProject::new("author-workflow-catalog-repair-review-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let review = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--dry-run",
            "--proposal-id",
            "catalog-repair/proposal-0001",
            "--review-id",
            "catalog-repair/review-json",
            "--decision",
            "rejected",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded repair review reason",
            "--persist-review",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains(r#""mode":"workflow_catalog_repair_review_persisted""#));
    assert!(out.contains(r#""status":"repair_review_record_written""#));
    assert!(out.contains(r#""review_id":"catalog-repair/review-json""#));
    assert!(out.contains(r#""proposal_id":"catalog-repair/proposal-0001""#));
    assert!(out.contains(r#""decision":"rejected""#));
    assert!(out.contains(r#""repair_apply_mode_enabled":false"#));
    assert!(!out.contains("bounded repair review reason"));
    assert!(!out.contains("secret-token"));
}

#[test]
fn author_workflow_catalog_repair_review_requires_explicit_flags() {
    let project = TestProject::new("author-workflow-catalog-repair-review-requires-flags");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let missing_dry_run = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--proposal-id",
            "catalog-repair/proposal-0001",
            "--review-id",
            "catalog-repair/review-flags",
            "--decision",
            "rejected",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded repair review reason",
            "--persist-review",
        ],
    );
    assert!(!missing_dry_run.status.success());
    assert!(stderr(&missing_dry_run).contains("requires --dry-run"));
    assert!(
        stderr(&missing_dry_run).contains("cli.workflow_catalog.repair_review.requires_dry_run")
    );

    let missing_persist = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--dry-run",
            "--proposal-id",
            "catalog-repair/proposal-0001",
            "--review-id",
            "catalog-repair/review-flags",
            "--decision",
            "rejected",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded repair review reason",
        ],
    );
    assert!(!missing_persist.status.success());
    assert!(stderr(&missing_persist).contains("requires --persist-review"));
    assert!(stderr(&missing_persist)
        .contains("cli.workflow_catalog.repair_review.requires_persist_review"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_catalog_repair_review_rejects_unknown_proposal_without_writes() {
    let project = TestProject::new("author-workflow-catalog-repair-review-unknown-proposal");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--dry-run",
            "--proposal-id",
            "catalog-repair/proposal-9999",
            "--review-id",
            "catalog-repair/review-unknown",
            "--decision",
            "rejected",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded repair review reason",
            "--persist-review",
        ],
    );

    assert!(!review.status.success());
    assert!(stderr(&review).contains("cli.workflow_catalog.repair_review.proposal_not_found"));
    assert!(!stderr(&review).contains("proposal-9999"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_catalog_repair_review_duplicate_persistence_fails_closed() {
    let project = TestProject::new("author-workflow-catalog-repair-review-duplicate");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let args = [
        "author",
        "workflow",
        "catalog-repair",
        "review",
        "--dry-run",
        "--proposal-id",
        "catalog-repair/proposal-0001",
        "--review-id",
        "catalog-repair/review-duplicate",
        "--decision",
        "deferred",
        "--reviewer",
        "user/workflow-steward",
        "--reason",
        "bounded repair review reason",
        "--persist-review",
    ];
    let first = workflow_os(&project, &args);
    assert!(first.status.success(), "{}", stderr(&first));
    let second = workflow_os(&project, &args);
    assert!(!second.status.success());
    assert!(stderr(&second).contains("cli.workflow_catalog.repair_review.duplicate_review"));
    assert!(!stdout(&second).contains("bounded repair review reason"));
    assert!(!stderr(&second).contains("bounded repair review reason"));

    let records = fs::read_dir(project.path().join(".workflow-os/catalog/repair-reviews"))
        .expect("repair review directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("repair review records can be read");
    assert_eq!(records.len(), 1);
}

#[test]
fn author_workflow_catalog_repair_review_rejects_secret_like_reason_without_leakage() {
    let project = TestProject::new("author-workflow-catalog-repair-review-secret");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "catalog-repair",
            "review",
            "--dry-run",
            "--proposal-id",
            "catalog-repair/proposal-0001",
            "--review-id",
            "catalog-repair/review-sensitive",
            "--decision",
            "rejected",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bearer token value",
            "--persist-review",
        ],
    );

    assert!(!review.status.success());
    assert!(stderr(&review).contains("cli.workflow_catalog.repair_review.invalid_review"));
    assert!(!stdout(&review).contains("bearer token value"));
    assert!(!stderr(&review).contains("bearer token value"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_archive_draft_dry_run_reports_without_mutation() {
    let project = TestProject::new("author-workflow-archive-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
            "--dry-run",
        ],
    );

    assert!(archive.status.success(), "{}", stderr(&archive));
    let out = stdout(&archive);
    assert!(out.contains("mode: author_workflow_draft_archive"));
    assert!(out.contains("status: archive_dry_run"));
    assert!(out.contains("prior_draft_status: promoted_preserved"));
    assert!(out.contains("archive_path: workflows/drafts/archive/repo-implementation.workflow.yml"));
    assert!(out.contains("reason_status: provided"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("draft_moved: false"));
    assert!(out.contains("draft_archived: false"));
    assert!(out.contains("draft_deleted: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded archive review"));
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_archive_draft_moves_promoted_draft_without_touching_active() {
    let project = TestProject::new("author-workflow-archive-success");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));
    let active_before = std::fs::read_to_string(
        project
            .path()
            .join("workflows/repo-implementation.workflow.yml"),
    )
    .expect("active workflow should exist");

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
        ],
    );

    assert!(archive.status.success(), "{}", stderr(&archive));
    let out = stdout(&archive);
    assert!(out.contains("status: draft_archived"));
    assert!(out.contains("prior_draft_status: promoted_preserved"));
    assert!(out.contains("files_written: true"));
    assert!(out.contains("active_workflow_file_written: false"));
    assert!(out.contains("draft_moved: true"));
    assert!(out.contains("draft_archived: true"));
    assert!(out.contains("draft_deleted: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("archive_record_persistence_requested: false"));
    assert!(out.contains("archive_records_written: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded archive review"));
    assert!(!project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert_eq!(
        active_before,
        std::fs::read_to_string(
            project
                .path()
                .join("workflows/repo-implementation.workflow.yml")
        )
        .expect("active workflow should remain")
    );
    assert!(!project.state_root().exists());
    assert!(!project
        .path()
        .join(".workflow-os/catalog/archives")
        .exists());

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn author_workflow_archive_draft_persists_archive_record_when_requested() {
    let project = TestProject::new("author-workflow-archive-record");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );
    assert!(review.status.success(), "{}", stderr(&review));
    let decision_id = stewardship_decision_id(&review);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
            "--persist-archive-record",
            "--stewardship-decision-id",
            &decision_id,
        ],
    );

    assert!(archive.status.success(), "{}", stderr(&archive));
    let out = stdout(&archive);
    assert!(out.contains("status: draft_archived"));
    assert!(out.contains("archive_record_persistence_requested: true"));
    assert!(out.contains("archive_records_written: true"));
    assert!(out.contains("archive_record_id: archive/"));
    assert!(out.contains("catalog_root: .workflow-os/catalog"));
    assert!(out.contains(&format!("stewardship_decision_id: {decision_id}")));
    assert!(out.contains("stewardship_decision_verified: true"));
    assert!(!out.contains("bounded archive review"));
    assert!(!out.contains("bounded steward review reason"));

    let archive_records = fs::read_dir(project.path().join(".workflow-os/catalog/archives"))
        .expect("archive catalog directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("archive records can be read");
    assert_eq!(archive_records.len(), 1);
    let record = fs::read_to_string(archive_records[0].path()).expect("archive record readable");
    assert!(record.contains(r#""workflow_id": "local/repo-implementation""#));
    assert!(record
        .contains(r#""original_draft_path": "workflows/drafts/repo-implementation.workflow.yml""#));
    assert!(record.contains(
        r#""archive_path": "workflows/drafts/archive/repo-implementation.workflow.yml""#
    ));
    assert!(record.contains(r#""prior_draft_status": "promoted_preserved""#));
    assert!(record.contains(&format!(r#""stewardship_decision_id": "{decision_id}""#)));
    assert!(!record.contains("bounded archive review"));
    assert!(!record.contains("bounded steward review reason"));
}

#[test]
fn author_workflow_archive_draft_catalog_root_requires_persistence_flag() {
    let project = TestProject::new("author-workflow-archive-root-no-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
            "--catalog-root",
            ".workflow-os/catalog",
        ],
    );

    assert!(!archive.status.success());
    assert!(stderr(&archive).contains("--catalog-root requires --persist-archive-record"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_archive_draft_rejects_stale_stewardship_before_moving() {
    let project = TestProject::new("author-workflow-archive-stale-stewardship");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );
    assert!(review.status.success(), "{}", stderr(&review));
    let decision_id = stewardship_decision_id(&review);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));
    write_updated_promotable_workflow_draft(&project);

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
            "--persist-archive-record",
            "--stewardship-decision-id",
            &decision_id,
        ],
    );

    assert!(!archive.status.success());
    assert!(stderr(&archive).contains("cli.workflow_authoring.archive_stewardship_record_mismatch"));
    assert!(!stdout(&archive).contains("bounded-updated-implementation"));
    assert!(!stderr(&archive).contains("bounded-updated-implementation"));
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join(".workflow-os/catalog/archives")
        .exists());
}

#[test]
fn author_workflow_archive_draft_archives_superseded_by_active_path() {
    let project = TestProject::new("author-workflow-archive-superseded");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    project.write(
        "workflows/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/existing-active
version: v0
display_name: Existing Active
description: Existing active workflow occupying the archive candidate output path.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: existing-active
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
  latency_tracking: true
",
    );

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
        ],
    );

    assert!(archive.status.success(), "{}", stderr(&archive));
    let out = stdout(&archive);
    assert!(out.contains("prior_draft_status: superseded_by_active"));
    assert!(out.contains("active_workflow_id_conflict_status: active_workflow_path_occupied"));
    assert!(out.contains("draft_archived: true"));
    assert!(!project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_archive_draft_rejects_active_candidate_without_mutation() {
    let project = TestProject::new("author-workflow-archive-active-candidate");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
        ],
    );

    assert!(!archive.status.success());
    let out = stdout(&archive);
    assert!(out.contains("status: archive_blocked"));
    assert!(out.contains("prior_draft_status: active_candidate"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("draft_archived: false"));
    assert!(out.contains("draft_deleted: false"));
    assert!(stderr(&archive).contains("cli.workflow_authoring.archive_draft_not_eligible"));
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_archive_draft_rejects_destination_overwrite() {
    let project = TestProject::new("author-workflow-archive-overwrite");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));
    project.write(
        "workflows/drafts/archive/repo-implementation.workflow.yml",
        "already archived",
    );

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
        ],
    );

    assert!(!archive.status.success());
    assert!(stderr(&archive).contains("cli.workflow_authoring.archive_destination_exists"));
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert_eq!(
        "already archived",
        std::fs::read_to_string(
            project
                .path()
                .join("workflows/drafts/archive/repo-implementation.workflow.yml"),
        )
        .expect("archive placeholder should remain")
    );
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_archive_draft_json_is_bounded() {
    let project = TestProject::new("author-workflow-archive-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let archive = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded archive review",
            "--dry-run",
        ],
    );

    assert!(archive.status.success(), "{}", stderr(&archive));
    let out = stdout(&archive);
    assert!(out.contains(r#""mode":"author_workflow_draft_archive""#));
    assert!(out.contains(r#""status":"archive_dry_run""#));
    assert!(out.contains(r#""prior_draft_status":"promoted_preserved""#));
    assert!(out
        .contains(r#""archive_path":"workflows/drafts/archive/repo-implementation.workflow.yml""#));
    assert!(out.contains(r#""reason_status":"provided""#));
    assert!(out.contains(r#""files_written":false"#));
    assert!(out.contains(r#""draft_archived":false"#));
    assert!(out.contains(r#""draft_deleted":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""archive_record_persistence_requested":false"#));
    assert!(out.contains(r#""archive_records_written":false"#));
    assert!(out.contains(r#""archive_record_id":null"#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded archive review"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_archive_draft_rejects_secret_like_reason_without_leakage() {
    let project = TestProject::new("author-workflow-archive-secret-reason");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );
    assert!(promote.status.success(), "{}", stderr(&promote));

    let archive = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "archive-draft",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "contains-secret-value",
        ],
    );

    assert!(!archive.status.success());
    assert!(stderr(&archive).contains("cli.workflow_authoring.archive_reason_invalid"));
    assert!(!stdout(&archive).contains("contains-secret-value"));
    assert!(!stderr(&archive).contains("contains-secret-value"));
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join("workflows/drafts/archive/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_steward_review_approves_preflight_passing_draft_without_promotion() {
    let project = TestProject::new("author-workflow-steward-review-approved");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains("mode: author_workflow_steward_review_preview"));
    assert!(out.contains("status: approved_for_future_promotion"));
    assert!(out.contains("candidate_workflow_id: local/repo-implementation"));
    assert!(out.contains("preflight_status: passed"));
    assert!(out.contains("decision: approved_for_promotion"));
    assert!(out.contains("reviewer: user/workflow-steward"));
    assert!(out.contains("owner_summary: owner_posture_configured"));
    assert!(out.contains("escalation_summary: escalation_posture_configured"));
    assert!(out.contains("policy_summary: policy_and_approval_posture_declared"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("workflow_files_written: false"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("approval_persisted: false"));
    assert!(out.contains("stewardship_persisted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(out.contains("future_active_promotion_may_proceed_if_draft_unchanged"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded steward review reason"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_steward_review_persists_one_catalog_stewardship_record_when_requested() {
    let project = TestProject::new("author-workflow-steward-review-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains("mode: author_workflow_steward_review_persisted"));
    assert!(out.contains("files_written: true"));
    assert!(out.contains("workflow_files_written: false"));
    assert!(out.contains("catalog_records_written: true"));
    assert!(out.contains("workflow_registered: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("approval_persisted: false"));
    assert!(out.contains("stewardship_persisted: true"));
    assert!(out.contains("stewardship_decision_id: stewardship/approved_for_promotion/"));
    assert!(out.contains("catalog_root: .workflow-os/catalog"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded steward review reason"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());

    let stewardship_dir = project.path().join(".workflow-os/catalog/stewardship");
    let records = fs::read_dir(&stewardship_dir)
        .expect("stewardship directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("stewardship records can be read");
    assert_eq!(records.len(), 1);
    let record = fs::read_to_string(records[0].path()).expect("stewardship record is readable");
    assert!(record.contains(r#""decision_kind": "approved_for_promotion""#));
    assert!(record.contains(r#""workflow_id": "local/repo-implementation""#));
    assert!(record.contains(r#""draft_path": "workflows/drafts/repo-implementation.workflow.yml""#));
    assert!(record.contains(r#""candidate_content_hash""#));
    assert!(!record.contains("bounded-governed-implementation"));
}

#[test]
fn author_workflow_steward_review_persist_json_is_bounded() {
    let project = TestProject::new("author-workflow-steward-review-persist-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains(r#""mode":"author_workflow_steward_review_persisted""#));
    assert!(out.contains(r#""files_written":true"#));
    assert!(out.contains(r#""workflow_files_written":false"#));
    assert!(out.contains(r#""catalog_records_written":true"#));
    assert!(out.contains(r#""workflow_registered":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""approval_persisted":false"#));
    assert!(out.contains(r#""stewardship_persisted":true"#));
    assert!(out.contains(r#""stewardship_decision_id":"stewardship/approved_for_promotion/"#));
    assert!(out.contains(r#""catalog_root":".workflow-os/catalog""#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded steward review reason"));
}

#[test]
fn author_workflow_steward_review_catalog_root_requires_persistence() {
    let project = TestProject::new("author-workflow-steward-review-root-no-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--catalog-root",
            ".workflow-os/catalog",
        ],
    );

    assert!(!review.status.success());
    assert!(stderr(&review).contains("--catalog-root requires --persist-stewardship"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_steward_review_persist_rejects_unsafe_catalog_root_without_leakage() {
    let project = TestProject::new("author-workflow-steward-review-unsafe-root");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
            "--catalog-root",
            "../secret-token-catalog",
        ],
    );

    assert!(!review.status.success());
    assert!(stderr(&review).contains("cli.workflow_catalog.catalog_root_rejected"));
    assert!(!stdout(&review).contains("secret-token-catalog"));
    assert!(!stderr(&review).contains("secret-token-catalog"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_steward_review_duplicate_persistence_fails_closed() {
    let project = TestProject::new("author-workflow-steward-review-duplicate-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let args = [
        "author",
        "workflow",
        "steward-review",
        "--draft",
        "workflows/drafts/repo-implementation.workflow.yml",
        "--decision",
        "approved-for-promotion",
        "--reviewer",
        "user/workflow-steward",
        "--reason",
        "bounded steward review reason",
        "--persist-stewardship",
    ];
    let first = workflow_os(&project, &args);
    assert!(first.status.success(), "{}", stderr(&first));
    let second = workflow_os(&project, &args);
    assert!(!second.status.success());
    assert!(stderr(&second).contains("cli.workflow_authoring.stewardship_persist_failed"));
    assert!(!stdout(&second).contains("bounded steward review reason"));
    assert!(!stderr(&second).contains("bounded steward review reason"));

    let records = fs::read_dir(project.path().join(".workflow-os/catalog/stewardship"))
        .expect("stewardship directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("stewardship records can be read");
    assert_eq!(records.len(), 1);
}

#[test]
fn author_workflow_steward_review_non_authorizing_decision_stays_preview_only() {
    let project = TestProject::new("author-workflow-steward-review-needs-changes");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let draft = "workflows/drafts/repo-implementation.workflow.yml";
    let original = fs::read(project.path().join(draft)).expect("original draft bytes");
    for (decision, label) in [
        ("needs-changes", "needs_changes"),
        ("denied", "denied"),
        ("deferred", "deferred"),
    ] {
        let args = [
            "author",
            "workflow",
            "steward-review",
            "--draft",
            draft,
            "--decision",
            decision,
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded non-authorizing review",
        ];
        let review = workflow_os(&project, &args);
        assert!(review.status.success(), "{}", stderr(&review));
        let out = stdout(&review);
        assert!(out.contains("status: not_authorized"));
        assert!(out.contains(&format!("decision: {label}")));
        assert!(out
            .contains("approval_allows: none; this decision grants no future promotion authority"));
        assert!(out.contains("approval_does_not_allow: future promotion, file movement,"));
        assert!(out.contains("next_action: keep_draft_inactive_until_steward_decision_changes"));
        assert!(out.contains("workflow_promoted: false"));
        let mut json_args = vec!["--json"];
        json_args.extend_from_slice(&args);
        let review = workflow_os(&project, &json_args);
        assert!(review.status.success(), "{}", stderr(&review));
        let value: serde_json::Value = serde_json::from_str(&stdout(&review)).expect("review JSON");
        let card = &value["author_workflow_steward_review"];
        assert_eq!(card["decision"], label);
        assert_eq!(card["status"], "not_authorized");
        assert_eq!(
            card["approval_allows"],
            "none; this decision grants no future promotion authority"
        );
        assert!(card["approval_does_not_allow"]
            .as_str()
            .expect("prohibitions")
            .starts_with("future promotion, file movement,"));
        assert_eq!(card["boundary"]["workflow_promoted"], false);
        assert_eq!(card["boundary"]["approval_persisted"], false);
    }
    assert_eq!(
        fs::read(project.path().join(draft)).expect("unchanged draft bytes"),
        original
    );
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.path().join(".workflow-os/catalog").exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_steward_review_blocks_failed_preflight_without_review() {
    let project = TestProject::new("author-workflow-steward-review-blocked");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let write = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );
    assert!(write.status.success(), "{}", stderr(&write));

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
        ],
    );

    assert!(!review.status.success());
    let out = stdout(&review);
    assert!(out.contains("status: review_blocked"));
    assert!(out.contains("remediation: steps:"));
    assert!(out.contains("draft_review_boundary: Keep edits in workflows/drafts/"));
    assert!(out.contains("workflow_id_still_draft_namespace"));
    assert!(out.contains("steps_missing"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(stderr(&review).contains("cli.workflow_authoring.steward_review_blocked"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_steward_review_json_is_bounded_and_non_mutating() {
    let project = TestProject::new("author-workflow-steward-review-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
        ],
    );

    assert!(review.status.success(), "{}", stderr(&review));
    let out = stdout(&review);
    assert!(out.contains(r#""mode":"author_workflow_steward_review_preview""#));
    assert!(out.contains(r#""status":"approved_for_future_promotion""#));
    assert!(out.contains(r#""candidate_workflow_id":"local/repo-implementation""#));
    assert!(out.contains(r#""workflow_registered":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""approval_persisted":false"#));
    assert!(out.contains(r#""runtime_state_created":false"#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded steward review reason"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_steward_review_rejects_secret_like_reason_without_leakage() {
    let project = TestProject::new("author-workflow-steward-review-secret-reason");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "contains-secret-value",
        ],
    );

    assert!(!review.status.success());
    assert!(stderr(&review).contains("workflow_authoring.steward_review.secret_like_value"));
    assert!(!stdout(&review).contains("contains-secret-value"));
    assert!(!stderr(&review).contains("contains-secret-value"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_promote_dry_run_validates_without_writing() {
    let project = TestProject::new("author-workflow-promote-dry-run");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
            "--dry-run",
        ],
    );

    assert!(promote.status.success(), "{}", stderr(&promote));
    let out = stdout(&promote);
    assert!(out.contains("mode: author_workflow_active_promotion_dry_run"));
    assert!(out.contains("status: active_promotion_dry_run"));
    assert!(out.contains("active_workflow_path: workflows/repo-implementation.workflow.yml"));
    assert!(out.contains("candidate_workflow_id: local/repo-implementation"));
    assert!(out.contains("pre_write_active_context_validated: true"));
    assert!(out.contains("post_write_project_validation: not_run_dry_run"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("active_workflow_file_written: false"));
    assert!(out.contains("draft_preserved: true"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(out.contains("approval_persisted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded active promotion review"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_promote_writes_one_active_file_and_project_validates() {
    let project = TestProject::new("author-workflow-promote-success");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );

    assert!(promote.status.success(), "{}", stderr(&promote));
    let out = stdout(&promote);
    assert!(out.contains("status: active_workflow_promoted"));
    assert!(out.contains("pre_write_active_context_validated: true"));
    assert!(out.contains("post_write_project_validation: passed"));
    assert!(out.contains("files_written: true"));
    assert!(out.contains("active_workflow_file_written: true"));
    assert!(out.contains("workflow_promoted: true"));
    assert!(out.contains("draft_preserved: true"));
    assert!(out.contains("approval_persisted: false"));
    assert!(out.contains("commands_executed: false"));
    assert!(out.contains("providers_called: false"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(out.contains("report_artifact_written: false"));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded active promotion review"));
    assert!(project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(project
        .path()
        .join("workflows/drafts/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());

    let validate = workflow_os(&project, &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));
}

#[test]
fn author_workflow_promote_persists_catalog_record_when_requested() {
    let project = TestProject::new("author-workflow-promote-catalog-record");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );
    assert!(review.status.success(), "{}", stderr(&review));
    let decision_id = stewardship_decision_id(&review);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
            "--persist-catalog-record",
            "--stewardship-decision-id",
            &decision_id,
        ],
    );

    assert!(promote.status.success(), "{}", stderr(&promote));
    let out = stdout(&promote);
    assert!(out.contains("status: active_workflow_promoted"));
    assert!(out.contains("catalog_record_persistence_requested: true"));
    assert!(out.contains("catalog_records_written: true"));
    assert!(out.contains("catalog_record_id: catalog/workflow/"));
    assert!(out.contains("catalog_root: .workflow-os/catalog"));
    assert!(out.contains(&format!("stewardship_decision_id: {decision_id}")));
    assert!(out.contains("stewardship_decision_verified: true"));
    assert!(out.contains("runtime_state_created: false"));
    assert!(!out.contains("bounded active promotion review"));
    assert!(!out.contains("bounded steward review reason"));

    let workflow_records = fs::read_dir(project.path().join(".workflow-os/catalog/workflows"))
        .expect("workflow catalog directory exists")
        .collect::<Result<Vec<_>, _>>()
        .expect("workflow catalog records can be read");
    assert_eq!(workflow_records.len(), 1);
    let record = fs::read_to_string(workflow_records[0].path()).expect("catalog record readable");
    assert!(record.contains(r#""workflow_id": "local/repo-implementation""#));
    assert!(record.contains(r#""workflow_path": "workflows/repo-implementation.workflow.yml""#));
    assert!(record.contains(r#""lifecycle_status": "active""#));
    assert!(record.contains(&format!(
        r#""latest_stewardship_decision_id": "{decision_id}""#
    )));
    assert!(!record.contains("bounded-governed-implementation"));
}

#[test]
fn author_workflow_promote_default_remains_without_catalog_write() {
    let project = TestProject::new("author-workflow-promote-no-catalog-record");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );

    assert!(promote.status.success(), "{}", stderr(&promote));
    let out = stdout(&promote);
    assert!(out.contains("catalog_record_persistence_requested: false"));
    assert!(out.contains("catalog_records_written: false"));
    assert!(!project
        .path()
        .join(".workflow-os/catalog/workflows")
        .exists());
}

#[test]
fn author_workflow_promote_catalog_root_requires_persistence_flag() {
    let project = TestProject::new("author-workflow-promote-root-no-persist");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
            "--catalog-root",
            ".workflow-os/catalog",
        ],
    );

    assert!(!promote.status.success());
    assert!(stderr(&promote).contains("--catalog-root requires --persist-catalog-record"));
    assert!(!project.path().join(".workflow-os/catalog").exists());
}

#[test]
fn author_workflow_promote_rejects_stale_stewardship_decision_before_writing() {
    let project = TestProject::new("author-workflow-promote-stale-stewardship");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    let review = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "steward-review",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--decision",
            "approved-for-promotion",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded steward review reason",
            "--persist-stewardship",
        ],
    );
    assert!(review.status.success(), "{}", stderr(&review));
    let decision_id = stewardship_decision_id(&review);
    project.write(
        "workflows/drafts/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/repo-implementation
version: v0
display_name: Repo Implementation Updated
description: Updated governed implementation workflow candidate.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: bounded-updated-implementation
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
  latency_tracking: true
",
    );

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
            "--persist-catalog-record",
            "--stewardship-decision-id",
            &decision_id,
        ],
    );

    assert!(!promote.status.success());
    assert!(
        stderr(&promote).contains("cli.workflow_authoring.promotion_stewardship_record_mismatch")
    );
    assert!(!stderr(&promote).contains("bounded-updated-implementation"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project
        .path()
        .join(".workflow-os/catalog/workflows")
        .exists());
}

#[test]
fn author_workflow_promote_json_is_bounded() {
    let project = TestProject::new("author-workflow-promote-json");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "--json",
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
            "--dry-run",
        ],
    );

    assert!(promote.status.success(), "{}", stderr(&promote));
    let out = stdout(&promote);
    assert!(out.contains(r#""mode":"author_workflow_active_promotion_dry_run""#));
    assert!(out.contains(r#""status":"active_promotion_dry_run""#));
    assert!(out.contains(r#""active_workflow_path":"workflows/repo-implementation.workflow.yml""#));
    assert!(out.contains(r#""pre_write_active_context_validated":true"#));
    assert!(out.contains(r#""active_workflow_file_written":false"#));
    assert!(out.contains(r#""workflow_promoted":false"#));
    assert!(out.contains(r#""approval_persisted":false"#));
    assert!(!out.contains("bounded-governed-implementation"));
    assert!(!out.contains("bounded active promotion review"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_promote_rejects_active_output_overwrite_before_writing() {
    let project = TestProject::new("author-workflow-promote-output-exists");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);
    project.write(
        "workflows/repo-implementation.workflow.yml",
        r"
schema_version: workflowos.dev/v0
id: local/existing-active
version: v0
display_name: Existing Active
description: Existing active workflow occupying the promotion output path.
owner:
  owning_team: workflow-stewards
  maintainer: user/workflow-steward
  escalation_contact: user/workflow-escalation
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: manual-start
    kind: manual
steps:
  - id: report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: existing-active
        to: task
    policy_requirements:
      - id: local/allow
    approval_policy:
      policy:
        id: default/governed-work
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
observability_requirements:
  tracing: true
  latency_tracking: true
",
    );

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );

    assert!(!promote.status.success());
    assert!(
        stderr(&promote).contains("cli.workflow_authoring.active_promotion_output_exists"),
        "{}",
        stderr(&promote)
    );
    assert!(!stderr(&promote).contains("bounded-governed-implementation"));
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_promote_blocks_failed_preflight_before_writing() {
    let project = TestProject::new("author-workflow-promote-blocked");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let write = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "--from-recommendation",
            "first_run.repo_implementation",
            "--output",
            "workflows/drafts/repo-implementation.workflow.yml",
        ],
    );
    assert!(write.status.success(), "{}", stderr(&write));

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "bounded active promotion review",
        ],
    );

    assert!(!promote.status.success());
    let out = stdout(&promote);
    assert!(out.contains("status: active_promotion_blocked"));
    assert!(out.contains("pre_write_active_context_validated: false"));
    assert!(out.contains("workflow_id_still_draft_namespace"));
    assert!(out.contains("files_written: false"));
    assert!(out.contains("workflow_promoted: false"));
    assert!(stderr(&promote).contains("cli.workflow_authoring.active_promotion_blocked"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn author_workflow_promote_rejects_secret_like_reason_without_leakage() {
    let project = TestProject::new("author-workflow-promote-secret-reason");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    write_promotable_workflow_draft(&project);

    let promote = workflow_os(
        &project,
        &[
            "author",
            "workflow",
            "promote",
            "--draft",
            "workflows/drafts/repo-implementation.workflow.yml",
            "--reviewer",
            "user/workflow-steward",
            "--reason",
            "contains-secret-value",
        ],
    );

    assert!(!promote.status.success());
    assert!(stderr(&promote).contains("workflow_authoring.steward_review.secret_like_value"));
    assert!(!stdout(&promote).contains("contains-secret-value"));
    assert!(!stderr(&promote).contains("contains-secret-value"));
    assert!(!project
        .path()
        .join("workflows/repo-implementation.workflow.yml")
        .exists());
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_detects_package_metadata_without_copying_script_payloads() {
    let project = TestProject::new("first-run-package-metadata");
    project.write(
        "package.json",
        r#"{
  "name": "metadata-fixture",
  "scripts": {
    "build": "tsc",
    "test": "node test.js --token=secret-package-script-token",
    "lint": "xo"
  },
  "devDependencies": {
    "typescript": "5.0.0",
    "secret-dependency-marker": "1.0.0"
  }
}"#,
    );
    project.write("package-lock.json", "{}");
    project.write("tsconfig.json", "{}");
    project.write("source/index.ts", "export const value = 1;");
    project.write("test/test.ts", "import '../source/index.ts';");
    project.write(".github/workflows/ci.yml", "name: CI");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("safe_repo_metadata:"));
    assert!(out.contains("  package_json: present"));
    assert!(out.contains("  package_manager: npm"));
    assert!(out.contains("  package_scripts: build|lint|test"));
    assert!(out.contains("  typescript: present"));
    assert!(out.contains("  typescript_markers: dependency_typescript|tsconfig_json"));
    assert!(out.contains("  github_workflows: 1"));
    assert!(out.contains("  source_dirs: source"));
    assert!(out.contains("  test_dirs: test"));
    assert!(out.contains("  workflow_os_scaffold_dirs: tests"));
    assert!(out.contains("workflow_discovery_recommendations: 10"));
    assert!(out.contains(
        "  - detected TypeScript/package metadata can guide implementation and validation workflows"
    ));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.typescript_implementation kind=create_workflow target=project#1 status=review_only summary=typescript_implementation_workflow"));
    assert!(out.contains("workflow_candidate: first_run.typescript_implementation"));
    assert!(out.contains(
        "rationale=repo_metadata.package_json_present|repo_metadata.typescript_detected"
    ));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.package_validation_obligations kind=add_evidence_check_requirements target=project#1 status=review_only summary=add_package_validation_obligations"));
    assert!(out.contains("validation_candidate: first_run.package_validation_obligations"));
    assert!(out.contains("review TypeScript package metadata and decide required build, test, lint, and typecheck obligations"));
    assert!(!out.contains("secret-package-script-token"));
    assert!(!out.contains("secret-dependency-marker"));
    assert!(!out.contains("node test.js"));
    assert!(!out.contains("\"tsc\""));
    assert!(!out.contains("xo"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_default_authoring_guidance_selects_typescript_recommendation() {
    let project = TestProject::new("first-run-typescript-authoring-guidance");
    project.write(
        "package.json",
        r#"{
  "scripts": {
    "build": "secret-build-command",
    "test": "secret-test-command"
  },
  "devDependencies": {
    "typescript": "5.0.0"
  }
}"#,
    );
    project.write("tsconfig.json", "{}");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("authoring_command_guidance:"));
    assert!(out.contains(
        "  - inspect_recommendation: workflow-os first-run --recommendation first_run.typescript_implementation"
    ));
    assert!(out.contains(
        "  - preview_authoring: workflow-os author workflow --from-recommendation first_run.typescript_implementation --dry-run"
    ));
    assert!(out.contains("  - posture: review_only_non_mutating"));
    assert!(!out.contains("secret-build-command"));
    assert!(!out.contains("secret-test-command"));
    assert!(!out.contains("--output workflows/drafts"));
    assert!(!out.contains("author workflow promote"));
    assert!(!out.contains("provider"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_json_reports_bounded_package_metadata() {
    let project = TestProject::new("first-run-package-metadata-json");
    project.write(
        "package.json",
        r#"{
  "scripts": {
    "build": "secret-build-command",
    "prepare": "secret-prepare-command",
    "release": "secret-release-command"
  },
  "dependencies": {
    "tsx": "4.0.0"
  }
}"#,
    );
    project.write("pnpm-lock.yaml", "");
    project.write("src/lib.ts", "export {};");
    project.write("tests/lib.test.ts", "import '../src/lib.ts';");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["--json", "first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""safe_repo_metadata":{"package_json":{"present":true"#));
    assert!(out.contains(r#""package_manager":"pnpm""#));
    assert!(out.contains(r#""common_script_keys":["build","prepare","release"]"#));
    assert!(out.contains(r#""typescript_detected":true"#));
    assert!(out.contains(r#""typescript_markers":["dependency_tsx"]"#));
    assert!(out.contains(r#""conventional_source_dirs":["src"]"#));
    assert!(out.contains(r#""conventional_test_dirs":["tests"]"#));
    assert!(out.contains(r#""workflow_os_scaffold_dirs":[]"#));
    assert!(out.contains(r#""id":"first_run.typescript_implementation""#));
    assert!(out.contains(r#""id":"first_run.package_validation_obligations""#));
    assert!(out.contains(r#""workflow_candidate: first_run.typescript_implementation""#));
    assert!(out.contains(r#""validation_candidate: first_run.package_validation_obligations""#));
    assert!(!out.contains("secret-build-command"));
    assert!(!out.contains("secret-prepare-command"));
    assert!(!out.contains("secret-release-command"));
    assert!(!out.contains(r#""tsx":"#));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_separates_scaffold_only_test_dir_from_repo_metadata() {
    let project = TestProject::new("first-run-scaffold-test-dir-provenance");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let verbose = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(verbose.status.success(), "{}", stderr(&verbose));
    let out = stdout(&verbose);
    assert!(out.contains("safe_repo_metadata:"));
    assert!(out.contains("  test_dirs: none"));
    assert!(out.contains("  workflow_os_scaffold_dirs: tests"));

    let json = workflow_os(&project, &["--json", "first-run"]);

    assert!(json.status.success(), "{}", stderr(&json));
    let out = stdout(&json);
    assert!(out.contains(r#""conventional_test_dirs":[]"#));
    assert!(out.contains(r#""workflow_os_scaffold_dirs":["tests"]"#));
}

#[test]
fn first_run_detects_broader_ecosystem_metadata_without_copying_payloads() {
    let project = TestProject::new("first-run-broader-ecosystem-metadata");
    project.write(
        "Cargo.toml",
        "[package]\nname = \"secret-rust-package-name\"\n",
    );
    project.write("Cargo.lock", "secret-cargo-lock-payload");
    project.write(
        "pyproject.toml",
        "[project]\nname = \"secret-python-project-name\"\n",
    );
    project.write("uv.lock", "secret-python-lock-payload");
    project.write("go.mod", "module example.com/secret-go-module\n");
    project.write("go.sum", "secret-go-sum-payload");
    project.write(".github/workflows/ci.yaml", "name: secret-ci-workflow-name");
    project.write("src/lib.rs", "pub fn secret_source_payload() {}");
    project.write("tests/integration.rs", "secret-test-payload");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out
        .contains("  - detected Rust metadata can guide implementation and validation workflows"));
    assert!(out.contains("  cargo_toml: present"));
    assert!(out.contains("  cargo_lock: present"));
    assert!(out.contains("  pyproject_toml: present"));
    assert!(out.contains("  python_lock_files: uv_lock"));
    assert!(out.contains("  go_mod: present"));
    assert!(out.contains("  go_sum: present"));
    assert!(out.contains("  github_workflows: 1"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.rust_implementation kind=create_workflow target=project#1 status=review_only summary=rust_implementation_workflow"));
    assert!(out.contains("workflow_candidate: first_run.rust_implementation"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.rust_validation_obligations kind=add_evidence_check_requirements target=project#1 status=review_only summary=add_rust_validation_obligations"));
    assert!(out.contains("validation_candidate: first_run.rust_validation_obligations"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.python_implementation kind=create_workflow target=project#1 status=review_only summary=python_implementation_workflow"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.python_validation_obligations kind=add_evidence_check_requirements target=project#1 status=review_only summary=add_python_validation_obligations"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.go_implementation kind=create_workflow target=project#1 status=review_only summary=go_implementation_workflow"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.go_validation_obligations kind=add_evidence_check_requirements target=project#1 status=review_only summary=add_go_validation_obligations"));
    assert!(out.contains("workflow_discovery_recommendation: id=first_run.github_actions_ci_evidence kind=add_evidence_check_requirements target=project#1 status=review_only summary=add_github_actions_ci_evidence_obligations"));
    assert!(out.contains(
        "review Rust metadata and decide required fmt, clippy, test, and release obligations"
    ));
    assert!(out.contains("review Python metadata and decide required test, lint, typecheck, and packaging obligations"));
    assert!(out.contains(
        "review Go metadata and decide required test, vet, build, and module obligations"
    ));
    assert!(
        out.contains("review GitHub Actions workflow presence and decide CI evidence obligations")
    );
    assert!(!out.contains("secret-rust-package-name"));
    assert!(!out.contains("secret-cargo-lock-payload"));
    assert!(!out.contains("secret-python-project-name"));
    assert!(!out.contains("secret-python-lock-payload"));
    assert!(!out.contains("secret-go-module"));
    assert!(!out.contains("secret-go-sum-payload"));
    assert!(!out.contains("secret-ci-workflow-name"));
    assert!(!out.contains("secret_source_payload"));
    assert!(!out.contains("secret-test-payload"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_json_reports_broader_ecosystem_metadata_bounded() {
    let project = TestProject::new("first-run-broader-ecosystem-metadata-json");
    project.write("Cargo.toml", "[package]\nname = \"secret-rust-json\"\n");
    project.write("Cargo.lock", "secret-cargo-json-lock");
    project.write(
        "pyproject.toml",
        "[project]\nname = \"secret-python-json\"\n",
    );
    project.write("poetry.lock", "secret-poetry-lock");
    project.write("go.mod", "module example.com/secret-json-module\n");
    project.write("go.sum", "secret-go-json-sum");
    project.write(
        ".github/workflows/release.yml",
        "name: secret-release-workflow",
    );
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));

    let output = workflow_os(&project, &["--json", "first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""cargo_toml_present":true"#));
    assert!(out.contains(r#""cargo_lock_present":true"#));
    assert!(out.contains(r#""pyproject_toml_present":true"#));
    assert!(out.contains(r#""python_lock_files":["poetry_lock"]"#));
    assert!(out.contains(r#""go_mod_present":true"#));
    assert!(out.contains(r#""go_sum_present":true"#));
    assert!(out.contains(r#""github_workflow_count":1"#));
    assert!(out.contains(r#""github_actions_detected":true"#));
    assert!(out.contains(r#""id":"first_run.rust_implementation""#));
    assert!(out.contains(r#""id":"first_run.python_implementation""#));
    assert!(out.contains(r#""id":"first_run.go_implementation""#));
    assert!(out.contains(r#""id":"first_run.github_actions_ci_evidence""#));
    assert!(!out.contains("secret-rust-json"));
    assert!(!out.contains("secret-cargo-json-lock"));
    assert!(!out.contains("secret-python-json"));
    assert!(!out.contains("secret-poetry-lock"));
    assert!(!out.contains("secret-json-module"));
    assert!(!out.contains("secret-go-json-sum"));
    assert!(!out.contains("secret-release-workflow"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_discloses_configured_owner_without_printing_owner_values() {
    let project = TestProject::new("first-run-configured-owner");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let workflow_path = project
        .path()
        .join("workflows")
        .join("first-run-governance.workflow.yml");
    let workflow = fs::read_to_string(&workflow_path)
        .expect("workflow scaffold exists")
        .replace("local-maintainers", "platform-governance")
        .replace("local-maintainer", "platform-owner");
    fs::write(&workflow_path, workflow).expect("workflow owner is updated");
    let skill_path = project
        .path()
        .join("skills")
        .join("first-run-report.skill.yml");
    let skill = fs::read_to_string(&skill_path)
        .expect("skill scaffold exists")
        .replace("local-maintainers", "platform-governance")
        .replace("local-maintainer", "platform-owner");
    fs::write(&skill_path, skill).expect("skill owner is updated");
    for relative_path in [
        "workflows/first-run-report-artifact.workflow.yml",
        "skills/first-run-report-artifact.skill.yml",
    ] {
        let path = project.path().join(relative_path);
        let content = fs::read_to_string(&path)
            .expect("artifact scaffold exists")
            .replace("local-maintainers", "platform-governance")
            .replace("local-maintainer", "platform-owner");
        fs::write(path, content).expect("artifact owner is updated");
    }

    let output = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("ownership: configured"));
    assert!(out.contains("escalation: configured"));
    assert!(!out.contains("platform-governance"));
    assert!(!out.contains("platform-owner"));
}

#[test]
fn first_run_ownership_escalation_check_reports_missing_metadata_without_leaking_values() {
    let project = TestProject::new("first-run-missing-owner-escalation");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let workflow_path = project
        .path()
        .join("workflows")
        .join("first-run-governance.workflow.yml");
    let workflow = fs::read_to_string(&workflow_path)
        .expect("workflow scaffold exists")
        .replace("  owning_team: local-maintainers\n", "")
        .replace("  maintainer: local-maintainer\n", "")
        .replace("  escalation_contact: local-maintainer\n", "");
    fs::write(&workflow_path, workflow).expect("workflow owner metadata is updated");
    let skill_path = project
        .path()
        .join("skills")
        .join("first-run-report.skill.yml");
    let skill = fs::read_to_string(&skill_path)
        .expect("skill scaffold exists")
        .replace("  owning_team: local-maintainers\n", "")
        .replace("  maintainer: local-maintainer\n", "")
        .replace("  escalation_contact: local-maintainer\n", "");
    fs::write(&skill_path, skill).expect("skill owner metadata is updated");
    for relative_path in [
        "workflows/first-run-report-artifact.workflow.yml",
        "skills/first-run-report-artifact.skill.yml",
    ] {
        let path = project.path().join(relative_path);
        let content = fs::read_to_string(&path)
            .expect("artifact scaffold exists")
            .replace("  owning_team: local-maintainers\n", "")
            .replace("  maintainer: local-maintainer\n", "")
            .replace("  escalation_contact: local-maintainer\n", "");
        fs::write(path, content).expect("artifact owner metadata is updated");
    }

    let output = workflow_os(&project, &["first-run", "--verbose"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("ownership: missing"));
    assert!(out.contains("escalation: missing"));
    assert!(out.contains("ownership_escalation_check: warnings"));
    assert!(out.contains("ownership_missing_owner: 4"));
    assert!(out.contains("escalation_missing_contact: 4"));
    assert!(out.contains(
        "ownership_escalation_finding: target=workflow#1 code=ownership.missing_owner severity=warning"
    ));
    assert!(out.contains(
        "ownership_escalation_finding: target=skill#1 code=escalation.missing_contact severity=warning"
    ));
    assert!(!out.contains("local-maintainer"));
    assert!(!out.contains("local-maintainers"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_missing_manifest_fails_actionably_without_writes() {
    let project = TestProject::new("first-run-missing");

    let output = workflow_os(&project, &["first-run"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.first_run.manifest_missing"));
    assert!(stderr(&output).contains("init-repo-governance"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_invalid_project_fails_without_leaking_secret_like_contents() {
    let project = TestProject::new("first-run-invalid");
    project.write("workflow-os.yml", "secret-token-first-run-invalid: [");

    let output = workflow_os(&project, &["first-run"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.first_run.validation_failed"));
    assert!(!stderr(&output).contains("secret-token-first-run-invalid"));
    assert!(!project.state_root().exists());
}

#[test]
fn first_run_does_not_copy_raw_repo_payloads_or_create_artifacts() {
    let project = TestProject::new("first-run-no-payload-copy");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let manifest_path = project.path().join("workflow-os.yml");
    let manifest = fs::read_to_string(&manifest_path)
        .expect("manifest exists")
        .replace(
            "value: first-run",
            "value: raw-config-value-should-not-print",
        );
    fs::write(manifest_path, manifest).expect("manifest is updated with raw config marker");
    let workflow_path = project
        .path()
        .join("workflows")
        .join("first-run-governance.workflow.yml");
    let workflow = fs::read_to_string(&workflow_path)
        .expect("workflow scaffold exists")
        .replace(
            "First-run governance posture",
            "raw-mapping-literal-should-not-print",
        );
    fs::write(workflow_path, workflow).expect("workflow scaffold is updated");
    project.write(
        "src/app.rs",
        "raw-provider-payload secret-token-command-output raw-parser-payload",
    );

    let output = workflow_os(&project, &["first-run"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(!out.contains("raw-provider-payload"));
    assert!(!out.contains("secret-token-command-output"));
    assert!(!out.contains("raw-parser-payload"));
    assert!(!out.contains("raw-config-value-should-not-print"));
    assert!(!out.contains("raw-mapping-literal-should-not-print"));
    assert!(!project.state_root().exists());
    assert!(!project.path().join(".workflow-os").join("reports").exists());
}

#[test]
fn first_run_discloses_authoritative_execution_activation_in_verbose_and_json_output() {
    let project = TestProject::new("first-run-authoritative-activation");
    project.write_valid_project(false, false);
    project.declare_authoritative_governance();

    let verbose = workflow_os(&project, &["first-run", "--verbose"]);
    assert!(verbose.status.success(), "{}", stderr(&verbose));
    let verbose_out = stdout(&verbose);
    assert!(verbose_out.contains("project_validation_path: configured_not_run"));
    assert!(verbose_out.contains("profile_posture_scope: first_run_analysis_only"));
    assert!(verbose_out.contains("authoritative_execution: configured_for_eligible_runs"));
    assert!(verbose_out
        .contains("authoritative_execution_scope: eligible_governed_project_validation_only"));
    assert!(verbose_out.contains("repository_enforcement: not_established_by_this_inspection"));
    assert!(verbose_out.contains("authoritative_execution_profile: observe_and_report"));
    assert!(verbose_out
        .contains("authoritative_execution_local_check_profile: workflow_os_project_validation"));

    let json = workflow_os(&project, &["--json", "first-run"]);
    assert!(json.status.success(), "{}", stderr(&json));
    let value: serde_json::Value =
        serde_json::from_str(stdout(&json).trim()).expect("first-run JSON parses");
    assert_eq!(value["authoritative_execution"]["declared"], true);
    assert_eq!(value["authoritative_execution"]["supported"], true);
    assert_eq!(value["authoritative_execution"]["enforced"], true);
    assert_eq!(value["profile_posture_scope"], "first_run_analysis_only");
    assert_eq!(value["project_validation_path"], "configured_not_run");
    assert_eq!(
        value["repository_enforcement"],
        "not_established_by_this_inspection"
    );
    assert_eq!(
        value["authoritative_execution"]["enforcement_scope"],
        "eligible_governed_project_validation_only"
    );
    assert_eq!(
        value["authoritative_execution"]["local_check_ran_in_this_command"],
        false
    );
    assert_eq!(value["checks"], "skipped");
    assert!(!project.state_root().exists());
    assert_eq!(
        value["authoritative_execution"]["local_check_profile"],
        "workflow_os_project_validation"
    );
}

#[test]
fn run_minimal_local_workflow() {
    let project = TestProject::new("run-minimal");
    project.write_valid_project(false, false);

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("status: Completed"));
}

#[test]
fn next_action_recovers_ordinary_wait_without_creating_a_presentation() {
    let project = TestProject::new("next-action-wait-no-proof");
    project.write_valid_project(true, false);
    let missing = workflow_os(&project, &["next-action", "missing-run"]);
    assert!(!missing.status.success());
    assert!(!project.state_root().exists());
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run = run_id(&waiting);
    let before = run_events(&project, &run);
    let preview = workflow_os(&project, &["--json", "next-action", &run]);
    assert!(preview.status.success(), "{}", stderr(&preview));
    let card: serde_json::Value = serde_json::from_slice(&preview.stdout).expect("waiting card");
    assert_eq!(card["mode"], "waiting_approval_preview");
    assert_eq!(card["status"], "waiting_for_approval");
    assert_eq!(card["approval_subject"], "step");
    assert_eq!(card["presentation_posture"], "not_recorded");
    assert!(card["approval_handoff"].is_null());
    assert_eq!(card["execution_authorized"], false);
    assert_eq!(run_events(&project, &run), before);
    assert_eq!(
        LocalStateBackend::for_inspection(project.state_root())
            .list_approval_presentation_records(&WorkflowRunId::new(run).expect("run"))
            .expect("presentation records"),
        [] as [workflow_core::ApprovalPresentationRecord; 0]
    );
}

fn assert_waiting_approval_card(
    project: &TestProject,
    run: &str,
    expected_id: &str,
    subject: &str,
) -> serde_json::Value {
    let before = run_events(project, run);
    let preview = workflow_os(project, &["--json", "next-action", run]);
    assert!(preview.status.success(), "{}", stderr(&preview));
    let card: serde_json::Value = serde_json::from_slice(&preview.stdout).expect("waiting card");
    assert_eq!(card["run_id"], run);
    assert_eq!(card["approval_id"], expected_id);
    assert_eq!(card["approval_subject"], subject);
    assert_eq!(card["presentation_posture"], "recorded_not_revalidated");
    assert!(card["approval_handoff"]["approved_scope"].is_string());
    assert!(card["approval_handoff"].get("next_action").is_none());
    assert_eq!(card["execution_authorized"], false);
    assert!(card.get("allowed_next_action").is_none());
    assert_eq!(run_events(project, run), before);
    card["approval_handoff"]["presentation_id"].clone()
}

#[test]
fn next_action_does_not_choose_between_two_saved_approval_presentations() {
    let project = TestProject::new("next-action-ambiguous-proof");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run = run_id(&waiting);
    let typed_run = WorkflowRunId::new(&run).expect("run");
    let backend = LocalStateBackend::for_inspection(project.state_root());
    let original = backend
        .list_approval_presentation_records(&typed_run)
        .expect("presentations");
    assert_eq!(original.len(), 1);
    let mut record = serde_json::to_value(&original[0]).expect("serialize fixture presentation");
    record["presentation_id"] = serde_json::json!("presentation/second-review");
    let second = serde_json::from_value(record).expect("valid distinct presentation record");
    backend
        .write_approval_presentation_record(&second)
        .expect("record second presentation");
    let events = run_events(&project, &run);

    let preview = workflow_os(&project, &["--json", "next-action", &run]);
    assert!(preview.status.success(), "{}", stderr(&preview));
    let card: serde_json::Value = serde_json::from_slice(&preview.stdout).expect("waiting card");
    assert_eq!(card["presentation_posture"], "ambiguous");
    assert!(card["approval_handoff"].is_null());
    assert_eq!(card["execution_authorized"], false);
    assert_eq!(run_events(&project, &run), events);
    assert_eq!(
        backend
            .list_approval_presentation_records(&typed_run)
            .expect("presentations")
            .len(),
        2
    );
}

#[test]
fn next_action_summarizes_terminal_run_without_mutating_events() {
    let project = TestProject::new("next-action-terminal");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let run_id = "run-next-action-terminal";
    let run = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "run",
            "local/main",
            "--run-id",
            run_id,
        ],
    );
    assert!(run.status.success(), "{}", stderr(&run));
    let events_before = run_events(&project, run_id);

    let preview = workflow_os(&project, &["next-action", run_id]);
    assert!(preview.status.success(), "{}", stderr(&preview));
    assert!(stdout(&preview).contains("status: Completed"));
    assert!(stdout(&preview).contains("next_action: none; run is terminal"));
    assert!(stdout(&preview).contains("inspect: workflow-os inspect run-next-action-terminal"));
    assert_eq!(run_events(&project, run_id), events_before);
    assert!(!stdout(&preview).contains("allowed_next_action"));
}

#[test]
fn next_action_summarizes_denied_local_run_as_failed_not_allowed() {
    let project = TestProject::new("next-action-denied");
    project.write_valid_project(true, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let id = run_id(&run);
    let gate = approval_id(&run);
    let denied = workflow_os(
        &project,
        &["approve", &id, &gate, "--deny", "--reason", "not approved"],
    );
    assert!(denied.status.success(), "{}", stderr(&denied));
    let before = run_events(&project, &id);
    let preview = workflow_os(&project, &["--json", "next-action", &id]);
    assert!(preview.status.success(), "{}", stderr(&preview));
    let value: serde_json::Value =
        serde_json::from_slice(&preview.stdout).expect("terminal summary");
    assert_eq!(value["mode"], "terminal_summary");
    assert_eq!(value["status"], "failed");
    assert_eq!(value["terminal"], true);
    assert_eq!(value["execution_authorized"], false);
    assert_eq!(value["next_action"], "none");
    assert_eq!(value["status_args"], serde_json::json!(["status", id]));
    assert_eq!(value["inspect_args"], serde_json::json!(["inspect", id]));
    assert!(value.get("allowed_next_action").is_none());
    assert_eq!(run_events(&project, &id), before);
}

#[test]
fn next_action_rejects_terminal_run_with_missing_bound_bundle() {
    let project = TestProject::new("next-action-terminal-missing-bundle");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let id = "run-next-action-missing-bundle";
    let run = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "run",
            "local/main",
            "--run-id",
            id,
        ],
    );
    assert!(run.status.success(), "{}", stderr(&run));
    let before = run_events(&project, id);
    fs::rename(
        project.state_root().join("immutable-run-bundles"),
        project.path().join("isolated-bundle"),
    )
    .expect("move the required bundle out of the test store");
    let result = workflow_os(&project, &["next-action", id]);
    assert!(!result.status.success());
    assert!(
        stderr(&result).contains("immutable_run_bundle"),
        "{}",
        stderr(&result)
    );
    assert_eq!(stdout(&result), "");
    assert_eq!(run_events(&project, id), before);
}

#[test]
fn help_discloses_read_only_next_action_preview() {
    let project = TestProject::new("next-action-help");

    let output = workflow_os(&project, &["next-action", "--help"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("next-action <run-id>"));
    assert!(stdout(&output).contains("without consuming it or changing run state"));
    assert!(!project.state_root().exists());
}

#[test]
fn authoritative_governance_quiet_run_uses_concise_default_output() {
    let project = TestProject::new("authoritative-quiet-run");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("status: Completed"));
    assert!(out.contains("governance: quiet_success"));
    assert!(out.contains("report: persisted report/run-"));
    assert!(out.contains("inspect: workflow-os inspect "));
    assert!(!out.contains("workflow_id:"));
    assert!(!out.contains("route:"));
    assert!(!out.contains("disclosure:"));
    assert!(!out.contains("governance_disclosure: visible"));
    assert!(!out.contains("local_check_result_reference_id:"));
    assert!(project.state_root().join("work_reports").exists());
}

#[test]
fn authoritative_governance_quiet_run_verbose_output_retains_bounded_detail() {
    let project = TestProject::new("authoritative-quiet-run-verbose");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let output = workflow_os(
        &project,
        &["--mock-all-local-skills", "run", "local/main", "--verbose"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("status: Completed"));
    assert!(out.contains("route: quiet_proceed"));
    assert!(out.contains("governance: proceed"));
    assert!(out.contains("disclosure: quiet"));
    assert!(out.contains("report: generated_in_memory"));
    assert!(out.contains("report_id: report/run-"), "{out}");
    assert!(out.contains("artifact: persisted"));
    assert!(out.contains("local_check_result_reference_id: authoritative-check/"));
    assert!(out.contains("inspect: workflow-os inspect "));
    assert!(project.state_root().join("work_reports").exists());
}

#[test]
fn authoritative_governance_report_artifact_retry_is_idempotent_and_inspectable() {
    let project = TestProject::new("authoritative-artifact-retry");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let run_id = "run-authoritative-artifact-retry";

    let first = workflow_os(
        &project,
        &[
            "--json",
            "--mock-all-local-skills",
            "run",
            "local/main",
            "--run-id",
            run_id,
        ],
    );
    assert!(first.status.success(), "{}", stderr(&first));
    let first_value: serde_json::Value =
        serde_json::from_str(stdout(&first).trim()).expect("first result is JSON");
    assert_eq!(first_value["report_artifact_posture"], "persisted");
    assert_eq!(first_value["report_id"], format!("report/{run_id}"));
    let first_events = run_events(&project, run_id);

    let retry = workflow_os(
        &project,
        &[
            "--json",
            "--mock-all-local-skills",
            "run",
            "local/main",
            "--run-id",
            run_id,
        ],
    );
    assert!(retry.status.success(), "{}", stderr(&retry));
    let retry_value: serde_json::Value =
        serde_json::from_str(stdout(&retry).trim()).expect("retry result is JSON");
    assert_eq!(retry_value["report_artifact_posture"], "already_persisted");
    assert_eq!(retry_value["report_id"], format!("report/{run_id}"));
    assert_eq!(run_events(&project, run_id), first_events);

    let inspect = workflow_os(&project, &["--json", "inspect", run_id]);
    assert!(inspect.status.success(), "{}", stderr(&inspect));
    let inspect_value: serde_json::Value =
        serde_json::from_str(stdout(&inspect).trim()).expect("inspect result is JSON");
    let artifacts = inspect_value["work_report_artifacts"]
        .as_array()
        .expect("artifact metadata array");
    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0]["report_id"], format!("report/{run_id}"));
    assert_eq!(artifacts[0]["run_id"], run_id);
    assert_eq!(artifacts[0]["terminal_status"], "completed");
    assert!(artifacts[0].get("work_report").is_none());
    assert!(!stdout(&inspect).contains("Only the closed project-validation"));
}

#[test]
fn ordinary_run_does_not_persist_work_report_artifacts() {
    let project = TestProject::new("ordinary-run-no-artifact");
    project.write_valid_project(false, false);

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stdout(&output).contains("report: persisted"));
    let run_id = WorkflowRunId::new(run_id(&output)).expect("run id");
    let backend = LocalStateBackend::new(project.state_root()).expect("state backend");
    assert_eq!(
        backend
            .list_work_report_artifacts(&run_id)
            .expect("artifacts list"),
        []
    );
}

#[test]
fn project_declaration_activates_authoritative_quiet_run_without_flag() {
    let project = TestProject::new("declared-authoritative-quiet-run");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains("status: Completed"));
    assert!(out.contains("governance: quiet_success"));
    assert!(!out.contains("route:"));
    assert!(out.contains("report: persisted report/run-"));
}

#[test]
fn run_verbose_rejects_non_authoritative_execution() {
    let project = TestProject::new("ordinary-run-verbose");
    project.write_valid_project(false, false);

    let output = workflow_os(
        &project,
        &["--mock-all-local-skills", "run", "local/main", "--verbose"],
    );

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains(
        "run --verbose requires authoritative governance through the validated project declaration"
    ));
    assert!(!project.state_root().exists());
}

fn printed_demo_approval_args(text: &str) -> Vec<&str> {
    text.lines()
        .find_map(|line| line.strip_prefix("  next_action: workflow-os "))
        .expect("printed approval continuation")
        .split_whitespace()
        .map(|arg| match arg {
            "user/<approver>" => "user/tester",
            "<bounded-reason>" => "reviewed-demo",
            _ => arg,
        })
        .collect()
}

fn assert_demo_terminal_replay(
    invoke: impl Fn(&[&str]) -> Output,
    state: &LocalStateBackend,
    id: &WorkflowRunId,
) {
    assert_eq!(
        state
            .rehydrate_run(id)
            .expect("completed run")
            .snapshot
            .status,
        WorkflowRunStatus::Completed
    );
    let events = state.read_events(id).expect("completed events");
    let replay = invoke(&[
        "--mock-all-local-skills",
        "run",
        "local/first-run-governance",
        "--run-id",
        id.as_str(),
    ]);
    assert!(replay.status.success(), "{}", stderr(&replay));
    assert_eq!(state.read_events(id).expect("replayed events"), events);
}

#[test]
fn scaffolded_demo_uses_printed_approval_commands_in_fresh_processes() {
    for deny_gate in [None, Some(0), Some(1)] {
        let project = TestProject::new("demo-copy-safe-approval");
        let invoke = |args: &[&str]| {
            Command::new(env!("CARGO_BIN_EXE_workflow-os"))
                .current_dir(project.path())
                .args(args)
                .output()
                .expect("workflow-os runs in a fresh process")
        };
        let init = invoke(&["init-repo-governance", "--agent", "codex"]);
        assert!(init.status.success(), "{}", stderr(&init));
        let mut output = invoke(&[
            "--mock-all-local-skills",
            "run",
            "local/first-run-governance",
        ]);
        assert!(output.status.success(), "{}", stderr(&output));
        let id = WorkflowRunId::new(run_id(&output)).expect("run id");
        let state = LocalStateBackend::for_inspection(project.state_root());

        for gate in 0..2 {
            let approval = approval_id(&output);
            let text = stdout(&output);
            let args = printed_demo_approval_args(&text);
            assert_eq!(
                args,
                [
                    "--mock-all-local-skills",
                    "approve",
                    id.as_str(),
                    &approval,
                    "--actor",
                    "user/tester",
                    "--reason",
                    "reviewed-demo",
                ]
            );
            assert_eq!(
                state
                    .list_approval_presentation_records_for_approval(&id, &approval)
                    .expect("approval presentations")
                    .len(),
                1
            );
            if gate == 0 {
                let before = state.read_events(&id).expect("waiting events");
                let mismatch = invoke(&args[1..]);
                assert!(!mismatch.status.success());
                assert!(stderr(&mismatch).contains(
                    "executor.selected_project_validation.current_bundle_handlers_mismatch"
                ));
                assert_eq!(state.read_events(&id).expect("unchanged events"), before);
            }
            if deny_gate == Some(gate) {
                let mut deny_args = args;
                deny_args.push("--deny");
                let denied = invoke(&deny_args);
                assert!(
                    stdout(&denied).contains("decision: denied"),
                    "{}",
                    stderr(&denied)
                );
                assert_eq!(
                    state
                        .rehydrate_run(&id)
                        .expect("denied run")
                        .snapshot
                        .status,
                    WorkflowRunStatus::Failed
                );
                assert!(!state.read_events(&id).expect("denied events").iter().any(
                    |event| matches!(event.kind, WorkflowRunEventKind::SkillInvocationStarted(_))
                ));
                break;
            }
            output = invoke(&args);
            assert!(
                output.status.success(),
                "{}\n{}",
                stdout(&output),
                stderr(&output)
            );
            assert!(stdout(&output).contains("decision: granted"));
        }
        if deny_gate.is_none() {
            assert_demo_terminal_replay(invoke, &state, &id);
        }
    }
}

#[test]
fn project_declaration_activates_authoritative_approval_resume_without_flag() {
    let project = TestProject::new("declared-authoritative-approval");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let waiting_out = stdout(&waiting);
    assert!(waiting_out.contains("route: approval_required"));
    assert!(!waiting_out.contains("governance_disclosure: visible"));
    assert!(!waiting_out.contains("--authoritative-governance"));
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let approved = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "reviewed declared authoritative run",
        ],
    );

    assert!(approved.status.success(), "{}", stderr(&approved));
    assert!(stdout(&approved).contains("decision: granted"));
}

#[test]
fn project_declaration_drift_fails_closed_on_approval_resume() {
    let project = TestProject::new("declared-authoritative-drift");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);
    project.remove_authoritative_governance_declaration();

    let approved = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "attempted approval after declaration drift",
        ],
    );

    assert!(!approved.status.success());
    assert!(stderr(&approved).contains("cli.authoritative_governance.activation_mismatch"));
}

#[test]
fn project_manifest_identity_drift_fails_closed_on_approval_resume() {
    let project = TestProject::new("declared-authoritative-manifest-drift");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);
    project.change_project_manifest_name();

    let approved = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "attempted approval after manifest identity drift",
        ],
    );

    assert!(!approved.status.success());
    assert!(
        stderr(&approved)
            .contains("executor.selected_project_validation.immutable_request_mismatch"),
        "{}",
        stderr(&approved)
    );
}

#[test]
fn authoritative_governance_visible_run_reports_durable_surface_acceptance_without_approval() {
    let project = TestProject::new("authoritative-visible-run");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.make_authoritative_governance_visible();
    project.declare_authoritative_governance();

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(!out.contains("governance_disclosure: visible"));
    assert!(out.contains("governance_disclosure_surface_acceptance: persisted"));
    assert!(out.contains("human_observation: not_claimed"));
    assert!(out.contains("acknowledgement: not_claimed"));
    assert!(out.contains("route: visible_proceed"));
    assert!(out.contains("disclosure: visible"));
    assert!(out.contains("artifact: persisted"));
    assert!(!out.contains("approval_handoff_required: true"));
    assert!(project.state_root().join("work_reports").exists());
}

#[test]
fn authoritative_governance_visible_json_reports_persisted_surface_acceptance() {
    let project = TestProject::new("authoritative-visible-run-json");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.make_authoritative_governance_visible();
    project.declare_authoritative_governance();

    let output = workflow_os(
        &project,
        &["--json", "--mock-all-local-skills", "run", "local/main"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let value: serde_json::Value =
        serde_json::from_str(stdout(&output).trim()).expect("visible result JSON parses");
    assert_eq!(value["disclosure"], "visible");
    assert_eq!(value["disclosure_surface_acceptance"], "persisted");
}

#[test]
fn authoritative_governance_approval_persists_complete_handoff_and_resumes() {
    let project = TestProject::new("authoritative-approval-run");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let waiting_out = stdout(&waiting);
    assert_authoritative_artifact_approval_handoff(&waiting_out);
    assert!(!waiting_out.contains("governance_disclosure: visible"));
    let run_id = run_id(&waiting);
    let governance_approval_id = approval_id(&waiting);

    let governance_approved = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &governance_approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "reviewed bounded authoritative run",
        ],
    );

    assert!(
        governance_approved.status.success(),
        "{}",
        stderr(&governance_approved)
    );
    let governance_approved_out = stdout(&governance_approved);
    assert!(governance_approved_out.contains("decision: granted"));
    assert!(
        governance_approved_out.contains("status: WaitingForApproval"),
        "stdout:\n{governance_approved_out}\nstderr:\n{}",
        stderr(&governance_approved)
    );
    assert!(governance_approved_out.contains("report: deferred_non_terminal"));
    assert!(governance_approved_out.contains("approval_handoff_required: true"));
    assert!(governance_approved_out.contains("presentation_id: presentation/"));
    assert!(governance_approved_out.contains(
        "requested_action: approve the exact authored workflow step after reviewing its step-scoped execution contract"
    ));
    assert!(governance_approved_out.contains(
        "approved_scope: Resume only the exact waiting authored step in this immutable workflow run"
    ));
    assert!(!governance_approved_out
        .contains("requested_action: approve the aggregate governance boundary"));
    let workflow_approval_id = approval_id(&governance_approved);

    let workflow_approved = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &workflow_approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "reviewed bounded authored workflow gate",
        ],
    );

    assert!(
        workflow_approved.status.success(),
        "{}",
        stderr(&workflow_approved)
    );
    let approved_out = stdout(&workflow_approved);
    assert!(approved_out.contains("decision: granted"));
    assert!(
        approved_out.contains("status: Completed"),
        "stdout:\n{approved_out}\nstderr:\n{}",
        stderr(&workflow_approved)
    );
    assert!(approved_out.contains("report: generated_in_memory"));
    assert!(approved_out.contains("artifact: persisted"));
    assert!(approved_out.contains("local_check_result_reference_id: authoritative-check/"));
    let events = run_events(&project, &run_id);
    let granted = events
        .iter()
        .filter(|event| {
            matches!(
                &event.kind,
                WorkflowRunEventKind::ApprovalGranted(decision) if decision.proof_marker.is_some()
            )
        })
        .count();
    assert_eq!(granted, 2);

    assert_authoritative_terminal_retry_is_idempotent(&project, &run_id, &events);
}

#[test]
#[allow(clippy::too_many_lines)]
fn authoritative_governance_selected_approval_envelope_preserves_json_routes_and_receipt() {
    let project = TestProject::new("authoritative-selected-approval-envelope");
    project.write_valid_project(true, false);
    project.remove_workflow_approval_requirement();
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    let waiting = workflow_os(
        &project,
        &["--json", "--mock-all-local-skills", "run", "local/main"],
    );

    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let waiting_value: serde_json::Value =
        serde_json::from_str(stdout(&waiting).trim()).expect("waiting result is JSON");
    let run_id = waiting_value["run_id"].as_str().expect("run id").to_owned();
    let governance_approval_id = waiting_value["approval_id"]
        .as_str()
        .expect("governance approval id")
        .to_owned();
    let aggregate_presentation =
        assert_waiting_approval_card(&project, &run_id, &governance_approval_id, "aggregate");

    let governance_approved = workflow_os(
        &project,
        &[
            "--json",
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &governance_approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "reviewed selected aggregate governance gate",
        ],
    );

    assert!(
        governance_approved.status.success(),
        "{}",
        stderr(&governance_approved)
    );
    let governance_value: serde_json::Value =
        serde_json::from_str(stdout(&governance_approved).trim())
            .expect("aggregate approval result is JSON");
    assert_eq!(governance_value["route"], "approval_decision");
    assert_eq!(governance_value["status"], "waiting_for_approval");
    assert_eq!(
        governance_value["report_artifact_posture"],
        "deferred_non_terminal"
    );
    assert!(governance_value["local_check_result_reference_id"]
        .as_str()
        .is_some_and(|value| value.starts_with("authoritative-check/")));
    let workflow_approval_id = governance_value["approval_id"]
        .as_str()
        .expect("authored approval id")
        .to_owned();
    let step_presentation =
        assert_waiting_approval_card(&project, &run_id, &workflow_approval_id, "step");
    assert_ne!(aggregate_presentation, step_presentation);

    let workflow_approved = workflow_os(
        &project,
        &[
            "--json",
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &workflow_approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "reviewed selected authored workflow gate",
        ],
    );

    assert!(
        workflow_approved.status.success(),
        "{}",
        stderr(&workflow_approved)
    );
    let workflow_value: serde_json::Value = serde_json::from_str(stdout(&workflow_approved).trim())
        .expect("authored approval result is JSON");
    assert_eq!(workflow_value["route"], "authored_approval_decision");
    assert_eq!(workflow_value["status"], "completed");
    assert_eq!(workflow_value["report_artifact_posture"], "persisted");
    assert!(workflow_value["local_check_result_reference_id"]
        .as_str()
        .is_some_and(|value| value.starts_with("authoritative-check/")));

    let receipt_records = fs::read_dir(
        project
            .state_root()
            .join("governance-decision-authority-receipts")
            .join("records"),
    )
    .expect("authority receipt records directory")
    .collect::<Result<Vec<_>, _>>()
    .expect("authority receipt records");
    assert_eq!(receipt_records.len(), 1);
    assert_eq!(
        receipt_records[0]
            .path()
            .extension()
            .and_then(|value| value.to_str()),
        Some("json")
    );
}

#[test]
fn authoritative_governance_denied_route_is_terminal_and_inspectable() {
    let project = TestProject::new("authoritative-denied-run");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.make_authoritative_governance_denied();
    project.declare_authoritative_governance();

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("route: denied"));
    assert!(stdout(&output).contains("governance: denied"));
    assert!(!stdout(&output).contains("governance_disclosure: visible"));
    assert!(stdout(&output).contains("artifact: persisted"));
    assert!(stdout(&output).contains("inspect: workflow-os inspect "));
    assert!(stderr(&output).contains("cli.authoritative_governance.denied"));
    let run_id = WorkflowRunId::new(run_id(&output)).expect("run id");
    let backend = LocalStateBackend::new(project.state_root()).expect("state backend");
    assert_eq!(
        backend
            .list_work_report_artifacts(&run_id)
            .expect("artifacts list")
            .len(),
        1
    );
}

#[test]
fn authoritative_governance_requires_the_closed_check_profile_before_run_creation() {
    let project = TestProject::new("authoritative-profile-missing");
    project.write_valid_project(false, false);
    project.declare_authoritative_governance();

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.authoritative_governance.check_profile_missing"));
    assert!(!project.state_root().exists());
}

#[test]
fn authoritative_governance_json_is_bounded_and_excludes_payloads() {
    let project = TestProject::new("authoritative-json");
    project.write_valid_project(false, true);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();
    project.write(
        "raw-input.txt",
        "raw-provider-payload raw-command-output raw-parser-payload",
    );

    let output = workflow_os(
        &project,
        &["--json", "--mock-all-local-skills", "run", "local/main"],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    let value: serde_json::Value =
        serde_json::from_str(out.trim()).expect("bounded output is valid JSON");
    assert_eq!(value["route"], "quiet_proceed");
    assert_eq!(value["report_posture"], "generated_in_memory");
    assert_eq!(value["report_artifact_posture"], "persisted");
    assert!(value.get("artifact_posture").is_none());
    assert!(value.get("artifact_error_code").is_none());
    assert!(!out.contains("secret-token-should-not-print"));
    assert!(!out.contains("raw-provider-payload"));
    assert!(!out.contains("raw-command-output"));
    assert!(!out.contains("raw-parser-payload"));
    assert!(!out.contains(project.path().to_string_lossy().as_ref()));
}

#[test]
fn authoritative_governance_runtime_flag_is_retired_before_state_mutation() {
    let project = TestProject::new("authoritative-runtime-flag-retired");
    project.write_valid_project(false, false);
    project.add_authoritative_project_validation_check();
    project.declare_authoritative_governance();

    for args in [
        vec!["run", "local/main", "--authoritative-governance"],
        vec![
            "approve",
            "run/retired-authority",
            "approval/retired-authority",
            "--authoritative-governance",
        ],
    ] {
        let output = workflow_os(&project, &args);
        assert!(!output.status.success());
        assert!(stderr(&output).contains("cli.authoritative_governance.runtime_flag_retired"));
        assert!(!stderr(&output).contains("retired-authority"));
        assert!(!project.state_root().exists());
    }
}

#[test]
fn run_with_unregistered_local_skill_fails_clearly_by_default() {
    let project = TestProject::new("run-unregistered");
    project.write_valid_project(false, false);

    let output = workflow_os(&project, &["run", "local/main"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("status: Failed"));
    assert!(stderr(&output).contains("workflow run failed"));
    let run_id = run_id(&output);
    let events = run_events(&project, &run_id);
    assert!(events.iter().any(|event| match &event.kind {
        WorkflowRunEventKind::RunFailed(failure) => {
            failure.code == "executor.skill_handler.missing"
                && failure.message.contains("no local handler registered")
        }
        _ => false,
    }));
}

#[test]
fn status_shows_completed_run() {
    let project = TestProject::new("status-completed");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&run);

    let output = workflow_os(&project, &["status", &run_id]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("status: Completed"));
    assert!(stdout(&output).contains("schema_version: workflowos.dev/v0"));
    assert!(stdout(&output).contains("terminal: true"));
}

#[test]
fn approval_gated_run_pauses() {
    let project = TestProject::new("approval-pauses");
    project.write_valid_project(true, false);

    let output = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("status: WaitingForApproval"));
    assert!(stdout(&output).contains("approval_id: "));
}

#[test]
fn approve_resumes_approval_gated_run() {
    let project = TestProject::new("approval-resumes");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let output = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/tester",
            "--reason",
            "approved in cli test",
            "--mock-all-local-skills",
        ],
    );

    assert!(output.status.success());
    assert!(stdout(&output).contains("status: Completed"));
}

#[test]
fn dogfood_multi_step_workflow_pauses_at_planning_approval() {
    let state = TestProject::new("dogfood-multistep-pause");
    let project_dir = dogfood_project_root();
    let validate = workflow_os_with_paths(&project_dir, &state.state_root(), &["validate"]);
    assert!(validate.status.success(), "{}", stderr(&validate));

    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/d"],
    );

    assert!(waiting.status.success(), "{}", stderr(&waiting));
    assert!(stdout(&waiting).contains("status: WaitingForApproval"));
    assert!(approval_id(&waiting).contains("/planning-approved"));
    let events = run_events_from_state(&state.state_root(), &run_id(&waiting));
    let scheduled = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::StepScheduled { step_id } => Some(step_id.as_str()),
        _ => None,
    });
    assert_eq!(scheduled, ["scope-requested", "planning-approved"]);
    let requested = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::SkillInvocationRequested(invocation) => {
            Some(invocation.step_id.as_str())
        }
        _ => None,
    });
    assert_eq!(requested, ["scope-requested"]);
}

#[test]
fn dogfood_multi_step_workflow_approval_grant_completes_all_steps() {
    let state = TestProject::new("dogfood-multistep-grant");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/d"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let completed = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "--mock-all-local-skills",
            "approve",
            &run_id,
            &approval_id,
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "approved multi-step dogfood run",
        ],
    );

    assert!(completed.status.success(), "{}", stderr(&completed));
    assert!(stdout(&completed).contains("status: Completed"));
    let events = run_events_from_state(&state.state_root(), &run_id);
    let scheduled = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::StepScheduled { step_id } => Some(step_id.as_str()),
        _ => None,
    });
    assert_eq!(
        scheduled,
        [
            "scope-requested",
            "planning-approved",
            "implementation-handoff",
            "validation-disclosure",
            "docs-check",
            "review-and-report-posture"
        ]
    );
    let succeeded = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::SkillInvocationSucceeded { step_id, .. } => Some(step_id.as_str()),
        _ => None,
    });
    assert_eq!(
        succeeded,
        [
            "scope-requested",
            "planning-approved",
            "implementation-handoff",
            "validation-disclosure",
            "docs-check",
            "review-and-report-posture"
        ]
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn operator_receipt_recovers_interruption_after_durable_decision_without_dispatch() {
    let state = TestProject::new("operator-receipt-partial");
    let project = dogfood_project_root();
    let state_root = state.state_root();
    let invoke = |args: &[&str]| workflow_os_with_paths(&project, &state_root, args);
    let waiting = invoke(&["--mock-all-local-skills", "run", "dg/operator-receipt"]);
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run_name = run_id(&waiting);
    let copy_approval = approval_id(&waiting);
    let scope = format!(
        "operator-receipt-v1 {} {} {}",
        "a".repeat(64),
        "b".repeat(64),
        "c".repeat(64)
    );
    let proof = invoke(&[
        "dogfood",
        "approval-presentation",
        "persist",
        "--run-id",
        &run_name,
        "--approval-id",
        &copy_approval,
        "--phase",
        "operator-receipt",
        "--work-summary",
        "Synthetic post-decision interruption",
        "--approved-scope",
        &scope,
        "--strict-non-goals",
        "No native copy or boot",
        "--expected-touched-surfaces",
        "Disposable local event state",
        "--validation-required",
        "Verify partial run projection",
        "--why-now",
        "Exercise restart between event appends",
    ]);
    assert!(proof.status.success(), "{}", stderr(&proof));
    let approved = invoke(&[
        "--mock-all-local-skills",
        "dogfood",
        "approval-presentation",
        "approve",
        "--run-id",
        &run_name,
        "--approval-id",
        &copy_approval,
        "--presentation-id",
        &presentation_id(&proof),
    ]);
    assert!(approved.status.success(), "{}", stderr(&approved));
    assert!(stdout(&approved).contains("waiting_for_operator_receipt"));

    let backend = LocalStateBackend::new(&state_root).expect("fixture backend");
    let id = WorkflowRunId::new(&run_name).expect("fixture run ID");
    let pending = backend.rehydrate_run(&id).expect("pending receipt run");
    assert_operator_receipt_copy_grant_interruption(&project, &backend, &pending);
    let wait = pending
        .snapshot
        .approval_requests
        .last()
        .expect("receipt request");
    assert_eq!(
        wait.step_id.as_ref().map(workflow_core::StepId::as_str),
        Some("operator-receipt")
    );
    assert!(wait.decision.is_none());
    // Model a process that durably appended its decision and stopped before
    // writing RunResumed. Use the real event API, never edit state files.
    let mut partial_event = pending.events.last().expect("last event").clone();
    let now = workflow_core::Timestamp::now_utc();
    let actor =
        workflow_core::ActorId::new("user/dogfood-operator-receipt").expect("fixture actor");
    let correlation = workflow_core::CorrelationId::generate();
    partial_event.sequence_number = partial_event.sequence_number.next();
    partial_event.event_id = workflow_core::EventId::generate();
    partial_event.timestamp = now;
    partial_event.actor = Some(actor.clone());
    partial_event.correlation_id = Some(correlation.clone());
    partial_event.idempotency_key = None;
    partial_event.kind = WorkflowRunEventKind::ApprovalGranted(workflow_core::ApprovalDecision {
        approval_id: wait.approval_id.clone(),
        actor,
        decided_at: now,
        decision: workflow_core::ApprovalDecisionKind::Granted,
        reason: format!("operator receipt verified for this run: {}", "d".repeat(64)),
        correlation_id: correlation,
        proof_marker: None,
    });
    backend
        .append_event(&partial_event)
        .expect("commit only the decision");
    let before = backend.read_events(&id).expect("partial stream");
    for args in [
        vec!["--json", "next-action", &run_name],
        vec!["--json", "status", &run_name],
        vec![
            "--json",
            "--mock-all-local-skills",
            "run",
            "dg/operator-receipt",
            "--run-id",
            &run_name,
        ],
    ] {
        let result = invoke(&args);
        assert!(result.status.success(), "{}", stderr(&result));
        let json: serde_json::Value =
            serde_json::from_slice(&result.stdout).expect("valid reconciliation JSON");
        assert_eq!(json["run_id"], run_name);
        assert_eq!(json["status"], "operator_receipt_reconciliation_required");
        assert_eq!(json["terminal"], false);
        assert_eq!(json["copy_replay_allowed"], false);
        assert_eq!(json["blocks_other_work"], false);
        assert_eq!(json["boot_authorized"], false);
        assert!(json["submit_args"].is_null());
        assert!(json.get("approval_id").is_none());
    }
    let other = invoke(&["--mock-all-local-skills", "run", "dg/review"]);
    assert!(other.status.success(), "{}", stderr(&other));
    let other_done = invoke(&[
        "--mock-all-local-skills",
        "approve",
        &run_id(&other),
        &approval_id(&other),
        "--reason",
        "Synthetic unrelated review",
    ]);
    assert!(other_done.status.success(), "{}", stderr(&other_done));
    assert!(stdout(&other_done).contains("status: Completed"));
    assert_eq!(
        backend.read_events(&id).expect("unchanged partial stream"),
        before
    );
}

fn assert_operator_receipt_copy_grant_interruption(
    project: &Path,
    source: &LocalStateBackend,
    pending: &workflow_core::WorkflowRun,
) {
    let fixture = TestProject::new("operator-receipt-partial-copy-grant");
    let state = fixture.state_root();
    let backend = LocalStateBackend::new(&state).expect("fixture backend");
    let id = &pending.snapshot.identity.run_id;
    let run_id = id.as_str();
    // Replay only the authentic prefix ending at the recorded copy grant.
    for event in &pending.events {
        backend
            .append_event(event)
            .expect("replay authentic prefix");
        if let WorkflowRunEventKind::ApprovalGranted(decision) = &event.kind {
            let marker = decision.proof_marker.as_ref().expect("copy approval proof");
            let proof = source
                .read_approval_presentation_record(marker.presentation_id())
                .expect("read copy presentation")
                .expect("copy presentation exists");
            backend
                .write_approval_presentation_record(&proof)
                .expect("copy authentic presentation");
            break;
        }
    }
    let before = backend.read_events(id).expect("partial events");
    assert!(matches!(
        before.last().map(|event| &event.kind),
        Some(WorkflowRunEventKind::ApprovalGranted(_))
    ));
    for args in [
        vec!["--json", "next-action", run_id],
        vec!["--json", "status", run_id],
        vec!["--json", "run", "dg/operator-receipt", "--run-id", run_id],
    ] {
        let result = workflow_os_with_paths(project, &state, &args);
        assert!(result.status.success(), "{}", stderr(&result));
        let json: serde_json::Value =
            serde_json::from_slice(&result.stdout).expect("reconciliation JSON");
        assert_eq!(json["status"], "operator_receipt_reconciliation_required");
        assert_eq!(json["terminal"], false);
        assert_eq!(json["blocks_other_work"], false);
        assert_eq!(json["copy_replay_allowed"], false);
        assert_eq!(json["boot_authorized"], false);
        assert!(json["submit_args"].is_null());
        assert!(json.get("approval_id").is_none());
        assert!(json["next_action"]
            .as_str()
            .expect("next-action message")
            .contains("receipt wait did not open"));
    }
    let receipt = fixture.path().join("receipt.json");
    fs::write(
        &receipt,
        serde_json::json!({
            "run_id": run_id, "manifest": "a".repeat(64), "receipt": "b".repeat(64),
            "helper_sha256": "c".repeat(64), "verified_artifacts": 7,
            "stage": "/private/tmp/wos-bootstrap.synthetic", "device": 1, "inode": 2,
            "helper": "/private/tmp/wos-offline-entry.synthetic/preimport_offline.py",
            "helper_device": 1, "helper_inode": 3,
            "activation_allowed": false, "transport_connected": false, "handoff_granted": false
        })
        .to_string(),
    )
    .expect("write matching fixture receipt");
    let submit = workflow_os_with_paths(
        project,
        &state,
        &[
            "dogfood",
            "operator-receipt",
            "submit",
            "--run-id",
            run_id,
            "--receipt-file",
            receipt.to_str().expect("fixture receipt path"),
        ],
    );
    assert!(!submit.status.success());
    assert!(stderr(&submit).contains("dogfood.operator_receipt.invalid"));
    assert_eq!(
        backend.read_events(id).expect("unchanged partial events"),
        before
    );
}

#[test]
fn dogfood_approval_presentation_approval_projects_proof_marker_in_inspect() {
    let state = TestProject::new("dogfood-proof-marker-inspect");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/implement"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let persisted = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "dogfood",
            "approval-presentation",
            "persist",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--phase",
            "implementation",
            "--work-summary",
            "inspect projection test",
            "--approved-scope",
            "bounded proof marker projection only",
            "--strict-non-goals",
            "no writes",
            "--expected-touched-surfaces",
            "inspect output",
            "--validation-required",
            "cli test",
            "--why-now",
            "proof marker projection",
        ],
    );
    assert!(persisted.status.success(), "{}", stderr(&persisted));
    let presentation_id = presentation_id(&persisted);

    let approved = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "--mock-all-local-skills",
            "dogfood",
            "approval-presentation",
            "approve",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--presentation-id",
            &presentation_id,
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "approved proof marker projection test",
        ],
    );
    assert!(approved.status.success(), "{}", stderr(&approved));

    let json = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--json", "inspect", &run_id],
    );
    assert!(json.status.success(), "{}", stderr(&json));
    let json_out = stdout(&json);
    assert!(json_out.contains(r#""approval_proof_marker":{"status":"present""#));
    assert!(json_out.contains(r#""enforcement_mode":"approval_presentation_required""#));
    assert!(json_out.contains(r#""presentation_id":"#));
    assert!(json_out.contains(r#""presentation_content_hash":"#));
    assert!(json_out.contains(r#""proof_validation_policy":"approval_presentation_request_match""#));
    assert!(json_out.contains(r#""proof_record_sensitivity":"internal""#));
    assert!(!json_out.contains("inspect projection test"));
    assert!(!json_out.contains("bounded proof marker projection only"));

    let text = workflow_os_with_paths(&project_dir, &state.state_root(), &["inspect", &run_id]);
    assert!(text.status.success(), "{}", stderr(&text));
    assert!(stdout(&text).contains("ApprovalGranted approval_proof_marker=present"));
}

#[test]
fn dogfood_approval_presentation_approval_rejects_stale_proof() {
    let state = TestProject::new("dogfood-proof-marker-stale");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/implement"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let persisted = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "dogfood",
            "approval-presentation",
            "persist",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--phase",
            "implementation",
            "--work-summary",
            "stale proof rejection test",
            "--approved-scope",
            "bounded stale proof validation only",
            "--strict-non-goals",
            "no writes",
            "--expected-touched-surfaces",
            "approval presentation freshness",
            "--validation-required",
            "cli test",
            "--why-now",
            "freshness enforcement",
        ],
    );
    assert!(persisted.status.success(), "{}", stderr(&persisted));
    let presentation_id = presentation_id(&persisted);

    let rejected = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "--mock-all-local-skills",
            "dogfood",
            "approval-presentation",
            "approve",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--presentation-id",
            &presentation_id,
            "--max-presentation-age-ms",
            "0",
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "stale proof must fail",
        ],
    );
    assert!(!rejected.status.success());
    assert!(stderr(&rejected).contains("approval_presentation_enforcement.proof_stale"));
    assert!(!stderr(&rejected).contains(&presentation_id));

    let status = workflow_os_with_paths(&project_dir, &state.state_root(), &["status", &run_id]);
    assert!(status.status.success(), "{}", stderr(&status));
    assert!(stdout(&status).contains("status: WaitingForApproval"));
    let events = run_events_from_state(&state.state_root(), &run_id);
    assert!(!events
        .iter()
        .any(|event| matches!(event.kind, WorkflowRunEventKind::ApprovalGranted { .. })));
}

#[test]
fn dogfood_approval_presentation_denial_uses_proof_marker_and_fails_closed() {
    let state = TestProject::new("dogfood-proof-marker-denial");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/implement"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let persisted = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "dogfood",
            "approval-presentation",
            "persist",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--phase",
            "implementation",
            "--work-summary",
            "proof marker denial test",
            "--approved-scope",
            "bounded denial proof validation only",
            "--strict-non-goals",
            "no writes",
            "--expected-touched-surfaces",
            "approval presentation denial proof",
            "--validation-required",
            "cli test",
            "--why-now",
            "denial proof enforcement",
        ],
    );
    assert!(persisted.status.success(), "{}", stderr(&persisted));
    let presentation_id = presentation_id(&persisted);

    let denied = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "--mock-all-local-skills",
            "dogfood",
            "approval-presentation",
            "approve",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--presentation-id",
            &presentation_id,
            "--max-presentation-age-ms",
            "86400000",
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "denied after reviewing presented scope",
            "--deny",
        ],
    );

    assert!(denied.status.success(), "{}", stderr(&denied));
    assert!(stdout(&denied).contains("decision: denied"));
    assert!(stdout(&denied).contains("status: Failed"));
    let events = run_events_from_state(&state.state_root(), &run_id);
    let denial = events
        .iter()
        .find_map(|event| match &event.kind {
            WorkflowRunEventKind::ApprovalDenied(decision) => Some(decision),
            _ => None,
        })
        .expect("approval denial event is emitted");
    assert!(denial.proof_marker.is_some());
    assert!(events
        .iter()
        .any(|event| matches!(event.kind, WorkflowRunEventKind::RunFailed(_))));

    let text = workflow_os_with_paths(&project_dir, &state.state_root(), &["inspect", &run_id]);
    assert!(text.status.success(), "{}", stderr(&text));
    assert!(stdout(&text).contains("ApprovalDenied approval_proof_marker=present"));
}

#[test]
fn dogfood_approval_presentation_denial_rejects_stale_proof_without_events() {
    let state = TestProject::new("dogfood-proof-marker-denial-stale");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/implement"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let persisted = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "dogfood",
            "approval-presentation",
            "persist",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--phase",
            "implementation",
            "--work-summary",
            "stale denial proof rejection test",
            "--approved-scope",
            "bounded stale denial proof validation only",
            "--strict-non-goals",
            "no writes",
            "--expected-touched-surfaces",
            "approval presentation denial freshness",
            "--validation-required",
            "cli test",
            "--why-now",
            "denial freshness enforcement",
        ],
    );
    assert!(persisted.status.success(), "{}", stderr(&persisted));
    let presentation_id = presentation_id(&persisted);

    let rejected = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "--mock-all-local-skills",
            "dogfood",
            "approval-presentation",
            "approve",
            "--run-id",
            &run_id,
            "--approval-id",
            &approval_id,
            "--presentation-id",
            &presentation_id,
            "--max-presentation-age-ms",
            "0",
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "stale denial proof must fail",
            "--deny",
        ],
    );
    assert!(!rejected.status.success());
    assert!(stderr(&rejected).contains("approval_presentation_enforcement.proof_stale"));
    assert!(!stderr(&rejected).contains(&presentation_id));

    let status = workflow_os_with_paths(&project_dir, &state.state_root(), &["status", &run_id]);
    assert!(status.status.success(), "{}", stderr(&status));
    assert!(stdout(&status).contains("status: WaitingForApproval"));
    let events = run_events_from_state(&state.state_root(), &run_id);
    assert!(!events
        .iter()
        .any(|event| matches!(event.kind, WorkflowRunEventKind::ApprovalDenied(_))));
    assert!(!events
        .iter()
        .any(|event| matches!(event.kind, WorkflowRunEventKind::RunFailed(_))));
}

#[test]
fn dogfood_multi_step_workflow_approval_denial_stops_downstream_steps() {
    let state = TestProject::new("dogfood-multistep-deny");
    let project_dir = dogfood_project_root();
    let waiting = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &["--mock-all-local-skills", "run", "dg/d"],
    );
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let denied = workflow_os_with_paths(
        &project_dir,
        &state.state_root(),
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--actor",
            "user/dogfood-reviewer",
            "--reason",
            "denied multi-step dogfood run",
        ],
    );

    assert!(denied.status.success(), "{}", stderr(&denied));
    assert!(stdout(&denied).contains("status: Failed"));
    let events = run_events_from_state(&state.state_root(), &run_id);
    let scheduled = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::StepScheduled { step_id } => Some(step_id.as_str()),
        _ => None,
    });
    assert_eq!(scheduled, ["scope-requested", "planning-approved"]);
    let requested = event_step_ids(&events, |kind| match kind {
        WorkflowRunEventKind::SkillInvocationRequested(invocation) => {
            Some(invocation.step_id.as_str())
        }
        _ => None,
    });
    assert_eq!(requested, ["scope-requested"]);
}

#[test]
fn approval_denial_fails_run_and_records_decision_metadata() {
    let project = TestProject::new("approval-denial");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let output = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--actor",
            "user/denier",
            "--reason",
            "risk is not acceptable",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("decision: denied"));
    assert!(stdout(&output).contains("status: Failed"));

    let events = run_events(&project, &run_id);
    let denied = events
        .iter()
        .find_map(|event| match &event.kind {
            WorkflowRunEventKind::ApprovalDenied(decision) => Some((event, decision)),
            _ => None,
        })
        .expect("approval denial event is emitted");
    assert_eq!(denied.1.actor.as_str(), "user/denier");
    assert_eq!(denied.1.reason, "risk is not acceptable");
    assert!(events
        .iter()
        .any(|event| matches!(event.kind, WorkflowRunEventKind::RunFailed(_))));

    let audit = AuditEvent::from_workflow_event(denied.0, "workflow-cli-test");
    assert_eq!(audit.actor.expect("audit actor").as_str(), "user/denier");
    assert!(audit
        .decision_context
        .expect("audit decision context")
        .contains("risk is not acceptable"));
}

#[test]
fn approval_denial_does_not_execute_gated_skill() {
    let project = TestProject::new("approval-denial-no-skill");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let output = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--reason",
            "operator denied local action",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    let events = run_events(&project, &run_id);
    assert!(!events.iter().any(|event| matches!(
        event.kind,
        WorkflowRunEventKind::SkillInvocationRequested(_)
            | WorkflowRunEventKind::SkillInvocationStarted(_)
            | WorkflowRunEventKind::SkillInvocationSucceeded { .. }
    )));
}

#[test]
fn approval_denial_requires_reason() {
    let project = TestProject::new("approval-denial-reason");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let output = workflow_os(&project, &["approve", &run_id, &approval_id, "--deny"]);

    assert!(!output.status.success());
    assert!(stderr(&output).contains("approval denial requires --reason"));
}

#[test]
fn approval_denial_after_terminal_state_is_rejected() {
    let project = TestProject::new("approval-denial-terminal");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);
    let granted = workflow_os(
        &project,
        &["--mock-all-local-skills", "approve", &run_id, &approval_id],
    );
    assert!(granted.status.success(), "{}", stderr(&granted));

    let denied = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--reason",
            "late denial should fail",
        ],
    );

    assert!(!denied.status.success());
    assert!(stderr(&denied).contains("approval decisions after a terminal state are rejected"));
}

#[test]
fn duplicate_denial_and_later_grant_are_rejected_deterministically() {
    let project = TestProject::new("approval-denial-duplicate");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);
    let denied = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--reason",
            "first denial",
        ],
    );
    assert!(denied.status.success(), "{}", stderr(&denied));

    let duplicate_denial = workflow_os(
        &project,
        &[
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--reason",
            "second denial",
        ],
    );
    let later_grant = workflow_os(&project, &["approve", &run_id, &approval_id]);

    assert!(!duplicate_denial.status.success());
    assert!(stderr(&duplicate_denial)
        .contains("approval decisions after a terminal state are rejected"));
    assert!(!later_grant.status.success());
    assert!(stderr(&later_grant).contains("approval decisions after a terminal state are rejected"));

    let backend = LocalStateBackend::new(project.state_root()).expect("state backend");
    let run = backend
        .rehydrate_run(&WorkflowRunId::new(&run_id).expect("valid run id"))
        .expect("run rehydrates");
    assert_eq!(run.snapshot.status, WorkflowRunStatus::Failed);
}

#[test]
fn approval_denial_json_output_includes_decision() {
    let project = TestProject::new("approval-denial-json");
    project.write_valid_project(true, false);
    let waiting = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&waiting);
    let approval_id = approval_id(&waiting);

    let output = workflow_os(
        &project,
        &[
            "--json",
            "approve",
            &run_id,
            &approval_id,
            "--deny",
            "--reason",
            "json denial",
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("\"decision\":\"denied\""));
    assert!(stdout(&output).contains("\"status\":\"Failed\""));
}

#[test]
fn inspect_shows_event_history() {
    let project = TestProject::new("inspect");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&run);

    let output = workflow_os(&project, &["inspect", &run_id]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("events:"));
    assert!(stdout(&output).contains("RunCreated"));
    assert!(stdout(&output).contains("mock-local-cli-output/"));
    assert!(stdout(&output).contains("schema_version: workflowos.dev/v0"));
}

#[test]
fn inspect_json_exposes_schema_version() {
    let project = TestProject::new("inspect-json-schema-version");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&run);

    let output = workflow_os(&project, &["--json", "inspect", &run_id]);

    assert!(output.status.success());
    assert!(stdout(&output).contains("\"schema_version\":\"workflowos.dev/v0\""));
}

#[test]
fn doctor_detects_missing_project() {
    let project = TestProject::new("doctor-missing");

    let output = workflow_os(&project, &["doctor"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("project_manifest: failed"));
    assert!(stdout(&output).contains("schemas: unavailable_optional"));
    assert!(!stdout(&output).contains("schemas: failed"));
}

#[test]
fn doctor_state_reports_healthy_local_state() {
    let project = TestProject::new("doctor-state-healthy");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));

    let output = workflow_os(&project, &["doctor", "state"]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("state_backend: ok"));
    assert!(stdout(&output).contains("issues: none"));
}

#[test]
fn doctor_state_reports_missing_event_index() {
    let project = TestProject::new("doctor-state-missing-index");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let index_path =
        first_json_file_under(&project.state_root().join("event_ids")).expect("event index exists");
    fs::remove_file(index_path).expect("test removes event index");

    let output = workflow_os(&project, &["doctor", "state"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("state_backend: failed"));
    assert!(stdout(&output).contains("state.event_index.missing"));
}

#[test]
fn doctor_state_reports_dangling_event_index() {
    let project = TestProject::new("doctor-state-dangling-index");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let event_path =
        first_json_file_under(&project.state_root().join("events")).expect("event file exists");
    fs::remove_file(event_path).expect("test removes event file");

    let output = workflow_os(&project, &["doctor", "state"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("state.event_index.dangling"));
}

#[test]
fn doctor_state_reports_corrupt_event_file() {
    let project = TestProject::new("doctor-state-corrupt-event");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let event_path =
        first_json_file_under(&project.state_root().join("events")).expect("event file exists");
    fs::write(event_path, "{not valid json").expect("test corrupts event file");

    let output = workflow_os(&project, &["doctor", "state"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("state.corrupt"));
}

#[test]
fn doctor_state_reports_rehydration_failure() {
    let project = TestProject::new("doctor-state-rehydrate");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let run_id = run_id(&run);
    let events = run_events(&project, &run_id);
    let middle_event = events
        .iter()
        .find(|event| event.sequence_number.get() == 2)
        .expect("completed run has second event");
    let event_path = project
        .state_root()
        .join("events")
        .join(encode_key(middle_event.run_id.as_str()))
        .join(format!("{:020}.json", middle_event.sequence_number.get()));
    let index_path = project.state_root().join("event_ids").join(format!(
        "{}.json",
        encode_key(middle_event.event_id.as_str())
    ));
    fs::remove_file(event_path).expect("test removes event file");
    fs::remove_file(index_path).expect("test removes matching event index");

    let output = workflow_os(&project, &["doctor", "state"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("state.rehydration.failed"));
}

#[test]
fn doctor_state_json_reports_unhealthy_state() {
    let project = TestProject::new("doctor-state-json");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let event_path =
        first_json_file_under(&project.state_root().join("events")).expect("event file exists");
    fs::write(event_path, "{not valid json").expect("test corrupts event file");

    let output = workflow_os(&project, &["--json", "doctor", "state"]);

    assert!(!output.status.success());
    assert!(stdout(&output).contains("\"healthy\":false"));
    assert!(stdout(&output).contains("\"code\":\"state.corrupt\""));
}

#[test]
fn doctor_state_does_not_create_missing_state_root() {
    let project = TestProject::new("doctor-state-read-only");
    let state_root = project.path().join("missing-state-root");

    let output = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--project-dir")
        .arg(project.path())
        .arg("--state-dir")
        .arg(&state_root)
        .arg("doctor")
        .arg("state")
        .output()
        .expect("workflow-os command runs");

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!state_root.exists());
}

#[test]
#[allow(clippy::too_many_lines)]
fn scaffolded_approval_authority_receipt_survives_sqlite_migration() {
    let project = TestProject::new("scaffolded-receipt-migration");
    let initialized = workflow_os(&project, &["init-repo-governance", "--agent", "codex"]);
    assert!(initialized.status.success(), "{}", stderr(&initialized));
    let first_run = workflow_os(&project, &["first-run", "--write-report-artifact"]);
    assert!(first_run.status.success(), "{}", stderr(&first_run));

    let waiting = workflow_os(
        &project,
        &[
            "--mock-all-local-skills",
            "run",
            "local/first-run-governance",
        ],
    );
    assert!(waiting.status.success(), "{}", stderr(&waiting));
    let run = run_id(&waiting);
    let aggregate = approval_id(&waiting);
    let approve = |id: &str| {
        workflow_os(
            &project,
            &[
                "--mock-all-local-skills",
                "approve",
                &run,
                id,
                "--actor",
                "user/migration-review",
                "--reason",
                "Verify migration of generated approval evidence",
            ],
        )
    };
    let waiting_for_step = approve(&aggregate);
    assert!(
        waiting_for_step.status.success(),
        "{}",
        stderr(&waiting_for_step)
    );
    let step = approval_id(&waiting_for_step);
    assert_ne!(step, aggregate);
    let completed = approve(&step);
    assert!(completed.status.success(), "{}", stderr(&completed));
    assert!(stdout(&completed).contains("artifact: persisted"));
    let run_id = WorkflowRunId::new(&run).expect("governed run ID");
    let report_id = WorkReportId::new(format!("report/{run}")).expect("governed report ID");
    let source = LocalStateBackend::for_inspection(project.state_root());
    let events = source.read_events(&run_id).expect("source events");
    let artifact = source
        .read_work_report_artifact(&run_id, &report_id)
        .expect("source report reads")
        .expect("source report exists");

    let database = project.path().join("migrated.sqlite3");
    let receipt = project.path().join("migration-receipt.json");
    let stage = |receipt: &Path| {
        workflow_os(
            &project,
            &[
                "state",
                "migrate-sqlite",
                "--destination",
                database.to_str().expect("database path"),
                "--receipt-output",
                receipt.to_str().expect("receipt path"),
                "--migration-id",
                "migration/scaffolded",
                "--destination-id",
                "sqlite/scaffolded",
                "--verified-by",
                "user/migration-review",
                "--incompatible-older-writers-stopped",
            ],
        )
    };
    let record_file = first_json_file_under(
        &project
            .state_root()
            .join("governance-decision-authority-receipts"),
    )
    .expect("receipt produced by approval");
    let record_bytes = fs::read(&record_file).expect("read authoritatively generated receipt");
    let address = record_file.with_file_name("zzz-private-wrong-address.json");
    fs::rename(&record_file, &address).expect("move only the test receipt");
    let wrong_address = stage(&receipt);
    assert!(!wrong_address.status.success());
    let diagnostic = stderr(&wrong_address);
    assert!(diagnostic.contains("governance_decision_authority_receipts"));
    assert!(diagnostic.contains("malformed_storage_address"));
    assert!(!diagnostic.contains("zzz-private-wrong-address"));
    assert!(!diagnostic.contains(project.path().to_str().expect("test path")));
    fs::rename(&address, &record_file).expect("restore the test receipt");
    fs::copy(&record_file, &address).expect("duplicate the test receipt");
    let duplicate = stage(&receipt);
    assert!(!duplicate.status.success());
    assert!(stderr(&duplicate).contains("duplicate_identity"));
    fs::remove_file(&address).expect("remove test duplicate");
    assert!(!database.exists());

    source
        .with_shared_writer_guard(|| {
            let contended = stage(&receipt);
            assert!(!contended.status.success());
            assert!(stderr(&contended).contains("state.migration.source.quiescence_contended"));
            Ok(())
        })
        .expect("source writer guard");
    let staged = stage(&receipt);
    assert!(staged.status.success(), "{}", stderr(&staged));
    assert!(stdout(&staged).contains("migration_status: verified_inactive"));
    assert!(stdout(&staged).contains("authority_evidence_companion_required: true"));
    assert!(stdout(&staged).contains("Preserve the original filesystem state"));
    assert!(!stdout(&staged).contains(project.path().to_str().expect("test path")));
    let verification: serde_json::Value =
        serde_json::from_slice(&fs::read(&receipt).expect("read migration receipt"))
            .expect("parse migration receipt");
    let receipt_family = verification["record_counts"]
        .as_array()
        .expect("migration family counts")
        .iter()
        .find(|entry| entry["family"] == "governance_decision_authority_receipts")
        .expect("verification binds the authority receipt family");
    assert_eq!(receipt_family["count"], 1);
    assert!(receipt_family["digest"].is_string());

    let verification_bytes = fs::read(&receipt).expect("original receipt");
    fs::remove_file(&receipt).expect("simulate lost receipt output");
    let resumed = stage(&receipt);
    assert!(resumed.status.success(), "{}", stderr(&resumed));
    assert_eq!(
        fs::read(&receipt).expect("recovered verification receipt"),
        verification_bytes,
    );
    let verification_receipt =
        serde_json::from_value(verification).expect("migration receipt models");
    assert_eq!(
        SqliteStateBackend::activate_verified_migration(&database, &verification_receipt)
            .expect_err("receipt-bearing migration requires its companion")
            .code(),
        "state.migration.companion.required"
    );

    let activate = || {
        workflow_os(
            &project,
            &[
                "state",
                "activate-sqlite",
                "--destination",
                database.to_str().expect("database path"),
                "--receipt",
                receipt.to_str().expect("receipt path"),
            ],
        )
    };
    let mut different_bytes = record_bytes.clone();
    different_bytes.push(b'\n');
    fs::write(&record_file, &different_bytes).expect("change the test companion after staging");
    let rejected = activate();
    assert!(!rejected.status.success());
    assert!(stderr(&rejected).contains("state.migration.companion.changed"));
    assert!(SqliteStateBackend::open(&database).is_err());
    fs::write(&record_file, &record_bytes).expect("restore exact companion bytes");

    let activated = activate();
    assert!(activated.status.success(), "{}", stderr(&activated));
    assert!(stdout(&activated).contains("authority_evidence_companion_required: true"));
    assert!(stdout(&activated).contains("for restore and authority-evidence recovery"));
    assert!(!stdout(&activated).contains(project.path().to_str().expect("test path")));
    let backend = SqliteStateBackend::open(&database).expect("activated SQLite database");
    assert!(backend.health_check().expect("destination health").healthy);
    assert_eq!(
        backend.read_events(&run_id).expect("migrated events"),
        events
    );
    assert_eq!(
        backend
            .read_work_report_artifact(&run_id, &report_id)
            .expect("migrated report reads"),
        Some(artifact),
    );
    let expected: workflow_core::PersistedGovernanceDecisionAuthorityReceiptRecord =
        serde_json::from_slice(&record_bytes).expect("original receipt record");
    let recovered = backend
        .read_retained_governance_decision_authority_receipt(&source, expected.receipt_id())
        .expect("verified recovery")
        .expect("receipt retained");
    assert_eq!(recovered, expected);
    fs::write(&record_file, &different_bytes).expect("change test companion after activation");
    assert_eq!(
        backend
            .read_retained_governance_decision_authority_receipt(&source, expected.receipt_id())
            .expect_err("drift must block recovery")
            .code(),
        "state.migration.companion.changed",
    );
}

#[test]
fn state_migration_cli_stages_inactive_then_explicitly_activates() {
    let project = TestProject::new("state-migration");
    project.write_valid_project(false, false);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let run_id = run_id(&run);
    let database = project.path().join("migrated.sqlite3");
    let receipt = project.path().join("migration-receipt.json");

    let staged = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--project-dir")
        .arg(project.path())
        .arg("state")
        .arg("migrate-sqlite")
        .arg("--destination")
        .arg(&database)
        .arg("--receipt-output")
        .arg(&receipt)
        .arg("--migration-id")
        .arg("migration/cli-state")
        .arg("--destination-id")
        .arg("sqlite/cli-state")
        .arg("--verified-by")
        .arg("user/cli-migration")
        .arg("--incompatible-older-writers-stopped")
        .output()
        .expect("migration command runs");

    assert!(staged.status.success(), "{}", stderr(&staged));
    assert!(stdout(&staged).contains("migration_status: verified_inactive"));
    assert!(!stdout(&staged).contains("authority_evidence_companion_required"));
    assert!(receipt.exists());
    assert!(SqliteStateBackend::open(&database).is_err());

    let activated = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--project-dir")
        .arg(project.path())
        .arg("state")
        .arg("activate-sqlite")
        .arg("--destination")
        .arg(&database)
        .arg("--receipt")
        .arg(&receipt)
        .output()
        .expect("activation command runs");

    assert!(activated.status.success(), "{}", stderr(&activated));
    assert!(stdout(&activated).contains("migration_status: ready"));
    assert!(!stdout(&activated).contains("authority_evidence_companion_required"));
    let backend = SqliteStateBackend::open(&database).expect("activated backend opens");
    assert_ne!(
        backend
            .read_events(&WorkflowRunId::new(run_id).expect("run id"))
            .expect("events")
            .len(),
        0
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn first_run_report_survives_sqlite_migration_with_retained_assurance() {
    let project = TestProject::new("first-run-report-migration");
    let init = workflow_os(&project, &["init-repo-governance"]);
    assert!(init.status.success(), "{}", stderr(&init));
    let run = "first-report-migration";
    let result = workflow_os(
        &project,
        &["first-run", "--write-report-artifact", "--run-id", run],
    );
    assert!(result.status.success(), "{}", stderr(&result));
    let run_id = WorkflowRunId::new(run).expect("run ID");
    let report_id = WorkReportId::new(format!("report/{run}")).expect("report ID");
    let source = LocalStateBackend::for_inspection(project.state_root());
    let events = source.read_events(&run_id).expect("source events");
    let artifact = source
        .read_work_report_artifact(&run_id, &report_id)
        .expect("source artifact reads")
        .expect("source artifact exists");
    let inventory = source.inspect_migration_inventory().expect("inventory");
    assert!(inventory.is_migration_compatible());
    let fingerprint = inventory.source_fingerprint().expect("source fingerprint");
    let assurance_dir = project
        .state_root()
        .join("immutable-run-bundles")
        .join("local-check-evidence-assurance-projections");
    let run_dir = fs::read_dir(assurance_dir)
        .expect("assurance records")
        .next()
        .expect("run directory")
        .expect("read run directory")
        .path();
    let projection = fs::read_dir(run_dir)
        .expect("run projections")
        .next()
        .expect("projection")
        .expect("read projection path")
        .path();
    let original = fs::read_to_string(&projection).expect("read retained proof");
    let tampered = original.replace("\"unattested\"", "\"kernel_accepted_local_process\"");
    assert_ne!(tampered, original);

    let database = project.path().join("migrated.sqlite3");
    let database_arg = database.to_str().expect("database arg");
    let receipt = project.path().join("receipt.json");
    let receipt_arg = receipt.to_str().expect("receipt arg");
    let stage = || {
        workflow_os(
            &project,
            &[
                "state",
                "migrate-sqlite",
                "--destination",
                database_arg,
                "--receipt-output",
                receipt_arg,
                "--migration-id",
                "migration/first-report",
                "--destination-id",
                "sqlite/first-report",
                "--verified-by",
                "user/cli-migration",
                "--incompatible-older-writers-stopped",
            ],
        )
    };
    let assert_rejected = || {
        let rejected = stage();
        assert!(!rejected.status.success());
        assert!(stderr(&rejected).contains("state.migration.source.incompatible"));
        assert!(!database.exists());
        assert!(!receipt.exists());
    };
    fs::write(&projection, tampered).expect("tamper disposable proof");
    assert_rejected();
    fs::write(&projection, &original).expect("restore exact proof");

    let misplaced = projection.with_file_name("6f746865722d726573756c74.json");
    fs::rename(&projection, &misplaced).expect("move proof to wrong result address");
    assert_rejected();
    fs::rename(&misplaced, &projection).expect("restore exact result address");

    let staged = stage();
    assert!(staged.status.success(), "{}", stderr(&staged));
    assert!(stdout(&staged).contains("migration_status: verified_inactive"));
    assert!(SqliteStateBackend::open(&database).is_err());
    let activated = workflow_os(
        &project,
        &[
            "state",
            "activate-sqlite",
            "--destination",
            database_arg,
            "--receipt",
            receipt_arg,
        ],
    );
    assert!(activated.status.success(), "{}", stderr(&activated));
    let destination = SqliteStateBackend::open(&database).expect("activated SQLite");
    assert_eq!(
        destination
            .read_events(&run_id)
            .expect("destination events"),
        events
    );
    assert_eq!(
        destination
            .read_work_report_artifact(&run_id, &report_id)
            .expect("destination artifact reads"),
        Some(artifact)
    );
    assert_eq!(
        fs::read_to_string(&projection).expect("retained proof"),
        original
    );
    let inspection = workflow_os(&project, &["inspect", run]);
    assert!(inspection.status.success(), "{}", stderr(&inspection));
    assert_eq!(
        source
            .inspect_migration_inventory()
            .expect("retained inventory")
            .source_fingerprint(),
        Some(fingerprint)
    );
}

#[test]
fn state_upgrade_sqlite_is_explicit_and_never_creates_a_missing_database() {
    let project = TestProject::new("state-upgrade-ready");
    let database = project.path().join("ready.sqlite3");
    let path = database.to_str().expect("fixture path");
    let invoke = || {
        workflow_os(
            &project,
            &["--json", "state", "upgrade-sqlite", "--database", path],
        )
    };
    assert!(!invoke().status.success());
    assert!(!database.exists());
    SqliteStateBackend::open(&database).expect("ready fixture");
    let upgraded = invoke();
    assert!(upgraded.status.success(), "{}", stderr(&upgraded));
    let result: serde_json::Value = serde_json::from_slice(&upgraded.stdout).expect("JSON result");
    assert_eq!(
        result["adapter_schema_version"],
        SqliteStateBackend::adapter_schema_version()
    );
    assert_eq!(result["authority_issued"], false);
}

#[test]
fn state_migration_cli_requires_explicit_older_writer_assertion() {
    let project = TestProject::new("state-migration-assertion");
    project.write_valid_project(false, false);
    let database = project.path().join("migrated.sqlite3");
    let receipt = project.path().join("migration-receipt.json");

    let output = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--project-dir")
        .arg(project.path())
        .arg("state")
        .arg("migrate-sqlite")
        .arg("--destination")
        .arg(&database)
        .arg("--receipt-output")
        .arg(&receipt)
        .arg("--migration-id")
        .arg("migration/cli-state")
        .arg("--destination-id")
        .arg("sqlite/cli-state")
        .arg("--verified-by")
        .arg("user/cli-migration")
        .output()
        .expect("migration command runs");

    assert!(!output.status.success());
    assert!(stderr(&output).contains("cli.state_migration.writer_assertion_required"));
    assert!(!database.exists());
    assert!(!receipt.exists());
}

#[test]
fn json_output_is_available_for_validate() {
    let project = TestProject::new("json-validate");
    project.write_valid_project(false, false);

    let output = workflow_os(&project, &["--json", "validate"]);

    assert!(output.status.success());
    assert_eq!(stdout(&output).trim(), "[]");
}

#[test]
fn version_command_reports_cli_version_without_project() {
    let output = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--version")
        .output()
        .expect("workflow-os command runs");

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("workflow-os {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn version_subcommand_reports_cli_version_without_project() {
    let output = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("version")
        .output()
        .expect("workflow-os command runs");

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output).trim(),
        format!("workflow-os {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn version_json_is_bounded_without_project() {
    let output = Command::new(env!("CARGO_BIN_EXE_workflow-os"))
        .arg("--json")
        .arg("version")
        .output()
        .expect("workflow-os command runs");

    assert!(output.status.success(), "{}", stderr(&output));
    let out = stdout(&output);
    assert!(out.contains(r#""name":"workflow-os""#));
    assert!(out.contains(&format!(r#""version":"{}""#, env!("CARGO_PKG_VERSION"))));
    assert!(out.contains(r#""schema_version":"workflowos.dev/v0""#));
    assert!(out.contains(r#""release_posture":"governed_authority_repository_adoption_preview""#));
}

#[test]
fn inspect_does_not_print_sensitive_literal() {
    let project = TestProject::new("inspect-redaction");
    project.write_valid_project(false, true);
    let run = workflow_os(&project, &["--mock-all-local-skills", "run", "local/main"]);
    let run_id = run_id(&run);

    let output = workflow_os(&project, &["inspect", &run_id]);

    assert!(output.status.success());
    assert!(!stdout(&output).contains("secret-token-should-not-print"));
}
