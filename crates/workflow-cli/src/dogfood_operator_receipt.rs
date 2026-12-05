use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use serde::{Deserialize, Serialize};
use workflow_core::{
    validate_approval_presentation_for_request, ActorId, ApprovalDecisionKind,
    ApprovalPresentationRecord, ApprovalPresentationRecordStore,
    ApprovalPresentationValidationInput, ApprovalRequest, CorrelationId,
    LocalApprovalDecisionRequest, LocalExecutor, SpecContentHash, StateBackend, WorkflowOsError,
    WorkflowRun, WorkflowRunId, WorkflowRunStatus,
};

use super::{local_backend, local_registry, Invocation};

pub(super) const WORKFLOW: &str = "dg/operator-receipt";
pub(super) const COPY_STEP: &str = "copy-authorized";
pub(super) const WAIT_STEP: &str = "operator-receipt";
const OBSERVER: &str = "user/dogfood-operator-receipt";

fn invalid() -> WorkflowOsError {
    WorkflowOsError::validation(
        "dogfood.operator_receipt.invalid",
        "operator receipt or its exact approved run binding did not match",
    )
}

pub(super) fn approval_requires_specialized_path() -> WorkflowOsError {
    WorkflowOsError::validation(
        "dogfood.operator_receipt.specialized_path_required",
        "use the copy approval handoff or the operator receipt command; ordinary approval cannot clear this wait",
    )
}

pub(super) fn is_run(run: &WorkflowRun) -> bool {
    run.snapshot.identity.workflow_id.as_str() == WORKFLOW
}

pub(super) fn is_step(request: &ApprovalRequest, step: &str) -> bool {
    request
        .step_id
        .as_ref()
        .is_some_and(|id| id.as_str() == step)
}

pub(super) fn is_waiting(run: &WorkflowRun) -> bool {
    is_run(run)
        && run.snapshot.status == WorkflowRunStatus::WaitingForApproval
        && run
            .snapshot
            .approval_requests
            .iter()
            .any(|r| is_step(r, WAIT_STEP) && r.decision.is_none())
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(super) fn needs_reconciliation(run: &WorkflowRun) -> bool {
    if !is_run(run) || run.snapshot.status.is_terminal() {
        return false;
    }
    let requests = &run.snapshot.approval_requests;
    if let Some(wait) = requests.iter().find(|request| is_step(request, WAIT_STEP)) {
        return wait.decision.is_some();
    }
    requests.iter().any(|request| {
        is_step(request, COPY_STEP)
            && request
                .decision
                .as_ref()
                .is_some_and(|decision| decision.decision == ApprovalDecisionKind::Granted)
    })
}

struct Expected<'a> {
    manifest: &'a str,
    receipt: &'a str,
    helper: &'a str,
}

fn expected(scope: &str) -> Result<Expected<'_>, WorkflowOsError> {
    let fields: Vec<_> = scope.split(' ').collect();
    let ["operator-receipt-v1", manifest, receipt, helper] = fields.as_slice() else {
        return Err(invalid());
    };
    if ![manifest, receipt, helper].iter().all(|v| digest(v)) {
        return Err(invalid());
    }
    Ok(Expected {
        manifest,
        receipt,
        helper,
    })
}

pub(super) fn check_copy_presentation(
    record: &ApprovalPresentationRecord,
) -> Result<(), WorkflowOsError> {
    expected(record.approved_scope()).map(|_| ())
}

fn copy_proof(
    backend: &impl ApprovalPresentationRecordStore,
    run: &WorkflowRun,
) -> Result<ApprovalPresentationRecord, WorkflowOsError> {
    let request = run
        .snapshot
        .approval_requests
        .iter()
        .find(|request| is_step(request, COPY_STEP))
        .ok_or_else(invalid)?;
    let marker = request
        .decision
        .as_ref()
        .filter(|decision| decision.decision == ApprovalDecisionKind::Granted)
        .and_then(|decision| decision.proof_marker.as_ref())
        .ok_or_else(invalid)?;
    let record = backend
        .read_approval_presentation_record(marker.presentation_id())?
        .filter(|record| record.content_hash() == marker.presentation_content_hash())
        .ok_or_else(invalid)?;
    validate_approval_presentation_for_request(ApprovalPresentationValidationInput {
        presentation: &record,
        approval_request: request,
    })?;
    Ok(record)
}

pub(super) fn print_wait(
    invocation: &Invocation,
    backend: &impl ApprovalPresentationRecordStore,
    run: &WorkflowRun,
) -> Result<(), WorkflowOsError> {
    let proof = copy_proof(backend, run)?;
    let target = expected(proof.approved_scope())?;
    let reconciling = needs_reconciliation(run);
    let status = if reconciling {
        "operator_receipt_reconciliation_required"
    } else {
        "waiting_for_operator_receipt"
    };
    let next = if reconciling {
        if run
            .snapshot
            .approval_requests
            .iter()
            .any(|r| is_step(r, WAIT_STEP))
        {
            "Receipt decision is recorded but the run did not finish. Inspect its events; do not repeat the copy."
        } else {
            "Copy approval is recorded but the receipt wait did not open. Inspect its events; do not repeat the copy."
        }
    } else {
        "Await the operator's verified copy receipt; do not rerun the copy. Continue other authorized work."
    };
    let submit_args = (!reconciling).then(|| {
        [
            "dogfood",
            "operator-receipt",
            "submit",
            "--run-id",
            run.snapshot.identity.run_id.as_str(),
            "--receipt-file",
            "<receipt.json>",
        ]
    });
    let fields = serde_json::json!({
        "mode": "operator_receipt_wait",
        "run_id": run.snapshot.identity.run_id,
        "workflow_id": WORKFLOW,
        "step_id": WAIT_STEP,
        "status": status,
        "terminal": false,
        "blocks_other_work": false,
        "copy_replay_allowed": false,
        "boot_authorized": false,
        "expected_manifest": target.manifest,
        "expected_receipt": target.receipt,
        "expected_helper_sha256": target.helper,
        "next_action": next,
        "submit_args": submit_args
    });
    if invocation.json {
        println!("{fields}");
    } else if let serde_json::Value::Object(values) = fields {
        for (key, value) in values {
            println!(
                "{key}: {}",
                value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)
            );
        }
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct OperatorReport {
    run_id: String,
    stage: String,
    device: u64,
    inode: u64,
    helper: String,
    helper_device: u64,
    helper_inode: u64,
    helper_sha256: String,
    manifest: String,
    #[serde(rename = "receipt")]
    receipt_digest: String,
    verified_artifacts: u8,
    activation_allowed: bool,
    transport_connected: bool,
    handoff_granted: bool,
}

fn suffix(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 48
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn read_receipt(path: &Path) -> Result<OperatorReport, WorkflowOsError> {
    if !path.symlink_metadata().map_err(|_| invalid())?.is_file() {
        return Err(invalid());
    }
    let file = File::open(path).map_err(|_| invalid())?;
    if !file.metadata().map_err(|_| invalid())?.is_file() {
        return Err(invalid());
    }
    let mut bytes = Vec::new();
    file.take(4097)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid())?;
    if bytes.len() > 4096 {
        return Err(invalid());
    }
    serde_json::from_slice(&bytes).map_err(|_| invalid())
}

fn accepted(run: &WorkflowRun, reason: &str) -> bool {
    run.snapshot.status == WorkflowRunStatus::Completed
        && run.snapshot.approval_requests.iter().any(|request| {
            is_step(request, WAIT_STEP)
                && request.decision.as_ref().is_some_and(|decision| {
                    decision.decision == ApprovalDecisionKind::Granted
                        && decision.actor.as_str() == OBSERVER
                        && decision.reason == reason
                })
        })
}

pub(super) fn submit(
    invocation: &Invocation,
    run_id: &str,
    receipt_path: &Path,
) -> Result<(), WorkflowOsError> {
    let run_id = WorkflowRunId::new(run_id)?;
    let backend = local_backend(invocation)?;
    let run = backend.rehydrate_run(&run_id)?;
    if !is_run(&run) {
        return Err(invalid());
    }
    let proof = copy_proof(&backend, &run)?;
    let target = expected(proof.approved_scope())?;
    let receipt = read_receipt(receipt_path)?;
    if receipt.run_id != run_id.as_str()
        || receipt.manifest != target.manifest
        || receipt.receipt_digest != target.receipt
        || receipt.helper_sha256 != target.helper
        || receipt.verified_artifacts != 7
        || receipt.activation_allowed
        || receipt.transport_connected
        || receipt.handoff_granted
        || [
            receipt.device,
            receipt.inode,
            receipt.helper_device,
            receipt.helper_inode,
        ]
        .contains(&0)
        || !receipt
            .stage
            .strip_prefix("/private/tmp/wos-bootstrap.")
            .is_some_and(suffix)
        || !receipt
            .helper
            .strip_prefix("/private/tmp/wos-offline-entry.")
            .and_then(|p| p.strip_suffix("/preimport_offline.py"))
            .is_some_and(suffix)
    {
        return Err(invalid());
    }
    // Commit to the normalized operator report, not its path or raw input.
    let commitment =
        SpecContentHash::from_text(&serde_json::to_string(&receipt).map_err(|_| invalid())?);
    let reason = format!("operator receipt verified for this run: {commitment}");
    let already_recorded = if accepted(&run, &reason) {
        true
    } else {
        if !is_waiting(&run) {
            return Err(invalid());
        }
        let wait = run
            .snapshot
            .approval_requests
            .iter()
            .find(|r| is_step(r, WAIT_STEP))
            .ok_or_else(invalid)?;
        let registry = local_registry(invocation)?;
        let executor = LocalExecutor::new(&backend, &registry);
        match executor.decide_approval(LocalApprovalDecisionRequest {
            project_root: invocation.project_dir.clone(),
            run_id: run_id.clone(),
            approval_id: wait.approval_id.clone(),
            decision: ApprovalDecisionKind::Granted,
            actor: ActorId::new(OBSERVER)?,
            reason: reason.clone(),
            correlation_id: CorrelationId::generate(),
        }) {
            Ok(completed) if accepted(&completed, &reason) => false,
            Ok(_) => return Err(invalid()),
            Err(error) => {
                if !accepted(&backend.rehydrate_run(&run_id)?, &reason) {
                    return Err(error);
                }
                true
            }
        }
    };
    let result = serde_json::json!({
        "run_id":run_id, "status":"completed", "already_recorded":already_recorded,
        "receipt_commitment":commitment, "boot_authorized":false
    });
    println!("{result}");
    Ok(())
}
