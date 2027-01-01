#![deny(unsafe_code)]
#![doc = "Command-line interface for Workflow OS v0."]

mod dogfood_operator_receipt;
mod fixture_authority_cli;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write as IoWrite;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use workflow_core::{
    assess_proportional_governance_workload, build_workflow_catalog_index,
    canonical_yaml_content_hash, ci_actions, compute_approval_presentation_content_hash,
    decide_github_repository_metadata_fixture_approval,
    decide_selected_project_validation_approval_envelope,
    decide_selected_project_validation_approval_with_resolved_context,
    derive_workflow_step_governance_assessment_input, execute_github_repository_metadata_fixture,
    execute_selected_project_validation_governance_report, github_actions,
    github_actions_read_request, github_read_request, jira_actions, jira_read_request,
    load_project, parse_workflow_spec_yaml, persist_authoritative_governance_report_artifact,
    preview_governed_continuation, propose_workflow_catalog_repairs,
    reassess_selected_project_validation_governance_with_resolved_context,
    review_workflow_catalog_repair_proposal, review_workflow_draft_for_promotion,
    route_selected_project_validation_governance_with_resolved_context_reference,
    validate_approval_presentation_for_request, validate_loaded_project, validate_project_bundle,
    ActorId, AdapterOperationMode, AdapterPolicyPrecheck, AdapterRunScope, AdapterTelemetryRecord,
    ApprovalDecisionKind, ApprovalPresentationChannel, ApprovalPresentationId,
    ApprovalPresentationRecord, ApprovalPresentationRecordDefinition,
    ApprovalPresentationRecordStore, ApprovalPresentationSensitiveActionPosture,
    ApprovalPresentationSensitivity, ApprovalPresentationValidationInput,
    AuthoritativeDocsCheckReportReferenceInputs, AuthoritativeExecutionConfiguration,
    AuthoritativeGovernanceArtifactPersistenceInput,
    AuthoritativeGovernanceArtifactPersistenceResult, AuthoritativeGovernanceArtifactPosture,
    AuthoritativeGovernanceReportPosture, BackendHealthCheck, CorrelationId, Diagnostic,
    DiagnosticSeverity, EventLogStore, ExplicitLocalCheckProfileSelection,
    FilesystemToSqliteMigrationInput, GitHubActionsFixtureClient, GitHubActionsReadOnlyAdapter,
    GitHubActionsReadOnlyConfig, GitHubFixtureClient,
    GitHubPrCommentFixtureContinuationValidationRequest, GitHubPullRequestCommentFixture,
    GitHubPullRequestCommentFixtureDefinition,
    GitHubPullRequestCommentProviderEventProofRecoveryPosture,
    GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction,
    GitHubPullRequestCommentProviderLookupOperatorRecoverySummary,
    GitHubPullRequestCommentProviderLookupReconciliationPosture, GitHubPullRequestCommentTarget,
    GitHubPullRequestCommentWriteMode, GitHubPullRequestCommentWriteOutcome,
    GitHubPullRequestCommentWriteRequest, GitHubReadOnlyAdapter, GitHubReadOnlyConfig,
    GitHubRepositoryMetadataFixtureExecutionPosture,
    GitHubRepositoryMetadataFixtureExecutionRequest, GovernanceAssessmentCompleteness,
    GovernanceAssessmentUnknownFact, GovernanceDisclosureDeliveryHandler,
    GovernanceDisclosureDeliveryId, GovernanceDisclosureDeliveryRequest,
    GovernanceDisclosureRequirement, GovernanceDisclosureSensitivity, GovernanceDisclosureSurface,
    GovernanceDisclosureSurfaceKind, GovernanceExecutionDisposition, GovernanceStrictnessProfile,
    GovernedContinuationBrief, IdempotencyKey, ImmutableRunBundleId, ImmutableRunBundleSensitivity,
    ImmutableRunBundleStore, ImmutableRunBundleVersion, JiraFixtureClient, JiraReadOnlyAdapter,
    JiraReadOnlyConfig, LifecycleStatus, LoadedSpec, LocalApprovalDecisionRequest,
    LocalApprovalPresentationDecisionRequest, LocalApprovalPresentationProof,
    LocalApprovalPresentationResolvedContextDecisionRequest,
    LocalApprovalProofMarkerAuditProjectionStore, LocalCheckEvidenceAssuranceProjection,
    LocalCheckEvidenceAttestationPosture, LocalCheckEvidenceExecutionPosture,
    LocalCheckEvidenceExternalVerifiabilityPosture, LocalCheckEvidenceProducerPosture,
    LocalCheckResultId, LocalCheckResultReference,
    LocalExecutionAuthoritativeVisibleGovernanceDependencies,
    LocalExecutionBeforeSkillInvocationCheckpointInputs, LocalExecutionHookCheckpointInputs,
    LocalExecutionImmutableRunBundleInputs, LocalExecutionReportInputs, LocalExecutionRequest,
    LocalExecutionWithAuthoritativeGovernanceReportResult,
    LocalExecutionWithAuthoritativeGovernanceRouteResult,
    LocalExecutionWithCoreOwnedAuthoritativeDocsCheckGovernanceRequest,
    LocalExecutionWithImmutableRunBundleRequest, LocalExecutor,
    LocalGovernanceAuthorityReceiptArtifactWritePosture,
    LocalGovernanceDecisionAuthorityReceiptRecordStore, LocalImmutableRunBundleStore,
    LocalSelectedProjectValidationApprovalEnvelopeInput,
    LocalSelectedProjectValidationApprovalEnvelopeResult,
    LocalSelectedProjectValidationApprovalGateKind,
    LocalSelectedProjectValidationGovernanceReportRequest,
    LocalSelectedProjectValidationResolvedContextApprovalInput,
    LocalSelectedProjectValidationResolvedContextReassessmentInput,
    LocalSelectedProjectValidationResolvedContextRequest, LocalSkillRegistry, LocalStateBackend,
    LocalStateInspection, LocalStateIssue, LocalStateIssueSeverity, LocalWorkflowCatalogStore,
    RedactionMetadata, SideEffectId, SideEffectRecordStore, SideEffectSensitivity, SkillDefinition,
    SkillHandler, SkillInput, SkillOutput, SpecContentHash, SqliteStateBackend, StateBackend,
    StateMigrationDestinationId, StateMigrationId, StateMigrationPlan, StateMigrationRecordFamily,
    StateMigrationVerificationReceipt, Timestamp, WorkReport,
    WorkReportArtifactHighAssuranceRequirement, WorkReportArtifactLocationExpectation,
    WorkReportArtifactLocatorClass, WorkReportArtifactStore, WorkReportBodyCommitmentPosture,
    WorkReportCitation, WorkReportCitationDefinition, WorkReportCitationKind,
    WorkReportCitationTarget, WorkReportContractId, WorkReportContractVersion,
    WorkReportDefinition, WorkReportGenerationContext, WorkReportHandoffNote, WorkReportId,
    WorkReportIncompleteWorkDisclosure, WorkReportKnownLimitation, WorkReportRisk,
    WorkReportSection, WorkReportSectionKind, WorkReportSensitivity, WorkReportStableReference,
    WorkReportStatus, WorkflowArchiveRecord, WorkflowArchiveRecordDefinition,
    WorkflowArchiveRecordId, WorkflowCatalogActiveWorkflowSummary,
    WorkflowCatalogArchivedDraftSummary, WorkflowCatalogConflict, WorkflowCatalogConflictSeverity,
    WorkflowCatalogDraftSummary, WorkflowCatalogIndex, WorkflowCatalogIndexInput,
    WorkflowCatalogRecord, WorkflowCatalogRecordDefinition, WorkflowCatalogRecordId,
    WorkflowCatalogRepairActionKind, WorkflowCatalogRepairProposal,
    WorkflowCatalogRepairProposalDecisionKind, WorkflowCatalogRepairProposalId,
    WorkflowCatalogRepairProposalReviewId, WorkflowCatalogRepairProposalReviewInput,
    WorkflowDefinition, WorkflowDraftPromotionPreflightStatus,
    WorkflowDraftStewardReviewAuthorization, WorkflowDraftStewardReviewDecision,
    WorkflowDraftStewardReviewInput, WorkflowDraftStewardReviewResult, WorkflowId,
    WorkflowLifecycleStatus, WorkflowOsError, WorkflowOsErrorKind, WorkflowRun,
    WorkflowRunEventKind, WorkflowRunEventKindName, WorkflowRunId, WorkflowRunStatus,
    WorkflowStepGovernanceDerivationRequest, WorkflowStewardshipDecisionId,
    WorkflowStewardshipDecisionKind, WorkflowStewardshipRecord,
    WorkflowStewardshipRecordDefinition,
};

const EXIT_OK: i32 = 0;
const EXIT_VALIDATION: i32 = 1;
const EXIT_USAGE: i32 = 2;
const EXIT_RUNTIME: i32 = 3;
const AGENT_HARNESS_BEGIN: &str = "<!-- BEGIN WORKFLOW OS AGENT HARNESS -->";
const AGENT_HARNESS_END: &str = "<!-- END WORKFLOW OS AGENT HARNESS -->";

fn main() {
    #[cfg(target_os = "linux")]
    if env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "launch-peer-preflight")
    {
        use std::os::unix::fs::FileTypeExt as _;

        // Do not echo evidence or diagnostics into the inspected connection.
        if ["/proc/self/fd/1", "/proc/self/fd/2"].iter().any(|path| {
            !std::fs::metadata(path).is_ok_and(|metadata| !metadata.file_type().is_socket())
        }) {
            std::process::exit(EXIT_RUNTIME);
        }
    }
    #[cfg(target_os = "linux")]
    if env::args_os().nth(1).is_some_and(|arg| {
        arg == "launch-recovery-preflight"
            || (arg == "launch-preflight"
                && env::args_os().any(|option| option == "--receiver-descriptors"))
    }) {
        use std::os::unix::fs::FileTypeExt as _;

        // Keep all output off inherited regular files and connections.
        if ["/proc/self/fd/1", "/proc/self/fd/2"].iter().any(|path| {
            !std::fs::metadata(path).is_ok_and(|meta| {
                let kind = meta.file_type();
                kind.is_fifo() || kind.is_char_device()
            })
        }) {
            std::process::exit(EXIT_RUNTIME);
        }
    }
    let args = env::args().skip(1).collect::<Vec<_>>();
    let exit = match run(&args) {
        Ok(()) => EXIT_OK,
        Err(error) => {
            eprintln!("error[{}]: {}", error.code(), error.message());
            for diagnostic in error.diagnostics() {
                eprintln!("{diagnostic}");
            }
            exit_code_for_error(&error)
        }
    };
    std::process::exit(exit);
}

#[allow(clippy::too_many_lines)] // Exhaustive top-level command routing.
fn run(args: &[String]) -> Result<(), WorkflowOsError> {
    match args.first().map(String::as_str) {
        Some("launch-preflight") => return launch_preflight_command(&args[1..], false),
        Some("launch-peer-preflight") => return launch_preflight_command(&args[1..], true),
        Some("launch-recovery-preflight") => return launch_recovery_preflight_command(&args[1..]),
        _ => {}
    }
    let invocation = Invocation::parse(args)?;
    match &invocation.command {
        Command::Validate => validate_command(&invocation),
        Command::Run { .. } => run_command_dispatch(&invocation),
        Command::Status { run_id } => status_command(&invocation, run_id),
        Command::NextAction { run_id } => next_action_command(&invocation, run_id),
        Command::Approve { .. } => approve_command_dispatch(&invocation),
        Command::Inspect { run_id } => inspect_command(&invocation, run_id),
        Command::Doctor => doctor_command(&invocation),
        Command::DoctorState => doctor_state_command(&invocation),
        Command::StateMigrateSqlite {
            destination,
            receipt_output,
            migration_id,
            destination_id,
            verified_by,
            incompatible_older_writers_stopped,
        } => state_migrate_sqlite_command(
            &invocation,
            destination,
            receipt_output,
            migration_id,
            destination_id,
            verified_by,
            *incompatible_older_writers_stopped,
        ),
        Command::StateActivateSqlite {
            destination,
            receipt,
        } => state_activate_sqlite_command(&invocation, destination, receipt),
        Command::StateUpgradeSqlite { database } => {
            state_upgrade_sqlite_command(&invocation, database)
        }
        Command::InitAgentHarness {
            output_dir,
            agent,
            force,
            dry_run,
        } => {
            init_agent_harness_command(&invocation, output_dir.as_deref(), *agent, *force, *dry_run)
        }
        Command::InitRepoGovernance {
            output_dir,
            agent,
            force,
            dry_run,
            authoritative_governance,
        } => init_repo_governance_command(
            &invocation,
            output_dir.as_deref(),
            *agent,
            *force,
            *dry_run,
            *authoritative_governance,
        ),
        Command::FirstRun {
            verbose,
            recommendation,
            write_report_artifact,
            run_id,
        } => first_run_command(
            &invocation,
            *verbose,
            recommendation.as_deref(),
            *write_report_artifact,
            run_id.as_deref(),
        ),
        Command::AuthorWorkflow { .. }
        | Command::AuthorWorkflowPreflight { .. }
        | Command::AuthorWorkflowDraftStatus { .. }
        | Command::AuthorWorkflowCatalogStatus { .. }
        | Command::AuthorWorkflowCatalogRepair { .. } => author_workflow_dispatch(&invocation),
        Command::AuthorWorkflowCatalogRepairReview { .. } => {
            author_workflow_catalog_repair_review_dispatch(&invocation)
        }
        Command::AuthorWorkflowArchiveDraft { .. } => {
            author_workflow_archive_draft_dispatch(&invocation)
        }
        Command::AuthorWorkflowStewardReview { .. } => {
            author_workflow_steward_review_dispatch(&invocation)
        }
        Command::AuthorWorkflowPromote { .. } => author_workflow_promote_dispatch(&invocation),
        Command::ProviderGitHubPrCommentRecoverySummary { .. }
        | Command::ProviderGitHubPrCommentInspectSyntheticRecovery { .. }
        | Command::ProviderGitHubPrCommentContinueSandbox { .. }
        | Command::ProviderFixtureAuthority(_) => provider_command_dispatch(&invocation),
        Command::DogfoodApprovalPresentationPersist { .. } => {
            dogfood_approval_presentation_persist_command(&invocation)
        }
        Command::DogfoodApprovalPresentationApprove { .. } => {
            dogfood_approval_presentation_approve_command(&invocation)
        }
        Command::DogfoodOperatorReceiptSubmit {
            run_id,
            receipt_file,
        } => dogfood_operator_receipt::submit(&invocation, run_id, receipt_file),
        Command::DogfoodOperatorReceiptCheck {
            run_id,
            receipt_file,
        } => dogfood_operator_receipt::check(&invocation, run_id, receipt_file),
        Command::Version => {
            version_command(&invocation);
            Ok(())
        }
        Command::Help => {
            print_help();
            Ok(())
        }
        Command::OperatorHelp => {
            print_operator_help();
            Ok(())
        }
    }
}

fn launch_preflight_command(args: &[String], peer: bool) -> Result<(), WorkflowOsError> {
    let usage_message = if peer {
        "launch-peer-preflight requires --manifest <absolute-path> --sha256 <digest> [--named-endpoint]"
    } else {
        "launch-preflight requires --manifest <absolute-path> --sha256 <digest> [--receiver-descriptors]"
    };
    let [manifest_flag, manifest, digest_flag, digest, options @ ..] = args else {
        return Err(usage(usage_message));
    };
    let (named_endpoint, receiver_descriptors) = match options {
        [] => (false, false),
        [option] if peer && option == "--named-endpoint" => (true, false),
        [option] if !peer && option == "--receiver-descriptors" => (false, true),
        _ => return Err(usage(usage_message)),
    };
    if manifest_flag != "--manifest"
        || digest_flag != "--sha256"
        || !Path::new(manifest).is_absolute()
    {
        return Err(usage(usage_message));
    }
    let expected = SpecContentHash::new(digest.as_str())?;
    let path = Path::new(manifest);
    let json = if receiver_descriptors {
        serde_json::to_string(
            &workflow_core::protected_launch::inspect_protected_receiver_descriptors(
                path, &expected,
            )?,
        )
    } else if named_endpoint {
        serde_json::to_string(
            &workflow_core::protected_launch::inspect_protected_launch_endpoint(path, &expected)?,
        )
    } else if peer {
        serde_json::to_string(
            &workflow_core::protected_launch::inspect_protected_launch_peer(path, &expected)?,
        )
    } else {
        serde_json::to_string(&workflow_core::protected_launch::inspect_protected_launch(
            path, &expected,
        )?)
    }
    .map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::Internal,
            "protected_launch.output.invalid",
            "cannot serialize launch inspection",
        )
    })?;
    println!("{json}");
    Ok(())
}

fn launch_recovery_preflight_command(args: &[String]) -> Result<(), WorkflowOsError> {
    let usage_message = "launch-recovery-preflight requires --manifest <absolute-path> --sha256 <digest> --recovery-sha256 <digest>";
    let [manifest_flag, manifest, digest_flag, digest, recovery_flag, recovery_digest] = args
    else {
        return Err(usage(usage_message));
    };
    if manifest_flag != "--manifest"
        || digest_flag != "--sha256"
        || recovery_flag != "--recovery-sha256"
        || !Path::new(manifest).is_absolute()
    {
        return Err(usage(usage_message));
    }
    let result = workflow_core::protected_launch::inspect_protected_synthetic_recovery(
        Path::new(manifest),
        &SpecContentHash::new(digest.as_str())?,
        &SpecContentHash::new(recovery_digest.as_str())?,
    )?;
    let json = serde_json::to_string(&result).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::Internal,
            "protected_launch.output.invalid",
            "cannot serialize launch inspection",
        )
    })?;
    println!("{json}");
    Ok(())
}

fn run_command_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let Command::Run {
        workflow_id,
        run_id,
        verbose,
    } = &invocation.command
    else {
        return Err(usage("run dispatch requires a run command"));
    };
    if let Some(step_id) = github_repository_metadata_fixture_step(invocation, workflow_id)? {
        return github_repository_metadata_fixture_run_command(
            invocation,
            workflow_id,
            run_id.as_deref(),
            step_id,
        );
    }
    let project_authoritative_execution = current_project_authoritative_execution(invocation);
    if project_authoritative_execution.is_some() {
        authoritative_governance_run_command(
            invocation,
            workflow_id,
            run_id.as_deref(),
            project_authoritative_execution,
            *verbose,
        )
    } else if *verbose {
        Err(usage(
            "run --verbose requires authoritative governance through the validated project declaration",
        ))
    } else {
        run_command(invocation, workflow_id, run_id.as_deref())
    }
}

fn approve_command_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let Command::Approve {
        run_id,
        approval_id,
        actor,
        reason,
        deny,
    } = &invocation.command
    else {
        return Err(usage("approve dispatch requires an approve command"));
    };
    let run_id_value = WorkflowRunId::new(run_id)?;
    if decide_github_repository_metadata_approval_if_present(
        invocation,
        &run_id_value,
        approval_id,
        actor.as_deref(),
        reason.as_deref(),
        *deny,
    )? {
        return Ok(());
    }
    let backend = local_backend(invocation)?;
    let waiting_run = backend.rehydrate_run(&run_id_value)?;
    if dogfood_operator_receipt::is_run(&waiting_run) {
        return Err(dogfood_operator_receipt::approval_requires_specialized_path());
    }
    if is_first_run_artifact_run(&backend, &waiting_run)? {
        return decide_first_run_artifact_approval(
            invocation,
            &backend,
            &waiting_run,
            approval_id,
            actor.as_deref(),
            reason.as_deref(),
            *deny,
        );
    }
    let durable_authoritative_execution =
        durable_run_authoritative_execution(invocation, &run_id_value)?;
    if durable_authoritative_execution.is_some() {
        authoritative_governance_approve_command(
            invocation,
            run_id,
            approval_id,
            actor.as_deref(),
            reason.as_deref(),
            *deny,
            durable_authoritative_execution,
        )
    } else {
        approve_command(
            invocation,
            run_id,
            approval_id,
            actor.as_deref(),
            reason.as_deref(),
            *deny,
        )
    }
}

fn decide_github_repository_metadata_approval_if_present(
    invocation: &Invocation,
    run_id: &WorkflowRunId,
    approval_id: &str,
    actor: Option<&str>,
    reason: Option<&str>,
    deny: bool,
) -> Result<bool, WorkflowOsError> {
    if !github_repository_metadata_database_path(invocation).is_file() {
        return Ok(false);
    }
    let provider_backend = github_repository_metadata_backend(invocation)?;
    if provider_backend.read_events(run_id)?.is_empty() {
        return Ok(false);
    }
    let decision = if deny {
        ApprovalDecisionKind::Denied
    } else {
        ApprovalDecisionKind::Granted
    };
    let fixture_json = if deny {
        None
    } else {
        Some(read_github_repository_metadata_fixture(invocation)?)
    };
    let run = decide_github_repository_metadata_fixture_approval(
        &provider_backend,
        LocalApprovalPresentationDecisionRequest {
            approval: LocalApprovalDecisionRequest {
                project_root: invocation.project_dir.clone(),
                run_id: run_id.clone(),
                approval_id: approval_id.to_owned(),
                decision,
                actor: ActorId::new(actor.unwrap_or("user/local-approver"))?,
                reason: reason
                    .unwrap_or("approved through workflow-os CLI")
                    .to_owned(),
                correlation_id: CorrelationId::generate(),
            },
            proof: LocalApprovalPresentationProof::ResolveByRunAndApproval,
            max_presentation_age: Some(AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE),
        },
        fixture_json.as_deref(),
    )?;
    if invocation.json {
        println!(
            "{}",
            github_repository_metadata_run_json(&run, Some(decision))
        );
    } else {
        print_approval_summary(invocation, &run, decision);
        println!("provider_operation: github.repository.metadata");
        println!("provider_mode: fixture");
        if decision == ApprovalDecisionKind::Denied {
            println!(
                "next_action: workflow-os inspect {}",
                run.snapshot.identity.run_id
            );
        } else {
            println!(
                "next_action: workflow-os run {} --run-id {}",
                run.snapshot.identity.workflow_id, run.snapshot.identity.run_id
            );
        }
    }
    Ok(true)
}

fn author_workflow_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    match &invocation.command {
        Command::AuthorWorkflow {
            from_recommendation,
            dry_run,
            output,
        } => author_workflow_command(
            invocation,
            from_recommendation.as_deref(),
            *dry_run,
            output.as_deref(),
        ),
        Command::AuthorWorkflowPreflight { draft } => {
            author_workflow_preflight_command(invocation, draft)
        }
        Command::AuthorWorkflowDraftStatus { draft } => {
            author_workflow_draft_status_command(invocation, draft)
        }
        Command::AuthorWorkflowCatalogStatus {
            catalog_root,
            strict_catalog_coverage,
        } => author_workflow_catalog_status_command(
            invocation,
            catalog_root.as_deref(),
            *strict_catalog_coverage,
        ),
        Command::AuthorWorkflowCatalogRepair {
            dry_run,
            catalog_root,
            strict_catalog_coverage,
        } => author_workflow_catalog_repair_command(
            invocation,
            *dry_run,
            catalog_root.as_deref(),
            *strict_catalog_coverage,
        ),
        _ => unreachable!("author workflow dispatch only handles author workflow commands"),
    }
}

fn provider_command_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    match &invocation.command {
        Command::ProviderGitHubPrCommentRecoverySummary { summary } => {
            provider_github_pr_comment_recovery_summary_command(invocation, summary)
        }
        Command::ProviderGitHubPrCommentInspectSyntheticRecovery {
            run_id,
            operation_id,
            side_effect_id,
        } => inspect_synthetic_sandbox_recovery_command(
            invocation,
            run_id,
            operation_id,
            side_effect_id,
        ),
        Command::ProviderGitHubPrCommentContinueSandbox { request } => {
            provider_github_pr_comment_continue_sandbox_command(invocation, request)
        }
        Command::ProviderFixtureAuthority(command) => {
            fixture_authority_cli::execute(invocation, command)
        }
        _ => unreachable!("provider dispatch only handles provider commands"),
    }
}

fn inspect_synthetic_sandbox_recovery_command(
    invocation: &Invocation,
    run_id: &str,
    operation_id: &str,
    side_effect_id: &str,
) -> Result<(), WorkflowOsError> {
    let inspection = SqliteStateBackend::open_read_only(github_pr_comment_continuation_database(invocation))
        .and_then(|backend| backend.inspect_synthetic_sandbox_recovery_proof(
            &WorkflowRunId::new(run_id)?,
            operation_id,
            &workflow_core::SideEffectId::new(side_effect_id)?,
        )).map_err(|_| WorkflowOsError::security(
            "cli.provider.synthetic_recovery_unverified",
            "synthetic recovery state is missing, unsupported, or does not match the supplied identifiers",
        ))?;
    println!(
        "{}",
        serde_json::json!({
            "evidence_source": "synthetic_sandbox",
            "historical_admission_verified": true,
            "execution_posture": inspection.posture(),
            "completion_proof_source": inspection.completion_proof_source(),
            "dispatch_authorized": false,
            "provider_called": false
        })
    );
    Ok(())
}

fn provider_github_pr_comment_continue_sandbox_command(
    invocation: &Invocation,
    request_path: &Path,
) -> Result<(), WorkflowOsError> {
    let parsed = load_github_pr_comment_fixture_continuation_input(invocation, request_path)?;
    let backend = github_pr_comment_continuation_backend(invocation)?;
    let result = with_fixture_continuation_request(&backend, parsed, |executor, request| {
        workflow_core::validate_github_pr_comment_fixture_continuation(executor, &backend, request)
    })?;
    print_github_pr_comment_fixture_continuation_result(invocation, &result, "exact_actor");
    Ok(())
}

fn with_fixture_continuation_request<T>(
    backend: &SqliteStateBackend,
    parsed: ParsedGitHubPrCommentFixtureContinuation,
    execute: impl FnOnce(
        &LocalExecutor<'_, SqliteStateBackend>,
        GitHubPrCommentFixtureContinuationValidationRequest<'_>,
    ) -> Result<T, WorkflowOsError>,
) -> Result<T, WorkflowOsError> {
    let ParsedGitHubPrCommentFixtureContinuation {
        write_request,
        fixture,
        replacement_actor,
        delegated_by,
    } = parsed;
    let durable_run = backend.rehydrate_run(write_request.run_id())?;
    let attempted_record = backend
        .read_side_effect_record(write_request.side_effect_id())?
        .ok_or_else(|| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "github_pr_comment_fixture_continuation_cli.side_effect.missing",
                "fixture continuation could not resolve the attempted side effect",
            )
        })?;
    let binding = durable_run
        .snapshot
        .identity
        .immutable_run_bundle
        .as_ref()
        .ok_or_else(|| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "github_pr_comment_fixture_continuation_cli.immutable_run_bundle.missing",
                "fixture continuation requires a durable immutable run-bundle binding",
            )
        })?;
    let immutable_bundle = ImmutableRunBundleStore::read_exact_bundle(
        backend,
        write_request.run_id(),
        binding.bundle_id(),
    )?;
    let registry = LocalSkillRegistry::new();
    let executor = LocalExecutor::new(backend, &registry);
    execute(
        &executor,
        GitHubPrCommentFixtureContinuationValidationRequest {
            run: &durable_run,
            attempted_record: &attempted_record,
            write_request,
            fixture: &fixture,
            replacement_actor: &replacement_actor,
            delegated_by: delegated_by.as_ref(),
            presentation_policy:
                workflow_core::ApprovalPresentationDefaultEnforcementPolicy::required_for_sensitive_action(
                    LocalApprovalPresentationProof::ResolveByRunAndApproval,
                    ApprovalPresentationSensitiveActionPosture::WriteAdjacent,
                )
                .with_max_presentation_age(AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE),
            immutable_run_bundle: &immutable_bundle,
        },
    )
}

fn github_pr_comment_continuation_backend(
    invocation: &Invocation,
) -> Result<SqliteStateBackend, WorkflowOsError> {
    SqliteStateBackend::open_same_actor_fixture_read_only(github_pr_comment_continuation_database(
        invocation,
    ))
}

fn github_pr_comment_continuation_database(invocation: &Invocation) -> PathBuf {
    invocation
        .state_dir()
        .join("github-pr-comment-continuation.sqlite3")
}

struct ParsedGitHubPrCommentFixtureContinuation {
    write_request: GitHubPullRequestCommentWriteRequest,
    fixture: GitHubPullRequestCommentFixture,
    replacement_actor: ActorId,
    delegated_by: Option<ActorId>,
}

fn load_github_pr_comment_fixture_continuation_input(
    invocation: &Invocation,
    request_path: &Path,
) -> Result<ParsedGitHubPrCommentFixtureContinuation, WorkflowOsError> {
    let path = if request_path.is_absolute() {
        request_path.to_path_buf()
    } else {
        invocation.project_dir.join(request_path)
    };
    let source = fs::read_to_string(path).map_err(|_| {
        WorkflowOsError::validation(
            "github_pr_comment_fixture_continuation_cli.input.missing",
            "fixture continuation request is missing or unreadable",
        )
    })?;
    let value: serde_json::Value = serde_json::from_str(&source).map_err(|_| {
        WorkflowOsError::validation(
            "github_pr_comment_fixture_continuation_cli.input.invalid",
            "fixture continuation request JSON was rejected",
        )
    })?;
    parse_github_pr_comment_fixture_continuation_input(&value, None)
}

fn parse_github_pr_comment_fixture_continuation_input(
    value: &serde_json::Value,
    authenticated_principal: Option<ActorId>,
) -> Result<ParsedGitHubPrCommentFixtureContinuation, WorkflowOsError> {
    let object = value.as_object().ok_or_else(|| {
        WorkflowOsError::validation(
            "github_pr_comment_fixture_continuation_cli.input.invalid",
            "fixture continuation request must be a JSON object",
        )
    })?;
    let fixture =
        parse_github_pr_comment_continuation_fixture(continuation_json_field(object, "fixture")?)?;
    let write_request = serde_json::from_value::<GitHubPullRequestCommentWriteRequest>(
        continuation_json_field(object, "request")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("request"))?;
    let replacement_actor = match authenticated_principal {
        Some(actor)
            if object.len() == 2
                && object.contains_key("request")
                && object.contains_key("fixture") =>
        {
            actor
        }
        Some(_) => return Err(continuation_cli_input_error("delegated_request")),
        None => serde_json::from_value::<ActorId>(
            continuation_json_field(object, "replacement_actor")?.clone(),
        )
        .map_err(|_| continuation_cli_input_error("replacement_actor"))?,
    };
    let delegated_by = object
        .get("delegated_by")
        .filter(|value| !value.is_null())
        .map(|value| serde_json::from_value::<ActorId>(value.clone()))
        .transpose()
        .map_err(|_| continuation_cli_input_error("delegated_by"))?;
    Ok(ParsedGitHubPrCommentFixtureContinuation {
        write_request,
        fixture,
        replacement_actor,
        delegated_by,
    })
}

fn print_github_pr_comment_fixture_continuation_result(
    invocation: &Invocation,
    result: &workflow_core::GitHubPrCommentFixtureContinuationValidationResult,
    actor_posture: &str,
) {
    let outcome = github_pr_comment_write_outcome_label(result.fixture_response().outcome());
    if invocation.json {
        println!(
            "{}",
            serde_json::json!({
                "status": "validated",
                "mode": "fixture",
                "outcome": outcome,
                "actor_posture": actor_posture,
                "approval_reference_count": result.approval_linkage().approval_reference_count(),
                "linked_approval_reference_count": result.approval_linkage().linked_approval_reference_count(),
                "provider_call_performed": result.provider_call_performed(),
                "side_effect_mutated": result.side_effect_mutated(),
                "workflow_event_appended": result.workflow_event_appended(),
                "report_artifact_written": result.report_artifact_written()
            })
        );
    } else {
        println!("status: validated");
        println!("mode: fixture");
        println!("outcome: {outcome}");
        println!("actor_posture: {actor_posture}");
        println!(
            "approval_reference_count: {}",
            result.approval_linkage().approval_reference_count()
        );
        println!(
            "linked_approval_reference_count: {}",
            result.approval_linkage().linked_approval_reference_count()
        );
        println!(
            "provider_call_performed: {}",
            result.provider_call_performed()
        );
        println!("side_effect_mutated: {}", result.side_effect_mutated());
        println!(
            "workflow_event_appended: {}",
            result.workflow_event_appended()
        );
        println!(
            "report_artifact_written: {}",
            result.report_artifact_written()
        );
    }
}

fn continuation_json_field<'a>(
    object: &'a serde_json::Map<String, serde_json::Value>,
    field: &str,
) -> Result<&'a serde_json::Value, WorkflowOsError> {
    object
        .get(field)
        .ok_or_else(|| continuation_cli_input_error(field))
}

fn continuation_cli_input_error(field: &str) -> WorkflowOsError {
    WorkflowOsError::validation(
        format!("github_pr_comment_fixture_continuation_cli.input.{field}_invalid"),
        format!("fixture continuation {field} input was rejected"),
    )
}

fn parse_github_pr_comment_continuation_fixture(
    value: &serde_json::Value,
) -> Result<GitHubPullRequestCommentFixture, WorkflowOsError> {
    let object = value
        .as_object()
        .ok_or_else(|| continuation_cli_input_error("fixture"))?;
    let fixture_reference = object
        .get("fixture_reference")
        .filter(|value| !value.is_null())
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| continuation_cli_input_error("fixture.fixture_reference"))
        })
        .transpose()?;
    let target = serde_json::from_value::<GitHubPullRequestCommentTarget>(
        continuation_json_field(object, "target")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.target"))?;
    let side_effect_id = serde_json::from_value::<SideEffectId>(
        continuation_json_field(object, "side_effect_id")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.side_effect_id"))?;
    let idempotency_key = serde_json::from_value::<IdempotencyKey>(
        continuation_json_field(object, "idempotency_key")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.idempotency_key"))?;
    let mode = serde_json::from_value::<GitHubPullRequestCommentWriteMode>(
        continuation_json_field(object, "mode")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.mode"))?;
    let summary = continuation_json_field(object, "summary")?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| continuation_cli_input_error("fixture.summary"))?;
    let sensitivity = serde_json::from_value::<SideEffectSensitivity>(
        continuation_json_field(object, "sensitivity")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.sensitivity"))?;
    let redaction = serde_json::from_value::<RedactionMetadata>(
        continuation_json_field(object, "redaction")?.clone(),
    )
    .map_err(|_| continuation_cli_input_error("fixture.redaction"))?;
    GitHubPullRequestCommentFixture::new(GitHubPullRequestCommentFixtureDefinition {
        target,
        side_effect_id,
        idempotency_key,
        mode,
        fixture_reference,
        summary,
        sensitivity,
        redaction,
    })
}

const fn github_pr_comment_write_outcome_label(
    outcome: GitHubPullRequestCommentWriteOutcome,
) -> &'static str {
    match outcome {
        GitHubPullRequestCommentWriteOutcome::FixtureValidated => "fixture_validated",
        GitHubPullRequestCommentWriteOutcome::DryRunValidated => "dry_run_validated",
        GitHubPullRequestCommentWriteOutcome::ProviderSucceeded => "provider_succeeded",
        GitHubPullRequestCommentWriteOutcome::ProviderFailed => "provider_failed",
    }
}

fn provider_github_pr_comment_recovery_summary_command(
    invocation: &Invocation,
    summary: &Path,
) -> Result<(), WorkflowOsError> {
    let summary_path = if summary.is_absolute() {
        summary.to_path_buf()
    } else {
        invocation.project_dir.join(summary)
    };
    let source = fs::read_to_string(summary_path).map_err(|_| {
        WorkflowOsError::validation(
            "provider_lookup_operator_recovery_cli.input.missing",
            "provider lookup operator recovery summary input is missing or unreadable",
        )
    })?;
    let summary = serde_json::from_str::<
        GitHubPullRequestCommentProviderLookupOperatorRecoverySummary,
    >(&source)
    .map_err(|_| {
        WorkflowOsError::validation(
            "provider_lookup_operator_recovery_cli.input.invalid",
            "provider lookup operator recovery summary input was rejected",
        )
    })?;

    if invocation.json {
        println!(
            "{}",
            serde_json::to_string(&summary).map_err(|_| {
                WorkflowOsError::new(
                    WorkflowOsErrorKind::Internal,
                    "provider_lookup_operator_recovery_cli.render.invalid_json",
                    "provider lookup operator recovery summary JSON rendering failed",
                )
            })?
        );
    } else {
        print_provider_lookup_operator_recovery_summary(&summary);
    }
    Ok(())
}

fn dogfood_approval_presentation_persist_command(
    invocation: &Invocation,
) -> Result<(), WorkflowOsError> {
    let Command::DogfoodApprovalPresentationPersist {
        run_id,
        approval_id,
        phase,
        work_summary,
        approved_scope,
        strict_non_goals,
        expected_touched_surfaces,
        validation_required,
        why_now,
        presented_by,
    } = &invocation.command
    else {
        unreachable!("dogfood approval presentation dispatch only handles persist command");
    };
    let run_id = WorkflowRunId::new(run_id)?;
    let backend = local_backend(invocation)?;
    let run = backend.rehydrate_run(&run_id)?;
    if run.snapshot.status != WorkflowRunStatus::WaitingForApproval {
        return Err(WorkflowOsError::validation(
            "dogfood.approval_presentation.status_not_waiting",
            "dogfood approval presentation can only be persisted for a waiting approval run",
        ));
    }
    let approval = run
        .snapshot
        .approval_requests
        .iter()
        .find(|candidate| candidate.approval_id == *approval_id)
        .ok_or_else(|| {
            WorkflowOsError::validation(
                "dogfood.approval_presentation.approval_not_found",
                "dogfood approval presentation approval request was not found",
            )
        })?;
    if dogfood_operator_receipt::is_run(&run)
        && !dogfood_operator_receipt::is_step(approval, dogfood_operator_receipt::COPY_STEP)
    {
        return Err(dogfood_operator_receipt::approval_requires_specialized_path());
    }
    let requested_action = format!("approve governed {phase} phase");
    let strict_non_goals = vec![strict_non_goals.clone()];
    let expected_touched_surfaces = vec![expected_touched_surfaces.clone()];
    let validation_expectations = vec![validation_required.clone()];
    let next_action = "run the explicit approval command, execute only the approved phase scope, run required validation, create or update the required report, and close the governed phase".to_owned();
    let channel = ApprovalPresentationChannel::Terminal;
    let sensitivity = ApprovalPresentationSensitivity::Internal;
    let content_hash = compute_approval_presentation_content_hash(
        &run_id,
        approval_id,
        &approval.workflow_id,
        Some(&approval.workflow_version),
        Some(&approval.schema_version),
        approval.step_id.as_ref(),
        &requested_action,
        work_summary,
        approved_scope,
        &strict_non_goals,
        &expected_touched_surfaces,
        &validation_expectations,
        why_now,
        &next_action,
        &channel,
        sensitivity,
    )?;
    let presentation_id =
        ApprovalPresentationId::new(format!("presentation/{}", &content_hash.as_str()[..16]))?;
    let record = ApprovalPresentationRecord::new(ApprovalPresentationRecordDefinition {
        presentation_id,
        run_id,
        approval_id: approval_id.clone(),
        workflow_id: approval.workflow_id.clone(),
        workflow_version: Some(approval.workflow_version.clone()),
        schema_version: Some(approval.schema_version.clone()),
        step_id: approval.step_id.clone(),
        requested_action,
        work_summary: work_summary.clone(),
        approved_scope: approved_scope.clone(),
        strict_non_goals,
        expected_touched_surfaces,
        validation_expectations,
        why_now: why_now.clone(),
        next_action,
        presented_at: Timestamp::now_utc(),
        presented_by: ActorId::new(
            presented_by
                .as_deref()
                .unwrap_or("user/dogfood-presentation-runner"),
        )?,
        channel,
        content_hash,
        redaction: RedactionMetadata::empty(),
        sensitivity,
    })?;
    if dogfood_operator_receipt::is_run(&run) {
        dogfood_operator_receipt::check_copy_presentation(&record)?;
    }
    backend.write_approval_presentation_record(&record)?;
    print_dogfood_approval_presentation_persisted(invocation, &record);
    Ok(())
}

fn print_dogfood_approval_presentation_persisted(
    invocation: &Invocation,
    record: &ApprovalPresentationRecord,
) {
    if invocation.json {
        println!(
            "{{\"approval_presentation_persisted\":true,\"presentation_id\":\"{}\",\"content_hash\":\"{}\",\"run_id\":\"{}\",\"approval_id\":\"{}\"}}",
            json_escape(record.presentation_id().as_str()),
            json_escape(record.content_hash().as_str()),
            json_escape(record.run_id().as_str()),
            json_escape(record.approval_id())
        );
    } else {
        println!("approval_presentation_persisted: true");
        println!("presentation_id: {}", record.presentation_id());
        println!("presentation_content_hash: {}", record.content_hash());
        println!("run_id: {}", record.run_id());
        println!("approval_id: {}", record.approval_id());
    }
}

fn print_provider_lookup_operator_recovery_summary(
    summary: &GitHubPullRequestCommentProviderLookupOperatorRecoverySummary,
) {
    println!("Provider lookup recovery posture");
    println!();
    println!(
        "remote_lookup: {}",
        provider_lookup_reconciliation_posture_label(summary.lookup_posture())
    );
    println!(
        "local_event_proof: {}",
        provider_event_proof_recovery_posture_label(summary.recovery_posture())
    );
    println!("observed_match_count: {}", summary.observed_match_count());
    println!(
        "observed_provider_reference: {}",
        provider_recovery_signal_label(summary.has_observed_provider_reference())
    );
    println!(
        "provider_error_code: {}",
        provider_recovery_signal_label(summary.has_provider_error_code())
    );
    println!(
        "retry: {}",
        if summary.retry_blocked() {
            "blocked"
        } else {
            "not_blocked"
        }
    );
    println!(
        "artifact_write: {}",
        if summary.artifact_write_blocked() {
            "blocked"
        } else {
            "not_blocked"
        }
    );
    println!(
        "operator_action: {}",
        if summary.operator_action_required() {
            "required"
        } else {
            "not_required"
        }
    );
    println!(
        "next_action: {}",
        summary
            .next_actions()
            .iter()
            .map(|action| provider_lookup_operator_recovery_next_action_label(*action))
            .collect::<Vec<_>>()
            .join(",")
    );
    println!();
    println!("Why:");
    println!("- Provider lookup posture is bounded summary vocabulary only.");
    println!("- Workflow OS requires durable workflow event proof for provider outcomes.");
    println!("- Provider lookup observations cannot replace workflow event proof.");
    println!();
    println!("What this command did not do:");
    println!("- did not call GitHub");
    println!("- did not write to GitHub");
    println!("- did not retry provider writes");
    println!("- did not repair state");
    println!("- did not append events");
    println!("- did not mutate side-effect records");
    println!("- did not write report artifacts");
}

fn provider_recovery_signal_label(present: bool) -> &'static str {
    if present {
        "present"
    } else {
        "absent"
    }
}

fn provider_lookup_reconciliation_posture_label(
    posture: GitHubPullRequestCommentProviderLookupReconciliationPosture,
) -> &'static str {
    match posture {
        GitHubPullRequestCommentProviderLookupReconciliationPosture::RemoteCommentObserved => {
            "remote_comment_observed"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::RemoteCommentAbsent => {
            "remote_comment_absent"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::RemoteCommentAmbiguous => {
            "remote_comment_ambiguous"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::LookupNotAuthorized => {
            "lookup_not_authorized"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::LookupUnavailable => {
            "lookup_unavailable"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::LookupRateLimited => {
            "lookup_rate_limited"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::LookupTargetInvalid => {
            "lookup_target_invalid"
        }
        GitHubPullRequestCommentProviderLookupReconciliationPosture::LookupResponseUntrusted => {
            "lookup_response_untrusted"
        }
    }
}

fn provider_event_proof_recovery_posture_label(
    posture: GitHubPullRequestCommentProviderEventProofRecoveryPosture,
) -> &'static str {
    match posture {
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::EventProofPresent => {
            "event_proof_present"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::EventProofMissing => {
            "event_proof_missing"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::EventProofMismatch => {
            "event_proof_mismatch"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::ProviderNotCalled => {
            "provider_not_called"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::ReconciliationRequired => {
            "reconciliation_required"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::ReconciliationUnavailable => {
            "reconciliation_unavailable"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::ProviderResponseAmbiguous => {
            "provider_response_ambiguous"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::LocalTransitionFailed => {
            "local_transition_failed"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::LocalStateAmbiguous => {
            "local_state_ambiguous"
        }
        GitHubPullRequestCommentProviderEventProofRecoveryPosture::UnsupportedPosture => {
            "unsupported_posture"
        }
    }
}

fn provider_lookup_operator_recovery_next_action_label(
    action: GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction,
) -> &'static str {
    match action {
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::NoActionRequired => {
            "no_action_required"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::InspectWorkflowEvents => {
            "inspect_workflow_events"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::InspectSideEffectRecord => {
            "inspect_side_effect_record"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::InspectReconciliationCandidate => {
            "inspect_reconciliation_candidate"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::ProvideAuthorizedLookup => {
            "provide_authorized_lookup"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::RetryLookupLater => {
            "retry_lookup_later"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::FixLookupInput => {
            "fix_lookup_input"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::ResolveRemoteAmbiguity => {
            "resolve_remote_ambiguity"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::PlanManualStateRepair => {
            "plan_manual_state_repair"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::ReevaluateRetryEligibility => {
            "reevaluate_retry_eligibility"
        }
        GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction::BlockReportArtifactWrite => {
            "block_report_artifact_write"
        }
    }
}

fn author_workflow_archive_draft_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let Command::AuthorWorkflowArchiveDraft {
        draft,
        reviewer,
        reason,
        dry_run,
        persist_archive_record,
        catalog_root,
        stewardship_decision_id,
    } = &invocation.command
    else {
        unreachable!("archive-draft dispatch called with a different command");
    };
    author_workflow_archive_draft_command(
        invocation,
        draft,
        reviewer,
        reason,
        AuthorWorkflowArchiveCatalogOptions {
            dry_run: *dry_run,
            persist_archive_record: *persist_archive_record,
            catalog_root: catalog_root.as_deref(),
            stewardship_decision_id: stewardship_decision_id.as_ref(),
        },
    )
}

fn author_workflow_steward_review_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let Command::AuthorWorkflowStewardReview {
        draft,
        decision,
        reviewer,
        reason,
        persist_stewardship,
        catalog_root,
    } = &invocation.command
    else {
        unreachable!("steward-review dispatch called with a different command");
    };
    author_workflow_steward_review_command(
        invocation,
        draft,
        *decision,
        reviewer,
        reason,
        *persist_stewardship,
        catalog_root.as_deref(),
    )
}

fn author_workflow_catalog_repair_review_dispatch(
    invocation: &Invocation,
) -> Result<(), WorkflowOsError> {
    let Command::AuthorWorkflowCatalogRepairReview {
        dry_run,
        persist_review,
        proposal_id,
        review_id,
        decision,
        reviewer,
        reason,
        catalog_root,
        strict_catalog_coverage,
    } = &invocation.command
    else {
        unreachable!("catalog-repair review dispatch called with a different command");
    };
    author_workflow_catalog_repair_review_command(
        invocation,
        *dry_run,
        *persist_review,
        proposal_id,
        review_id,
        *decision,
        reviewer,
        reason,
        catalog_root.as_deref(),
        *strict_catalog_coverage,
    )
}

fn author_workflow_promote_dispatch(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let Command::AuthorWorkflowPromote {
        draft,
        reviewer,
        reason,
        dry_run,
        persist_catalog_record,
        catalog_root,
        stewardship_decision_id,
    } = &invocation.command
    else {
        unreachable!("promote dispatch called with a different command");
    };
    author_workflow_promote_command(
        invocation,
        draft,
        reviewer,
        reason,
        AuthorWorkflowPromotionCatalogOptions {
            dry_run: *dry_run,
            persist_catalog_record: *persist_catalog_record,
            catalog_root: catalog_root.as_deref(),
            stewardship_decision_id: stewardship_decision_id.as_ref(),
        },
    )
}

fn validate_command(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    let manifest_missing = validation
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code() == "loader.manifest_missing");
    if invocation.json {
        print_diagnostics_json(&validation.diagnostics);
    } else {
        print_diagnostics_text(&validation.diagnostics);
        if manifest_missing {
            println!("next_step: workflow-os init-repo-governance");
        }
        if !validation.has_errors() {
            println!("Project is valid.");
        }
    }
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.validate.failed",
            "project validation failed",
        ));
    }
    Ok(())
}

fn run_command(
    invocation: &Invocation,
    workflow_id: &str,
    run_id: Option<&str>,
) -> Result<(), WorkflowOsError> {
    let workflow_id = WorkflowId::new(workflow_id)?;
    let run_id = run_id.map(WorkflowRunId::new).transpose()?;
    let backend = local_backend(invocation)?;
    let registry = local_registry(invocation)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let request = LocalExecutionRequest {
        project_root: invocation.project_dir.clone(),
        workflow_id,
        run_id,
        correlation_id: CorrelationId::generate(),
        actor: ActorId::new("system/workflow-os-cli")?,
        before_skill_invocation_checkpoints:
            LocalExecutionBeforeSkillInvocationCheckpointInputs::default(),
        before_skill_invocation_hook: None,
        side_effect_events: Vec::new(),
        side_effect_lifecycle_events: Vec::new(),
    };
    let run = executor.execute(&request)?;
    if dogfood_operator_receipt::is_waiting(&run)
        || dogfood_operator_receipt::needs_reconciliation(&run)
    {
        return dogfood_operator_receipt::print_wait(invocation, &backend, &run);
    }
    print_run_summary(invocation, &run);
    if run.snapshot.status == WorkflowRunStatus::Failed {
        return Err(WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.run.failed",
            "workflow run failed; inspect the run event history for details",
        ));
    }
    Ok(())
}

fn github_repository_metadata_fixture_run_command(
    invocation: &Invocation,
    workflow_id: &str,
    run_id: Option<&str>,
    selected_step_id: workflow_core::StepId,
) -> Result<(), WorkflowOsError> {
    let workflow_id = WorkflowId::new(workflow_id)?;
    let run_id = run_id
        .map(WorkflowRunId::new)
        .transpose()?
        .unwrap_or_else(WorkflowRunId::generate);
    let backend = github_repository_metadata_backend(invocation)?;
    let existing = if backend.read_events(&run_id)?.is_empty() {
        None
    } else {
        Some(backend.rehydrate_run(&run_id)?)
    };
    let bundle = github_repository_metadata_bundle_inputs(&backend, &run_id, existing.as_ref())?;
    let fixture_json = if existing
        .as_ref()
        .is_some_and(|run| run.snapshot.status.is_terminal())
    {
        String::new()
    } else {
        read_github_repository_metadata_fixture(invocation)?
    };
    let observed_at = Timestamp::now_utc();
    let expires_at = Timestamp::from_offset_date_time(
        observed_at.as_offset_date_time() + time::Duration::minutes(5),
    );
    let request = GitHubRepositoryMetadataFixtureExecutionRequest {
        execution: LocalExecutionWithImmutableRunBundleRequest {
            execution: LocalExecutionRequest {
                project_root: invocation.project_dir.clone(),
                workflow_id,
                run_id: Some(run_id),
                correlation_id: CorrelationId::generate(),
                actor: ActorId::new("system/workflow-os-cli")?,
                before_skill_invocation_checkpoints:
                    LocalExecutionBeforeSkillInvocationCheckpointInputs::default(),
                before_skill_invocation_hook: None,
                side_effect_events: Vec::new(),
                side_effect_lifecycle_events: Vec::new(),
            },
            bundle,
        },
        selected_step_id,
        fixture_json,
        observed_at,
        expires_at,
    };
    let result = execute_github_repository_metadata_fixture(&backend, &request)?;
    let presentation = if result.posture()
        == GitHubRepositoryMetadataFixtureExecutionPosture::WaitingForApproval
    {
        Some(persist_github_repository_metadata_approval_presentation(
            &backend,
            result.run(),
        )?)
    } else {
        None
    };
    if invocation.json {
        println!(
            "{}",
            github_repository_metadata_run_json(result.run(), None)
        );
    } else {
        print_run_summary(invocation, result.run());
        println!("provider_operation: {}", result.operation_code());
        println!("provider_mode: fixture");
        println!(
            "provider_posture: {}",
            github_repository_metadata_posture_label(result.posture())
        );
        println!("live_transport: disabled");
        println!("report_posture: bounded_terminal_event_reference");
        if result.posture() == GitHubRepositoryMetadataFixtureExecutionPosture::RecoveryRequired {
            println!("next_action: inspect the exact run; automatic retry is prohibited");
        }
        if let Some(presentation) = presentation.as_ref() {
            print_github_repository_metadata_approval_handoff(presentation);
        }
    }
    if result.run().snapshot.status == WorkflowRunStatus::Failed {
        return Err(authoritative_cli_error(
            "github_fixture_run_failed",
            "GitHub repository metadata fixture run failed; inspect the exact run",
        ));
    }
    Ok(())
}

fn github_repository_metadata_bundle_inputs(
    backend: &SqliteStateBackend,
    run_id: &WorkflowRunId,
    existing: Option<&WorkflowRun>,
) -> Result<LocalExecutionImmutableRunBundleInputs, WorkflowOsError> {
    let Some(run) = existing else {
        return Ok(LocalExecutionImmutableRunBundleInputs {
            bundle_id: ImmutableRunBundleId::new(format!("bundle/{run_id}"))?,
            bundle_version: ImmutableRunBundleVersion::new("v1")?,
            created_at: Timestamp::now_utc(),
            sensitivity: ImmutableRunBundleSensitivity::Internal,
            redaction_required: true,
        });
    };
    let binding = run
        .snapshot
        .identity
        .immutable_run_bundle
        .as_ref()
        .ok_or_else(|| {
            authoritative_cli_error(
                "immutable_bundle_missing",
                "GitHub fixture run requires an immutable run bundle",
            )
        })?;
    let stored = workflow_core::ImmutableRunBundleStore::read_exact_bundle(
        backend,
        run_id,
        binding.bundle_id(),
    )?;
    Ok(LocalExecutionImmutableRunBundleInputs {
        bundle_id: stored.manifest().bundle_id().clone(),
        bundle_version: stored.manifest().bundle_version().clone(),
        created_at: *stored.manifest().created_at(),
        sensitivity: stored.manifest().sensitivity(),
        redaction_required: stored.manifest().redaction_required(),
    })
}

fn github_repository_metadata_posture_label(
    posture: GitHubRepositoryMetadataFixtureExecutionPosture,
) -> &'static str {
    match posture {
        GitHubRepositoryMetadataFixtureExecutionPosture::WaitingForApproval => {
            "waiting_for_approval"
        }
        GitHubRepositoryMetadataFixtureExecutionPosture::Completed => "completed",
        GitHubRepositoryMetadataFixtureExecutionPosture::ExistingTerminal => "terminal_replay",
        GitHubRepositoryMetadataFixtureExecutionPosture::RecoveryRequired => "recovery_required",
        GitHubRepositoryMetadataFixtureExecutionPosture::Blocked => "blocked",
    }
}

fn github_repository_metadata_run_json(
    run: &WorkflowRun,
    decision: Option<ApprovalDecisionKind>,
) -> String {
    format!(
        "{{\"run_id\":\"{}\",\"workflow_id\":\"{}\",\"schema_version\":\"{}\",\"status\":\"{:?}\",\"current_step\":{},\"terminal\":{},\"decision\":{},\"provider_operation\":\"github.repository.metadata\",\"provider_mode\":\"fixture\",\"live_transport\":\"disabled\",\"report_posture\":\"bounded_terminal_event_reference\"}}",
        json_escape(run.snapshot.identity.run_id.as_str()),
        json_escape(run.snapshot.identity.workflow_id.as_str()),
        json_escape(run.snapshot.identity.schema_version.as_str()),
        run.snapshot.status,
        json_string_option(current_step(run).as_deref()),
        run.snapshot.status.is_terminal(),
        json_string_option(decision.map(approval_decision_label)),
    )
}

fn github_repository_metadata_backend(
    invocation: &Invocation,
) -> Result<SqliteStateBackend, WorkflowOsError> {
    let database = github_repository_metadata_database_path(invocation);
    match SqliteStateBackend::open(&database) {
        Err(error) if error.code() == "state.sqlite.schema.upgrade_required" => {
            SqliteStateBackend::upgrade_operational_opening_run_scope_v8_to_v9(&database)?;
            SqliteStateBackend::upgrade_fixture_replacement_authority_v9_to_v10(database)
        }
        result => result,
    }
}

fn github_repository_metadata_database_path(invocation: &Invocation) -> PathBuf {
    invocation
        .state_dir()
        .join("github-repository-metadata.sqlite3")
}

fn read_github_repository_metadata_fixture(
    invocation: &Invocation,
) -> Result<String, WorkflowOsError> {
    fs::read_to_string(
        invocation
            .project_dir
            .join("fixtures")
            .join("github")
            .join("repository.json"),
    )
    .map_err(|_| {
        authoritative_cli_error(
            "github_fixture_missing",
            "GitHub repository metadata fixture is missing or unreadable",
        )
    })
}

fn persist_github_repository_metadata_approval_presentation(
    backend: &SqliteStateBackend,
    run: &WorkflowRun,
) -> Result<ApprovalPresentationRecord, WorkflowOsError> {
    let approval = run.snapshot.approval_requests.last().ok_or_else(|| {
        authoritative_cli_error(
            "github_fixture_approval_missing",
            "GitHub repository metadata fixture run lacks its waiting approval request",
        )
    })?;
    let existing = backend.list_approval_presentation_records_for_approval(
        &run.snapshot.identity.run_id,
        &approval.approval_id,
    )?;
    match existing.as_slice() {
        [record] => return Ok(record.clone()),
        [] => {}
        _ => {
            return Err(authoritative_cli_error(
                "github_fixture_approval_ambiguous",
                "GitHub repository metadata fixture approval has multiple presentation records",
            ));
        }
    }
    let requested_action =
        "approve the exact fixture-backed GitHub repository metadata read".to_owned();
    let work_summary = "Read one declared repository metadata fixture through the GitHub read-only adapter and persist bounded audit, telemetry, receipt, and terminal run evidence.";
    let approved_scope = "Resume only this immutable run, exact workflow step, declared repository resource, and fixture payload commitment for github.repository.metadata.";
    let strict_non_goals = vec![
        "No live network transport, ambient credential lookup, provider mutation, repository write, second GitHub operation, OpenShell execution, hosted runtime, release, or publication.".to_owned(),
    ];
    let expected_touched_surfaces = vec![
        "Dedicated local SQLite provider-run state containing immutable run, approval-presentation, adapter audit, observability, authority receipt, and bounded event records.".to_owned(),
    ];
    let validation_expectations = vec![
        "The current project, exact workflow and skill contracts, declared GitHub repository resource, and fixture content commitment must still match before approval is accepted and again before provider admission.".to_owned(),
    ];
    let why_now = "This is the first public fixture-only vertical slice for the exact GitHub repository metadata operation; approval demonstrates fail-closed governance before any provider handler entry.";
    let next_action = format!(
        "workflow-os approve {} {} --actor user/<approver> --reason <bounded-reason>",
        run.snapshot.identity.run_id, approval.approval_id
    );
    let channel = ApprovalPresentationChannel::Terminal;
    let sensitivity = ApprovalPresentationSensitivity::Internal;
    let content_hash = compute_approval_presentation_content_hash(
        &run.snapshot.identity.run_id,
        &approval.approval_id,
        &approval.workflow_id,
        Some(&approval.workflow_version),
        Some(&approval.schema_version),
        approval.step_id.as_ref(),
        &requested_action,
        work_summary,
        approved_scope,
        &strict_non_goals,
        &expected_touched_surfaces,
        &validation_expectations,
        why_now,
        &next_action,
        &channel,
        sensitivity,
    )?;
    let record = ApprovalPresentationRecord::new(ApprovalPresentationRecordDefinition {
        presentation_id: ApprovalPresentationId::new(format!(
            "presentation/{}",
            &content_hash.as_str()[..16]
        ))?,
        run_id: run.snapshot.identity.run_id.clone(),
        approval_id: approval.approval_id.clone(),
        workflow_id: approval.workflow_id.clone(),
        workflow_version: Some(approval.workflow_version.clone()),
        schema_version: Some(approval.schema_version.clone()),
        step_id: approval.step_id.clone(),
        requested_action,
        work_summary: work_summary.to_owned(),
        approved_scope: approved_scope.to_owned(),
        strict_non_goals,
        expected_touched_surfaces,
        validation_expectations,
        why_now: why_now.to_owned(),
        next_action,
        presented_at: Timestamp::now_utc(),
        presented_by: ActorId::new("system/workflow-os-cli")?,
        channel,
        content_hash,
        redaction: RedactionMetadata::empty(),
        sensitivity,
    })?;
    backend.write_approval_presentation_record(&record)?;
    Ok(record)
}

fn github_repository_metadata_fixture_step(
    invocation: &Invocation,
    workflow_id: &str,
) -> Result<Option<workflow_core::StepId>, WorkflowOsError> {
    let load = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load);
    if validation.has_errors() {
        return Ok(None);
    }
    let Some(bundle) = load.bundle else {
        return Ok(None);
    };
    let provider_enabled = bundle
        .manifest
        .definition
        .governance
        .as_ref()
        .and_then(|governance| governance.provider_reads.as_ref())
        .is_some_and(|reads| reads.github_repository_metadata.enabled());
    if !provider_enabled {
        return Ok(None);
    }
    let workflow_id = WorkflowId::new(workflow_id)?;
    let Some(workflow) = bundle
        .workflows
        .iter()
        .find(|candidate| candidate.definition.id == workflow_id)
    else {
        return Ok(None);
    };
    let [step] = workflow.definition.steps.as_slice() else {
        return Ok(None);
    };
    let Some(skill) = bundle.skills.iter().find(|candidate| {
        candidate.definition.id == step.skill_ref.id
            && step
                .skill_ref
                .version
                .as_ref()
                .is_none_or(|version| &candidate.definition.version == version)
    }) else {
        return Ok(None);
    };
    let exact = skill.definition.adapter_requirements.len() == 1
        && skill.definition.adapter_requirements[0].adapter_id.as_str()
            == "symbolic/github-read-only"
        && skill.definition.adapter_requirements[0]
            .operation
            .as_ref()
            .is_some_and(|operation| operation.as_str() == "github.repository.metadata");
    Ok(exact.then(|| step.id.clone()))
}

const AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

struct AuthoritativeGovernanceCliInputs {
    execution: LocalExecutionWithCoreOwnedAuthoritativeDocsCheckGovernanceRequest,
    report: LocalExecutionReportInputs,
    local_check_reference: AuthoritativeDocsCheckReportReferenceInputs,
    workflow: WorkflowDefinition,
}

struct CliGovernanceDisclosureHandler;

impl GovernanceDisclosureDeliveryHandler for CliGovernanceDisclosureHandler {
    fn deliver(
        &self,
        _request: &GovernanceDisclosureDeliveryRequest,
    ) -> Result<Timestamp, WorkflowOsError> {
        Ok(Timestamp::now_utc())
    }
}

fn authoritative_governance_run_command(
    invocation: &Invocation,
    workflow_id: &str,
    run_id: Option<&str>,
    project_authoritative_execution: Option<AuthoritativeExecutionConfiguration>,
    verbose: bool,
) -> Result<(), WorkflowOsError> {
    let workflow_id = WorkflowId::new(workflow_id)?;
    let run_id = run_id
        .map(WorkflowRunId::new)
        .transpose()?
        .unwrap_or_else(WorkflowRunId::generate);
    let profile = ExplicitLocalCheckProfileSelection::workflow_os_project_validation().resolve(
        env::current_exe().map_err(|_| {
            authoritative_cli_error(
                "profile_unavailable",
                "authoritative governance could not resolve the current Workflow OS executable",
            )
        })?,
        invocation.project_dir.clone(),
    )?;
    let existing_run = if invocation.state_dir().exists() {
        let existing_backend = local_backend(invocation)?;
        if existing_backend.read_events(&run_id)?.is_empty() {
            None
        } else {
            Some(existing_backend.rehydrate_run(&run_id)?)
        }
    } else {
        None
    };
    let inputs = authoritative_governance_cli_inputs(
        invocation,
        workflow_id,
        &run_id,
        existing_run.as_ref(),
        project_authoritative_execution,
    )?;
    let workflow = inputs.workflow.clone();
    let backend = local_backend(invocation)?;
    let registry = local_registry(invocation)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let store = authoritative_immutable_bundle_store(invocation);
    let disclosure_handler = CliGovernanceDisclosureHandler;
    let disclosure = if existing_run.is_none() {
        Some(authoritative_visible_dependencies(
            &run_id,
            &disclosure_handler,
        )?)
    } else {
        None
    };
    let request = selected_project_validation_governance_report_request(inputs);
    let result = execute_selected_project_validation_governance_report(
        &executor, &store, &profile, disclosure, &request,
    )?;

    let presentation = if matches!(
        result.route(),
        LocalExecutionWithAuthoritativeGovernanceRouteResult::ApprovalRequired(_)
    ) {
        Some(persist_authoritative_governance_approval_presentation(
            invocation,
            &backend,
            result.run(),
        )?)
    } else {
        None
    };
    let artifact = persist_authoritative_cli_report_artifact(
        invocation,
        &backend,
        &workflow,
        result.run(),
        result.work_report(),
        result.report_generation_error(),
    )?;
    print_authoritative_governance_run_result(
        invocation,
        &result,
        &artifact,
        presentation.as_ref(),
        verbose,
    );
    ensure_authoritative_artifact_obligation(&artifact)?;
    if matches!(
        result.route(),
        LocalExecutionWithAuthoritativeGovernanceRouteResult::Denied(_)
    ) {
        return Err(authoritative_cli_error(
            "denied",
            "authoritative governance denied workflow execution; inspect the durable run",
        ));
    }
    if result.run().snapshot.status == WorkflowRunStatus::Failed {
        return Err(authoritative_cli_error(
            "run_failed",
            "authoritative workflow run failed; inspect the durable run",
        ));
    }
    Ok(())
}

fn selected_project_validation_governance_report_request(
    inputs: AuthoritativeGovernanceCliInputs,
) -> LocalSelectedProjectValidationGovernanceReportRequest {
    LocalSelectedProjectValidationGovernanceReportRequest {
        execution: workflow_core::LocalSelectedProjectValidationGovernanceRequest {
            execution: inputs.execution,
        },
        report: inputs.report,
        local_check_reference: inputs.local_check_reference,
    }
}

fn authoritative_governance_approve_command(
    invocation: &Invocation,
    run_id: &str,
    approval_id: &str,
    actor: Option<&str>,
    reason: Option<&str>,
    deny: bool,
    project_authoritative_execution: Option<AuthoritativeExecutionConfiguration>,
) -> Result<(), WorkflowOsError> {
    if deny && reason.is_none() {
        return Err(usage(
            "authoritative governance approval denial requires --reason",
        ));
    }
    let run_id = WorkflowRunId::new(run_id)?;
    let backend = local_backend(invocation)?;
    let waiting_run = backend.rehydrate_run(&run_id)?;
    let workflow_id = waiting_run.snapshot.identity.workflow_id.clone();
    let registry = local_registry(invocation)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let store = authoritative_immutable_bundle_store(invocation);
    let profile = ExplicitLocalCheckProfileSelection::workflow_os_project_validation().resolve(
        env::current_exe().map_err(|_| {
            authoritative_cli_error(
                "profile_unavailable",
                "authoritative governance could not resolve the current Workflow OS executable",
            )
        })?,
        invocation.project_dir.clone(),
    )?;
    let inputs = authoritative_governance_cli_inputs(
        invocation,
        workflow_id,
        &run_id,
        Some(&waiting_run),
        project_authoritative_execution,
    )?;
    let decision = if deny {
        ApprovalDecisionKind::Denied
    } else {
        ApprovalDecisionKind::Granted
    };
    let approval = LocalApprovalDecisionRequest {
        project_root: invocation.project_dir.clone(),
        run_id,
        approval_id: approval_id.to_owned(),
        decision,
        actor: ActorId::new(actor.unwrap_or("user/local-approver"))?,
        reason: reason
            .unwrap_or("approved through authoritative governance CLI preview")
            .to_owned(),
        correlation_id: CorrelationId::generate(),
    };
    let request = LocalSelectedProjectValidationApprovalEnvelopeInput {
        approval: LocalApprovalPresentationDecisionRequest {
            approval,
            proof: LocalApprovalPresentationProof::ResolveByRunAndApproval,
            max_presentation_age: Some(AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE),
        },
        execution: inputs.execution,
        report: inputs.report,
        local_check_reference: inputs.local_check_reference,
    };
    let receipt_store =
        LocalGovernanceDecisionAuthorityReceiptRecordStore::for_local_state(invocation.state_dir());
    let projection_store = LocalApprovalProofMarkerAuditProjectionStore::new(
        invocation
            .state_dir()
            .join("audit-projections")
            .join("approval-proof-markers"),
    )?;
    let result = backend.with_shared_writer_guard(|| {
        decide_selected_project_validation_approval_envelope(
            &executor,
            &store,
            &profile,
            &receipt_store,
            &backend,
            &backend,
            &projection_store,
            request,
        )
    })?;
    let presentation = if result.run().snapshot.status == WorkflowRunStatus::WaitingForApproval {
        Some(persist_authoritative_governance_approval_presentation(
            invocation,
            &backend,
            result.run(),
        )?)
    } else {
        None
    };
    print_selected_authoritative_governance_approval_result(
        invocation,
        &result,
        decision,
        presentation.as_ref(),
    );
    ensure_selected_authoritative_artifact_obligation(&result)?;
    if result.run().snapshot.status == WorkflowRunStatus::Failed && !deny {
        return Err(authoritative_cli_error(
            "run_failed",
            "authoritative workflow run failed after approval; inspect the durable run",
        ));
    }
    Ok(())
}

fn authoritative_governance_cli_inputs(
    invocation: &Invocation,
    workflow_id: WorkflowId,
    run_id: &WorkflowRunId,
    existing_run: Option<&WorkflowRun>,
    project_authoritative_execution: Option<AuthoritativeExecutionConfiguration>,
) -> Result<AuthoritativeGovernanceCliInputs, WorkflowOsError> {
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if validation.has_errors() {
        return Err(authoritative_cli_error(
            "project_invalid",
            "authoritative governance requires a valid Workflow OS project",
        )
        .with_diagnostics(validation.diagnostics));
    }
    let bundle = load_result.bundle.ok_or_else(|| {
        authoritative_cli_error(
            "project_unavailable",
            "authoritative governance could not load the Workflow OS project",
        )
    })?;
    let current_project_authoritative_execution = bundle
        .manifest
        .definition
        .governance
        .as_ref()
        .and_then(|governance| governance.authoritative_execution);
    if existing_run.is_some()
        && current_project_authoritative_execution != project_authoritative_execution
    {
        return Err(authoritative_cli_error(
            "activation_mismatch",
            "current project authoritative execution activation does not match the immutable run",
        ));
    }
    let workflow = bundle
        .workflows
        .iter()
        .find(|candidate| candidate.definition.id == workflow_id)
        .map(|candidate| candidate.definition.clone())
        .ok_or_else(|| {
            authoritative_cli_error(
                "workflow_not_found",
                "authoritative governance could not resolve the selected workflow",
            )
        })?;
    let project_authoritative_execution = project_authoritative_execution.ok_or_else(|| {
        authoritative_cli_error(
            "project_declaration_required",
            "authoritative execution requires the validated project governance declaration",
        )
    })?;
    let selected_step_id = authoritative_governance_selected_step_id(&bundle, &workflow_id)?;
    let bundle_inputs = authoritative_governance_bundle_inputs(invocation, run_id, existing_run)?;
    let report_generated_at = bundle_inputs.created_at;
    let correlation_id = CorrelationId::new(format!("correlation/{run_id}"))?;
    let actor = ActorId::new("system/workflow-os-cli")?;
    let execution = LocalExecutionWithCoreOwnedAuthoritativeDocsCheckGovernanceRequest {
        execution: LocalExecutionWithImmutableRunBundleRequest {
            execution: LocalExecutionRequest {
                project_root: invocation.project_dir.clone(),
                workflow_id,
                run_id: Some(run_id.clone()),
                correlation_id: correlation_id.clone(),
                actor: actor.clone(),
                before_skill_invocation_checkpoints:
                    LocalExecutionBeforeSkillInvocationCheckpointInputs::default(),
                before_skill_invocation_hook: None,
                side_effect_events: Vec::new(),
                side_effect_lifecycle_events: Vec::new(),
            },
            bundle: bundle_inputs,
        },
        selected_step_id,
        profile: GovernanceStrictnessProfile::ObserveAndReport,
        expected_aggregate_fingerprint: None,
        project_authoritative_execution,
    };
    Ok(AuthoritativeGovernanceCliInputs {
        report: authoritative_governance_report_inputs(
            run_id,
            correlation_id,
            actor,
            report_generated_at,
        )?,
        local_check_reference: AuthoritativeDocsCheckReportReferenceInputs {
            result_id: LocalCheckResultId::new(format!("local-check-result/{run_id}"))?,
            workflow_event_id: None,
            audit_event_id: None,
            output_reference: None,
            redaction: RedactionMetadata::empty(),
            sensitivity: WorkReportSensitivity::Internal,
        },
        execution,
        workflow,
    })
}

fn authoritative_governance_selected_step_id(
    bundle: &workflow_core::ProjectBundle,
    workflow_id: &WorkflowId,
) -> Result<workflow_core::StepId, WorkflowOsError> {
    let workflow = bundle
        .workflows
        .iter()
        .find(|candidate| candidate.definition.id == *workflow_id)
        .ok_or_else(|| {
            authoritative_cli_error(
                "workflow_not_found",
                "authoritative governance could not resolve the selected workflow",
            )
        })?;
    let [step] = workflow.definition.steps.as_slice() else {
        return Err(authoritative_cli_error(
            "workflow_shape_unsupported",
            "authoritative governance requires exactly one workflow step",
        ));
    };
    let mut selected_step_id = None;
    for requirement in &step.local_check_requirements {
        if requirement.command_id().as_str() != "local-check/workflow-os-validate" {
            return Err(authoritative_cli_error(
                "check_profile_unsupported",
                "authoritative governance supports only the closed project-validation check profile",
            ));
        }
        if selected_step_id.replace(step.id.clone()).is_some() {
            return Err(authoritative_cli_error(
                "check_profile_ambiguous",
                "authoritative governance requires exactly one project-validation check declaration",
            ));
        }
    }
    selected_step_id.ok_or_else(|| {
        authoritative_cli_error(
            "check_profile_missing",
            "authoritative governance requires one workflow-os project-validation check declaration",
        )
    })
}

fn authoritative_governance_bundle_inputs(
    invocation: &Invocation,
    run_id: &WorkflowRunId,
    existing_run: Option<&WorkflowRun>,
) -> Result<LocalExecutionImmutableRunBundleInputs, WorkflowOsError> {
    if let Some(run) = existing_run {
        let binding = run
            .snapshot
            .identity
            .immutable_run_bundle
            .as_ref()
            .ok_or_else(|| {
                authoritative_cli_error(
                    "immutable_bundle_missing",
                    "authoritative approval resume requires an immutable run bundle",
                )
            })?;
        let manifest = authoritative_immutable_bundle_store(invocation)
            .read_manifest(run_id, binding.bundle_id())?;
        Ok(LocalExecutionImmutableRunBundleInputs {
            bundle_id: manifest.bundle_id().clone(),
            bundle_version: manifest.bundle_version().clone(),
            created_at: *manifest.created_at(),
            sensitivity: manifest.sensitivity(),
            redaction_required: manifest.redaction_required(),
        })
    } else {
        Ok(LocalExecutionImmutableRunBundleInputs {
            bundle_id: ImmutableRunBundleId::new(format!("bundle/{run_id}"))?,
            bundle_version: ImmutableRunBundleVersion::new("v1")?,
            created_at: Timestamp::now_utc(),
            sensitivity: ImmutableRunBundleSensitivity::Internal,
            redaction_required: true,
        })
    }
}

fn authoritative_visible_dependencies<'a>(
    run_id: &WorkflowRunId,
    handler: &'a dyn GovernanceDisclosureDeliveryHandler,
) -> Result<LocalExecutionAuthoritativeVisibleGovernanceDependencies<'a>, WorkflowOsError> {
    Ok(LocalExecutionAuthoritativeVisibleGovernanceDependencies {
        disclosure: workflow_core::LocalExecutionGovernanceDisclosureInputs {
            delivery_id: GovernanceDisclosureDeliveryId::new(format!(
                "governance-disclosure/{run_id}"
            ))?,
            surface: GovernanceDisclosureSurface::new(
                GovernanceDisclosureSurfaceKind::InjectedLocal,
                "surface/workflow-os-cli",
            )?,
            requested_at: Timestamp::now_utc(),
            sensitivity: GovernanceDisclosureSensitivity::Internal,
        },
        disclosure_handler: handler,
    })
}

fn authoritative_governance_report_inputs(
    run_id: &WorkflowRunId,
    correlation_id: CorrelationId,
    generated_by: ActorId,
    generated_at: Timestamp,
) -> Result<LocalExecutionReportInputs, WorkflowOsError> {
    Ok(LocalExecutionReportInputs {
        report_id: WorkReportId::new(format!("report/{run_id}"))?,
        report_contract_id: WorkReportContractId::new(
            "governed-handoff/authoritative-cli-preview",
        )?,
        report_contract_version: WorkReportContractVersion::new("v1")?,
        generated_at,
        generated_by,
        sensitivity: WorkReportSensitivity::Internal,
        redaction: RedactionMetadata::empty(),
        correlation_id: Some(correlation_id),
        evidence_reference_ids: Vec::new(),
        validation_reference_ids: Vec::new(),
        local_check_result_references: Vec::new(),
        workflow_event_ids: Vec::new(),
        audit_event_ids: Vec::new(),
        adapter_telemetry_references: Vec::new(),
        policy_event_ids: Vec::new(),
        approval_reference_ids: Vec::new(),
        approval_proof_marker_citation_policy: None,
        high_assurance_approval: None,
        typed_handoff_ids: Vec::new(),
        agent_harness_hook_invocation_ids: Vec::new(),
        agent_harness_hook_disclosure_ids: Vec::new(),
        side_effect_ids: Vec::new(),
        github_pr_comment_provider_disclosures: Vec::new(),
        hook_checkpoints: LocalExecutionHookCheckpointInputs::default(),
        before_report_hook: None,
        incomplete_work: vec![
            "Hosted report storage, report export, and report publication remain deferred."
                .to_owned(),
        ],
        known_limitations: vec![
            "Authoritative governance is an explicit local CLI preview.".to_owned()
        ],
        risks: vec!["Only the closed project-validation check profile is enabled.".to_owned()],
        handoff_notes: vec![format!(
            "Run workflow-os inspect {run_id} to review durable workflow and governance event history."
        )],
    })
}

fn persist_authoritative_cli_report_artifact(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    workflow: &WorkflowDefinition,
    run: &WorkflowRun,
    work_report: Option<&workflow_core::WorkReport>,
    report_generation_error: Option<&WorkflowOsError>,
) -> Result<AuthoritativeGovernanceArtifactPersistenceResult, WorkflowOsError> {
    if run.snapshot.status.is_terminal() {
        let report_id = WorkReportId::new(format!("report/{}", run.snapshot.identity.run_id))?;
        let expectation = WorkReportArtifactLocationExpectation::for_report(
            run.snapshot.identity.run_id.clone(),
            report_id,
            WorkReportArtifactLocatorClass::InjectedStore,
        )
        .with_run_identity(&run.snapshot.identity);
        if let Some(existing) = backend.read_work_report_artifact_with_expectation(&expectation)? {
            return Ok(authoritative_existing_artifact_result(existing));
        }
    }
    let projection_store = LocalApprovalProofMarkerAuditProjectionStore::new(
        invocation
            .state_dir()
            .join("audit-projections")
            .join("approval-proof-markers"),
    )?;
    Ok(persist_authoritative_governance_report_artifact(
        backend,
        backend,
        AuthoritativeGovernanceArtifactPersistenceInput {
            run,
            work_report,
            report_generation_error,
            workflow,
            approval_proof_marker_projection_store: &projection_store,
            projection_sensitivity: WorkReportSensitivity::Internal,
            projection_redaction: &RedactionMetadata::empty(),
        },
    ))
}

fn authoritative_existing_artifact_result(
    artifact: workflow_core::WorkReportArtifactRecord,
) -> AuthoritativeGovernanceArtifactPersistenceResult {
    workflow_core::reconcile_existing_authoritative_governance_report_artifact(artifact)
}

fn ensure_authoritative_artifact_obligation(
    result: &AuthoritativeGovernanceArtifactPersistenceResult,
) -> Result<(), WorkflowOsError> {
    match result.posture() {
        AuthoritativeGovernanceArtifactPosture::Persisted
        | AuthoritativeGovernanceArtifactPosture::AlreadyPersisted
        | AuthoritativeGovernanceArtifactPosture::DeferredNonTerminal => Ok(()),
        AuthoritativeGovernanceArtifactPosture::ReportUnavailable
        | AuthoritativeGovernanceArtifactPosture::PersistenceFailed => {
            Err(result.error().cloned().unwrap_or_else(|| {
                authoritative_cli_error(
                    "artifact_failed",
                    "authoritative report artifact persistence failed",
                )
            }))
        }
    }
}

fn authoritative_immutable_bundle_store(invocation: &Invocation) -> LocalImmutableRunBundleStore {
    LocalImmutableRunBundleStore::new(invocation.state_dir().join("immutable-run-bundles"))
}

fn authoritative_cli_error(code: &str, message: &str) -> WorkflowOsError {
    WorkflowOsError::new(
        WorkflowOsErrorKind::InvalidState,
        format!("cli.authoritative_governance.{code}"),
        message,
    )
}

fn existing_authoritative_approval_presentation(
    backend: &LocalStateBackend,
    run_id: &WorkflowRunId,
    approval: &workflow_core::ApprovalRequest,
) -> Result<Option<ApprovalPresentationRecord>, WorkflowOsError> {
    let existing =
        backend.list_approval_presentation_records_for_approval(run_id, &approval.approval_id)?;
    match existing.as_slice() {
        [] => Ok(None),
        [record]
            if backend
                .read_approval_presentation_record(record.presentation_id())?
                .as_ref()
                == Some(record) =>
        {
            validate_approval_presentation_for_request(ApprovalPresentationValidationInput {
                presentation: record,
                approval_request: approval,
            })?;
            Ok(Some(record.clone()))
        }
        _ => Err(authoritative_cli_error(
            "approval_presentation_inconsistent",
            "waiting approval has ambiguous or inconsistent presentation records",
        )),
    }
}

fn persist_authoritative_governance_approval_presentation(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    run: &WorkflowRun,
) -> Result<ApprovalPresentationRecord, WorkflowOsError> {
    let approval = run.snapshot.approval_requests.last().ok_or_else(|| {
        authoritative_cli_error(
            "approval_request_missing",
            "authoritative governance could not resolve the waiting approval request",
        )
    })?;
    if let Some(record) = existing_authoritative_approval_presentation(
        backend,
        &run.snapshot.identity.run_id,
        approval,
    )? {
        return Ok(record);
    }
    let aggregate = approval.governance_approval_binding.is_some();
    let (requested_action, work_summary, approved_scope, why_now) = if aggregate {
        (
            "approve the aggregate governance boundary for the exact authoritative workflow run after reviewing its bounded governance context".to_owned(),
            "Authorize this immutable run to pass Core-derived proportional governance and authoritative project validation; authored workflow gates remain separately enforceable.",
            "Resume only this immutable workflow run through the closed project-validation profile and aggregate governance boundary. This approval does not grant any authored step approval.",
            "Core selected a blocking aggregate governance route from complete source-bound governance facts.",
        )
    } else {
        (
            "approve the exact authored workflow step after reviewing its step-scoped execution contract".to_owned(),
            "Authorize the exact authored step now waiting after the aggregate governance boundary was satisfied.",
            "Resume only the exact waiting authored step in this immutable workflow run and persist its exact governed terminal WorkReport artifact if terminal report generation succeeds.",
            "The aggregate governance boundary is satisfied and the authored workflow contract now requires a distinct step-scoped approval.",
        )
    };
    let strict_non_goals = vec![
        "No arbitrary commands, provider writes, arbitrary artifacts, report export or publication, hosted persistence, schemas, runtime configuration, OpenShell, or automatic approval.".to_owned(),
    ];
    let expected_touched_surfaces = vec![
        "Durable local run state, immutable run-bundle state, approval presentation and proof-marker projection state, and the exact governed terminal WorkReport artifact when the run completes.".to_owned(),
    ];
    let validation_expectations = vec![
        "The canonical workflow-os project validation check must pass again at approval decision time.".to_owned(),
    ];
    let handler_option = if invocation.mock_all_local_skills {
        " --mock-all-local-skills"
    } else {
        ""
    };
    let next_action = format!(
        "workflow-os{handler_option} approve {} {} --actor user/<approver> --reason <bounded-reason>",
        run.snapshot.identity.run_id, approval.approval_id
    );
    let channel = ApprovalPresentationChannel::Terminal;
    let sensitivity = ApprovalPresentationSensitivity::Internal;
    let content_hash = compute_approval_presentation_content_hash(
        &run.snapshot.identity.run_id,
        &approval.approval_id,
        &approval.workflow_id,
        Some(&approval.workflow_version),
        Some(&approval.schema_version),
        approval.step_id.as_ref(),
        &requested_action,
        work_summary,
        approved_scope,
        &strict_non_goals,
        &expected_touched_surfaces,
        &validation_expectations,
        why_now,
        &next_action,
        &channel,
        sensitivity,
    )?;
    let record = ApprovalPresentationRecord::new(ApprovalPresentationRecordDefinition {
        presentation_id: ApprovalPresentationId::new(format!(
            "presentation/{}",
            &content_hash.as_str()[..16]
        ))?,
        run_id: run.snapshot.identity.run_id.clone(),
        approval_id: approval.approval_id.clone(),
        workflow_id: approval.workflow_id.clone(),
        workflow_version: Some(approval.workflow_version.clone()),
        schema_version: Some(approval.schema_version.clone()),
        step_id: approval.step_id.clone(),
        requested_action,
        work_summary: work_summary.to_owned(),
        approved_scope: approved_scope.to_owned(),
        strict_non_goals,
        expected_touched_surfaces,
        validation_expectations,
        why_now: why_now.to_owned(),
        next_action,
        presented_at: Timestamp::now_utc(),
        presented_by: ActorId::new("system/workflow-os-cli")?,
        channel,
        content_hash,
        redaction: RedactionMetadata::empty(),
        sensitivity,
    })?;
    backend.write_approval_presentation_record(&record)?;
    Ok(record)
}

#[allow(clippy::too_many_lines)]
fn print_authoritative_governance_run_result(
    invocation: &Invocation,
    result: &LocalExecutionWithAuthoritativeGovernanceReportResult,
    artifact: &AuthoritativeGovernanceArtifactPersistenceResult,
    presentation: Option<&ApprovalPresentationRecord>,
    verbose: bool,
) {
    let run = result.run();
    let binding = result.route().governance_assessment_binding();
    let route = authoritative_route_label(result.route());
    let surface_acceptance = run
        .snapshot
        .governance_disclosure_surface_acceptances
        .last();
    if invocation.json {
        let approval_id = json_string_option(
            run.snapshot
                .approval_requests
                .last()
                .map(|approval| approval.approval_id.as_str()),
        );
        let report_id = json_string_option(
            result
                .work_report()
                .map(|report| report.report_id().as_str()),
        );
        let reference_id = json_string_option(
            result
                .local_check_result_reference()
                .map(|reference| reference.result_id().as_str()),
        );
        let report_error =
            json_string_option(result.report_generation_error().map(WorkflowOsError::code));
        let artifact_error = json_string_option(artifact.error().map(WorkflowOsError::code));
        println!(
            "{{\"schema_version\":\"{}\",\"run_id\":\"{}\",\"workflow_id\":\"{}\",\"status\":\"{}\",\"route\":\"{}\",\"execution_disposition\":\"{}\",\"disclosure\":\"{}\",\"disclosure_surface_acceptance\":\"{}\",\"report_posture\":\"{}\",\"report_id\":{},\"report_artifact_posture\":\"{}\",\"report_artifact_error_code\":{},\"local_check_result_reference_id\":{},\"approval_id\":{},\"approval_presentation\":\"{}\",\"report_error_code\":{},\"inspect\":\"workflow-os inspect {}\"}}",
            json_escape(run.snapshot.identity.schema_version.as_str()),
            json_escape(run.snapshot.identity.run_id.as_str()),
            json_escape(run.snapshot.identity.workflow_id.as_str()),
            workflow_run_status_label(run.snapshot.status),
            route,
            governance_execution_label(binding.execution()),
            governance_disclosure_label(binding.disclosure()),
            if surface_acceptance.is_some() {
                "persisted"
            } else {
                "not_applicable"
            },
            authoritative_report_posture_label(result.report_posture()),
            report_id,
            authoritative_artifact_posture_label(artifact.posture()),
            artifact_error,
            reference_id,
            approval_id,
            if presentation.is_some() {
                "persisted"
            } else {
                "not_applicable"
            },
            report_error,
            json_escape(run.snapshot.identity.run_id.as_str())
        );
        return;
    }

    if print_authoritative_quiet_success(result, artifact, verbose) {
        return;
    }

    println!("run_id: {}", run.snapshot.identity.run_id);
    println!("workflow_id: {}", run.snapshot.identity.workflow_id);
    println!("status: {:?}", run.snapshot.status);
    println!("route: {route}");
    println!(
        "governance: {}",
        governance_execution_label(binding.execution())
    );
    println!(
        "disclosure: {}",
        governance_disclosure_label(binding.disclosure())
    );
    if surface_acceptance.is_some() {
        println!("governance_disclosure_surface_acceptance: persisted");
        println!("human_observation: not_claimed");
        println!("acknowledgement: not_claimed");
    }
    println!(
        "report: {}",
        authoritative_report_posture_label(result.report_posture())
    );
    if let Some(report) = result.work_report() {
        println!("report_id: {}", report.report_id());
    }
    if let Some(reference) = result.local_check_result_reference() {
        println!("local_check_result_reference_id: {}", reference.result_id());
    }
    if let Some(error) = result.report_generation_error() {
        println!("report_error_code: {}", error.code());
    }
    println!(
        "artifact: {}",
        authoritative_artifact_posture_label(artifact.posture())
    );
    if let Some(error) = artifact.error() {
        println!("artifact_error_code: {}", error.code());
    }
    if let Some(approval) = run
        .snapshot
        .approval_requests
        .last()
        .filter(|_| run.snapshot.status == WorkflowRunStatus::WaitingForApproval)
    {
        println!("approval_id: {}", approval.approval_id);
    }
    if let Some(record) = presentation {
        print_authoritative_approval_handoff(record);
    }
    println!(
        "inspect: workflow-os inspect {}",
        run.snapshot.identity.run_id
    );
}

fn print_authoritative_quiet_success(
    result: &LocalExecutionWithAuthoritativeGovernanceReportResult,
    artifact: &AuthoritativeGovernanceArtifactPersistenceResult,
    verbose: bool,
) -> bool {
    let run = result.run();
    if verbose
        || !matches!(
            result.route(),
            LocalExecutionWithAuthoritativeGovernanceRouteResult::QuietProceed(_)
                | LocalExecutionWithAuthoritativeGovernanceRouteResult::ExistingTerminal(_)
        )
        || run.snapshot.status != WorkflowRunStatus::Completed
        || result.report_posture() != AuthoritativeGovernanceReportPosture::Generated
        || !matches!(
            artifact.posture(),
            AuthoritativeGovernanceArtifactPosture::Persisted
                | AuthoritativeGovernanceArtifactPosture::AlreadyPersisted
        )
    {
        return false;
    }

    println!("status: Completed");
    println!("governance: quiet_success");
    if let Some(record) = artifact.artifact() {
        println!("report: persisted {}", record.report_id());
    }
    println!(
        "inspect: workflow-os inspect {}",
        run.snapshot.identity.run_id
    );
    true
}

fn print_selected_authoritative_governance_approval_result(
    invocation: &Invocation,
    result: &LocalSelectedProjectValidationApprovalEnvelopeResult,
    decision: ApprovalDecisionKind,
    presentation: Option<&ApprovalPresentationRecord>,
) {
    let run = result.run();
    let binding = run.snapshot.governance_assessment_binding.as_ref();
    if invocation.json {
        let approval_id = json_string_option(
            run.snapshot
                .approval_requests
                .last()
                .filter(|_| run.snapshot.status == WorkflowRunStatus::WaitingForApproval)
                .map(|approval| approval.approval_id.as_str()),
        );
        let report_id = json_string_option(
            result
                .work_report()
                .map(|report| report.report_id().as_str()),
        );
        let reference_id = json_string_option(
            result
                .local_check_result_reference()
                .map(|reference| reference.result_id().as_str()),
        );
        let report_error =
            json_string_option(result.report_generation_error().map(WorkflowOsError::code));
        let artifact_error = json_string_option(result.artifact_error().map(WorkflowOsError::code));
        println!(
            "{{\"schema_version\":\"{}\",\"run_id\":\"{}\",\"workflow_id\":\"{}\",\"status\":\"{}\",\"route\":\"{}\",\"decision\":\"{}\",\"execution_disposition\":\"{}\",\"disclosure\":\"{}\",\"report_posture\":\"{}\",\"report_id\":{},\"report_artifact_posture\":\"{}\",\"report_artifact_error_code\":{},\"local_check_result_reference_id\":{},\"approval_id\":{},\"approval_presentation\":\"{}\",\"report_error_code\":{},\"inspect\":\"workflow-os inspect {}\"}}",
            json_escape(run.snapshot.identity.schema_version.as_str()),
            json_escape(run.snapshot.identity.run_id.as_str()),
            json_escape(run.snapshot.identity.workflow_id.as_str()),
            workflow_run_status_label(run.snapshot.status),
            selected_approval_route_label(result.gate_kind()),
            approval_decision_label(decision),
            binding.map_or("not_available", |value| {
                governance_execution_label(value.execution())
            }),
            binding.map_or("not_available", |value| {
                governance_disclosure_label(value.disclosure())
            }),
            authoritative_report_posture_label(result.report_posture()),
            report_id,
            selected_authoritative_artifact_posture_label(result),
            artifact_error,
            reference_id,
            approval_id,
            if presentation.is_some() {
                "persisted"
            } else {
                "not_applicable"
            },
            report_error,
            json_escape(run.snapshot.identity.run_id.as_str())
        );
        return;
    }
    println!("decision: {}", approval_decision_label(decision));
    println!("run_id: {}", run.snapshot.identity.run_id);
    println!("workflow_id: {}", run.snapshot.identity.workflow_id);
    println!("status: {:?}", run.snapshot.status);
    println!(
        "report: {}",
        authoritative_report_posture_label(result.report_posture())
    );
    if let Some(report) = result.work_report() {
        println!("report_id: {}", report.report_id());
    }
    if let Some(reference) = result.local_check_result_reference() {
        println!("local_check_result_reference_id: {}", reference.result_id());
    }
    if let Some(error) = result.report_generation_error() {
        println!("report_error_code: {}", error.code());
    }
    println!(
        "artifact: {}",
        selected_authoritative_artifact_posture_label(result)
    );
    if let Some(error) = result.artifact_error() {
        println!("artifact_error_code: {}", error.code());
    }
    if let Some(approval) = run
        .snapshot
        .approval_requests
        .last()
        .filter(|_| run.snapshot.status == WorkflowRunStatus::WaitingForApproval)
    {
        println!("approval_id: {}", approval.approval_id);
    }
    if let Some(record) = presentation {
        print_authoritative_approval_handoff(record);
    }
    println!(
        "inspect: workflow-os inspect {}",
        run.snapshot.identity.run_id
    );
}

fn selected_approval_route_label(
    gate_kind: LocalSelectedProjectValidationApprovalGateKind,
) -> &'static str {
    match gate_kind {
        LocalSelectedProjectValidationApprovalGateKind::AggregateGovernance => "approval_decision",
        LocalSelectedProjectValidationApprovalGateKind::AuthoredWorkflowStep => {
            "authored_approval_decision"
        }
    }
}

fn selected_authoritative_artifact_posture_label(
    result: &LocalSelectedProjectValidationApprovalEnvelopeResult,
) -> &'static str {
    match result.artifact_posture() {
        LocalGovernanceAuthorityReceiptArtifactWritePosture::Persisted => "persisted",
        LocalGovernanceAuthorityReceiptArtifactWritePosture::AlreadyPersisted => {
            "already_persisted"
        }
        LocalGovernanceAuthorityReceiptArtifactWritePosture::NotApplicable
            if !result.run().snapshot.status.is_terminal() =>
        {
            "deferred_non_terminal"
        }
        LocalGovernanceAuthorityReceiptArtifactWritePosture::ReportUnavailable => {
            "report_unavailable"
        }
        LocalGovernanceAuthorityReceiptArtifactWritePosture::NotApplicable
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ReceiptUnavailable
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ArtifactInvalid
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ReceiptPersistenceFailed
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ReceiptIntegrityFailed
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ArtifactGateFailed
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ArtifactDuplicateConflict
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::ArtifactOutcomeAmbiguous => {
            "persistence_failed"
        }
    }
}

fn ensure_selected_authoritative_artifact_obligation(
    result: &LocalSelectedProjectValidationApprovalEnvelopeResult,
) -> Result<(), WorkflowOsError> {
    match result.artifact_posture() {
        LocalGovernanceAuthorityReceiptArtifactWritePosture::Persisted
        | LocalGovernanceAuthorityReceiptArtifactWritePosture::AlreadyPersisted => Ok(()),
        LocalGovernanceAuthorityReceiptArtifactWritePosture::NotApplicable
            if !result.run().snapshot.status.is_terminal() =>
        {
            Ok(())
        }
        _ => Err(result.artifact_error().cloned().unwrap_or_else(|| {
            authoritative_cli_error(
                "artifact_failed",
                "authoritative report artifact persistence failed",
            )
        })),
    }
}

fn print_authoritative_approval_handoff(record: &ApprovalPresentationRecord) {
    print_approval_handoff(
        record,
        "Resume only the exact waiting run after fresh validation and proof enforcement, then persist its exact governed terminal WorkReport artifact if terminal report generation succeeds.",
        "New commands, broader runtime authority, provider writes, arbitrary artifacts, report export or publication, hosted persistence, or scope expansion.",
    );
}

fn print_github_repository_metadata_approval_handoff(record: &ApprovalPresentationRecord) {
    print_approval_handoff(
        record,
        "Resume only the exact waiting fixture run after fresh validation and proof enforcement, then persist bounded terminal event, adapter audit, observability, and authority-receipt references.",
        "A WorkReport artifact, live transport, credentials, provider writes, new commands, broader runtime authority, report export or publication, hosted persistence, or scope expansion.",
    );
}

fn print_approval_handoff(
    record: &ApprovalPresentationRecord,
    approval_allows: &str,
    approval_does_not_allow: &str,
) {
    println!("approval_handoff_required: true");
    println!("approval_handoff:");
    println!("  run_id: {}", record.run_id());
    println!("  approval_id: {}", record.approval_id());
    println!("  presentation_id: {}", record.presentation_id());
    println!("  presentation_content_hash: {}", record.content_hash());
    println!("  status: WaitingForApproval");
    println!("  requested_action: {}", record.requested_action());
    println!("  work_summary: {}", record.work_summary());
    println!("  approved_scope: {}", record.approved_scope());
    println!(
        "  strict_non_goals: {}",
        record.strict_non_goals().join("; ")
    );
    println!(
        "  expected_touched_surfaces: {}",
        record.expected_touched_surfaces().join("; ")
    );
    println!(
        "  validation_required: {}",
        record.validation_expectations().join("; ")
    );
    println!("  why_now: {}", record.why_now());
    println!("  approval_allows: {approval_allows}");
    println!("  approval_does_not_allow: {approval_does_not_allow}");
    println!("  next_action: {}", record.next_action());
}

fn authoritative_route_label(
    route: &LocalExecutionWithAuthoritativeGovernanceRouteResult,
) -> &'static str {
    match route {
        LocalExecutionWithAuthoritativeGovernanceRouteResult::QuietProceed(_) => "quiet_proceed",
        LocalExecutionWithAuthoritativeGovernanceRouteResult::VisibleProceed(_) => {
            "visible_proceed"
        }
        LocalExecutionWithAuthoritativeGovernanceRouteResult::ApprovalRequired(_) => {
            "approval_required"
        }
        LocalExecutionWithAuthoritativeGovernanceRouteResult::Denied(_) => "denied",
        LocalExecutionWithAuthoritativeGovernanceRouteResult::ExistingTerminal(_) => {
            "existing_terminal"
        }
    }
}

fn authoritative_report_posture_label(
    posture: AuthoritativeGovernanceReportPosture,
) -> &'static str {
    match posture {
        AuthoritativeGovernanceReportPosture::Generated => "generated_in_memory",
        AuthoritativeGovernanceReportPosture::DeferredNonTerminal => "deferred_non_terminal",
        AuthoritativeGovernanceReportPosture::GenerationFailed => "generation_failed",
    }
}

fn authoritative_artifact_posture_label(
    posture: AuthoritativeGovernanceArtifactPosture,
) -> &'static str {
    match posture {
        AuthoritativeGovernanceArtifactPosture::Persisted => "persisted",
        AuthoritativeGovernanceArtifactPosture::AlreadyPersisted => "already_persisted",
        AuthoritativeGovernanceArtifactPosture::DeferredNonTerminal => "deferred_non_terminal",
        AuthoritativeGovernanceArtifactPosture::ReportUnavailable => "report_unavailable",
        AuthoritativeGovernanceArtifactPosture::PersistenceFailed => "persistence_failed",
    }
}

fn workflow_run_status_label(status: WorkflowRunStatus) -> &'static str {
    match status {
        WorkflowRunStatus::Created => "created",
        WorkflowRunStatus::Validated => "validated",
        WorkflowRunStatus::Running => "running",
        WorkflowRunStatus::WaitingForApproval => "waiting_for_approval",
        WorkflowRunStatus::WaitingForExternalEvent => "waiting_for_external_event",
        WorkflowRunStatus::Retrying => "retrying",
        WorkflowRunStatus::Escalated => "escalated",
        WorkflowRunStatus::Completed => "completed",
        WorkflowRunStatus::Failed => "failed",
        WorkflowRunStatus::Canceled => "canceled",
    }
}

fn status_command(invocation: &Invocation, run_id: &str) -> Result<(), WorkflowOsError> {
    let run_id = WorkflowRunId::new(run_id)?;
    if github_repository_metadata_database_path(invocation).is_file() {
        let backend = github_repository_metadata_backend(invocation)?;
        if !backend.read_events(&run_id)?.is_empty() {
            return status_from_backend(invocation, &backend, &run_id, true);
        }
    }
    let backend = local_backend(invocation)?;
    status_from_backend(invocation, &backend, &run_id, false)
}

fn status_from_backend<B: StateBackend>(
    invocation: &Invocation,
    backend: &B,
    run_id: &WorkflowRunId,
    provider_fixture: bool,
) -> Result<(), WorkflowOsError> {
    let run = backend.rehydrate_run(run_id)?;
    if !provider_fixture
        && (dogfood_operator_receipt::is_waiting(&run)
            || dogfood_operator_receipt::needs_reconciliation(&run))
    {
        return dogfood_operator_receipt::print_wait(invocation, backend, &run);
    }
    if invocation.json {
        if provider_fixture {
            println!("{}", github_repository_metadata_run_json(&run, None));
        } else {
            println!("{}", run_status_json(&run));
        }
    } else {
        println!("run_id: {}", run.snapshot.identity.run_id);
        println!("schema_version: {}", run.snapshot.identity.schema_version);
        println!("status: {:?}", run.snapshot.status);
        if let Some(step) = current_step(&run) {
            println!("current_step: {step}");
        }
        if run.snapshot.status.is_terminal() {
            println!("terminal: true");
        }
        println!("last_event_id: {}", run.snapshot.last_event_id);
        if let Some(last) = run.events.last() {
            println!("last_event_at: {}", last.timestamp);
        }
        if provider_fixture {
            println!("provider_operation: github.repository.metadata");
            println!("provider_mode: fixture");
            println!("live_transport: disabled");
        }
    }
    Ok(())
}

fn next_action_command(invocation: &Invocation, run_id: &str) -> Result<(), WorkflowOsError> {
    let run_id = WorkflowRunId::new(run_id)?;
    let database = github_repository_metadata_database_path(invocation);
    if database.is_file() {
        let backend = SqliteStateBackend::open_same_actor_fixture_read_only(database)?;
        if !backend.read_events(&run_id)?.is_empty() {
            return next_action_from_sources(invocation, &backend, &backend, &run_id, true);
        }
    }
    let backend = LocalStateBackend::for_inspection(invocation.state_dir());
    let bundle_store = authoritative_immutable_bundle_store(invocation);
    next_action_from_sources(invocation, &backend, &bundle_store, &run_id, false)
}

fn next_action_from_sources<B, S>(
    invocation: &Invocation,
    backend: &B,
    bundle_store: &S,
    run_id: &WorkflowRunId,
    provider_fixture: bool,
) -> Result<(), WorkflowOsError>
where
    B: StateBackend,
    S: ImmutableRunBundleStore,
{
    let run = backend.rehydrate_run(run_id)?;
    if !provider_fixture
        && (dogfood_operator_receipt::is_waiting(&run)
            || dogfood_operator_receipt::needs_reconciliation(&run))
    {
        return dogfood_operator_receipt::print_wait(invocation, backend, &run);
    }
    if run.snapshot.status == WorkflowRunStatus::WaitingForApproval {
        return print_waiting_approval_next_action(invocation, backend, &run, provider_fixture);
    }
    if run.snapshot.status.is_terminal() {
        let identity = &run.snapshot.identity;
        if let Some(binding) = &identity.immutable_run_bundle {
            let bundle = bundle_store.read_exact_bundle(run_id, binding.bundle_id())?;
            let manifest = bundle.manifest();
            if manifest.run_binding() != *binding
                || manifest.run_id() != &identity.run_id
                || manifest.workflow_id() != &identity.workflow_id
                || manifest.workflow_version() != &identity.workflow_version
                || manifest.schema_version() != &identity.schema_version
                || manifest.workflow_content_hash() != &identity.spec_content_hash
            {
                return Err(WorkflowOsError::new(
                    WorkflowOsErrorKind::InvalidState,
                    "cli.next_action.immutable_bundle.mismatch",
                    "stored bundle does not match the terminal run identity",
                ));
            }
        }
        print_terminal_next_action(invocation, run_id, run.snapshot.status, provider_fixture);
        return Ok(());
    }
    let binding = run
        .snapshot
        .identity
        .immutable_run_bundle
        .as_ref()
        .ok_or_else(|| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.next_action.immutable_bundle.required",
                "next-action preview requires an immutable run bundle",
            )
        })?;
    let bundle = bundle_store.read_exact_bundle(run_id, binding.bundle_id())?;
    let brief = preview_governed_continuation(&run, &bundle)?;
    if invocation.json {
        let rendered = render_next_action_json(&brief)?;
        if provider_fixture {
            println!(
                "{}",
                append_github_repository_metadata_json_fields(&rendered)
            );
        } else {
            println!("{rendered}");
        }
    } else {
        print!("{}", render_next_action_human(&brief));
        if provider_fixture {
            println!("provider_operation: github.repository.metadata");
            println!("provider_mode: fixture");
            println!("live_transport: disabled");
        }
    }
    Ok(())
}

fn print_terminal_next_action(
    invocation: &Invocation,
    run_id: &WorkflowRunId,
    status: WorkflowRunStatus,
    provider_fixture: bool,
) {
    if invocation.json {
        let result = serde_json::json!({
            "mode": "terminal_summary",
            "run_id": run_id,
            "status": workflow_run_status_label(status),
            "terminal": true,
            "execution_authorized": false,
            "next_action": "none",
            "status_args": ["status", run_id.as_str()],
            "inspect_args": ["inspect", run_id.as_str()],
        })
        .to_string();
        if provider_fixture {
            println!("{}", append_github_repository_metadata_json_fields(&result));
        } else {
            println!("{result}");
        }
    } else {
        println!("mode: terminal_summary");
        println!("run_id: {run_id}");
        println!("status: {status:?}");
        println!("execution_authorized: false");
        println!("next_action: none; run is terminal");
        println!("status_command: workflow-os status {run_id}");
        println!("inspect: workflow-os inspect {run_id}");
        if provider_fixture {
            println!("provider_operation: github.repository.metadata");
            println!("provider_mode: fixture");
            println!("live_transport: disabled");
        }
    }
}

fn print_waiting_approval_next_action(
    invocation: &Invocation,
    backend: &impl ApprovalPresentationRecordStore,
    run: &WorkflowRun,
    provider_fixture: bool,
) -> Result<(), WorkflowOsError> {
    let run_id = &run.snapshot.identity.run_id;
    let mut pending = run
        .snapshot
        .approval_requests
        .iter()
        .filter(|request| request.decision.is_none());
    let request = pending
        .next()
        .filter(|_| pending.next().is_none())
        .ok_or_else(|| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.next_action.approval_request_ambiguous",
                "waiting run must have exactly one undecided approval request",
            )
        })?;
    request.validate_subject()?;
    let records =
        backend.list_approval_presentation_records_for_approval(run_id, &request.approval_id)?;
    let (presentation_posture, presentation) = match records.as_slice() {
        [] => ("not_recorded", None),
        [record] => {
            if backend
                .read_approval_presentation_record(record.presentation_id())?
                .as_ref()
                != Some(record)
            {
                return Err(WorkflowOsError::new(
                    WorkflowOsErrorKind::InvalidState,
                    "cli.next_action.approval_presentation_inconsistent",
                    "saved approval presentation does not match its indexed record",
                ));
            }
            validate_approval_presentation_for_request(ApprovalPresentationValidationInput {
                presentation: record,
                approval_request: request,
            })?;
            ("recorded_not_revalidated", Some(record))
        }
        _ => ("ambiguous", None),
    };
    let next_action = if presentation.is_some() {
        "Review the saved handoff with the responsible approver before using the normal approval flow."
    } else {
        "Ask the responsible approver to recover the exact handoff; do not infer permission from the approval ID."
    };
    let step = request.step_id.as_ref().map(workflow_core::StepId::as_str);
    let subject = if step.is_some() { "step" } else { "aggregate" };
    let handoff = presentation.map(saved_approval_handoff_json);
    if invocation.json {
        let result = serde_json::json!({
            "mode": "waiting_approval_preview",
            "run_id": run_id,
            "status": "waiting_for_approval",
            "approval_id": request.approval_id,
            "approval_subject": subject,
            "step_id": step,
            "presentation_posture": presentation_posture,
            "approval_handoff": handoff,
            "execution_authorized": false,
            "next_action": next_action,
            "inspect_args": ["inspect", run_id.as_str()],
        })
        .to_string();
        if provider_fixture {
            println!("{}", append_github_repository_metadata_json_fields(&result));
        } else {
            println!("{result}");
        }
    } else {
        println!("mode: waiting_approval_preview");
        println!("status: WaitingForApproval");
        println!("run_id: {run_id}");
        println!("approval_id: {}", terminal_escape(&request.approval_id));
        println!("approval_subject: {subject}");
        if let Some(step) = step {
            println!("step_id: {}", terminal_escape(step));
        }
        println!("presentation_posture: {presentation_posture}");
        if let Some(serde_json::Value::Object(fields)) = handoff {
            print_saved_approval_handoff(fields);
        }
        println!("execution_authorized: false");
        println!("next_action: {next_action}");
        println!("inspect: workflow-os inspect {run_id}");
        if provider_fixture {
            println!("provider_operation: github.repository.metadata");
            println!("provider_mode: fixture");
            println!("live_transport: disabled");
        }
    }
    Ok(())
}

fn saved_approval_handoff_json(record: &ApprovalPresentationRecord) -> serde_json::Value {
    serde_json::json!({
        "presentation_id": record.presentation_id(),
        "presentation_content_hash": record.content_hash(),
        "requested_action": record.requested_action(),
        "work_summary": record.work_summary(),
        "approved_scope": record.approved_scope(),
        "strict_non_goals": record.strict_non_goals(),
        "expected_touched_surfaces": record.expected_touched_surfaces(),
        "validation_required": record.validation_expectations(),
        "why_now": record.why_now(),
    })
}

fn print_saved_approval_handoff(fields: serde_json::Map<String, serde_json::Value>) {
    println!("approval_handoff:");
    for (key, value) in fields {
        let text = match value {
            serde_json::Value::String(value) => value,
            serde_json::Value::Array(values) => values
                .iter()
                .filter_map(serde_json::Value::as_str)
                .collect::<Vec<_>>()
                .join("; "),
            _ => continue,
        };
        println!("  {key}: {}", terminal_escape(&text));
    }
}

fn render_next_action_json(brief: &GovernedContinuationBrief) -> Result<String, WorkflowOsError> {
    serde_json::to_string(brief).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.next_action.serialization_failed",
            "next-action preview could not be serialized",
        )
    })
}

fn render_next_action_human(brief: &GovernedContinuationBrief) -> String {
    let binding = brief.binding();
    format!(
        "Workflow OS governed continuation preview\n\
authoritative: false\n\
consumed: false\n\
run_id: {}\n\
run_status: {}\n\
step_id: {}\n\
allowed_next_action: {}\n\
event_sequence: {}\n\
event_id: {}\n\
immutable_bundle_root: {}\n\
governance_commitment: {}\n\
next_step: invoke the material action through the kernel consumer; this preview grants no authority\n",
        binding.run_id(),
        workflow_run_status_label(brief.run_status()),
        binding.step_id(),
        brief.allowed_next_action().code(),
        binding.last_sequence_number(),
        binding.last_event_id(),
        binding.immutable_run_bundle().root_hash(),
        binding.governance_commitment(),
    )
}

fn approve_command(
    invocation: &Invocation,
    run_id: &str,
    approval_id: &str,
    actor: Option<&str>,
    reason: Option<&str>,
    deny: bool,
) -> Result<(), WorkflowOsError> {
    if deny && reason.is_none() {
        return Err(usage(
            "approval denial requires --reason so the event log captures operator intent",
        ));
    }
    let backend = local_backend(invocation)?;
    let run_id = WorkflowRunId::new(run_id)?;
    let waiting_run = backend.rehydrate_run(&run_id)?;
    if is_first_run_artifact_run(&backend, &waiting_run)? {
        return decide_first_run_artifact_approval(
            invocation,
            &backend,
            &waiting_run,
            approval_id,
            actor,
            reason,
            deny,
        );
    }
    let registry = local_registry(invocation)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let decision = if deny {
        ApprovalDecisionKind::Denied
    } else {
        ApprovalDecisionKind::Granted
    };
    let request = LocalApprovalDecisionRequest {
        project_root: invocation.project_dir.clone(),
        run_id,
        approval_id: approval_id.to_owned(),
        decision,
        actor: ActorId::new(actor.unwrap_or("user/local-approver"))?,
        reason: reason
            .unwrap_or("approved through workflow-os CLI")
            .to_owned(),
        correlation_id: CorrelationId::generate(),
    };
    let run = executor.decide_approval(request)?;
    print_approval_summary(invocation, &run, decision);
    Ok(())
}

const FIRST_RUN_ARTIFACT_AGGREGATE_REQUESTED_ACTION: &str =
    "approve the immutable first-run analysis run and its local report artifact write";
const FIRST_RUN_ARTIFACT_AGGREGATE_WORK_SUMMARY: &str =
    "Run bounded first-run repository governance analysis and persist its terminal WorkReport artifact.";
const FIRST_RUN_ARTIFACT_STEP_REQUESTED_ACTION: &str =
    "approve the exact first-run analysis step and its create-only local report artifact write";
const FIRST_RUN_ARTIFACT_STEP_WORK_SUMMARY: &str =
    "Execute the authored first-run analysis step under its immutable run commitment and persist its terminal WorkReport artifact.";
const FIRST_RUN_DEMO_WORKFLOW_ID: &str = "local/first-run-governance";
const FIRST_RUN_DEMO_SKILL_ID: &str = "local/first-run-report";
const FIRST_RUN_ARTIFACT_WORKFLOW_ID: &str = "local/first-run-report-artifact";
const FIRST_RUN_REPO_IMPLEMENTATION_RECOMMENDATION_ID: &str = "first_run.repo_implementation";
const FIRST_RUN_ARTIFACT_SKILL_ID: &str = "local/first-run-report-artifact";

fn is_first_run_artifact_run(
    backend: &LocalStateBackend,
    run: &WorkflowRun,
) -> Result<bool, WorkflowOsError> {
    if !matches!(
        run.snapshot.identity.workflow_id.as_str(),
        FIRST_RUN_DEMO_WORKFLOW_ID | FIRST_RUN_ARTIFACT_WORKFLOW_ID
    ) {
        return Ok(false);
    }
    Ok(backend
        .list_approval_presentation_records(&run.snapshot.identity.run_id)?
        .iter()
        .any(|record| {
            record.workflow_id() == &run.snapshot.identity.workflow_id
                && matches!(
                    (record.requested_action(), record.work_summary()),
                    (
                        FIRST_RUN_ARTIFACT_AGGREGATE_REQUESTED_ACTION,
                        FIRST_RUN_ARTIFACT_AGGREGATE_WORK_SUMMARY
                    ) | (
                        FIRST_RUN_ARTIFACT_STEP_REQUESTED_ACTION,
                        FIRST_RUN_ARTIFACT_STEP_WORK_SUMMARY
                    )
                )
        }))
}

#[allow(clippy::too_many_arguments)]
fn decide_first_run_artifact_approval(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    waiting_run: &WorkflowRun,
    approval_id: &str,
    actor: Option<&str>,
    reason: Option<&str>,
    deny: bool,
) -> Result<(), WorkflowOsError> {
    if deny {
        return deny_first_run_artifact_approval(
            invocation,
            backend,
            waiting_run,
            approval_id,
            actor,
            reason,
        );
    }
    let workflow_id = waiting_run.snapshot.identity.workflow_id.as_str();
    let bundle = load_valid_first_run_project(invocation, workflow_id)?;
    let workflow = first_run_workflow_for_identity(&bundle, workflow_id)?;
    let snapshot = Arc::new(FirstRunAnalysisSnapshot::new_artifact(
        FirstRunReportReadyContext::new(invocation, &bundle)?,
        &bundle,
        invocation,
        &waiting_run.snapshot.identity.run_id,
        workflow_id,
    )?);
    let stored_commitment = first_run_stored_analysis_commitment(invocation, waiting_run)?;
    if stored_commitment != snapshot.commitment {
        return Err(first_run_artifact_error(
            "approval_analysis_drift",
            "first-run bounded analysis changed before approval",
        ));
    }
    let mut registry = LocalSkillRegistry::new();
    register_first_run_report_handler(&bundle, &mut registry, Arc::clone(&snapshot), workflow_id)?;
    let executor = LocalExecutor::new(backend, &registry);
    let profile = ExplicitLocalCheckProfileSelection::workflow_os_project_validation().resolve(
        env::current_exe().map_err(|_| {
            first_run_artifact_error(
                "profile_unavailable",
                "first-run report artifact could not resolve the project-validation profile",
            )
        })?,
        invocation.project_dir.clone(),
    )?;
    let inputs = authoritative_governance_cli_inputs(
        invocation,
        WorkflowId::new(workflow_id)?,
        &waiting_run.snapshot.identity.run_id,
        Some(waiting_run),
        current_project_authoritative_execution(invocation),
    )?;
    let decision = ApprovalDecisionKind::Granted;
    let result = decide_selected_project_validation_approval_with_resolved_context(
        &executor,
        &authoritative_immutable_bundle_store(invocation),
        &profile,
        LocalSelectedProjectValidationResolvedContextApprovalInput {
            approval: LocalApprovalPresentationDecisionRequest {
                approval: LocalApprovalDecisionRequest {
                    project_root: invocation.project_dir.clone(),
                    run_id: waiting_run.snapshot.identity.run_id.clone(),
                    approval_id: approval_id.to_owned(),
                    decision,
                    actor: ActorId::new(actor.unwrap_or("user/local-approver"))?,
                    reason: reason
                        .unwrap_or("approved first-run governed report artifact")
                        .to_owned(),
                    correlation_id: CorrelationId::generate(),
                },
                proof: LocalApprovalPresentationProof::ResolveByRunAndApproval,
                max_presentation_age: Some(AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE),
            },
            execution: inputs.execution,
            resolved_context_commitment: stored_commitment,
            local_check_reference: inputs.local_check_reference,
        },
    )?;
    let run = result.run();
    print_approval_summary(invocation, run, decision);
    if run.snapshot.status == WorkflowRunStatus::WaitingForApproval {
        let presentation =
            persist_first_run_artifact_approval_presentation(invocation, backend, run)?;
        return print_first_run_artifact_waiting(
            invocation,
            run,
            &presentation,
            &snapshot.commitment,
        );
    }
    if run.snapshot.status != WorkflowRunStatus::Completed {
        return Err(first_run_artifact_error(
            "run_failed",
            "first-run governed report artifact did not complete after approval",
        ));
    }
    persist_first_run_report_artifact(
        invocation,
        backend,
        &workflow,
        run,
        &snapshot,
        "blocking_approval",
        result.local_check_result_reference(),
        false,
    )
}

fn deny_first_run_artifact_approval(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    waiting_run: &WorkflowRun,
    approval_id: &str,
    actor: Option<&str>,
    reason: Option<&str>,
) -> Result<(), WorkflowOsError> {
    let reason = reason.ok_or_else(|| {
        usage("approval denial requires --reason so the event log captures operator intent")
    })?;
    let stored_commitment = first_run_stored_analysis_commitment(invocation, waiting_run)?;
    let registry = LocalSkillRegistry::new();
    let executor = LocalExecutor::new(backend, &registry);
    let run = executor.decide_approval_with_presentation_and_resolved_context(
        LocalApprovalPresentationResolvedContextDecisionRequest {
            approval: LocalApprovalPresentationDecisionRequest {
                approval: LocalApprovalDecisionRequest {
                    project_root: invocation.project_dir.clone(),
                    run_id: waiting_run.snapshot.identity.run_id.clone(),
                    approval_id: approval_id.to_owned(),
                    decision: ApprovalDecisionKind::Denied,
                    actor: ActorId::new(actor.unwrap_or("user/local-approver"))?,
                    reason: reason.to_owned(),
                    correlation_id: CorrelationId::generate(),
                },
                proof: LocalApprovalPresentationProof::ResolveByRunAndApproval,
                max_presentation_age: Some(AUTHORITATIVE_GOVERNANCE_PRESENTATION_MAX_AGE),
            },
            resolved_context_commitment: stored_commitment,
        },
    )?;
    print_approval_summary(invocation, &run, ApprovalDecisionKind::Denied);
    Ok(())
}

fn dogfood_approval_presentation_approve_command(
    invocation: &Invocation,
) -> Result<(), WorkflowOsError> {
    let Command::DogfoodApprovalPresentationApprove {
        run_id,
        approval_id,
        presentation_id,
        max_presentation_age_ms,
        actor,
        reason,
        deny,
    } = &invocation.command
    else {
        return Err(usage(
            "dogfood approval-presentation approve command expected",
        ));
    };
    if *deny && reason.is_none() {
        return Err(usage(
            "dogfood approval-presentation approve denial requires --reason",
        ));
    }
    let backend = local_backend(invocation)?;
    let run_id_typed = WorkflowRunId::new(run_id)?;
    let before = backend.rehydrate_run(&run_id_typed)?;
    if dogfood_operator_receipt::is_run(&before) {
        let copy = before.snapshot.approval_requests.iter().any(|request| {
            request.approval_id == *approval_id
                && dogfood_operator_receipt::is_step(request, dogfood_operator_receipt::COPY_STEP)
        });
        if !copy {
            return Err(dogfood_operator_receipt::approval_requires_specialized_path());
        }
        let presentation = backend
            .read_approval_presentation_record(&ApprovalPresentationId::new(presentation_id)?)?
            .ok_or_else(dogfood_operator_receipt::approval_requires_specialized_path)?;
        dogfood_operator_receipt::check_copy_presentation(&presentation)?;
    }
    let registry = local_registry(invocation)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let decision = if *deny {
        ApprovalDecisionKind::Denied
    } else {
        ApprovalDecisionKind::Granted
    };
    let approval = LocalApprovalDecisionRequest {
        project_root: invocation.project_dir.clone(),
        run_id: run_id_typed,
        approval_id: approval_id.to_owned(),
        decision,
        actor: ActorId::new(actor.as_deref().unwrap_or("user/local-approver"))?,
        reason: reason
            .as_deref()
            .unwrap_or("approved through workflow-os dogfood approval-presentation path")
            .to_owned(),
        correlation_id: CorrelationId::generate(),
    };
    let request = LocalApprovalPresentationDecisionRequest {
        approval,
        proof: LocalApprovalPresentationProof::PresentationId(ApprovalPresentationId::new(
            presentation_id,
        )?),
        max_presentation_age: max_presentation_age_ms.map(Duration::from_millis),
    };
    let run = executor.decide_approval_with_presentation(request)?;
    if dogfood_operator_receipt::is_waiting(&run) {
        return dogfood_operator_receipt::print_wait(invocation, &backend, &run);
    }
    print_approval_summary(invocation, &run, decision);
    Ok(())
}

fn inspect_command(invocation: &Invocation, run_id: &str) -> Result<(), WorkflowOsError> {
    let run_id = WorkflowRunId::new(run_id)?;
    if github_repository_metadata_database_path(invocation).is_file() {
        let backend = github_repository_metadata_backend(invocation)?;
        if !backend.read_events(&run_id)?.is_empty() {
            return inspect_from_backend(invocation, &backend, &run_id, true);
        }
    }
    let backend = local_backend(invocation)?;
    inspect_from_backend(invocation, &backend, &run_id, false)
}

fn inspect_from_backend<B: StateBackend + WorkReportArtifactStore>(
    invocation: &Invocation,
    backend: &B,
    run_id: &WorkflowRunId,
    provider_fixture: bool,
) -> Result<(), WorkflowOsError> {
    let run = backend.rehydrate_run(run_id)?;
    let adapter_audit = backend.read_adapter_audit_records(run_id)?;
    let adapter_observability = backend.read_adapter_observability_records(run_id)?;
    let expectation = WorkReportArtifactLocationExpectation::for_run(
        run_id.clone(),
        WorkReportArtifactLocatorClass::InjectedStore,
    )
    .with_run_identity(&run.snapshot.identity);
    let report_artifacts = backend.list_work_report_artifacts_with_expectation(&expectation)?;
    let local_check_assurance = authoritative_immutable_bundle_store(invocation)
        .list_local_check_evidence_assurance_projections(run_id)?;
    if invocation.json {
        let rendered = inspect_json(
            &run,
            &adapter_audit,
            &adapter_observability,
            &report_artifacts,
            &local_check_assurance,
        );
        if provider_fixture {
            println!(
                "{}",
                append_github_repository_metadata_json_fields(&rendered)
            );
        } else {
            println!("{rendered}");
        }
    } else {
        println!("run_id: {}", run.snapshot.identity.run_id);
        println!("workflow_id: {}", run.snapshot.identity.workflow_id);
        println!("schema_version: {}", run.snapshot.identity.schema_version);
        println!(
            "workflow_version: {}",
            run.snapshot.identity.workflow_version
        );
        println!("spec_hash: {}", run.snapshot.identity.spec_content_hash);
        println!("status: {:?}", run.snapshot.status);
        if let Some(failure) = &run.snapshot.failure {
            println!("failure_code: {}", failure.code);
            println!("failure_message: {}", failure.message);
        }
        println!("events:");
        for event in &run.events {
            println!(
                "  {} {} {}",
                event.sequence_number,
                event.event_id,
                format_event(&event.kind, event.kind())
            );
        }
        if !run.snapshot.approval_requests.is_empty() {
            println!("approvals: {}", run.snapshot.approval_requests.len());
        }
        if !run.snapshot.retries.is_empty() {
            println!("retries: {}", run.snapshot.retries.len());
        }
        if !run.snapshot.escalations.is_empty() {
            println!("escalations: {}", run.snapshot.escalations.len());
        }
        if !adapter_audit.is_empty() {
            println!("adapter_telemetry: {}", adapter_audit.len());
            for record in &adapter_audit {
                println!(
                    "  {:?} {} action={} capability={:?} mode={:?} policy_precheck={:?} status={:?}",
                    record.adapter_kind,
                    record.adapter_id,
                    record.action,
                    record.capability,
                    record.operation_mode,
                    record.policy_precheck,
                    record.status
                );
            }
        }
        if !adapter_observability.is_empty() {
            println!("adapter_observability: {}", adapter_observability.len());
        }
        print_local_check_evidence_assurance(&local_check_assurance);
        print_work_report_artifacts(&report_artifacts);
        if provider_fixture {
            println!("provider_operation: github.repository.metadata");
            println!("provider_mode: fixture");
            println!("live_transport: disabled");
            println!("report_posture: bounded_terminal_event_reference");
            if run.snapshot.status == WorkflowRunStatus::WaitingForExternalEvent {
                println!("recovery_posture: explicit_operator_reassessment_required");
                println!("automatic_retry: prohibited");
            }
        }
    }
    Ok(())
}

fn print_work_report_artifacts(artifacts: &[workflow_core::WorkReportArtifactRecord]) {
    if artifacts.is_empty() {
        return;
    }

    println!("work_report_artifacts: {}", artifacts.len());
    for artifact in artifacts {
        let metadata = artifact.metadata();
        let (citation_count, missing_citation_count, local_check_citation_count) =
            report_artifact_citation_counts(artifact);
        println!(
            "  report_id={} terminal_status={:?} generated_at={} sensitivity={:?} body_commitment_read_posture={} sections={} citations={} missing_citations={} local_check_citations={}",
            metadata.report_id(),
            metadata.terminal_run_status(),
            metadata.generated_at(),
            metadata.sensitivity(),
            work_report_body_commitment_read_posture_label(
                metadata.body_commitment_posture(),
            ),
            artifact.work_report().sections().len(),
            citation_count,
            missing_citation_count,
            local_check_citation_count,
        );
        for reference in report_artifact_local_check_references(artifact) {
            println!("    local_check_reference={}", terminal_escape(reference));
        }
    }
}

fn doctor_command(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let manifest_exists = invocation.project_dir.join("workflow-os.yml").is_file();
    let schemas_exist =
        PathBuf::from("schemas").is_dir() || invocation.project_dir.join("schemas").is_dir();
    let backend = local_backend(invocation)?;
    let health = backend.health_check()?;
    let load_result = load_project(&invocation.project_dir);
    let ok = manifest_exists && health.healthy && !load_result.has_errors();

    if invocation.json {
        println!(
            "{{\"ok\":{},\"manifest_exists\":{},\"backend\":{},\"schemas_available\":{},\"diagnostics\":{}}}",
            ok,
            manifest_exists,
            backend_health_json(&health),
            schemas_exist,
            diagnostics_json(&load_result.diagnostics)
        );
    } else {
        println!("project_manifest: {}", status_word(manifest_exists));
        println!(
            "backend: {} ({})",
            status_word(health.healthy),
            health.backend
        );
        println!("backend_message: {}", health.message);
        println!("schemas: {}", schema_status_word(schemas_exist));
        print_diagnostics_text(&load_result.diagnostics);
    }

    if ok {
        Ok(())
    } else {
        Err(
            WorkflowOsError::validation("cli.doctor.failed", "doctor found local project issues")
                .with_diagnostics(load_result.diagnostics),
        )
    }
}

fn doctor_state_command(invocation: &Invocation) -> Result<(), WorkflowOsError> {
    let backend = LocalStateBackend::for_inspection(invocation.state_dir());
    let inspection = backend.inspect_state();
    if invocation.json {
        println!("{}", state_inspection_json(&inspection));
    } else {
        println!(
            "state_backend: {} ({})",
            status_word(inspection.healthy),
            inspection.backend
        );
        println!("state_root: {}", inspection.root.display());
        if inspection.issues.is_empty() {
            println!("issues: none");
        } else {
            println!("issues:");
            for issue in &inspection.issues {
                println!("  {}", format_state_issue(issue));
            }
        }
    }

    if inspection.healthy {
        Ok(())
    } else {
        Err(WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.doctor_state.unhealthy",
            "local state inspection found unhealthy state",
        ))
    }
}

fn state_migrate_sqlite_command(
    invocation: &Invocation,
    destination: &Path,
    receipt_output: &Path,
    migration_id: &str,
    destination_id: &str,
    verified_by: &str,
    incompatible_older_writers_stopped: bool,
) -> Result<(), WorkflowOsError> {
    if !incompatible_older_writers_stopped {
        return Err(WorkflowOsError::validation(
            "cli.state_migration.writer_assertion_required",
            "state migration requires explicit older-writer exclusion assertion",
        ));
    }
    let source = LocalStateBackend::for_inspection(invocation.state_dir());
    let inventory = source.inspect_migration_inventory()?;
    let plan = StateMigrationPlan::new(
        StateMigrationId::new(migration_id)?,
        &inventory,
        StateMigrationDestinationId::new(destination_id)?,
        SqliteStateBackend::adapter_schema_version(),
    )?;
    let receipt =
        SqliteStateBackend::stage_filesystem_migration(FilesystemToSqliteMigrationInput {
            source: &source,
            plan: &plan,
            destination_path: destination.to_path_buf(),
            verified_by: ActorId::new(verified_by)?,
            verified_at: Timestamp::now_utc(),
            incompatible_older_writers_stopped,
        })?;
    write_json_create_new(receipt_output, &receipt)?;
    if invocation.json {
        println!(
            "{{\"status\":\"verified_inactive\",\"migration_id\":{},\"destination_id\":{},\"source_preserved\":true,\"runtime_selected\":false}}",
            serde_json::to_string(migration_id).unwrap_or_else(|_| "\"[redacted]\"".to_owned()),
            serde_json::to_string(destination_id).unwrap_or_else(|_| "\"[redacted]\"".to_owned())
        );
    } else {
        println!("migration_status: verified_inactive");
        println!("migration_id: {migration_id}");
        println!("destination_id: {destination_id}");
        println!("source_preserved: true");
        println!("runtime_selected: false");
        print_migration_companion_backup_guidance(&receipt);
        println!(
            "next_step: workflow-os state activate-sqlite --destination <path> --receipt <path>"
        );
    }
    Ok(())
}

fn state_activate_sqlite_command(
    invocation: &Invocation,
    destination: &Path,
    receipt_path: &Path,
) -> Result<(), WorkflowOsError> {
    let receipt_json = fs::read_to_string(receipt_path).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.state_migration.receipt_read_failed",
            "state migration verification receipt could not be read",
        )
    })?;
    let receipt: StateMigrationVerificationReceipt =
        serde_json::from_str(&receipt_json).map_err(|_| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.state_migration.receipt_invalid",
                "state migration verification receipt is invalid",
            )
        })?;
    let source = LocalStateBackend::for_inspection(invocation.state_dir());
    let backend = SqliteStateBackend::activate_verified_migration_with_source(
        destination,
        &receipt,
        &source,
    )?;
    let health = backend.health_check()?;
    if invocation.json {
        println!(
            "{{\"status\":\"ready\",\"backend\":\"embedded_sqlite\",\"healthy\":{},\"source_preserved\":true,\"automatic_selection\":false}}",
            health.healthy
        );
    } else {
        println!("migration_status: ready");
        println!("backend: embedded_sqlite");
        println!("healthy: {}", health.healthy);
        println!("source_preserved: true");
        println!("automatic_selection: false");
        print_migration_companion_backup_guidance(&receipt);
    }
    Ok(())
}

fn print_migration_companion_backup_guidance(receipt: &StateMigrationVerificationReceipt) {
    if receipt.record_counts().iter().any(|entry| {
        entry.family() == StateMigrationRecordFamily::GovernanceDecisionAuthorityReceipts
            && entry.count() > 0
    }) {
        println!("authority_evidence_companion_required: true");
        println!(
            "backup_guidance: Preserve the original filesystem state with the SQLite database and verification receipt for restore and authority-evidence recovery."
        );
    }
}

fn state_upgrade_sqlite_command(
    invocation: &Invocation,
    database: &Path,
) -> Result<(), WorkflowOsError> {
    SqliteStateBackend::upgrade_fixture_replacement_authority_v9_to_v10(database)?;
    let version = SqliteStateBackend::adapter_schema_version();
    if invocation.json {
        println!("{{\"status\":\"ready\",\"adapter_schema_version\":{version},\"authority_issued\":false}}");
    } else {
        println!("state_schema: ready\nadapter_schema_version: {version}\nauthority_issued: false");
    }
    Ok(())
}

fn write_json_create_new(
    path: &Path,
    value: &StateMigrationVerificationReceipt,
) -> Result<(), WorkflowOsError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.state_migration.receipt_write_failed",
                "state migration verification receipt could not be written",
            )
        })?;
    }
    let bytes = serde_json::to_vec_pretty(value).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.state_migration.receipt_encode_failed",
            "state migration verification receipt could not be encoded",
        )
    })?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|_| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.state_migration.receipt_write_failed",
                "state migration verification receipt could not be written",
            )
        })?;
    file.write_all(&bytes).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.state_migration.receipt_write_failed",
            "state migration verification receipt could not be written",
        )
    })?;
    file.sync_all().map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.state_migration.receipt_write_failed",
            "state migration verification receipt could not be written",
        )
    })
}

fn init_agent_harness_command(
    invocation: &Invocation,
    output_dir: Option<&Path>,
    agent: AgentHarnessFlavor,
    force: bool,
    dry_run: bool,
) -> Result<(), WorkflowOsError> {
    let root = output_dir.map_or_else(|| invocation.project_dir.clone(), Path::to_path_buf);
    let agents_path = root.join("AGENTS.md");
    let prompt_path = root.join(".workflow-os").join("agent-harness-prompt.md");
    let agents_content = scaffold_file_content(
        &agents_path,
        &agent_harness_agents_file(agent, false),
        force,
        "AGENTS.md",
    )?;
    let prompt_content = scaffold_file_content(
        &prompt_path,
        &agent_harness_prompt_file(agent),
        force,
        ".workflow-os/agent-harness-prompt.md",
    )?;

    let planned = [
        (agents_path, "AGENTS.md", agents_content),
        (
            prompt_path,
            ".workflow-os/agent-harness-prompt.md",
            prompt_content,
        ),
    ];
    if dry_run {
        println!("dry_run: true");
    }
    for (path, label, content) in planned {
        apply_scaffold_target(&path, label, &content, force, dry_run)?;
    }
    if !dry_run {
        println!("mode: documentation scaffold only");
        println!("next_step: paste .workflow-os/agent-harness-prompt.md into your coding agent");
    }
    Ok(())
}

fn init_repo_governance_command(
    invocation: &Invocation,
    output_dir: Option<&Path>,
    agent: AgentHarnessFlavor,
    force: bool,
    dry_run: bool,
    authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
) -> Result<(), WorkflowOsError> {
    let root = output_dir.map_or_else(|| invocation.project_dir.clone(), Path::to_path_buf);
    let files = repo_governance_scaffold_files(agent, authoritative_governance);
    let mut planned = Vec::new();
    for (relative_path, content, kind) in &files {
        let path = root.join(relative_path);
        let content = match kind {
            ScaffoldKind::Plain => {
                plain_scaffold_file_content(&path, content, force, relative_path)?
            }
            ScaffoldKind::ManagedBlock => {
                scaffold_file_content(&path, content, force, relative_path)?
            }
        };
        planned.push((path, *relative_path, content));
    }

    if dry_run {
        println!("dry_run: true");
    }
    for (path, relative_path, content) in planned {
        apply_scaffold_target(&path, relative_path, &content, force, dry_run)?;
    }
    println!("mode: existing repo governance scaffold only");
    print_scaffold_authoritative_governance_posture(authoritative_governance);
    if dry_run {
        return Ok(());
    }
    println!("next_step: workflow-os validate");
    println!("next_step: workflow-os first-run");
    print_first_run_report_guidance("next_step");
    println!("optional_demo: workflow-os --mock-all-local-skills run local/first-run-governance");
    Ok(())
}

fn print_first_run_report_guidance(label: &str) {
    println!("{label}: workflow-os first-run --write-report-artifact");
    println!("report_note: starts a new analysis each time. For prior work, use the original run's inspect or exact_retry command.");
}

fn first_run_command(
    invocation: &Invocation,
    verbose: bool,
    recommendation_id: Option<&str>,
    write_report_artifact: bool,
    run_id: Option<&str>,
) -> Result<(), WorkflowOsError> {
    if write_report_artifact && recommendation_id.is_some() {
        return Err(usage(
            "first-run --write-report-artifact cannot be combined with --recommendation",
        ));
    }
    if !write_report_artifact && run_id.is_some() {
        return Err(usage("first-run --run-id requires --write-report-artifact"));
    }
    if write_report_artifact && invocation.mock_all_local_skills {
        return Err(first_run_artifact_error(
            "mock_mode_rejected",
            "first-run report artifacts reject mock local skill handlers",
        ));
    }
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if load_result.bundle.is_none()
        && validation
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code() == "loader.manifest_missing")
    {
        return Err(WorkflowOsError::validation(
            "cli.first_run.manifest_missing",
            "no Workflow OS project was found; run `workflow-os init-repo-governance` first",
        ));
    }
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.first_run.validation_failed",
            "project validation failed; run `workflow-os validate` for diagnostics",
        ));
    }
    let bundle = load_result.bundle.as_ref().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.first_run.project_unavailable",
            "first-run requires a loaded Workflow OS project",
        )
    })?;
    if write_report_artifact {
        return first_run_report_artifact_command(invocation, bundle, run_id, verbose);
    }
    let context = FirstRunReportReadyContext::new(invocation, bundle)?;
    if let Some(recommendation_id) = recommendation_id {
        let recommendation = context
            .workflow_discovery_recommendation(recommendation_id)
            .ok_or_else(|| {
                WorkflowOsError::validation(
                    "cli.first_run.recommendation_not_found",
                    "requested first-run recommendation was not found; run `workflow-os first-run --verbose` for available recommendation ids",
                )
            })?;
        let draft_proposal = governed_workflow_draft_proposal_from_recommendation(recommendation)?;
        if invocation.json {
            println!(
                "{}",
                first_run_recommendation_detail_json(recommendation, &draft_proposal)
            );
        } else {
            print_first_run_recommendation_detail(recommendation, &draft_proposal);
        }
        return Ok(());
    }
    if invocation.json {
        println!("{}", first_run_json(&context));
    } else {
        print_first_run_text(&context, verbose);
    }
    Ok(())
}

#[allow(clippy::too_many_lines)]
fn first_run_report_artifact_command(
    invocation: &Invocation,
    bundle: &workflow_core::ProjectBundle,
    run_id: Option<&str>,
    verbose: bool,
) -> Result<(), WorkflowOsError> {
    let run_id = run_id
        .map(WorkflowRunId::new)
        .transpose()?
        .unwrap_or_else(WorkflowRunId::generate);
    let existing_run = if invocation.state_dir().exists() {
        let existing_backend = local_backend(invocation)?;
        if existing_backend.read_events(&run_id)?.is_empty() {
            None
        } else {
            Some(existing_backend.rehydrate_run(&run_id)?)
        }
    } else {
        None
    };
    let workflow_id = existing_run
        .as_ref()
        .map_or(FIRST_RUN_ARTIFACT_WORKFLOW_ID, |run| {
            run.snapshot.identity.workflow_id.as_str()
        });
    let workflow = match workflow_id {
        FIRST_RUN_DEMO_WORKFLOW_ID => validate_first_run_legacy_generated_contract(bundle)?,
        FIRST_RUN_ARTIFACT_WORKFLOW_ID => validate_first_run_generated_contract(bundle)?,
        _ => {
            return Err(first_run_artifact_error(
                "identity_conflict",
                "requested run id belongs to a different workflow",
            ));
        }
    };
    let backend = local_backend(invocation)?;
    if let Some(existing_run) = existing_run.as_ref() {
        if existing_run.snapshot.status.is_terminal() {
            let report_id = WorkReportId::new(format!("report/{run_id}"))?;
            let expectation = WorkReportArtifactLocationExpectation::for_report(
                run_id.clone(),
                report_id,
                WorkReportArtifactLocatorClass::InjectedStore,
            )
            .with_run_identity(&existing_run.snapshot.identity);
            if let Some(artifact) =
                backend.read_work_report_artifact_with_expectation(&expectation)?
            {
                let commitment = first_run_stored_analysis_commitment(invocation, existing_run)?;
                return print_first_run_artifact_result(
                    invocation,
                    existing_run,
                    "existing_terminal",
                    authoritative_existing_artifact_result(artifact),
                    None,
                    &commitment,
                    verbose,
                );
            }
        }
    }

    let snapshot = Arc::new(FirstRunAnalysisSnapshot::new_artifact(
        FirstRunReportReadyContext::new(invocation, bundle)?,
        bundle,
        invocation,
        &run_id,
        workflow_id,
    )?);
    if let Some(existing_run) = existing_run
        .as_ref()
        .filter(|run| run.snapshot.status.is_terminal())
    {
        let immutable_commitment = first_run_stored_analysis_commitment(invocation, existing_run)?;
        if immutable_commitment != snapshot.commitment
            || existing_run
                .snapshot
                .governance_assessment_binding
                .is_none()
        {
            return Err(first_run_artifact_error(
                "terminal_artifact_recovery_drift",
                "terminal first-run artifact recovery rejected changed or incomplete governed context",
            ));
        }
        let local_check_result_reference = reassess_first_run_terminal_artifact(
            invocation,
            &backend,
            bundle,
            existing_run,
            &snapshot,
        )?;
        return persist_first_run_report_artifact(
            invocation,
            &backend,
            &workflow,
            existing_run,
            &snapshot,
            "existing_terminal",
            Some(&local_check_result_reference),
            verbose,
        );
    }
    let mut registry = LocalSkillRegistry::new();
    register_first_run_report_handler(bundle, &mut registry, Arc::clone(&snapshot), workflow_id)?;
    let executor = LocalExecutor::new(&backend, &registry);
    let profile = ExplicitLocalCheckProfileSelection::workflow_os_project_validation().resolve(
        env::current_exe().map_err(|_| {
            first_run_artifact_error(
                "profile_unavailable",
                "first-run report artifact could not resolve the project-validation profile",
            )
        })?,
        invocation.project_dir.clone(),
    )?;
    let inputs = authoritative_governance_cli_inputs(
        invocation,
        WorkflowId::new(workflow_id)?,
        &run_id,
        existing_run.as_ref(),
        current_project_authoritative_execution(invocation),
    )?;
    let disclosure_handler = CliGovernanceDisclosureHandler;
    let request = LocalSelectedProjectValidationResolvedContextRequest {
        execution: inputs.execution,
        resolved_context_commitment: snapshot.commitment.clone(),
    };
    let result = route_selected_project_validation_governance_with_resolved_context_reference(
        &executor,
        &authoritative_immutable_bundle_store(invocation),
        &profile,
        Some(authoritative_visible_dependencies(
            &run_id,
            &disclosure_handler,
        )?),
        &request,
        &inputs.local_check_reference,
    )?;
    let run = result.route().run();
    if run.snapshot.status == WorkflowRunStatus::WaitingForApproval {
        let presentation =
            persist_first_run_artifact_approval_presentation(invocation, &backend, run)?;
        return print_first_run_artifact_waiting(
            invocation,
            run,
            &presentation,
            &snapshot.commitment,
        );
    }
    if run.snapshot.status != WorkflowRunStatus::Completed {
        return Err(first_run_artifact_error(
            "run_failed",
            "first-run governed report artifact run did not complete successfully",
        ));
    }
    persist_first_run_report_artifact(
        invocation,
        &backend,
        &workflow,
        run,
        &snapshot,
        authoritative_route_label(result.route()),
        Some(result.local_check_result_reference()),
        verbose,
    )
}

fn reassess_first_run_terminal_artifact(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    bundle: &workflow_core::ProjectBundle,
    run: &WorkflowRun,
    snapshot: &FirstRunAnalysisSnapshot,
) -> Result<LocalCheckResultReference, WorkflowOsError> {
    let mut registry = LocalSkillRegistry::new();
    let workflow_id = run.snapshot.identity.workflow_id.as_str();
    let handler_snapshot = FirstRunAnalysisSnapshot::new_artifact(
        FirstRunReportReadyContext::new(invocation, bundle)?,
        bundle,
        invocation,
        &run.snapshot.identity.run_id,
        workflow_id,
    )?;
    if handler_snapshot.commitment != snapshot.commitment {
        return Err(first_run_artifact_error(
            "terminal_artifact_recovery_drift",
            "terminal first-run artifact recovery rejected changed bounded analysis",
        ));
    }
    register_first_run_report_handler(
        bundle,
        &mut registry,
        Arc::new(handler_snapshot),
        workflow_id,
    )?;
    let executor = LocalExecutor::new(backend, &registry);
    let profile = ExplicitLocalCheckProfileSelection::workflow_os_project_validation().resolve(
        env::current_exe().map_err(|_| {
            first_run_artifact_error(
                "profile_unavailable",
                "first-run report artifact could not resolve the project-validation profile",
            )
        })?,
        invocation.project_dir.clone(),
    )?;
    let inputs = authoritative_governance_cli_inputs(
        invocation,
        WorkflowId::new(workflow_id)?,
        &run.snapshot.identity.run_id,
        Some(run),
        current_project_authoritative_execution(invocation),
    )?;
    let result = reassess_selected_project_validation_governance_with_resolved_context(
        &executor,
        &authoritative_immutable_bundle_store(invocation),
        &profile,
        LocalSelectedProjectValidationResolvedContextReassessmentInput {
            execution: inputs.execution,
            resolved_context_commitment: snapshot.commitment.clone(),
            local_check_reference: inputs.local_check_reference,
        },
    )?;
    let (_, reference) = result.into_parts();
    Ok(reference)
}

fn register_first_run_report_handler(
    bundle: &workflow_core::ProjectBundle,
    registry: &mut LocalSkillRegistry,
    snapshot: Arc<FirstRunAnalysisSnapshot>,
    workflow_id: &str,
) -> Result<(), WorkflowOsError> {
    let skill_id = if workflow_id == FIRST_RUN_DEMO_WORKFLOW_ID {
        FIRST_RUN_DEMO_SKILL_ID
    } else if workflow_id == FIRST_RUN_ARTIFACT_WORKFLOW_ID {
        FIRST_RUN_ARTIFACT_SKILL_ID
    } else {
        return Err(first_run_artifact_error(
            "identity_conflict",
            "first-run artifact handler rejected an unknown workflow",
        ));
    };
    let skill = bundle
        .skills
        .iter()
        .find(|skill| skill.definition.id.as_str() == skill_id)
        .ok_or_else(|| {
            first_run_artifact_error(
                "unsupported_contract",
                "first-run generated skill contract is unavailable",
            )
        })?;
    registry.register(
        skill.definition.id.clone(),
        skill.definition.version.clone(),
        Box::new(CliFirstRunReportHandler { snapshot }),
    );
    Ok(())
}

struct CliFirstRunReportHandler {
    snapshot: Arc<FirstRunAnalysisSnapshot>,
}

impl SkillHandler for CliFirstRunReportHandler {
    fn invoke(&self, _input: SkillInput) -> Result<SkillOutput, WorkflowOsError> {
        let mut values = BTreeMap::new();
        values.insert(
            "summary".to_owned(),
            format!(
                "bounded first-run governance analysis commitment {}",
                self.snapshot.commitment
            ),
        );
        Ok(SkillOutput::new(
            values,
            Some(format!("first-run-analysis/{}", self.snapshot.commitment)),
        ))
    }
}

#[allow(clippy::too_many_arguments)]
fn persist_first_run_report_artifact(
    invocation: &Invocation,
    backend: &LocalStateBackend,
    workflow: &WorkflowDefinition,
    run: &WorkflowRun,
    snapshot: &FirstRunAnalysisSnapshot,
    route: &str,
    local_check_result_reference: Option<&LocalCheckResultReference>,
    verbose: bool,
) -> Result<(), WorkflowOsError> {
    let current_bundle =
        load_valid_first_run_project(invocation, run.snapshot.identity.workflow_id.as_str())?;
    let current = FirstRunAnalysisSnapshot::new_artifact(
        FirstRunReportReadyContext::new(invocation, &current_bundle)?,
        &current_bundle,
        invocation,
        &run.snapshot.identity.run_id,
        run.snapshot.identity.workflow_id.as_str(),
    )?;
    let immutable_commitment = first_run_stored_analysis_commitment(invocation, run)?;
    if current.commitment != snapshot.commitment || immutable_commitment != snapshot.commitment {
        return Err(first_run_artifact_error(
            "analysis_drift",
            "first-run bounded analysis changed before report artifact persistence",
        ));
    }
    let report = first_run_work_report(run, snapshot, local_check_result_reference)?;
    let artifact = persist_authoritative_cli_report_artifact(
        invocation,
        backend,
        workflow,
        run,
        Some(&report),
        None,
    )?;
    ensure_authoritative_artifact_obligation(&artifact)?;
    print_first_run_artifact_result(
        invocation,
        run,
        route,
        artifact,
        Some(&report),
        &snapshot.commitment,
        verbose,
    )
}

fn load_valid_first_run_project(
    invocation: &Invocation,
    workflow_id: &str,
) -> Result<workflow_core::ProjectBundle, WorkflowOsError> {
    let load = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load);
    if validation.has_errors() {
        return Err(first_run_artifact_error(
            "analysis_failed",
            "first-run project validation failed during bounded analysis",
        )
        .with_diagnostics(validation.diagnostics));
    }
    let bundle = load.bundle.ok_or_else(|| {
        first_run_artifact_error(
            "analysis_failed",
            "first-run project became unavailable during bounded analysis",
        )
    })?;
    first_run_workflow_for_identity(&bundle, workflow_id)?;
    Ok(bundle)
}

fn first_run_workflow_for_identity(
    bundle: &workflow_core::ProjectBundle,
    workflow_id: &str,
) -> Result<WorkflowDefinition, WorkflowOsError> {
    match workflow_id {
        FIRST_RUN_DEMO_WORKFLOW_ID => validate_first_run_legacy_generated_contract(bundle),
        FIRST_RUN_ARTIFACT_WORKFLOW_ID => validate_first_run_generated_contract(bundle),
        _ => Err(first_run_artifact_error(
            "identity_conflict",
            "first-run report artifact rejected an unknown durable workflow identity",
        )),
    }
}

fn first_run_work_report(
    run: &WorkflowRun,
    snapshot: &FirstRunAnalysisSnapshot,
    local_check_result_reference: Option<&LocalCheckResultReference>,
) -> Result<WorkReport, WorkflowOsError> {
    let terminal = run.events.last().ok_or_else(|| {
        first_run_artifact_error(
            "report_generation_failed",
            "first-run terminal event is unavailable",
        )
    })?;
    WorkReport::new(WorkReportDefinition {
        report_id: WorkReportId::new(format!("report/{}", run.snapshot.identity.run_id))?,
        report_contract_id: WorkReportContractId::new("governed-handoff/first-run-analysis")?,
        report_contract_version: WorkReportContractVersion::new("v1")?,
        generation_context: WorkReportGenerationContext {
            workflow_id: run.snapshot.identity.workflow_id.clone(),
            workflow_version: run.snapshot.identity.workflow_version.clone(),
            schema_version: run.snapshot.identity.schema_version.clone(),
            spec_hash: run.snapshot.identity.spec_content_hash.clone(),
            run_id: run.snapshot.identity.run_id.clone(),
            terminal_run_status: WorkReportStatus::Completed,
            generated_at: terminal.timestamp,
            generated_by: ActorId::new("system/workflow-os-first-run")?,
            correlation_id: terminal.correlation_id.clone(),
        },
        sections: first_run_artifact_sections(run, snapshot, local_check_result_reference)?,
        incomplete_work: vec![
            WorkReportIncompleteWorkDisclosure::new(
                "Repository commands, tests, provider access, arbitrary source inspection, workflow promotion, and external writes were not performed.",
                Vec::new(),
            )?,
            WorkReportIncompleteWorkDisclosure::new(
                "Workflow recommendations remain review-only and were not registered or activated.",
                Vec::new(),
            )?,
        ],
        known_limitations: vec![
            WorkReportKnownLimitation::new(
                "The analysis is limited to validated Workflow OS definitions and bounded safe repository metadata.",
                Vec::new(),
            )?,
            WorkReportKnownLimitation::new(
                "The trusted first-run handler is available only to an exact allowlisted generated contract.",
                Vec::new(),
            )?,
        ],
        risks: vec![WorkReportRisk::new(
            "Review-only recommendations may remain incomplete until real evidence and project checks are supplied.",
            Vec::new(),
        )?],
        handoff_notes: vec![WorkReportHandoffNote::new(
            format!(
                "Inspect run {} and review its persisted report artifact before acting on recommendations.",
                run.snapshot.identity.run_id
            ),
            Vec::new(),
        )?],
        high_assurance_approval: None,
        sensitivity: WorkReportSensitivity::Internal,
        redaction: RedactionMetadata::empty(),
    })
}

#[allow(clippy::too_many_lines)]
fn first_run_artifact_sections(
    run: &WorkflowRun,
    snapshot: &FirstRunAnalysisSnapshot,
    local_check_result_reference: Option<&LocalCheckResultReference>,
) -> Result<Vec<WorkReportSection>, WorkflowOsError> {
    let context = &snapshot.context;
    let commitment = &snapshot.commitment;
    let approval_request_count = run.snapshot.approval_requests.len();
    let approval_grant_count = run
        .snapshot
        .approval_requests
        .iter()
        .filter(|approval| {
            approval
                .decision
                .as_ref()
                .is_some_and(|decision| decision.decision == ApprovalDecisionKind::Granted)
        })
        .count();
    let approval_summary = if approval_request_count > 0 {
        format!(
            "The durable first-run run recorded {approval_request_count} approval requests and {approval_grant_count} grants with approval-presentation proof before the trusted analysis handler ran."
        )
    } else {
        "No approval request or grant was required by the selected governed route.".to_owned()
    };
    let local_state_summary = if approval_request_count > 0 {
        format!(
            "Wrote durable local run, immutable-bundle, {approval_request_count} approval request records, {approval_grant_count} approval decisions, approval-presentation, event, and WorkReport artifact state; no external SideEffect occurred."
        )
    } else {
        "Wrote durable local run, immutable-bundle, event, and WorkReport artifact state; no approval record or external SideEffect occurred.".to_owned()
    };
    let definitions = [
        (
            WorkReportSectionKind::WorkPerformed,
            format!(
                "Completed bounded first-run governance analysis under immutable commitment {commitment}; validated workflows={}, skills={}, policies={}, and tests={}.",
                context.workflow_count,
                context.skill_count,
                context.policy_count,
                context.test_count,
            ),
        ),
        (
            WorkReportSectionKind::EvidenceConsidered,
            format!(
                "Considered validated Workflow OS definitions and bounded safe repository metadata only (git_present={}, package_metadata_present={}, ecosystem_file_count={}, repository_workflow_count={}); no command, provider, CI, or mock output was treated as evidence.",
                context.git_present,
                context.repo_metadata.package_json.is_some(),
                context.repo_metadata.ecosystem_files.len(),
                context.repo_metadata.github_workflow_count,
            ),
        ),
        (
            WorkReportSectionKind::DecisionsMade,
            format!(
                "Produced {} proportional-governance assessments and {} review-only workflow recommendations; no recommendation was promoted or activated.",
                context.proportional_governance_assessments.len(),
                context.workflow_discovery_recommendations.len(),
            ),
        ),
        (
            WorkReportSectionKind::PolicyGatesEvaluated,
            "Evaluated the generated workflow's declared local and approval policies through the durable local executor.".to_owned(),
        ),
        (WorkReportSectionKind::Approvals, approval_summary),
        (
            WorkReportSectionKind::ValidationAndQualityChecks,
            "Workflow OS project validation and exact generated-contract fingerprint checks passed; repository build, test, lint, typecheck, and external checks were skipped.".to_owned(),
        ),
        (
            WorkReportSectionKind::SideEffects,
            local_state_summary,
        ),
        (
            WorkReportSectionKind::IncompleteOrDeferredWork,
            "Repository commands, source analysis, providers, workflow promotion, and external writes remain unperformed.".to_owned(),
        ),
        (
            WorkReportSectionKind::KnownLimitations,
            "This report covers bounded safe metadata and governance posture, not repository correctness or production readiness.".to_owned(),
        ),
        (
            WorkReportSectionKind::Risks,
            "Recommendations can remain incomplete until maintainers supply real evidence, checks, ownership, and side-effect posture.".to_owned(),
        ),
        (
            WorkReportSectionKind::OperatorHandoffNotes,
            format!(
                "Run workflow-os inspect {} and review recommendations before authoring governed workflows.",
                run.snapshot.identity.run_id
            ),
        ),
    ];
    let local_check_citation = local_check_result_reference
        .map(|reference| {
            let assurance_summary = reference.assurance_projection().map_or_else(
                || "assurance unavailable".to_owned(),
                |assurance| {
                    format!(
                        "assurance producer={}, execution={}, attestation={}, external_verifiability={}, projection_fingerprint={}",
                        local_check_assurance_producer_label(assurance.producer_posture()),
                        local_check_assurance_execution_label(assurance.execution_posture()),
                        local_check_assurance_attestation_label(assurance.attestation_posture()),
                        local_check_assurance_external_verifiability_label(
                            assurance.external_verifiability(),
                        ),
                        assurance.projection_fingerprint(),
                    )
                },
            );
            WorkReportCitation::new(WorkReportCitationDefinition {
                target: WorkReportCitationTarget::LocalCheckResult {
                    reference: WorkReportStableReference::new(
                        reference.result_id().as_str().to_owned(),
                    )?,
                },
                summary: Some(format!(
                    "Authoritative project-validation result considered before execution; {assurance_summary}."
                )),
                missing: false,
                redaction: RedactionMetadata::empty(),
                sensitivity: WorkReportSensitivity::Internal,
            })
        })
        .transpose()?;
    definitions
        .into_iter()
        .map(|(kind, summary)| {
            let references = if kind == WorkReportSectionKind::ValidationAndQualityChecks {
                local_check_citation.clone().into_iter().collect()
            } else {
                Vec::new()
            };
            WorkReportSection::new(kind, Some(summary), references)
        })
        .collect()
}

fn first_run_stored_analysis_commitment(
    invocation: &Invocation,
    run: &WorkflowRun,
) -> Result<SpecContentHash, WorkflowOsError> {
    let binding = run
        .snapshot
        .identity
        .immutable_run_bundle
        .as_ref()
        .ok_or_else(|| {
            first_run_artifact_error(
                "identity_conflict",
                "first-run report artifact run is missing its immutable bundle",
            )
        })?;
    let manifest = authoritative_immutable_bundle_store(invocation)
        .read_manifest(&run.snapshot.identity.run_id, binding.bundle_id())?;
    Ok(manifest.resolved_execution_context_hash().clone())
}

fn first_run_artifact_error(code: &str, message: impl Into<String>) -> WorkflowOsError {
    WorkflowOsError::new(
        WorkflowOsErrorKind::InvalidState,
        format!("cli.first_run.artifact.{code}"),
        message,
    )
}

fn persist_first_run_artifact_approval_presentation(
    _invocation: &Invocation,
    backend: &LocalStateBackend,
    run: &WorkflowRun,
) -> Result<ApprovalPresentationRecord, WorkflowOsError> {
    let approval = run.snapshot.approval_requests.last().ok_or_else(|| {
        first_run_artifact_error(
            "approval_request_missing",
            "first-run governed run did not expose its approval request",
        )
    })?;
    let aggregate = approval.governance_approval_binding.is_some();
    let (requested_action, work_summary, approved_scope, why_now) = if aggregate {
        (
            FIRST_RUN_ARTIFACT_AGGREGATE_REQUESTED_ACTION.to_owned(),
            FIRST_RUN_ARTIFACT_AGGREGATE_WORK_SUMMARY,
            "Authorize only this immutable generated first-run run to pass the Core-derived aggregate governance boundary; the authored analysis step remains separately gated if its contract requires approval.",
            "Core selected a blocking aggregate governance route for the explicitly requested first-run report artifact path.",
        )
    } else {
        (
            FIRST_RUN_ARTIFACT_STEP_REQUESTED_ACTION.to_owned(),
            FIRST_RUN_ARTIFACT_STEP_WORK_SUMMARY,
            "Resume only the exact authored first-run analysis step, rerun the bounded safe-metadata analysis, require commitment equality, and persist one create-only local report artifact.",
            "The aggregate governance boundary is satisfied and the exact authored first-run analysis step now requires its own approval.",
        )
    };
    let strict_non_goals = vec![
        "No arbitrary source reads, repository commands, provider or network access, external writes, mock evidence, report publication, hosted storage, or workflow promotion.".to_owned(),
    ];
    let expected_touched_surfaces = vec![
        "Durable local run state, immutable bundle state, approval presentation/proof state, and report artifact state under the selected local state directory.".to_owned(),
    ];
    let validation_expectations = vec![
        "The generated workflow, skill, and policy fingerprints must remain exact; the recomputed bounded analysis commitment must equal the immutable approved commitment before execution and artifact write.".to_owned(),
    ];
    let next_action = format!(
        "workflow-os approve {} {} --actor user/<approver> --reason <bounded-reason>",
        run.snapshot.identity.run_id, approval.approval_id
    );
    let channel = ApprovalPresentationChannel::Terminal;
    let sensitivity = ApprovalPresentationSensitivity::Internal;
    let content_hash = compute_approval_presentation_content_hash(
        &run.snapshot.identity.run_id,
        &approval.approval_id,
        &approval.workflow_id,
        Some(&approval.workflow_version),
        Some(&approval.schema_version),
        approval.step_id.as_ref(),
        &requested_action,
        work_summary,
        approved_scope,
        &strict_non_goals,
        &expected_touched_surfaces,
        &validation_expectations,
        why_now,
        &next_action,
        &channel,
        sensitivity,
    )?;
    let record = ApprovalPresentationRecord::new(ApprovalPresentationRecordDefinition {
        presentation_id: ApprovalPresentationId::new(format!(
            "presentation/{}",
            &content_hash.as_str()[..16]
        ))?,
        run_id: run.snapshot.identity.run_id.clone(),
        approval_id: approval.approval_id.clone(),
        workflow_id: approval.workflow_id.clone(),
        workflow_version: Some(approval.workflow_version.clone()),
        schema_version: Some(approval.schema_version.clone()),
        step_id: approval.step_id.clone(),
        requested_action,
        work_summary: work_summary.to_owned(),
        approved_scope: approved_scope.to_owned(),
        strict_non_goals,
        expected_touched_surfaces,
        validation_expectations,
        why_now: why_now.to_owned(),
        next_action,
        presented_at: Timestamp::now_utc(),
        presented_by: ActorId::new("system/workflow-os-first-run")?,
        channel,
        content_hash,
        redaction: RedactionMetadata::empty(),
        sensitivity,
    })?;
    backend.write_approval_presentation_record(&record)?;
    Ok(record)
}

fn print_first_run_artifact_waiting(
    invocation: &Invocation,
    run: &WorkflowRun,
    presentation: &ApprovalPresentationRecord,
    commitment: &SpecContentHash,
) -> Result<(), WorkflowOsError> {
    let approval = run.snapshot.approval_requests.last().ok_or_else(|| {
        first_run_artifact_error(
            "approval_request_missing",
            "first-run governed run did not expose its approval request",
        )
    })?;
    if invocation.json {
        println!(
            "{{\"mode\":\"first_run_governed_report_artifact\",\"status\":\"waiting_for_approval\",\"route\":\"blocking_approval\",\"run_id\":\"{}\",\"approval_id\":\"{}\",\"presentation_id\":\"{}\",\"report_artifact_posture\":\"deferred_non_terminal\",\"analysis_commitment\":\"{}\",\"inspect\":\"workflow-os inspect {}\"}}",
            json_escape(run.snapshot.identity.run_id.as_str()),
            json_escape(&approval.approval_id),
            json_escape(presentation.presentation_id().as_str()),
            commitment,
            json_escape(run.snapshot.identity.run_id.as_str()),
        );
    } else {
        println!("mode: first_run_governed_report_artifact");
        println!("status: waiting_for_approval");
        println!("route: blocking_approval");
        println!("run_id: {}", run.snapshot.identity.run_id);
        println!("approval_id: {}", approval.approval_id);
        println!("report_artifact_posture: deferred_non_terminal");
        println!("analysis_commitment: {commitment}");
        println!(
            "inspect: workflow-os inspect {}",
            run.snapshot.identity.run_id
        );
        print_authoritative_approval_handoff(presentation);
    }
    Ok(())
}

#[allow(clippy::needless_pass_by_value, clippy::unnecessary_wraps)]
fn print_first_run_artifact_result(
    invocation: &Invocation,
    run: &WorkflowRun,
    route: &str,
    artifact: AuthoritativeGovernanceArtifactPersistenceResult,
    report: Option<&WorkReport>,
    commitment: &SpecContentHash,
    verbose: bool,
) -> Result<(), WorkflowOsError> {
    let report_id = artifact
        .artifact()
        .map(|record| record.report_id().as_str())
        .or_else(|| report.map(|report| report.report_id().as_str()));
    if invocation.json {
        println!(
            "{{\"mode\":\"first_run_governed_report_artifact\",\"status\":\"completed\",\"route\":\"{}\",\"run_id\":\"{}\",\"report_id\":{},\"report_artifact_posture\":\"{}\",\"analysis_commitment\":\"{}\",\"inspect\":\"workflow-os inspect {}\"}}",
            json_escape(route),
            json_escape(run.snapshot.identity.run_id.as_str()),
            json_string_option(report_id),
            authoritative_artifact_posture_label(artifact.posture()),
            commitment,
            json_escape(run.snapshot.identity.run_id.as_str()),
        );
    } else {
        println!("mode: first_run_governed_report_artifact");
        println!("status: completed");
        println!("route: {route}");
        println!("run_id: {}", run.snapshot.identity.run_id);
        if let Some(report_id) = report_id {
            println!("report_id: {report_id}");
        }
        println!(
            "report_artifact_posture: {}",
            authoritative_artifact_posture_label(artifact.posture())
        );
        println!("analysis_commitment: {commitment}");
        println!("local_side_effects: durable run state and one local report artifact");
        println!("external_side_effects: none");
        println!(
            "inspect: workflow-os inspect {}",
            run.snapshot.identity.run_id
        );
        println!(
            "exact_retry: workflow-os first-run --write-report-artifact --run-id {}",
            run.snapshot.identity.run_id
        );
        if route == "existing_terminal" {
            println!("report_note: historical run; no new analysis was performed.");
        }
        println!("new_analysis: workflow-os first-run --write-report-artifact");
        println!(
            "review_example_recommendation: workflow-os first-run --recommendation {FIRST_RUN_REPO_IMPLEMENTATION_RECOMMENDATION_ID}"
        );
        println!("review_recommendations: workflow-os first-run");
        if verbose {
            println!("report_body: not_rendered");
            println!("checks: skipped");
            println!("provider_access: none");
        }
    }
    Ok(())
}

fn author_workflow_command(
    invocation: &Invocation,
    from_recommendation: Option<&str>,
    dry_run: bool,
    output: Option<&Path>,
) -> Result<(), WorkflowOsError> {
    if !dry_run && output.is_none() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.dry_run_required",
            "workflow authoring is preview-only; rerun with --dry-run",
        ));
    }
    let recommendation_id = from_recommendation.ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.recommendation_required",
            "workflow authoring dry-run requires --from-recommendation <id>",
        )
    })?;
    validate_authoring_recommendation_id(recommendation_id)?;
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if load_result.bundle.is_none()
        && validation
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code() == "loader.manifest_missing")
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.manifest_missing",
            "no Workflow OS project was found; run `workflow-os init-repo-governance` first",
        ));
    }
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.validation_failed",
            "project validation failed; run `workflow-os validate` for diagnostics",
        ));
    }
    let bundle = load_result.bundle.as_ref().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.project_unavailable",
            "workflow authoring dry-run requires a loaded Workflow OS project",
        )
    })?;
    let context = FirstRunReportReadyContext::new(invocation, bundle)?;
    let recommendation = context
        .workflow_discovery_recommendation(recommendation_id)
        .ok_or_else(|| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.recommendation_not_found",
                "requested first-run recommendation was not found; run `workflow-os first-run --verbose` for available recommendation ids",
            )
        })?;
    let draft_proposal = governed_workflow_draft_proposal_from_recommendation(recommendation)?;
    if let Some(output) = output {
        return author_workflow_output_command(
            invocation,
            bundle,
            recommendation,
            &draft_proposal,
            dry_run,
            output,
        );
    }
    if invocation.json {
        println!(
            "{}",
            author_workflow_dry_run_json(recommendation, &draft_proposal)
        );
    } else {
        print_author_workflow_dry_run(recommendation, &draft_proposal);
    }
    Ok(())
}

fn author_workflow_output_command(
    invocation: &Invocation,
    bundle: &workflow_core::ProjectBundle,
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
    dry_run: bool,
    output: &Path,
) -> Result<(), WorkflowOsError> {
    let output = validate_author_workflow_output_path(output)?;
    let proposed_workflow_id = proposed_workflow_id_from_output(&output)?;
    ensure_no_workflow_id_conflict(bundle, &proposed_workflow_id)?;
    if dry_run {
        if invocation.json {
            println!(
                "{}",
                author_workflow_file_output_preview_json(
                    recommendation,
                    draft_proposal,
                    &output,
                    &proposed_workflow_id,
                )
            );
        } else {
            print_author_workflow_file_output_preview(
                recommendation,
                draft_proposal,
                &output,
                &proposed_workflow_id,
            );
        }
        return Ok(());
    }
    write_author_workflow_draft(
        invocation,
        recommendation,
        draft_proposal,
        &output,
        &proposed_workflow_id,
    )?;
    if invocation.json {
        println!(
            "{}",
            author_workflow_file_output_result_json(recommendation, &output, &proposed_workflow_id)
        );
    } else {
        print_author_workflow_file_output_result(recommendation, &output, &proposed_workflow_id);
    }
    Ok(())
}

fn author_workflow_preflight_command(
    invocation: &Invocation,
    draft: &Path,
) -> Result<(), WorkflowOsError> {
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let draft = validate_author_workflow_output_path(draft)?;
    let (absolute_draft_path, definition, content_hash) =
        load_author_workflow_preflight_draft(invocation, &draft)?;
    let candidate_workflow_id = definition.id.clone();
    let (blockers, warnings, validation_error_codes) =
        assess_author_workflow_preflight(&bundle, absolute_draft_path, definition, content_hash);
    let status = if blockers.is_empty() {
        "promotable_preflight_passed"
    } else {
        "promotion_blocked"
    };
    if invocation.json {
        println!(
            "{}",
            author_workflow_preflight_json(
                &draft,
                &candidate_workflow_id,
                status,
                &blockers,
                &warnings,
                &validation_error_codes,
            )
        );
    } else {
        print_author_workflow_preflight_result(
            &draft,
            &candidate_workflow_id,
            status,
            &blockers,
            &warnings,
        );
    }
    if !blockers.is_empty() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.preflight_blocked",
            "workflow authoring preflight found promotion blockers",
        ));
    }
    Ok(())
}

fn author_workflow_draft_status_command(
    invocation: &Invocation,
    draft: &Path,
) -> Result<(), WorkflowOsError> {
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let draft = validate_author_workflow_output_path(draft)?;
    let active_path = active_workflow_path_from_draft(&draft)?;
    let (_, definition, content_hash) = load_author_workflow_preflight_draft(invocation, &draft)?;
    let status = assess_author_workflow_draft_status(
        invocation,
        &bundle,
        &draft,
        &active_path,
        &definition,
        content_hash,
    )?;
    if invocation.json {
        println!("{}", author_workflow_draft_status_json(&status));
    } else {
        print_author_workflow_draft_status(&status);
    }
    Ok(())
}

fn author_workflow_catalog_status_command(
    invocation: &Invocation,
    catalog_root: Option<&Path>,
    strict_catalog_coverage: bool,
) -> Result<(), WorkflowOsError> {
    let context =
        load_workflow_catalog_status_context(invocation, catalog_root, strict_catalog_coverage)?;

    if invocation.json {
        println!(
            "{}",
            author_workflow_catalog_status_json(
                &context.index,
                context.catalog_store,
                context.strict_catalog_coverage
            )
        );
    } else {
        print_author_workflow_catalog_status(
            &context.index,
            context.catalog_store,
            context.strict_catalog_coverage,
            catalog_root,
        );
    }

    if context
        .index
        .conflict_count_by_severity(WorkflowCatalogConflictSeverity::Blocker)
        > 0
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.status_blocked",
            "workflow catalog status found blocker conflicts",
        ));
    }
    Ok(())
}

fn author_workflow_catalog_repair_command(
    invocation: &Invocation,
    dry_run: bool,
    catalog_root: Option<&Path>,
    strict_catalog_coverage: bool,
) -> Result<(), WorkflowOsError> {
    if !dry_run {
        return Err(usage(
            "author workflow catalog-repair requires --dry-run in this release",
        ));
    }
    let context =
        load_workflow_catalog_status_context(invocation, catalog_root, strict_catalog_coverage)?;
    let proposals = propose_workflow_catalog_repairs(&context.index).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_catalog.repair_proposal_failed",
            "workflow catalog repair proposals could not be built",
        )
    })?;

    if invocation.json {
        println!(
            "{}",
            author_workflow_catalog_repair_json(
                &context.index,
                context.catalog_store,
                context.strict_catalog_coverage,
                &proposals,
            )
        );
    } else {
        print_author_workflow_catalog_repair(
            &context.index,
            context.catalog_store,
            context.strict_catalog_coverage,
            &proposals,
        );
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn author_workflow_catalog_repair_review_command(
    invocation: &Invocation,
    dry_run: bool,
    persist_review: bool,
    proposal_id: &WorkflowCatalogRepairProposalId,
    review_id: &WorkflowCatalogRepairProposalReviewId,
    decision: WorkflowCatalogRepairProposalDecisionKind,
    reviewer: &ActorId,
    reason: &str,
    catalog_root: Option<&Path>,
    strict_catalog_coverage: bool,
) -> Result<(), WorkflowOsError> {
    if !dry_run {
        return Err(WorkflowOsError::new(
            WorkflowOsErrorKind::Unsupported,
            "cli.workflow_catalog.repair_review.requires_dry_run",
            "author workflow catalog-repair review requires --dry-run",
        ));
    }
    if !persist_review {
        return Err(WorkflowOsError::new(
            WorkflowOsErrorKind::Unsupported,
            "cli.workflow_catalog.repair_review.requires_persist_review",
            "author workflow catalog-repair review requires --persist-review",
        ));
    }

    let catalog_root_relative = catalog_root.map_or_else(
        || PathBuf::from(".workflow-os").join("catalog"),
        Path::to_path_buf,
    );
    let catalog_root_absolute = resolve_workflow_catalog_root(invocation, catalog_root)?;
    let context =
        load_workflow_catalog_status_context(invocation, catalog_root, strict_catalog_coverage)?;
    let proposals = propose_workflow_catalog_repairs(&context.index).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_catalog.repair_proposal_failed",
            "workflow catalog repair proposals could not be built",
        )
    })?;
    let selected = select_workflow_catalog_repair_proposal(&proposals, proposal_id)?;
    let review =
        review_workflow_catalog_repair_proposal(WorkflowCatalogRepairProposalReviewInput {
            review_id: review_id.clone(),
            proposal: selected,
            reviewer: reviewer.clone(),
            reason: reason.to_owned(),
            decision_kind: decision,
            reviewed_at: Timestamp::now_utc(),
            approval_references: Vec::new(),
            policy_decision_references: Vec::new(),
            evidence_references: Vec::new(),
            validation_references: Vec::new(),
            work_report_references: Vec::new(),
            sensitivity: WorkReportSensitivity::conservative_default(),
            redaction: RedactionMetadata::empty(),
        })
        .map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_catalog.repair_review.invalid_review",
                "workflow catalog repair review could not be constructed",
            )
        })?;

    let store = LocalWorkflowCatalogStore::new(&catalog_root_absolute);
    store
        .write_repair_review_record_if_absent(&review, selected)
        .map_err(|error| map_workflow_catalog_repair_review_store_error(&error))?;

    if invocation.json {
        println!(
            "{}",
            workflow_catalog_repair_review_json(
                review.review_id().as_str(),
                selected.proposal_id().as_str(),
                decision,
                &catalog_root_relative,
            )
        );
    } else {
        print_workflow_catalog_repair_review_result(
            review.review_id().as_str(),
            selected.proposal_id().as_str(),
            decision,
            &catalog_root_relative,
        );
    }
    Ok(())
}

fn select_workflow_catalog_repair_proposal<'a>(
    proposals: &'a [WorkflowCatalogRepairProposal],
    proposal_id: &WorkflowCatalogRepairProposalId,
) -> Result<&'a WorkflowCatalogRepairProposal, WorkflowOsError> {
    let mut matches = proposals
        .iter()
        .filter(|proposal| proposal.proposal_id() == proposal_id);
    let Some(selected) = matches.next() else {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.proposal_not_found",
            "workflow catalog repair proposal was not found in the fresh dry-run set",
        ));
    };
    if matches.next().is_some() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.ambiguous_proposal",
            "workflow catalog repair proposal selection was ambiguous",
        ));
    }
    Ok(selected)
}

fn map_workflow_catalog_repair_review_store_error(error: &WorkflowOsError) -> WorkflowOsError {
    match error.code() {
        "workflow_catalog.repair_review_store.stale_proposal" => WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.stale_proposal",
            "workflow catalog repair review no longer matches the fresh proposal identity",
        ),
        "workflow_catalog.repair_review_store.duplicate_review"
        | "workflow_catalog_store.record_exists" => WorkflowOsError::invalid_state(
            "cli.workflow_catalog.repair_review.duplicate_review",
            "workflow catalog repair review already exists",
        ),
        _ => WorkflowOsError::invalid_state(
            "cli.workflow_catalog.repair_review.persist_failed",
            "workflow catalog repair review could not be persisted",
        ),
    }
}

struct WorkflowCatalogStatusContext {
    index: WorkflowCatalogIndex,
    catalog_store: &'static str,
    strict_catalog_coverage: bool,
}

fn load_workflow_catalog_status_context(
    invocation: &Invocation,
    catalog_root: Option<&Path>,
    strict_catalog_coverage: bool,
) -> Result<WorkflowCatalogStatusContext, WorkflowOsError> {
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let catalog_root = resolve_workflow_catalog_root(invocation, catalog_root)?;
    let catalog_store = if catalog_root.exists() {
        "loaded"
    } else {
        "not_available"
    };
    let active_workflows = active_workflow_catalog_summaries(invocation, &bundle)?;
    let drafts = workflow_catalog_draft_summaries(invocation, &bundle)?;
    let archived_drafts = workflow_catalog_archived_draft_summaries(invocation)?;
    let (catalog_records, stewardship_records, archive_records) = if catalog_root.exists() {
        let store = LocalWorkflowCatalogStore::new(&catalog_root);
        let catalog_records = store.list_catalog_records().map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_catalog.catalog_read_failed",
                "workflow catalog records could not be read",
            )
        })?;
        let stewardship_records = list_workflow_catalog_stewardship_records(
            &store,
            &active_workflows,
            &drafts,
            &archived_drafts,
            &catalog_records,
        )?;
        let archive_records = store.list_archive_records().map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_catalog.catalog_read_failed",
                "workflow catalog records could not be read",
            )
        })?;
        (catalog_records, stewardship_records, archive_records)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };

    let index = build_workflow_catalog_index(
        WorkflowCatalogIndexInput::new()
            .with_active_workflows(active_workflows)
            .with_drafts(drafts)
            .with_archived_drafts(archived_drafts)
            .with_catalog_records(catalog_records)
            .with_stewardship_records(stewardship_records)
            .with_archive_records(archive_records)
            .require_catalog_records_for_active_workflows(strict_catalog_coverage),
    )
    .map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_catalog.status_build_failed",
            "workflow catalog status index could not be built",
        )
    })?;

    Ok(WorkflowCatalogStatusContext {
        index,
        catalog_store,
        strict_catalog_coverage,
    })
}

fn author_workflow_archive_draft_command(
    invocation: &Invocation,
    draft: &Path,
    reviewer: &ActorId,
    reason: &str,
    options: AuthorWorkflowArchiveCatalogOptions<'_>,
) -> Result<(), WorkflowOsError> {
    validate_author_workflow_archive_reason(reason)?;
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let draft = validate_author_workflow_output_path(draft)?;
    let active_path = active_workflow_path_from_draft(&draft)?;
    let (absolute_draft_path, definition, content_hash) =
        load_author_workflow_preflight_draft(invocation, &draft)?;
    let status = assess_author_workflow_draft_status(
        invocation,
        &bundle,
        &draft,
        &active_path,
        &definition,
        content_hash,
    )?;
    let archive_path = archive_workflow_path_from_draft(&draft)?;
    let archive_absolute_path = invocation.project_dir.join(&archive_path);
    if !matches!(
        status.inferred_draft_state,
        "promoted_preserved" | "superseded_by_active"
    ) {
        emit_author_workflow_archive_draft_result(
            invocation,
            &status,
            &archive_path,
            reviewer,
            "archive_blocked",
            false,
            None,
        );
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.archive_draft_not_eligible",
            "workflow authoring draft archive requires a promoted or superseded draft",
        ));
    }
    if archive_absolute_path.exists() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.archive_destination_exists",
            "workflow authoring draft archive destination already exists",
        ));
    }
    let archive_record = if options.persist_archive_record {
        Some(prepare_author_workflow_archive_record(
            invocation,
            options.catalog_root,
            options.stewardship_decision_id,
            &status,
            &archive_path,
            reviewer,
        )?)
    } else {
        None
    };
    if options.dry_run {
        emit_author_workflow_archive_draft_result(
            invocation,
            &status,
            &archive_path,
            reviewer,
            "archive_dry_run",
            false,
            archive_record.as_ref().map(|(persisted, _)| persisted),
        );
        return Ok(());
    }

    archive_author_workflow_draft(invocation, &absolute_draft_path, &archive_path)?;
    validate_author_workflow_project_after_archive(invocation)?;
    let persisted_archive = if let Some((persisted, record)) = archive_record {
        let store =
            LocalWorkflowCatalogStore::new(invocation.project_dir.join(&persisted.catalog_root));
        store.write_archive_record_if_absent(&record).map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_authoring.archive_record_persist_failed",
                "workflow authoring draft archive succeeded but archive record was not persisted",
            )
        })?;
        Some(persisted)
    } else {
        None
    };
    emit_author_workflow_archive_draft_result(
        invocation,
        &status,
        &archive_path,
        reviewer,
        "draft_archived",
        true,
        persisted_archive.as_ref(),
    );
    Ok(())
}

fn author_workflow_steward_review_command(
    invocation: &Invocation,
    draft: &Path,
    decision: WorkflowDraftStewardReviewDecision,
    reviewer: &ActorId,
    reason: &str,
    persist_stewardship: bool,
    catalog_root: Option<&Path>,
) -> Result<(), WorkflowOsError> {
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let draft = validate_author_workflow_output_path(draft)?;
    let (absolute_draft_path, definition, content_hash) =
        load_author_workflow_preflight_draft(invocation, &draft)?;
    let candidate_workflow_id = definition.id.clone();
    let (blockers, warnings, validation_error_codes) = assess_author_workflow_preflight(
        &bundle,
        absolute_draft_path,
        definition.clone(),
        content_hash.clone(),
    );
    if !blockers.is_empty() {
        if invocation.json {
            println!(
                "{}",
                author_workflow_steward_review_blocked_json(
                    &draft,
                    &candidate_workflow_id,
                    &blockers,
                    &warnings,
                    &validation_error_codes,
                )
            );
        } else {
            print_author_workflow_steward_review_blocked(
                &draft,
                &candidate_workflow_id,
                &blockers,
                &warnings,
            );
        }
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.steward_review_blocked",
            "workflow authoring steward review requires passing preflight",
        ));
    }

    let input = WorkflowDraftStewardReviewInput {
        draft_path: draft.display().to_string(),
        candidate_workflow_id,
        preflight_draft_content_hash: content_hash.clone(),
        current_draft_content_hash: content_hash,
        preflight_status: WorkflowDraftPromotionPreflightStatus::Passed,
        preflight_blockers: blockers,
        preflight_warnings: warnings,
        owner_summary: owner_review_summary(&definition),
        escalation_summary: escalation_review_summary(&definition),
        policy_summary: policy_review_summary(&definition),
        evidence_report_summary: evidence_report_review_summary(&definition),
        side_effect_summary: "side_effect_posture_requires_steward_review".to_owned(),
        active_workflow_conflict: false,
        reviewer: reviewer.clone(),
        decision,
        approval_reason: reason.to_owned(),
    };
    let review = review_workflow_draft_for_promotion(input).map_err(|error| {
        WorkflowOsError::validation(error.code().to_owned(), error.message().to_owned())
    })?;

    let persisted = if persist_stewardship {
        Some(persist_author_workflow_stewardship_record(
            invocation,
            &draft,
            catalog_root,
            &review,
        )?)
    } else {
        None
    };

    if invocation.json {
        println!(
            "{}",
            author_workflow_steward_review_json(&review, persisted.as_ref())
        );
    } else {
        print_author_workflow_steward_review_result(&review, persisted.as_ref());
    }
    Ok(())
}

fn persist_author_workflow_stewardship_record(
    invocation: &Invocation,
    draft: &Path,
    catalog_root: Option<&Path>,
    review: &WorkflowDraftStewardReviewResult,
) -> Result<PersistedAuthorWorkflowStewardship, WorkflowOsError> {
    let catalog_root_relative = catalog_root.map_or_else(
        || PathBuf::from(".workflow-os").join("catalog"),
        Path::to_path_buf,
    );
    let catalog_root_absolute = resolve_workflow_catalog_root(invocation, catalog_root)?;
    let decision_id = workflow_stewardship_decision_id(
        review.card().candidate_workflow_id(),
        review.decision(),
        review.card().draft_content_hash(),
    )?;
    let record = WorkflowStewardshipRecord::new(WorkflowStewardshipRecordDefinition {
        decision_id: decision_id.clone(),
        decision_kind: workflow_stewardship_decision_kind(review.decision()),
        workflow_id: review.card().candidate_workflow_id().clone(),
        draft_path: Some(draft.display().to_string()),
        active_workflow_path: None,
        archive_path: None,
        candidate_content_hash: review.card().draft_content_hash().clone(),
        active_content_hash: None,
        reviewer: review.reviewer().clone(),
        decided_at: Timestamp::now_utc(),
        reason_summary: Some(review.approval_reason().to_owned()),
        preflight_reference: None,
        steward_review_reference: None,
        evidence_references: Vec::new(),
        approval_references: Vec::new(),
        policy_decision_references: Vec::new(),
        validation_references: Vec::new(),
        work_report_references: Vec::new(),
        known_limitations: Vec::new(),
        strict_non_goals: vec![
            "does_not_promote_workflow".to_owned(),
            "does_not_register_runtime_workflow".to_owned(),
            "does_not_create_runtime_state".to_owned(),
        ],
        sensitivity: WorkReportSensitivity::conservative_default(),
        redaction: RedactionMetadata::empty(),
    })
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.stewardship_record_invalid",
            "workflow authoring stewardship record could not be constructed",
        )
    })?;
    let store = LocalWorkflowCatalogStore::new(&catalog_root_absolute);
    store
        .write_stewardship_record_if_absent(&record)
        .map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_authoring.stewardship_persist_failed",
                "workflow authoring stewardship record could not be persisted",
            )
        })?;
    Ok(PersistedAuthorWorkflowStewardship {
        decision_id,
        catalog_root: catalog_root_relative,
    })
}

fn workflow_stewardship_decision_id(
    workflow_id: &WorkflowId,
    decision: WorkflowDraftStewardReviewDecision,
    content_hash: &workflow_core::SpecContentHash,
) -> Result<WorkflowStewardshipDecisionId, WorkflowOsError> {
    let workflow_hash = workflow_core::SpecContentHash::from_text(workflow_id.as_str());
    WorkflowStewardshipDecisionId::new(format!(
        "stewardship/{}/{}/{}",
        steward_review_decision_label(decision),
        &workflow_hash.as_str()[..12],
        &content_hash.as_str()[..12],
    ))
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.stewardship_decision_id_invalid",
            "workflow authoring stewardship decision id could not be constructed",
        )
    })
}

const fn workflow_stewardship_decision_kind(
    decision: WorkflowDraftStewardReviewDecision,
) -> WorkflowStewardshipDecisionKind {
    match decision {
        WorkflowDraftStewardReviewDecision::ApprovedForPromotion => {
            WorkflowStewardshipDecisionKind::ApprovedForPromotion
        }
        WorkflowDraftStewardReviewDecision::Denied => WorkflowStewardshipDecisionKind::Rejected,
        WorkflowDraftStewardReviewDecision::NeedsChanges => {
            WorkflowStewardshipDecisionKind::NeedsChanges
        }
        WorkflowDraftStewardReviewDecision::Deferred => WorkflowStewardshipDecisionKind::Deferred,
    }
}

fn prepare_author_workflow_promotion_catalog_record(
    invocation: &Invocation,
    catalog_root: Option<&Path>,
    stewardship_decision_id: Option<&WorkflowStewardshipDecisionId>,
    draft_path: &Path,
    active_path: &Path,
    definition: &WorkflowDefinition,
    content_hash: workflow_core::SpecContentHash,
) -> Result<(PersistedAuthorWorkflowCatalogRecord, WorkflowCatalogRecord), WorkflowOsError> {
    let catalog_root_relative = catalog_root.map_or_else(
        || PathBuf::from(".workflow-os").join("catalog"),
        Path::to_path_buf,
    );
    let catalog_root_absolute = resolve_workflow_catalog_root(invocation, catalog_root)?;
    let verified_stewardship_decision_id = if let Some(decision_id) = stewardship_decision_id {
        let store = LocalWorkflowCatalogStore::new(&catalog_root_absolute);
        let record = store.read_stewardship_record(decision_id).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.promotion_stewardship_record_unavailable",
                "workflow authoring promotion stewardship record could not be verified",
            )
        })?;
        verify_author_workflow_promotion_stewardship_record(
            &record,
            decision_id,
            draft_path,
            &definition.id,
            &content_hash,
        )?;
        Some(decision_id.clone())
    } else {
        None
    };
    let record_id = workflow_catalog_record_id(&definition.id)?;
    let now = Timestamp::now_utc();
    let record = WorkflowCatalogRecord::new(WorkflowCatalogRecordDefinition {
        record_id: record_id.clone(),
        workflow_id: definition.id.clone(),
        workflow_path: active_path.display().to_string(),
        workflow_content_hash: content_hash,
        schema_version: definition.schema_version.clone(),
        lifecycle_status: WorkflowLifecycleStatus::Active,
        source_recommendation_id: None,
        source_draft_path: Some(draft_path.display().to_string()),
        archived_draft_path: None,
        owner: definition.owner.maintainer.clone(),
        escalation_contact: definition.owner.escalation_contact.clone(),
        authority_scope: Some("active_workflow_promotion".to_owned()),
        evidence_check_report_posture: Some(evidence_report_review_summary(definition)),
        side_effect_posture: Some("none_skipped_unsupported".to_owned()),
        latest_stewardship_decision_id: verified_stewardship_decision_id.clone(),
        latest_promotion_decision_id: verified_stewardship_decision_id.clone(),
        latest_archive_record_id: None,
        created_at: now,
        updated_at: now,
        sensitivity: WorkReportSensitivity::conservative_default(),
        redaction: RedactionMetadata::empty(),
    })
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.promotion_catalog_record_invalid",
            "workflow authoring promotion catalog record could not be constructed",
        )
    })?;
    Ok((
        PersistedAuthorWorkflowCatalogRecord {
            record_id,
            catalog_root: catalog_root_relative,
            stewardship_decision_id: verified_stewardship_decision_id,
        },
        record,
    ))
}

fn verify_author_workflow_promotion_stewardship_record(
    record: &WorkflowStewardshipRecord,
    expected_decision_id: &WorkflowStewardshipDecisionId,
    draft_path: &Path,
    workflow_id: &WorkflowId,
    content_hash: &workflow_core::SpecContentHash,
) -> Result<(), WorkflowOsError> {
    let expected_draft_path = draft_path.display().to_string();
    if record.decision_id() != expected_decision_id
        || record.decision_kind() != WorkflowStewardshipDecisionKind::ApprovedForPromotion
        || record.workflow_id() != workflow_id
        || record.draft_path() != Some(expected_draft_path.as_str())
        || record.candidate_content_hash() != content_hash
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.promotion_stewardship_record_mismatch",
            "workflow authoring promotion stewardship record does not match the current draft",
        ));
    }
    Ok(())
}

fn prepare_author_workflow_archive_record(
    invocation: &Invocation,
    catalog_root: Option<&Path>,
    stewardship_decision_id: Option<&WorkflowStewardshipDecisionId>,
    draft_status: &AuthorWorkflowDraftStatus,
    archive_path: &Path,
    reviewer: &ActorId,
) -> Result<(PersistedAuthorWorkflowArchiveRecord, WorkflowArchiveRecord), WorkflowOsError> {
    let catalog_root_relative = catalog_root.map_or_else(
        || PathBuf::from(".workflow-os").join("catalog"),
        Path::to_path_buf,
    );
    let catalog_root_absolute = resolve_workflow_catalog_root(invocation, catalog_root)?;
    let verified_stewardship_decision_id = if let Some(decision_id) = stewardship_decision_id {
        let store = LocalWorkflowCatalogStore::new(&catalog_root_absolute);
        let record = store.read_stewardship_record(decision_id).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.archive_stewardship_record_unavailable",
                "workflow authoring archive stewardship record could not be verified",
            )
        })?;
        verify_author_workflow_archive_stewardship_record(&record, decision_id, draft_status)?;
        Some(decision_id.clone())
    } else {
        None
    };
    let record_id = workflow_archive_record_id(&draft_status.candidate_workflow_id, archive_path)?;
    let record = WorkflowArchiveRecord::new(WorkflowArchiveRecordDefinition {
        archive_record_id: record_id.clone(),
        original_draft_path: draft_status.draft_path.display().to_string(),
        archive_path: archive_path.display().to_string(),
        workflow_id: draft_status.candidate_workflow_id.clone(),
        draft_content_hash: draft_status.draft_content_hash.clone(),
        active_workflow_path: Some(draft_status.active_workflow_path.display().to_string()),
        active_workflow_content_hash: None,
        prior_draft_status: draft_status.inferred_draft_state.to_owned(),
        archive_actor: reviewer.clone(),
        archive_reason_summary: Some("provided".to_owned()),
        archived_at: Timestamp::now_utc(),
        validation_reference: None,
        stewardship_decision_id: verified_stewardship_decision_id.clone(),
        sensitivity: WorkReportSensitivity::conservative_default(),
        redaction: RedactionMetadata::empty(),
    })
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.archive_record_invalid",
            "workflow authoring archive record could not be constructed",
        )
    })?;
    Ok((
        PersistedAuthorWorkflowArchiveRecord {
            record_id,
            catalog_root: catalog_root_relative,
            stewardship_decision_id: verified_stewardship_decision_id,
        },
        record,
    ))
}

fn verify_author_workflow_archive_stewardship_record(
    record: &WorkflowStewardshipRecord,
    expected_decision_id: &WorkflowStewardshipDecisionId,
    draft_status: &AuthorWorkflowDraftStatus,
) -> Result<(), WorkflowOsError> {
    let expected_draft_path = draft_status.draft_path.display().to_string();
    if record.decision_id() != expected_decision_id
        || record.decision_kind() != WorkflowStewardshipDecisionKind::ApprovedForPromotion
        || record.workflow_id() != &draft_status.candidate_workflow_id
        || record.draft_path() != Some(expected_draft_path.as_str())
        || record.candidate_content_hash() != &draft_status.draft_content_hash
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.archive_stewardship_record_mismatch",
            "workflow authoring archive stewardship record does not match the current draft",
        ));
    }
    Ok(())
}

fn workflow_archive_record_id(
    workflow_id: &WorkflowId,
    archive_path: &Path,
) -> Result<WorkflowArchiveRecordId, WorkflowOsError> {
    let workflow_hash = workflow_core::SpecContentHash::from_text(workflow_id.as_str());
    let archive_hash =
        workflow_core::SpecContentHash::from_text(&archive_path.display().to_string());
    WorkflowArchiveRecordId::new(format!(
        "archive/{}/{}",
        &workflow_hash.as_str()[..12],
        &archive_hash.as_str()[..12],
    ))
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.archive_record_id_invalid",
            "workflow authoring archive record id could not be constructed",
        )
    })
}

fn workflow_catalog_record_id(
    workflow_id: &WorkflowId,
) -> Result<WorkflowCatalogRecordId, WorkflowOsError> {
    let workflow_hash = workflow_core::SpecContentHash::from_text(workflow_id.as_str());
    WorkflowCatalogRecordId::new(format!(
        "catalog/workflow/{}",
        &workflow_hash.as_str()[..12]
    ))
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.promotion_catalog_record_id_invalid",
            "workflow authoring promotion catalog record id could not be constructed",
        )
    })
}

fn author_workflow_promote_command(
    invocation: &Invocation,
    draft: &Path,
    reviewer: &ActorId,
    reason: &str,
    options: AuthorWorkflowPromotionCatalogOptions<'_>,
) -> Result<(), WorkflowOsError> {
    let bundle = load_author_workflow_preflight_bundle(invocation)?;
    let draft = validate_author_workflow_output_path(draft)?;
    let active_path = active_workflow_path_from_draft(&draft)?;
    let active_absolute_path = invocation.project_dir.join(&active_path);
    if active_absolute_path.exists() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_output_exists",
            "workflow authoring active promotion output already exists",
        ));
    }

    let (absolute_draft_path, definition, content_hash) =
        load_author_workflow_preflight_draft(invocation, &draft)?;
    let draft_source = read_author_workflow_draft_source(&absolute_draft_path)?;
    let candidate_workflow_id = definition.id.clone();
    let (blockers, warnings, validation_error_codes) = assess_author_workflow_preflight(
        &bundle,
        absolute_draft_path,
        definition.clone(),
        content_hash.clone(),
    );
    if !blockers.is_empty() {
        emit_author_workflow_active_promotion_blocked(
            invocation,
            &draft,
            &active_path,
            &candidate_workflow_id,
            &blockers,
            &warnings,
            &validation_error_codes,
        );
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_blocked",
            "workflow authoring active promotion requires passing preflight",
        ));
    }

    validate_author_workflow_active_context(
        &bundle,
        invocation.project_dir.join(&active_path),
        &definition,
        content_hash.clone(),
    )?;

    let review = authorize_author_workflow_active_promotion(
        &draft,
        &definition,
        content_hash.clone(),
        warnings.clone(),
        reviewer,
        reason,
    )?;
    let catalog_record = if options.persist_catalog_record {
        Some(prepare_author_workflow_promotion_catalog_record(
            invocation,
            options.catalog_root,
            options.stewardship_decision_id,
            &draft,
            &active_path,
            &definition,
            content_hash.clone(),
        )?)
    } else {
        None
    };

    if options.dry_run {
        emit_author_workflow_active_promotion_result(
            invocation,
            &review,
            &active_path,
            "active_promotion_dry_run",
            false,
            catalog_record.as_ref().map(|(persisted, _)| persisted),
        );
        return Ok(());
    }

    write_author_workflow_active_file(invocation, &active_path, &draft_source)?;
    validate_author_workflow_project_after_promotion(invocation)?;
    let persisted_catalog = if let Some((persisted, record)) = catalog_record {
        let store =
            LocalWorkflowCatalogStore::new(invocation.project_dir.join(&persisted.catalog_root));
        store.write_catalog_record_if_absent(&record).map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_authoring.promotion_catalog_persist_failed",
                "workflow authoring active promotion succeeded but catalog record was not persisted",
            )
        })?;
        Some(persisted)
    } else {
        None
    };

    emit_author_workflow_active_promotion_result(
        invocation,
        &review,
        &active_path,
        "active_workflow_promoted",
        true,
        persisted_catalog.as_ref(),
    );
    Ok(())
}

fn emit_author_workflow_active_promotion_blocked(
    invocation: &Invocation,
    draft: &Path,
    active_path: &Path,
    candidate_workflow_id: &WorkflowId,
    blockers: &[String],
    warnings: &[String],
    validation_error_codes: &[String],
) {
    if invocation.json {
        println!(
            "{}",
            author_workflow_active_promotion_blocked_json(
                draft,
                active_path,
                candidate_workflow_id,
                blockers,
                warnings,
                validation_error_codes,
            )
        );
    } else {
        print_author_workflow_active_promotion_blocked(
            draft,
            active_path,
            candidate_workflow_id,
            blockers,
            warnings,
        );
    }
}

fn emit_author_workflow_active_promotion_result(
    invocation: &Invocation,
    review: &WorkflowDraftStewardReviewResult,
    active_path: &Path,
    status: &str,
    file_written: bool,
    persisted_catalog: Option<&PersistedAuthorWorkflowCatalogRecord>,
) {
    if invocation.json {
        println!(
            "{}",
            author_workflow_active_promotion_json(
                review,
                active_path,
                status,
                file_written,
                persisted_catalog,
            )
        );
    } else {
        print_author_workflow_active_promotion_result(
            review,
            active_path,
            status,
            file_written,
            persisted_catalog,
        );
    }
}

fn load_author_workflow_preflight_bundle(
    invocation: &Invocation,
) -> Result<workflow_core::ProjectBundle, WorkflowOsError> {
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if load_result.bundle.is_none()
        && validation
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code() == "loader.manifest_missing")
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.manifest_missing",
            "no Workflow OS project was found; run `workflow-os init-repo-governance` first",
        ));
    }
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.validation_failed",
            "project validation failed; run `workflow-os validate` for diagnostics",
        ));
    }
    let bundle = load_result.bundle.as_ref().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.project_unavailable",
            "workflow authoring preflight requires a loaded Workflow OS project",
        )
    })?;
    Ok(bundle.clone())
}

fn load_author_workflow_preflight_draft(
    invocation: &Invocation,
    draft: &Path,
) -> Result<(PathBuf, WorkflowDefinition, workflow_core::SpecContentHash), WorkflowOsError> {
    let absolute_draft_path = invocation.project_dir.join(draft);
    if !absolute_draft_path.is_file() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.preflight_draft_missing",
            "workflow authoring preflight draft file was not found",
        ));
    }
    let source = fs::read_to_string(&absolute_draft_path).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.preflight_read_failed",
            "workflow authoring preflight draft file could not be read",
        )
    })?;
    let definition = parse_workflow_spec_yaml(&source).map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.preflight_parse_failed",
            "workflow authoring preflight draft could not be parsed",
        )
    })?;
    let content_hash = canonical_yaml_content_hash(&source).map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.preflight_parse_failed",
            "workflow authoring preflight draft could not be parsed",
        )
    })?;
    Ok((absolute_draft_path, definition, content_hash))
}

fn read_author_workflow_draft_source(
    absolute_draft_path: &Path,
) -> Result<String, WorkflowOsError> {
    fs::read_to_string(absolute_draft_path).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.preflight_read_failed",
            "workflow authoring preflight draft file could not be read",
        )
    })
}

fn assess_author_workflow_preflight(
    bundle: &workflow_core::ProjectBundle,
    absolute_draft_path: PathBuf,
    definition: WorkflowDefinition,
    content_hash: workflow_core::SpecContentHash,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let candidate_workflow_id = definition.id.clone();
    let mut blockers = BTreeSet::new();
    let mut warnings = BTreeSet::new();

    if candidate_workflow_id.as_str().starts_with("draft/") {
        blockers.insert("workflow_id_still_draft_namespace".to_owned());
    }
    if bundle
        .workflows
        .iter()
        .any(|workflow| workflow.definition.id == candidate_workflow_id)
    {
        blockers.insert("active_workflow_id_conflict".to_owned());
    }
    collect_promotion_preflight_field_blockers(&definition, &mut blockers);
    warnings.insert("purpose_authority_overlap_taxonomy_deferred".to_owned());
    warnings.insert("steward_approval_required_before_active_promotion".to_owned());
    warnings.insert("side_effect_and_report_posture_requires_review".to_owned());

    let candidate = LoadedSpec {
        path: absolute_draft_path,
        content_hash,
        definition,
    };
    let mut candidate_bundle = bundle.clone();
    candidate_bundle.workflows.push(candidate);
    let candidate_validation = validate_project_bundle(&candidate_bundle);
    let validation_error_codes = candidate_validation
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity() == DiagnosticSeverity::Error)
        .map(|diagnostic| diagnostic.code().to_owned())
        .collect::<BTreeSet<_>>();
    for code in &validation_error_codes {
        blockers.insert(format!("validation_error:{code}"));
    }

    let blockers = blockers.into_iter().collect::<Vec<_>>();
    let warnings = warnings.into_iter().collect::<Vec<_>>();
    let validation_error_codes = validation_error_codes.into_iter().collect::<Vec<_>>();
    (blockers, warnings, validation_error_codes)
}

struct AuthorWorkflowDraftStatus {
    draft_path: PathBuf,
    active_workflow_path: PathBuf,
    candidate_workflow_id: WorkflowId,
    draft_content_hash: workflow_core::SpecContentHash,
    matching_active_workflow_path: Option<PathBuf>,
    active_workflow_id_conflict_status: &'static str,
    inferred_draft_state: &'static str,
    recommended_next_action: &'static str,
}

struct PersistedAuthorWorkflowStewardship {
    decision_id: WorkflowStewardshipDecisionId,
    catalog_root: PathBuf,
}

struct PersistedAuthorWorkflowCatalogRecord {
    record_id: WorkflowCatalogRecordId,
    catalog_root: PathBuf,
    stewardship_decision_id: Option<WorkflowStewardshipDecisionId>,
}

struct PersistedAuthorWorkflowArchiveRecord {
    record_id: WorkflowArchiveRecordId,
    catalog_root: PathBuf,
    stewardship_decision_id: Option<WorkflowStewardshipDecisionId>,
}

#[derive(Clone, Copy)]
struct AuthorWorkflowPromotionCatalogOptions<'a> {
    dry_run: bool,
    persist_catalog_record: bool,
    catalog_root: Option<&'a Path>,
    stewardship_decision_id: Option<&'a WorkflowStewardshipDecisionId>,
}

#[derive(Clone, Copy)]
struct AuthorWorkflowArchiveCatalogOptions<'a> {
    dry_run: bool,
    persist_archive_record: bool,
    catalog_root: Option<&'a Path>,
    stewardship_decision_id: Option<&'a WorkflowStewardshipDecisionId>,
}

fn assess_author_workflow_draft_status(
    invocation: &Invocation,
    bundle: &workflow_core::ProjectBundle,
    draft_path: &Path,
    active_path: &Path,
    definition: &WorkflowDefinition,
    content_hash: workflow_core::SpecContentHash,
) -> Result<AuthorWorkflowDraftStatus, WorkflowOsError> {
    let candidate_workflow_id = definition.id.clone();
    let active_absolute_path = invocation.project_dir.join(active_path);
    let active_path_definition = if active_absolute_path.is_file() {
        Some(read_author_workflow_active_definition(
            &active_absolute_path,
        )?)
    } else {
        None
    };
    let matching_active_workflow_path = bundle
        .workflows
        .iter()
        .find(|workflow| workflow.definition.id == candidate_workflow_id)
        .and_then(|workflow| relative_project_path(invocation, &workflow.path));

    let active_path_matches_candidate = active_path_definition
        .as_ref()
        .is_some_and(|active_definition| active_definition.id == candidate_workflow_id);
    let active_path_occupied = active_path_definition.is_some() && !active_path_matches_candidate;

    let active_workflow_id_conflict_status = if active_path_matches_candidate {
        "matching_active_workflow_present"
    } else if matching_active_workflow_path.is_some() {
        "active_workflow_id_conflict"
    } else if active_path_occupied {
        "active_workflow_path_occupied"
    } else {
        "none"
    };

    let (inferred_draft_state, recommended_next_action) = if active_path_matches_candidate {
        (
            "promoted_preserved",
            "preserve_for_review_or_plan_archive_separately",
        )
    } else if matching_active_workflow_path.is_some() || active_path_occupied {
        (
            "superseded_by_active",
            "review_active_workflow_before_any_new_promotion_attempt",
        )
    } else {
        (
            "active_candidate",
            "run_preflight_then_steward_review_before_active_promotion",
        )
    };

    Ok(AuthorWorkflowDraftStatus {
        draft_path: draft_path.to_path_buf(),
        active_workflow_path: active_path.to_path_buf(),
        candidate_workflow_id,
        draft_content_hash: content_hash,
        matching_active_workflow_path,
        active_workflow_id_conflict_status,
        inferred_draft_state,
        recommended_next_action,
    })
}

fn read_author_workflow_active_definition(
    active_path: &Path,
) -> Result<WorkflowDefinition, WorkflowOsError> {
    let source = fs::read_to_string(active_path).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.draft_status_active_read_failed",
            "workflow authoring draft status active workflow file could not be read",
        )
    })?;
    parse_workflow_spec_yaml(&source).map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.draft_status_active_parse_failed",
            "workflow authoring draft status active workflow file could not be parsed",
        )
    })
}

fn relative_project_path(invocation: &Invocation, path: &Path) -> Option<PathBuf> {
    path.strip_prefix(&invocation.project_dir)
        .ok()
        .map(Path::to_path_buf)
        .or_else(|| {
            if path.is_relative() {
                Some(path.to_path_buf())
            } else {
                None
            }
        })
}

fn resolve_workflow_catalog_root(
    invocation: &Invocation,
    catalog_root: Option<&Path>,
) -> Result<PathBuf, WorkflowOsError> {
    let relative = catalog_root.map_or_else(
        || PathBuf::from(".workflow-os").join("catalog"),
        Path::to_path_buf,
    );
    validate_workflow_catalog_root_path(&relative)?;
    Ok(invocation.project_dir.join(relative))
}

fn validate_workflow_catalog_root_path(path: &Path) -> Result<(), WorkflowOsError> {
    if path.is_absolute() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.catalog_root_rejected",
            "workflow catalog root must be a safe repository-relative path",
        ));
    }
    let components = path.components().collect::<Vec<_>>();
    if components.is_empty() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.catalog_root_rejected",
            "workflow catalog root must be a safe repository-relative path",
        ));
    }
    for component in components {
        let Component::Normal(value) = component else {
            return Err(WorkflowOsError::validation(
                "cli.workflow_catalog.catalog_root_rejected",
                "workflow catalog root must be a safe repository-relative path",
            ));
        };
        let Some(value) = value.to_str() else {
            return Err(WorkflowOsError::validation(
                "cli.workflow_catalog.catalog_root_rejected",
                "workflow catalog root must be valid UTF-8",
            ));
        };
        if value.is_empty()
            || looks_secret_like(value)
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err(WorkflowOsError::validation(
                "cli.workflow_catalog.catalog_root_rejected",
                "workflow catalog root was rejected",
            ));
        }
    }
    Ok(())
}

fn active_workflow_catalog_summaries(
    invocation: &Invocation,
    bundle: &workflow_core::ProjectBundle,
) -> Result<Vec<WorkflowCatalogActiveWorkflowSummary>, WorkflowOsError> {
    let mut summaries = bundle
        .workflows
        .iter()
        .filter_map(|workflow| {
            relative_project_path(invocation, &workflow.path).map(|relative| (workflow, relative))
        })
        .map(|(workflow, relative)| {
            WorkflowCatalogActiveWorkflowSummary::new(
                workflow.definition.id.clone(),
                relative.display().to_string(),
                workflow.content_hash.clone(),
                workflow.definition.schema_version.clone(),
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    summaries.sort_by(|left, right| {
        (left.workflow_id().as_str(), left.workflow_path())
            .cmp(&(right.workflow_id().as_str(), right.workflow_path()))
    });
    Ok(summaries)
}

fn workflow_catalog_draft_summaries(
    invocation: &Invocation,
    bundle: &workflow_core::ProjectBundle,
) -> Result<Vec<WorkflowCatalogDraftSummary>, WorkflowOsError> {
    let drafts_dir = invocation.project_dir.join("workflows").join("drafts");
    let mut summaries = Vec::new();
    for path in workflow_catalog_files_in_dir(&drafts_dir)? {
        let Some(relative) = relative_project_path(invocation, &path) else {
            continue;
        };
        let source = fs::read_to_string(&path).map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_catalog.draft_read_failed",
                "workflow catalog draft file could not be read",
            )
        })?;
        let definition = parse_workflow_spec_yaml(&source).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_catalog.draft_parse_failed",
                "workflow catalog draft file could not be parsed",
            )
        })?;
        let content_hash = canonical_yaml_content_hash(&source).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_catalog.draft_parse_failed",
                "workflow catalog draft file could not be parsed",
            )
        })?;
        let active_path = active_workflow_path_from_draft(&relative)?;
        let status = assess_author_workflow_draft_status(
            invocation,
            bundle,
            &relative,
            &active_path,
            &definition,
            content_hash.clone(),
        )?;
        summaries.push(WorkflowCatalogDraftSummary::new(
            definition.id,
            relative.display().to_string(),
            content_hash,
            Some(status.inferred_draft_state.to_owned()),
        )?);
    }
    summaries.sort_by(|left, right| {
        (left.workflow_id().as_str(), left.draft_path())
            .cmp(&(right.workflow_id().as_str(), right.draft_path()))
    });
    Ok(summaries)
}

fn workflow_catalog_archived_draft_summaries(
    invocation: &Invocation,
) -> Result<Vec<WorkflowCatalogArchivedDraftSummary>, WorkflowOsError> {
    let archive_dir = invocation
        .project_dir
        .join("workflows")
        .join("drafts")
        .join("archive");
    let mut summaries = Vec::new();
    for path in workflow_catalog_files_in_dir(&archive_dir)? {
        let Some(relative) = relative_project_path(invocation, &path) else {
            continue;
        };
        let source = fs::read_to_string(&path).map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_catalog.draft_read_failed",
                "workflow catalog archived draft file could not be read",
            )
        })?;
        let definition = parse_workflow_spec_yaml(&source).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_catalog.draft_parse_failed",
                "workflow catalog archived draft file could not be parsed",
            )
        })?;
        let content_hash = canonical_yaml_content_hash(&source).map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_catalog.draft_parse_failed",
                "workflow catalog archived draft file could not be parsed",
            )
        })?;
        let original = archived_workflow_original_draft_path(&relative)?;
        summaries.push(WorkflowCatalogArchivedDraftSummary::new(
            definition.id,
            original.display().to_string(),
            relative.display().to_string(),
            content_hash,
        )?);
    }
    summaries.sort_by(|left, right| {
        (left.workflow_id().as_str(), left.archive_path())
            .cmp(&(right.workflow_id().as_str(), right.archive_path()))
    });
    Ok(summaries)
}

fn workflow_catalog_files_in_dir(directory: &Path) -> Result<Vec<PathBuf>, WorkflowOsError> {
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(directory).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_catalog.draft_read_failed",
            "workflow catalog draft directory could not be read",
        )
    })? {
        let entry = entry.map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_catalog.draft_read_failed",
                "workflow catalog draft directory entry could not be read",
            )
        })?;
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".workflow.yml"))
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

fn list_workflow_catalog_stewardship_records(
    store: &LocalWorkflowCatalogStore,
    active_workflows: &[WorkflowCatalogActiveWorkflowSummary],
    drafts: &[WorkflowCatalogDraftSummary],
    archived_drafts: &[WorkflowCatalogArchivedDraftSummary],
    catalog_records: &[WorkflowCatalogRecord],
) -> Result<Vec<workflow_core::WorkflowStewardshipRecord>, WorkflowOsError> {
    let mut workflow_ids = BTreeSet::new();
    for active in active_workflows {
        workflow_ids.insert(active.workflow_id().clone());
    }
    for draft in drafts {
        workflow_ids.insert(draft.workflow_id().clone());
    }
    for archived in archived_drafts {
        workflow_ids.insert(archived.workflow_id().clone());
    }
    for record in catalog_records {
        workflow_ids.insert(record.workflow_id().clone());
    }

    let mut records = Vec::new();
    let mut seen = BTreeSet::new();
    for workflow_id in workflow_ids {
        for record in store
            .list_stewardship_records_for_workflow(&workflow_id)
            .map_err(|_| {
                WorkflowOsError::invalid_state(
                    "cli.workflow_catalog.catalog_read_failed",
                    "workflow catalog stewardship records could not be read",
                )
            })?
        {
            if seen.insert(record.decision_id().clone()) {
                records.push(record);
            }
        }
    }
    records.sort_by(|left, right| {
        left.decision_id()
            .as_str()
            .cmp(right.decision_id().as_str())
    });
    Ok(records)
}

fn archived_workflow_original_draft_path(archive_path: &Path) -> Result<PathBuf, WorkflowOsError> {
    let components = archive_path.components().collect::<Vec<_>>();
    let [Component::Normal(workflows), Component::Normal(drafts), Component::Normal(archive), Component::Normal(file)] =
        components.as_slice()
    else {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.draft_parse_failed",
            "workflow catalog archived draft path was rejected",
        ));
    };
    if workflows.to_str() != Some("workflows")
        || drafts.to_str() != Some("drafts")
        || archive.to_str() != Some("archive")
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_catalog.draft_parse_failed",
            "workflow catalog archived draft path was rejected",
        ));
    }
    Ok(PathBuf::from("workflows").join("drafts").join(file))
}

fn validate_author_workflow_active_context(
    bundle: &workflow_core::ProjectBundle,
    active_absolute_path: PathBuf,
    definition: &WorkflowDefinition,
    content_hash: workflow_core::SpecContentHash,
) -> Result<(), WorkflowOsError> {
    let candidate = LoadedSpec {
        path: active_absolute_path,
        content_hash,
        definition: definition.clone(),
    };
    let mut candidate_bundle = bundle.clone();
    candidate_bundle.workflows.push(candidate);
    let validation = validate_project_bundle(&candidate_bundle);
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_context_validation_failed",
            "workflow authoring active promotion failed active-context validation",
        ));
    }
    Ok(())
}

fn authorize_author_workflow_active_promotion(
    draft: &Path,
    definition: &WorkflowDefinition,
    content_hash: workflow_core::SpecContentHash,
    warnings: Vec<String>,
    reviewer: &ActorId,
    reason: &str,
) -> Result<WorkflowDraftStewardReviewResult, WorkflowOsError> {
    let input = WorkflowDraftStewardReviewInput {
        draft_path: draft.display().to_string(),
        candidate_workflow_id: definition.id.clone(),
        preflight_draft_content_hash: content_hash.clone(),
        current_draft_content_hash: content_hash,
        preflight_status: WorkflowDraftPromotionPreflightStatus::Passed,
        preflight_blockers: Vec::new(),
        preflight_warnings: warnings,
        owner_summary: owner_review_summary(definition),
        escalation_summary: escalation_review_summary(definition),
        policy_summary: policy_review_summary(definition),
        evidence_report_summary: evidence_report_review_summary(definition),
        side_effect_summary: "side_effect_posture_requires_steward_review".to_owned(),
        active_workflow_conflict: false,
        reviewer: reviewer.clone(),
        decision: WorkflowDraftStewardReviewDecision::ApprovedForPromotion,
        approval_reason: reason.to_owned(),
    };
    let review = review_workflow_draft_for_promotion(input).map_err(|error| {
        WorkflowOsError::validation(error.code().to_owned(), error.message().to_owned())
    })?;
    if review.authorization() != WorkflowDraftStewardReviewAuthorization::AuthorizedForPromotion {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_not_authorized",
            "workflow authoring active promotion was not authorized",
        ));
    }
    Ok(review)
}

fn active_workflow_path_from_draft(draft: &Path) -> Result<PathBuf, WorkflowOsError> {
    let file = draft.file_name().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path must be workflows/drafts/<name>.workflow.yml",
        )
    })?;
    Ok(PathBuf::from("workflows").join(file))
}

fn archive_workflow_path_from_draft(draft: &Path) -> Result<PathBuf, WorkflowOsError> {
    let file = draft.file_name().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.archive_draft_unsafe_path",
            "workflow authoring draft archive path was rejected",
        )
    })?;
    Ok(PathBuf::from("workflows")
        .join("drafts")
        .join("archive")
        .join(file))
}

fn validate_author_workflow_archive_reason(reason: &str) -> Result<(), WorkflowOsError> {
    let trimmed = reason.trim();
    if trimmed.is_empty() || trimmed.len() > 160 || looks_secret_like(trimmed) {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.archive_reason_invalid",
            "workflow authoring draft archive reason was rejected",
        ));
    }
    Ok(())
}

fn archive_author_workflow_draft(
    invocation: &Invocation,
    absolute_draft_path: &Path,
    archive_path: &Path,
) -> Result<(), WorkflowOsError> {
    let archive_absolute_path = invocation.project_dir.join(archive_path);
    let parent = archive_absolute_path.parent().ok_or_else(|| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.archive_failed",
            "workflow authoring draft archive failed",
        )
    })?;
    fs::create_dir_all(parent).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.archive_failed",
            "workflow authoring draft archive failed",
        )
    })?;
    fs::rename(absolute_draft_path, &archive_absolute_path).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.archive_failed",
            "workflow authoring draft archive failed",
        )
    })
}

fn write_author_workflow_active_file(
    invocation: &Invocation,
    active_path: &Path,
    draft_source: &str,
) -> Result<(), WorkflowOsError> {
    let absolute = invocation.project_dir.join(active_path);
    if absolute.exists() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_output_exists",
            "workflow authoring active promotion output already exists",
        ));
    }
    let parent = absolute.parent().ok_or_else(|| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.active_promotion_write_failed",
            "workflow authoring active promotion file could not be written",
        )
    })?;
    fs::create_dir_all(parent).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.active_promotion_write_failed",
            "workflow authoring active promotion file could not be written",
        )
    })?;
    let file_name = active_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.output_path_rejected",
                "workflow authoring output path was rejected",
            )
        })?;
    let temporary_name = format!(".{file_name}.tmp-{}", std::process::id());
    let temporary = parent.join(temporary_name);
    fs::write(&temporary, draft_source).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.active_promotion_write_failed",
            "workflow authoring active promotion file could not be written",
        )
    })?;
    fs::rename(&temporary, &absolute).map_err(|_| {
        let _ = fs::remove_file(&temporary);
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.active_promotion_write_failed",
            "workflow authoring active promotion file could not be written",
        )
    })
}

fn validate_author_workflow_project_after_promotion(
    invocation: &Invocation,
) -> Result<(), WorkflowOsError> {
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_post_validation_failed",
            "workflow authoring active promotion post-write validation failed",
        ));
    }
    Ok(())
}

fn validate_author_workflow_project_after_archive(
    invocation: &Invocation,
) -> Result<(), WorkflowOsError> {
    let load_result = load_project(&invocation.project_dir);
    let validation = validate_loaded_project(&load_result);
    if validation.has_errors() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.archive_post_validation_failed",
            "workflow authoring draft archive post-write validation failed",
        ));
    }
    Ok(())
}

fn collect_promotion_preflight_field_blockers(
    definition: &WorkflowDefinition,
    blockers: &mut BTreeSet<String>,
) {
    if option_str_missing_or_placeholder(definition.owner.owning_team.as_deref())
        || definition
            .owner
            .maintainer
            .as_ref()
            .is_none_or(|maintainer| is_placeholder_owner_value(maintainer.as_str()))
    {
        blockers.insert("owner_posture_incomplete".to_owned());
    }
    if definition
        .owner
        .escalation_contact
        .as_ref()
        .is_none_or(|contact| is_placeholder_owner_value(contact.as_str()))
    {
        blockers.insert("escalation_posture_incomplete".to_owned());
    }
    if option_str_missing_or_placeholder(definition.description.as_deref()) {
        blockers.insert("purpose_missing".to_owned());
    }
    if definition.triggers.is_empty() {
        blockers.insert("triggers_missing".to_owned());
    }
    if definition.steps.is_empty() {
        blockers.insert("steps_missing".to_owned());
    }
    if definition.owner.lifecycle_status == LifecycleStatus::Experimental
        && definition.disabled_by_default
    {
        blockers.insert("draft_lifecycle_still_inactive".to_owned());
    }
}

fn owner_review_summary(definition: &WorkflowDefinition) -> String {
    if option_str_missing_or_placeholder(definition.owner.owning_team.as_deref())
        || definition
            .owner
            .maintainer
            .as_ref()
            .is_none_or(|maintainer| is_placeholder_owner_value(maintainer.as_str()))
    {
        "owner_posture_incomplete".to_owned()
    } else {
        "owner_posture_configured".to_owned()
    }
}

fn escalation_review_summary(definition: &WorkflowDefinition) -> String {
    if definition
        .owner
        .escalation_contact
        .as_ref()
        .is_none_or(|contact| is_placeholder_owner_value(contact.as_str()))
    {
        "escalation_posture_incomplete".to_owned()
    } else {
        "escalation_posture_configured".to_owned()
    }
}

fn policy_review_summary(definition: &WorkflowDefinition) -> String {
    let policy_refs = definition
        .steps
        .iter()
        .map(|step| step.policy_requirements.len())
        .sum::<usize>();
    let approval_refs = definition
        .steps
        .iter()
        .filter(|step| step.approval_policy.is_some())
        .count();
    if policy_refs > 0 && approval_refs > 0 {
        "policy_and_approval_posture_declared".to_owned()
    } else if policy_refs > 0 {
        "policy_posture_declared_without_step_approval".to_owned()
    } else if approval_refs > 0 {
        "approval_posture_declared_without_policy_refs".to_owned()
    } else {
        "policy_posture_not_declared".to_owned()
    }
}

fn evidence_report_review_summary(definition: &WorkflowDefinition) -> String {
    if definition
        .report_artifact_requirements
        .high_assurance_approval
        != WorkReportArtifactHighAssuranceRequirement::NotRequired
    {
        "report_artifact_high_assurance_posture_declared".to_owned()
    } else if definition.audit_requirements.required {
        "audit_posture_declared_report_artifact_not_required".to_owned()
    } else {
        "evidence_report_posture_not_declared".to_owned()
    }
}

fn option_str_missing_or_placeholder(value: Option<&str>) -> bool {
    value.is_none_or(is_placeholder_owner_value)
}

fn is_placeholder_owner_value(value: &str) -> bool {
    let normalized = value.trim();
    normalized.is_empty()
        || normalized == "local-maintainer"
        || normalized == "local-maintainers"
        || normalized == "placeholder"
        || normalized == "todo"
        || looks_secret_like(normalized)
}

fn parse_steward_review_decision(
    value: &str,
) -> Result<WorkflowDraftStewardReviewDecision, WorkflowOsError> {
    match value {
        "approved-for-promotion" => Ok(WorkflowDraftStewardReviewDecision::ApprovedForPromotion),
        "denied" => Ok(WorkflowDraftStewardReviewDecision::Denied),
        "needs-changes" => Ok(WorkflowDraftStewardReviewDecision::NeedsChanges),
        "deferred" => Ok(WorkflowDraftStewardReviewDecision::Deferred),
        _ => Err(WorkflowOsError::validation(
            "cli.workflow_authoring.steward_review_decision_invalid",
            "workflow authoring steward review decision was rejected",
        )),
    }
}

fn parse_catalog_repair_review_decision(
    value: &str,
) -> Result<WorkflowCatalogRepairProposalDecisionKind, WorkflowOsError> {
    match value {
        "approved-for-future-apply-planning" | "approved_for_future_apply_planning" => {
            Ok(WorkflowCatalogRepairProposalDecisionKind::ApprovedForFutureApplyPlanning)
        }
        "rejected" => Ok(WorkflowCatalogRepairProposalDecisionKind::Rejected),
        "deferred" => Ok(WorkflowCatalogRepairProposalDecisionKind::Deferred),
        "requires-manual-catalog-review" | "requires_manual_catalog_review" => {
            Ok(WorkflowCatalogRepairProposalDecisionKind::RequiresManualCatalogReview)
        }
        "requires-manual-workflow-review" | "requires_manual_workflow_review" => {
            Ok(WorkflowCatalogRepairProposalDecisionKind::RequiresManualWorkflowReview)
        }
        "requires-new-dry-run" | "requires_new_dry_run" => {
            Ok(WorkflowCatalogRepairProposalDecisionKind::RequiresNewDryRun)
        }
        _ => Err(WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.invalid_decision",
            "workflow catalog repair review decision was rejected",
        )),
    }
}

fn catalog_repair_review_decision_label(
    decision: WorkflowCatalogRepairProposalDecisionKind,
) -> &'static str {
    match decision {
        WorkflowCatalogRepairProposalDecisionKind::ApprovedForFutureApplyPlanning => {
            "approved_for_future_apply_planning"
        }
        WorkflowCatalogRepairProposalDecisionKind::Rejected => "rejected",
        WorkflowCatalogRepairProposalDecisionKind::Deferred => "deferred",
        WorkflowCatalogRepairProposalDecisionKind::RequiresManualCatalogReview => {
            "requires_manual_catalog_review"
        }
        WorkflowCatalogRepairProposalDecisionKind::RequiresManualWorkflowReview => {
            "requires_manual_workflow_review"
        }
        WorkflowCatalogRepairProposalDecisionKind::RequiresNewDryRun => "requires_new_dry_run",
    }
}

fn steward_review_decision_label(decision: WorkflowDraftStewardReviewDecision) -> &'static str {
    match decision {
        WorkflowDraftStewardReviewDecision::ApprovedForPromotion => "approved_for_promotion",
        WorkflowDraftStewardReviewDecision::Denied => "denied",
        WorkflowDraftStewardReviewDecision::NeedsChanges => "needs_changes",
        WorkflowDraftStewardReviewDecision::Deferred => "deferred",
    }
}

fn steward_review_status_label(
    authorization: WorkflowDraftStewardReviewAuthorization,
) -> &'static str {
    match authorization {
        WorkflowDraftStewardReviewAuthorization::AuthorizedForPromotion => {
            "approved_for_future_promotion"
        }
        WorkflowDraftStewardReviewAuthorization::NotAuthorized => "not_authorized",
    }
}

fn preflight_status_label(status: WorkflowDraftPromotionPreflightStatus) -> &'static str {
    match status {
        WorkflowDraftPromotionPreflightStatus::Passed => "passed",
        WorkflowDraftPromotionPreflightStatus::Blocked => "blocked",
    }
}

struct FirstRunReportReadyContext {
    scaffold_present: bool,
    git_present: bool,
    workflow_count: usize,
    skill_count: usize,
    policy_count: usize,
    test_count: usize,
    governance_posture: GovernanceFieldPosture,
    ownership_escalation_check: OwnershipEscalationCheck,
    spec_field_coverage_check: SpecFieldCoverageCheck,
    repo_metadata: SafeRepoMetadata,
    sections: Vec<WorkReportSection>,
    incomplete_work: Vec<WorkReportIncompleteWorkDisclosure>,
    known_limitations: Vec<WorkReportKnownLimitation>,
    risks: Vec<WorkReportRisk>,
    handoff_notes: Vec<WorkReportHandoffNote>,
    proportional_governance_assessments: Vec<FirstRunProportionalGovernanceAssessment>,
    workflow_discovery_recommendations: Vec<WorkflowDiscoveryRecommendation>,
    recommendation_next_actions: Vec<&'static str>,
    recommendations: Vec<&'static str>,
    authoritative_execution: Option<AuthoritativeExecutionConfiguration>,
}

impl FirstRunReportReadyContext {
    fn new(
        invocation: &Invocation,
        bundle: &workflow_core::ProjectBundle,
    ) -> Result<Self, WorkflowOsError> {
        let scaffold_present = bundle
            .workflows
            .iter()
            .any(|workflow| workflow.definition.id.as_str() == "local/first-run-governance");
        let governance_posture = GovernanceFieldPosture::from_bundle(bundle);
        let ownership_escalation_check = OwnershipEscalationCheck::from_bundle(bundle);
        let spec_field_coverage_check = SpecFieldCoverageCheck::from_bundle(bundle);
        let repo_metadata = SafeRepoMetadata::from_project_dir(&invocation.project_dir);
        let proportional_governance_assessments = first_run_proportional_governance_assessments(
            bundle,
            governance_posture.profile.profile(),
        )?;
        let workflow_discovery_recommendations = first_run_workflow_discovery_recommendations(
            &governance_posture,
            &ownership_escalation_check,
            &spec_field_coverage_check,
            &repo_metadata,
        );
        let recommendation_next_actions =
            first_run_recommendation_next_actions(&workflow_discovery_recommendations);
        let recommendations = first_run_recommendations(&repo_metadata);
        Ok(Self {
            scaffold_present,
            git_present: invocation.project_dir.join(".git").is_dir(),
            workflow_count: bundle.workflows.len(),
            skill_count: bundle.skills.len(),
            policy_count: bundle.policies.len(),
            test_count: bundle.tests.len(),
            governance_posture,
            ownership_escalation_check,
            spec_field_coverage_check,
            repo_metadata,
            sections: first_run_sections(scaffold_present)?,
            incomplete_work: first_run_incomplete_work()?,
            known_limitations: first_run_known_limitations()?,
            risks: first_run_risks()?,
            handoff_notes: first_run_handoff_notes()?,
            proportional_governance_assessments,
            workflow_discovery_recommendations,
            recommendation_next_actions,
            recommendations,
            authoritative_execution: bundle
                .manifest
                .definition
                .governance
                .as_ref()
                .and_then(|governance| governance.authoritative_execution),
        })
    }

    fn workflow_discovery_recommendation(
        &self,
        recommendation_id: &str,
    ) -> Option<&WorkflowDiscoveryRecommendation> {
        self.workflow_discovery_recommendations
            .iter()
            .find(|recommendation| recommendation.id == recommendation_id)
    }
}

struct FirstRunAnalysisSnapshot {
    context: FirstRunReportReadyContext,
    commitment: SpecContentHash,
}

impl FirstRunAnalysisSnapshot {
    fn new_artifact(
        context: FirstRunReportReadyContext,
        bundle: &workflow_core::ProjectBundle,
        invocation: &Invocation,
        run_id: &WorkflowRunId,
        workflow_id: &str,
    ) -> Result<Self, WorkflowOsError> {
        let analysis_commitment = first_run_analysis_commitment(&context, bundle);
        let request = ExplicitLocalArtifactRequest::new(
            invocation,
            run_id,
            workflow_id,
            &analysis_commitment,
        )?;
        Ok(Self {
            context,
            commitment: request.commitment,
        })
    }
}

struct ExplicitLocalArtifactRequest {
    commitment: SpecContentHash,
}

impl ExplicitLocalArtifactRequest {
    fn new(
        invocation: &Invocation,
        run_id: &WorkflowRunId,
        workflow_id: &str,
        analysis_commitment: &SpecContentHash,
    ) -> Result<Self, WorkflowOsError> {
        let project_root = invocation.project_dir.canonicalize().map_err(|_| {
            first_run_artifact_error(
                "request_context_invalid",
                "explicit local artifact request could not resolve the project root",
            )
        })?;
        let artifact_store_root = invocation.state_dir().join("work_reports");
        let mut canonical = String::new();
        append_first_run_commitment_field(
            &mut canonical,
            "domain",
            "workflow-os/explicit-local-first-run-artifact-request/v1",
        );
        append_first_run_commitment_field(&mut canonical, "actor", "system/workflow-os-cli");
        append_first_run_commitment_field(
            &mut canonical,
            "project_root",
            &project_root.to_string_lossy(),
        );
        append_first_run_commitment_field(&mut canonical, "workflow_id", workflow_id);
        append_first_run_commitment_field(&mut canonical, "run_id", run_id.as_str());
        append_first_run_commitment_field(
            &mut canonical,
            "analysis_commitment",
            analysis_commitment.as_str(),
        );
        append_first_run_commitment_field(
            &mut canonical,
            "artifact_store_root",
            &artifact_store_root.to_string_lossy(),
        );
        append_first_run_commitment_field(&mut canonical, "operation_version", "v1");
        Ok(Self {
            commitment: SpecContentHash::from_text(&canonical),
        })
    }
}

fn first_run_analysis_commitment(
    context: &FirstRunReportReadyContext,
    bundle: &workflow_core::ProjectBundle,
) -> SpecContentHash {
    let mut canonical = String::new();
    append_first_run_commitment_field(
        &mut canonical,
        "domain",
        "workflow-os/first-run-analysis/v1",
    );
    append_first_run_commitment_field(
        &mut canonical,
        "manifest_project_id",
        bundle.manifest.definition.project.id.as_str(),
    );
    append_first_run_commitment_field(
        &mut canonical,
        "manifest_schema_version",
        bundle.manifest.definition.schema_version.as_str(),
    );
    append_first_run_commitment_field(
        &mut canonical,
        "manifest_hash",
        bundle.manifest.content_hash.as_str(),
    );

    let mut definitions = Vec::new();
    definitions.extend(bundle.workflows.iter().map(|spec| {
        format!(
            "workflow\0{}\0{}\0{}",
            spec.definition.id, spec.definition.version, spec.content_hash
        )
    }));
    definitions.extend(bundle.skills.iter().map(|spec| {
        format!(
            "skill\0{}\0{}\0{}",
            spec.definition.id, spec.definition.version, spec.content_hash
        )
    }));
    definitions.extend(
        bundle
            .policies
            .iter()
            .map(|spec| format!("policy\0{}\0{}", spec.definition.id, spec.content_hash)),
    );
    definitions.extend(
        bundle
            .tests
            .iter()
            .map(|spec| format!("test\0{}\0{}", spec.definition.id, spec.content_hash)),
    );
    definitions.sort();
    for definition in definitions {
        append_first_run_commitment_field(&mut canonical, "definition", &definition);
    }
    append_first_run_commitment_field(&mut canonical, "bounded_analysis", &first_run_json(context));
    SpecContentHash::from_text(&canonical)
}

fn append_first_run_commitment_field(target: &mut String, label: &str, value: &str) {
    let _ = write!(
        target,
        "{}:{}:{}:{};",
        label.len(),
        label,
        value.len(),
        value
    );
}

fn validate_first_run_legacy_generated_contract(
    bundle: &workflow_core::ProjectBundle,
) -> Result<WorkflowDefinition, WorkflowOsError> {
    let workflows = bundle
        .workflows
        .iter()
        .filter(|spec| spec.definition.id.as_str() == "local/first-run-governance")
        .collect::<Vec<_>>();
    let [workflow] = workflows.as_slice() else {
        return Err(first_run_artifact_error(
            "unsupported_contract",
            "first-run report artifact requires exactly one generated first-run workflow contract",
        ));
    };
    let accepted_workflow_hashes = [canonical_yaml_content_hash(&repo_governance_workflow(
        AuthoritativeGovernanceScaffoldSelection::Enabled,
    ))?];
    if !accepted_workflow_hashes.contains(&workflow.content_hash) {
        return Err(first_run_artifact_error(
            "unsupported_contract",
            "first-run workflow contract does not match an allowlisted generated fingerprint",
        ));
    }

    require_first_run_loaded_spec_hash(
        bundle
            .skills
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "local/first-run-report")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_skill())?,
        "skill",
    )?;
    require_first_run_loaded_spec_hash(
        bundle
            .policies
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "default/governed-work")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_policy())?,
        "approval policy",
    )?;
    require_first_run_loaded_spec_hash(
        bundle
            .policies
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "local/allow")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_local_policy())?,
        "local policy",
    )?;
    Ok(workflow.definition.clone())
}

fn validate_first_run_generated_contract(
    bundle: &workflow_core::ProjectBundle,
) -> Result<WorkflowDefinition, WorkflowOsError> {
    let workflows = bundle
        .workflows
        .iter()
        .filter(|spec| spec.definition.id.as_str() == FIRST_RUN_ARTIFACT_WORKFLOW_ID)
        .collect::<Vec<_>>();
    let [workflow] = workflows.as_slice() else {
        return Err(first_run_artifact_error(
            "contract_upgrade_required",
            "first-run report artifact contract is missing; rerun `workflow-os init-repo-governance` to add canonical files",
        ));
    };
    let accepted_workflow_hash = canonical_yaml_content_hash(&repo_governance_artifact_workflow(
        AuthoritativeGovernanceScaffoldSelection::Enabled,
    ))?;
    if workflow.content_hash != accepted_workflow_hash {
        return Err(first_run_artifact_error(
            "unsupported_contract",
            "first-run artifact workflow does not match the allowlisted generated fingerprint",
        ));
    }
    require_first_run_loaded_spec_hash(
        bundle
            .skills
            .iter()
            .filter(|spec| spec.definition.id.as_str() == FIRST_RUN_ARTIFACT_SKILL_ID)
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_artifact_skill())?,
        "artifact skill",
    )?;
    require_first_run_loaded_spec_hash(
        bundle
            .policies
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "default/observe-and-report")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_observe_policy())?,
        "observe-and-report policy",
    )?;
    require_first_run_loaded_spec_hash(
        bundle
            .policies
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "local/allow")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_local_policy())?,
        "local policy",
    )?;
    require_first_run_loaded_spec_hash(
        bundle
            .tests
            .iter()
            .filter(|spec| spec.definition.id.as_str() == "local/first-run-report-artifact-basic")
            .map(|spec| &spec.content_hash),
        &canonical_yaml_content_hash(&repo_governance_artifact_test())?,
        "artifact test",
    )?;
    Ok(workflow.definition.clone())
}

fn require_first_run_loaded_spec_hash<'a>(
    hashes: impl Iterator<Item = &'a SpecContentHash>,
    accepted: &SpecContentHash,
    label: &str,
) -> Result<(), WorkflowOsError> {
    let hashes = hashes.collect::<Vec<_>>();
    if hashes.len() != 1 || hashes[0] != accepted {
        return Err(first_run_artifact_error(
            "unsupported_contract",
            format!("first-run generated {label} contract is not allowlisted"),
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct FirstRunProportionalGovernanceAssessment {
    workflow_id: String,
    step_id: String,
    execution: GovernanceExecutionDisposition,
    disclosure: GovernanceDisclosureRequirement,
    completeness: GovernanceAssessmentCompleteness,
    unknown_facts: BTreeSet<GovernanceAssessmentUnknownFact>,
    algorithm: &'static str,
    input_fingerprint: String,
}

fn first_run_proportional_governance_assessments(
    bundle: &workflow_core::ProjectBundle,
    profile: workflow_core::GovernanceStrictnessProfile,
) -> Result<Vec<FirstRunProportionalGovernanceAssessment>, WorkflowOsError> {
    let mut assessments = Vec::new();
    for workflow in &bundle.workflows {
        for step in &workflow.definition.steps {
            let input = derive_workflow_step_governance_assessment_input(
                &WorkflowStepGovernanceDerivationRequest {
                    project: bundle,
                    workflow_id: &workflow.definition.id,
                    step_id: &step.id,
                    profile,
                    authority: None,
                    evidence_and_checks: None,
                    side_effect: None,
                    prior_execution: None,
                    prior_disclosure: None,
                    steward_minimum: None,
                },
            )?;
            let assessment = assess_proportional_governance_workload(&input)?;
            assessments.push(FirstRunProportionalGovernanceAssessment {
                workflow_id: workflow.definition.id.as_str().to_owned(),
                step_id: step.id.as_str().to_owned(),
                execution: assessment.decision().execution(),
                disclosure: assessment.decision().disclosure(),
                completeness: assessment.completeness(),
                unknown_facts: assessment.unknown_facts().clone(),
                algorithm: assessment.algorithm().identifier(),
                input_fingerprint: assessment.input_fingerprint().as_str().to_owned(),
            });
        }
    }
    Ok(assessments)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct WorkflowDiscoveryRecommendation {
    id: &'static str,
    kind: WorkflowDiscoveryRecommendationKind,
    target: WorkflowDiscoveryRecommendationTarget,
    status: WorkflowDiscoveryRecommendationStatus,
    summary: &'static str,
    rationale_codes: Vec<&'static str>,
    coverage_codes: Vec<&'static str>,
    ownership_issue_codes: Vec<&'static str>,
    next_action: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SafeRepoMetadata {
    package_json: Option<PackageJsonMetadata>,
    ecosystem_files: Vec<&'static str>,
    cargo_lock_present: bool,
    python_lock_files: Vec<&'static str>,
    go_sum_present: bool,
    github_workflow_count: usize,
    conventional_source_dirs: Vec<&'static str>,
    conventional_test_dirs: Vec<&'static str>,
    workflow_os_scaffold_dirs: Vec<&'static str>,
    repo_documents: Vec<&'static str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PackageJsonMetadata {
    package_manager: Option<&'static str>,
    common_script_keys: Vec<&'static str>,
    typescript_markers: Vec<&'static str>,
}

impl SafeRepoMetadata {
    fn from_project_dir(project_dir: &Path) -> Self {
        let package_json = package_json_metadata(project_dir);
        let workflow_os_scaffold_dirs = workflow_os_scaffold_dirs(project_dir);
        let conventional_test_dirs =
            present_dirs(project_dir, &[("test", "test"), ("tests", "tests")])
                .into_iter()
                .filter(|label| !workflow_os_scaffold_dirs.contains(label))
                .collect();
        Self {
            package_json,
            ecosystem_files: present_files(
                project_dir,
                &[
                    ("Cargo.toml", "cargo_toml"),
                    ("pyproject.toml", "pyproject_toml"),
                    ("go.mod", "go_mod"),
                ],
            ),
            cargo_lock_present: project_dir.join("Cargo.lock").is_file(),
            python_lock_files: present_files(
                project_dir,
                &[
                    ("uv.lock", "uv_lock"),
                    ("poetry.lock", "poetry_lock"),
                    ("Pipfile.lock", "pipfile_lock"),
                    ("requirements.txt", "requirements_txt"),
                ],
            ),
            go_sum_present: project_dir.join("go.sum").is_file(),
            github_workflow_count: github_workflow_count(project_dir),
            conventional_source_dirs: present_dirs(
                project_dir,
                &[("src", "src"), ("source", "source")],
            ),
            conventional_test_dirs,
            workflow_os_scaffold_dirs,
            repo_documents: present_file_groups(
                project_dir,
                &[
                    ("readme", &["README.md", "README"][..]),
                    ("license", &["LICENSE", "LICENSE.md", "COPYING"]),
                    ("contributing", &["CONTRIBUTING.md", "CONTRIBUTING"]),
                    ("security_policy", &["SECURITY.md", ".github/SECURITY.md"]),
                ],
            ),
        }
    }

    fn npm_package_present(&self) -> bool {
        self.package_json.is_some()
    }

    fn typescript_detected(&self) -> bool {
        self.package_json
            .as_ref()
            .is_some_and(|metadata| !metadata.typescript_markers.is_empty())
    }

    fn rust_detected(&self) -> bool {
        self.ecosystem_files.contains(&"cargo_toml")
    }

    fn python_detected(&self) -> bool {
        self.ecosystem_files.contains(&"pyproject_toml")
    }

    fn go_detected(&self) -> bool {
        self.ecosystem_files.contains(&"go_mod")
    }

    fn github_actions_detected(&self) -> bool {
        self.github_workflow_count > 0
    }
}

impl PackageJsonMetadata {
    fn has_script(&self, script_key: &str) -> bool {
        self.common_script_keys.contains(&script_key)
    }
}

fn package_json_metadata(project_dir: &Path) -> Option<PackageJsonMetadata> {
    let package_path = project_dir.join("package.json");
    let package_json = fs::read_to_string(package_path).ok()?;
    let value = serde_json::from_str::<serde_json::Value>(&package_json).ok()?;
    let scripts = value
        .get("scripts")
        .and_then(serde_json::Value::as_object)
        .map(common_package_script_keys)
        .unwrap_or_default();
    let dependencies = value
        .get("dependencies")
        .and_then(serde_json::Value::as_object);
    let dev_dependencies = value
        .get("devDependencies")
        .and_then(serde_json::Value::as_object);
    let mut typescript_markers = Vec::new();
    if package_dependency_present(dependencies, dev_dependencies, "typescript") {
        typescript_markers.push("dependency_typescript");
    }
    if package_dependency_present(dependencies, dev_dependencies, "ts-node") {
        typescript_markers.push("dependency_ts_node");
    }
    if package_dependency_present(dependencies, dev_dependencies, "tsx") {
        typescript_markers.push("dependency_tsx");
    }
    if project_dir.join("tsconfig.json").is_file() {
        typescript_markers.push("tsconfig_json");
    }
    typescript_markers.sort_unstable();
    typescript_markers.dedup();
    Some(PackageJsonMetadata {
        package_manager: package_manager_label(project_dir),
        common_script_keys: scripts,
        typescript_markers,
    })
}

fn common_package_script_keys(
    scripts: &serde_json::Map<String, serde_json::Value>,
) -> Vec<&'static str> {
    let mut keys = [
        "build",
        "test",
        "lint",
        "typecheck",
        "format",
        "prepare",
        "release",
    ]
    .into_iter()
    .filter(|key| scripts.contains_key(*key))
    .collect::<Vec<_>>();
    keys.sort_unstable();
    keys
}

fn package_dependency_present(
    dependencies: Option<&serde_json::Map<String, serde_json::Value>>,
    dev_dependencies: Option<&serde_json::Map<String, serde_json::Value>>,
    dependency_name: &str,
) -> bool {
    dependencies.is_some_and(|entries| entries.contains_key(dependency_name))
        || dev_dependencies.is_some_and(|entries| entries.contains_key(dependency_name))
}

fn package_manager_label(project_dir: &Path) -> Option<&'static str> {
    if project_dir.join("pnpm-lock.yaml").is_file() {
        Some("pnpm")
    } else if project_dir.join("yarn.lock").is_file() {
        Some("yarn")
    } else if project_dir.join("package-lock.json").is_file() {
        Some("npm")
    } else if project_dir.join("bun.lockb").is_file() || project_dir.join("bun.lock").is_file() {
        Some("bun")
    } else {
        None
    }
}

fn github_workflow_count(project_dir: &Path) -> usize {
    let workflows_dir = project_dir.join(".github").join("workflows");
    let Ok(entries) = fs::read_dir(workflows_dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            let path = entry.path();
            path.is_file()
                && matches!(
                    path.extension().and_then(|extension| extension.to_str()),
                    Some("yml" | "yaml")
                )
        })
        .count()
}

fn present_dirs(
    project_dir: &Path,
    candidates: &[(&'static str, &'static str)],
) -> Vec<&'static str> {
    candidates
        .iter()
        .filter_map(|(path, label)| project_dir.join(path).is_dir().then_some(*label))
        .collect()
}

fn workflow_os_scaffold_dirs(project_dir: &Path) -> Vec<&'static str> {
    let mut dirs = Vec::new();
    if scaffold_only_dir(
        project_dir,
        "tests",
        &[
            "first-run-governance.test.yml",
            "first-run-report-artifact.test.yml",
        ],
    ) {
        dirs.push("tests");
    }
    dirs
}

fn scaffold_only_dir(project_dir: &Path, dir: &str, expected_files: &[&str]) -> bool {
    let dir_path = project_dir.join(dir);
    let Ok(entries) = fs::read_dir(dir_path) else {
        return false;
    };
    let mut bounded_entries = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            return false;
        };
        if file_name.starts_with('.') {
            continue;
        }
        bounded_entries.push(file_name.to_owned());
    }
    !bounded_entries.is_empty()
        && bounded_entries
            .iter()
            .all(|entry| expected_files.contains(&entry.as_str()))
}

fn present_files(
    project_dir: &Path,
    candidates: &[(&'static str, &'static str)],
) -> Vec<&'static str> {
    candidates
        .iter()
        .filter_map(|(path, label)| project_dir.join(path).is_file().then_some(*label))
        .collect()
}

fn present_file_groups(
    project_dir: &Path,
    candidates: &[(&'static str, &[&str])],
) -> Vec<&'static str> {
    candidates
        .iter()
        .filter_map(|(label, paths)| any_file_present(project_dir, paths).then_some(*label))
        .collect()
}

fn any_file_present(project_dir: &Path, candidates: &[&str]) -> bool {
    candidates
        .iter()
        .any(|candidate| project_dir.join(candidate).is_file())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WorkflowDiscoveryRecommendationKind {
    CreateWorkflow,
    AssignOwnership,
    AddEvidenceCheckRequirements,
    AddSideEffectPosture,
    AddReportHandoffObligations,
}

impl WorkflowDiscoveryRecommendationKind {
    fn label(self) -> &'static str {
        match self {
            Self::CreateWorkflow => "create_workflow",
            Self::AssignOwnership => "assign_ownership",
            Self::AddEvidenceCheckRequirements => "add_evidence_check_requirements",
            Self::AddSideEffectPosture => "add_side_effect_posture",
            Self::AddReportHandoffObligations => "add_report_handoff_obligations",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct WorkflowDiscoveryRecommendationTarget {
    surface: WorkflowDiscoveryRecommendationTargetSurface,
    ordinal: usize,
}

impl WorkflowDiscoveryRecommendationTarget {
    fn project() -> Self {
        Self {
            surface: WorkflowDiscoveryRecommendationTargetSurface::Project,
            ordinal: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WorkflowDiscoveryRecommendationTargetSurface {
    Project,
}

impl WorkflowDiscoveryRecommendationTargetSurface {
    fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WorkflowDiscoveryRecommendationStatus {
    ReviewOnly,
    NeedsHumanReview,
}

impl WorkflowDiscoveryRecommendationStatus {
    fn label(self) -> &'static str {
        match self {
            Self::ReviewOnly => "review_only",
            Self::NeedsHumanReview => "needs_human_review",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct GovernanceFieldPosture {
    profile: workflow_core::GovernanceProfileDisclosure,
    ownership: FieldPosture,
    escalation: FieldPosture,
    approvals: FieldPosture,
    policy_gates: FieldPosture,
    evidence: FieldPosture,
    checks: FieldPosture,
    side_effects: FieldPosture,
    audit_observability: FieldPosture,
    deferred_fields: &'static [&'static str],
}

impl GovernanceFieldPosture {
    fn from_bundle(bundle: &workflow_core::ProjectBundle) -> Self {
        let ownership = ownership_posture(bundle);
        let escalation = escalation_posture(bundle);
        let approvals = if has_approval_posture(bundle) {
            FieldPosture::Configured
        } else {
            FieldPosture::NotRequired
        };
        let policy_gates = if has_policy_requirements(bundle) {
            FieldPosture::DeclaredNotEvaluated
        } else {
            FieldPosture::NotDeclared
        };
        let audit_observability = if has_audit_or_observability(bundle) {
            FieldPosture::DeclaredRuntimeAfterRun
        } else {
            FieldPosture::Missing
        };
        let side_effects = if has_external_adapter_requirements(bundle) {
            FieldPosture::DeclaredUnsupported
        } else {
            FieldPosture::NoneSkippedUnsupported
        };

        Self {
            profile: workflow_core::GovernanceProfileDisclosure::current_local_default(),
            ownership,
            escalation,
            approvals,
            policy_gates,
            evidence: FieldPosture::NotAvailable,
            checks: FieldPosture::Skipped,
            side_effects,
            audit_observability,
            deferred_fields: &[
                "triggers_declared_not_background_executed",
                "state_model_advisory",
                "tests_declared_not_automatically_executed",
                "workflow_recommendations_review_only",
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FieldPosture {
    Configured,
    Placeholder,
    Missing,
    NotRequired,
    NotDeclared,
    DeclaredNotEvaluated,
    DeclaredRuntimeAfterRun,
    DeclaredUnsupported,
    NotAvailable,
    Skipped,
    NoneSkippedUnsupported,
}

impl FieldPosture {
    fn label(self) -> &'static str {
        match self {
            Self::Configured => "configured",
            Self::Placeholder => "placeholder",
            Self::Missing => "missing",
            Self::NotRequired => "not_required",
            Self::NotDeclared => "not_declared",
            Self::DeclaredNotEvaluated => "declared_not_evaluated",
            Self::DeclaredRuntimeAfterRun => "declared_runtime_after_run",
            Self::DeclaredUnsupported => "declared_unsupported",
            Self::NotAvailable => "not_available",
            Self::Skipped => "skipped",
            Self::NoneSkippedUnsupported => "none_skipped_unsupported",
        }
    }
}

fn ownership_posture(bundle: &workflow_core::ProjectBundle) -> FieldPosture {
    let mut saw_owner = false;
    let mut saw_placeholder = false;
    let mut saw_configured = false;

    for owner in bundle
        .workflows
        .iter()
        .map(|workflow| &workflow.definition.owner)
        .chain(bundle.skills.iter().map(|skill| &skill.definition.owner))
    {
        let values = [
            owner.owning_team.as_deref(),
            owner.maintainer.as_ref().map(ActorId::as_str),
        ];
        for value in values.into_iter().flatten() {
            saw_owner = true;
            if is_placeholder_governance_value(value) {
                saw_placeholder = true;
            } else {
                saw_configured = true;
            }
        }
    }

    classify_configured_placeholder(saw_owner, saw_configured, saw_placeholder)
}

fn escalation_posture(bundle: &workflow_core::ProjectBundle) -> FieldPosture {
    let mut saw_escalation = false;
    let mut saw_placeholder = false;
    let mut saw_configured = false;

    for value in bundle
        .workflows
        .iter()
        .filter_map(|workflow| workflow.definition.owner.escalation_contact.as_ref())
        .chain(
            bundle
                .skills
                .iter()
                .filter_map(|skill| skill.definition.owner.escalation_contact.as_ref()),
        )
        .map(ActorId::as_str)
    {
        saw_escalation = true;
        if is_placeholder_governance_value(value) {
            saw_placeholder = true;
        } else {
            saw_configured = true;
        }
    }

    classify_configured_placeholder(saw_escalation, saw_configured, saw_placeholder)
}

fn classify_configured_placeholder(
    saw_any: bool,
    saw_configured: bool,
    saw_placeholder: bool,
) -> FieldPosture {
    if !saw_any {
        FieldPosture::Missing
    } else if saw_configured && !saw_placeholder {
        FieldPosture::Configured
    } else {
        FieldPosture::Placeholder
    }
}

fn is_placeholder_governance_value(value: &str) -> bool {
    matches!(
        value,
        "local-maintainer" | "local-maintainers" | "workflow-os" | "workflow-os-maintainers"
    )
}

fn has_approval_posture(bundle: &workflow_core::ProjectBundle) -> bool {
    bundle
        .workflows
        .iter()
        .any(|workflow| !workflow.definition.approval_requirements.is_empty())
        || bundle.workflows.iter().any(|workflow| {
            workflow
                .definition
                .steps
                .iter()
                .any(|step| step.approval_policy.is_some())
        })
        || bundle.skills.iter().any(|skill| {
            matches!(
                skill.definition.approval_sensitivity,
                workflow_core::ApprovalSensitivity::Medium
                    | workflow_core::ApprovalSensitivity::High
            )
        })
}

fn has_policy_requirements(bundle: &workflow_core::ProjectBundle) -> bool {
    bundle.workflows.iter().any(|workflow| {
        !workflow.definition.approval_requirements.is_empty()
            || !workflow.definition.retry_policy_refs.is_empty()
            || !workflow.definition.escalation_policy_refs.is_empty()
            || workflow
                .definition
                .steps
                .iter()
                .any(|step| !step.policy_requirements.is_empty())
    })
}

fn has_audit_or_observability(bundle: &workflow_core::ProjectBundle) -> bool {
    bundle.workflows.iter().any(|workflow| {
        workflow.definition.audit_requirements.required
            || !workflow.definition.audit_requirements.events.is_empty()
            || !workflow
                .definition
                .observability_requirements
                .metrics
                .is_empty()
            || workflow.definition.observability_requirements.tracing
            || workflow
                .definition
                .observability_requirements
                .latency_tracking
    }) || bundle.skills.iter().any(|skill| {
        skill.definition.audit_requirements.required
            || !skill.definition.audit_requirements.events.is_empty()
            || !skill
                .definition
                .observability_requirements
                .metrics
                .is_empty()
            || skill.definition.observability_requirements.tracing
            || skill.definition.observability_requirements.latency_tracking
    })
}

fn has_external_adapter_requirements(bundle: &workflow_core::ProjectBundle) -> bool {
    bundle
        .skills
        .iter()
        .any(|skill| !skill.definition.adapter_requirements.is_empty())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SpecFieldCoverageCheck {
    items: Vec<SpecFieldCoverageItem>,
}

impl SpecFieldCoverageCheck {
    fn from_bundle(bundle: &workflow_core::ProjectBundle) -> Self {
        let mut items = project_spec_field_coverage_items().to_vec();

        if !bundle.workflows.is_empty() {
            items.extend(workflow_spec_field_coverage_items());
        }

        if !bundle.skills.is_empty() {
            items.extend(skill_spec_field_coverage_items());
        }

        if !bundle.policies.is_empty() {
            items.extend(policy_spec_field_coverage_items());
        }

        if !bundle.tests.is_empty() {
            items.extend(test_spec_field_coverage_items());
        }

        Self { items }
    }

    fn status_label(&self) -> &'static str {
        if self.count(SpecFieldCoverageCategory::Advisory) > 0
            || self.count(SpecFieldCoverageCategory::Deferred) > 0
        {
            "warnings"
        } else {
            "passed"
        }
    }

    fn count(&self, category: SpecFieldCoverageCategory) -> usize {
        self.items
            .iter()
            .filter(|item| item.category == category)
            .count()
    }
}

fn project_spec_field_coverage_items() -> [SpecFieldCoverageItem; 4] {
    [
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Project,
            "schema_version",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.project.schema_version_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Project,
            "project_identity",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.project.identity_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Project,
            "layout",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.project.layout_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Project,
            "config",
            SpecFieldCoverageCategory::Advisory,
            "advisory_no_value_output",
            "spec_field.project.config_advisory",
        ),
    ]
}

fn workflow_spec_field_coverage_items() -> [SpecFieldCoverageItem; 13] {
    [
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "identity",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.workflow.identity_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "owner",
            SpecFieldCoverageCategory::Disclosed,
            "disclosed_without_values",
            "spec_field.workflow.owner_disclosed",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "autonomy",
            SpecFieldCoverageCategory::Validated,
            "validated_and_disclosed",
            "spec_field.workflow.autonomy_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "triggers",
            SpecFieldCoverageCategory::Validated,
            "validated_deferred_execution",
            "spec_field.triggers.not_background_executed",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "state_model",
            SpecFieldCoverageCategory::Advisory,
            "advisory",
            "spec_field.workflow.state_model_advisory",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "steps",
            SpecFieldCoverageCategory::Enforced,
            "enforced_supported_local_paths",
            "spec_field.workflow.steps_enforced_supported_local_paths",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "branches",
            SpecFieldCoverageCategory::Validated,
            "validated_deferred_branching_runtime",
            "spec_field.workflow.branches_not_runtime_branching",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "mappings",
            SpecFieldCoverageCategory::Advisory,
            "advisory_no_value_output",
            "spec_field.workflow.mappings_advisory",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "policy_requirements",
            SpecFieldCoverageCategory::Enforced,
            "enforced_supported_local_paths",
            "spec_field.workflow.policy_requirements_enforced_supported_local_paths",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "approval_requirements",
            SpecFieldCoverageCategory::Enforced,
            "enforced_supported_local_paths",
            "spec_field.workflow.approval_requirements_enforced_supported_local_paths",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "retry_escalation",
            SpecFieldCoverageCategory::Enforced,
            "enforced_supported_local_paths",
            "spec_field.workflow.retry_escalation_enforced_supported_local_paths",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "timeout_cancellation",
            SpecFieldCoverageCategory::Validated,
            "validated_selected_cases",
            "spec_field.workflow.timeout_cancellation_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Workflow,
            "audit_observability",
            SpecFieldCoverageCategory::Disclosed,
            "disclosed_runtime_after_run",
            "spec_field.workflow.audit_observability_disclosed",
        ),
    ]
}

fn skill_spec_field_coverage_items() -> [SpecFieldCoverageItem; 5] {
    [
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Skill,
            "identity",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.skill.identity_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Skill,
            "contracts",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.skill.contracts_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Skill,
            "sensitivity_redaction",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.skill.sensitivity_redaction_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Skill,
            "capabilities_adapters",
            SpecFieldCoverageCategory::Disclosed,
            "validated_writes_deferred",
            "spec_field.skill.capabilities_adapters_writes_deferred",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Skill,
            "failure_evaluation",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.skill.failure_evaluation_validated",
        ),
    ]
}

fn policy_spec_field_coverage_items() -> [SpecFieldCoverageItem; 2] {
    [
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Policy,
            "identity_rules",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.policy.identity_rules_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Policy,
            "effects",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.policy.effects_validated",
        ),
    ]
}

fn test_spec_field_coverage_items() -> [SpecFieldCoverageItem; 2] {
    [
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Test,
            "identity_target",
            SpecFieldCoverageCategory::Validated,
            "validated",
            "spec_field.test.identity_target_validated",
        ),
        SpecFieldCoverageItem::new(
            SpecFieldCoverageSurface::Test,
            "assertions",
            SpecFieldCoverageCategory::Deferred,
            "validated_deferred_execution",
            "spec_field.tests.not_automatically_executed",
        ),
    ]
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SpecFieldCoverageSurface {
    Project,
    Workflow,
    Skill,
    Policy,
    Test,
}

impl SpecFieldCoverageSurface {
    fn label(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Workflow => "workflow",
            Self::Skill => "skill",
            Self::Policy => "policy",
            Self::Test => "test",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SpecFieldCoverageCategory {
    Enforced,
    Validated,
    Disclosed,
    Advisory,
    Deferred,
}

impl SpecFieldCoverageCategory {
    fn label(self) -> &'static str {
        match self {
            Self::Enforced => "enforced",
            Self::Validated => "validated",
            Self::Disclosed => "disclosed",
            Self::Advisory => "advisory",
            Self::Deferred => "deferred",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SpecFieldCoverageItem {
    surface: SpecFieldCoverageSurface,
    field: &'static str,
    category: SpecFieldCoverageCategory,
    posture: &'static str,
    code: &'static str,
}

impl SpecFieldCoverageItem {
    fn new(
        surface: SpecFieldCoverageSurface,
        field: &'static str,
        category: SpecFieldCoverageCategory,
        posture: &'static str,
        code: &'static str,
    ) -> Self {
        Self {
            surface,
            field,
            category,
            posture,
            code,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OwnershipEscalationCheck {
    issues: Vec<OwnershipEscalationIssue>,
}

impl OwnershipEscalationCheck {
    fn from_bundle(bundle: &workflow_core::ProjectBundle) -> Self {
        let mut issues = Vec::new();
        for (index, workflow) in bundle.workflows.iter().enumerate() {
            let ordinal = index + 1;
            let owner_posture = owner_metadata_posture(&workflow.definition.owner);
            let escalation_posture = escalation_metadata_posture(&workflow.definition.owner);
            push_owner_escalation_issues(
                &mut issues,
                OwnershipEscalationTargetKind::Workflow,
                ordinal,
                owner_posture,
                escalation_posture,
            );
            push_lifecycle_issue(
                &mut issues,
                OwnershipEscalationTargetKind::Workflow,
                ordinal,
                workflow.definition.owner.lifecycle_status,
            );
            if workflow_requires_responsible_context(&workflow.definition)
                && (owner_posture != FieldPosture::Configured
                    || escalation_posture != FieldPosture::Configured)
            {
                issues.push(OwnershipEscalationIssue::new(
                    OwnershipEscalationTargetKind::Workflow,
                    ordinal,
                    OwnershipEscalationIssueCode::AuthorityContextRequired,
                ));
            }
        }
        for (index, skill) in bundle.skills.iter().enumerate() {
            let ordinal = index + 1;
            let owner_posture = owner_metadata_posture(&skill.definition.owner);
            let escalation_posture = escalation_metadata_posture(&skill.definition.owner);
            push_owner_escalation_issues(
                &mut issues,
                OwnershipEscalationTargetKind::Skill,
                ordinal,
                owner_posture,
                escalation_posture,
            );
            push_lifecycle_issue(
                &mut issues,
                OwnershipEscalationTargetKind::Skill,
                ordinal,
                skill.definition.owner.lifecycle_status,
            );
            if skill_requires_responsible_context(&skill.definition)
                && (owner_posture != FieldPosture::Configured
                    || escalation_posture != FieldPosture::Configured)
            {
                issues.push(OwnershipEscalationIssue::new(
                    OwnershipEscalationTargetKind::Skill,
                    ordinal,
                    OwnershipEscalationIssueCode::AuthorityContextRequired,
                ));
            }
        }
        Self { issues }
    }

    fn status_label(&self) -> &'static str {
        if self.issues.is_empty() {
            "passed"
        } else {
            "warnings"
        }
    }

    fn count(&self, code: OwnershipEscalationIssueCode) -> usize {
        self.issues
            .iter()
            .filter(|issue| issue.code == code)
            .count()
    }

    fn lifecycle_warning_count(&self) -> usize {
        self.count(OwnershipEscalationIssueCode::LifecycleExperimental)
            + self.count(OwnershipEscalationIssueCode::LifecycleDeprecated)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OwnershipEscalationTargetKind {
    Workflow,
    Skill,
}

impl OwnershipEscalationTargetKind {
    fn label(self) -> &'static str {
        match self {
            Self::Workflow => "workflow",
            Self::Skill => "skill",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OwnershipEscalationIssueCode {
    MissingOwner,
    PlaceholderOwner,
    MissingEscalation,
    PlaceholderEscalation,
    LifecycleExperimental,
    LifecycleDeprecated,
    AuthorityContextRequired,
}

impl OwnershipEscalationIssueCode {
    fn label(self) -> &'static str {
        match self {
            Self::MissingOwner => "ownership.missing_owner",
            Self::PlaceholderOwner => "ownership.placeholder_owner",
            Self::MissingEscalation => "escalation.missing_contact",
            Self::PlaceholderEscalation => "escalation.placeholder_contact",
            Self::LifecycleExperimental => "lifecycle.experimental",
            Self::LifecycleDeprecated => "lifecycle.deprecated",
            Self::AuthorityContextRequired => "authority.owner_context_required",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct OwnershipEscalationIssue {
    target_kind: OwnershipEscalationTargetKind,
    target_ordinal: usize,
    code: OwnershipEscalationIssueCode,
}

impl OwnershipEscalationIssue {
    fn new(
        target_kind: OwnershipEscalationTargetKind,
        target_ordinal: usize,
        code: OwnershipEscalationIssueCode,
    ) -> Self {
        Self {
            target_kind,
            target_ordinal,
            code,
        }
    }
}

fn owner_metadata_posture(owner: &workflow_core::OwnershipMetadata) -> FieldPosture {
    let mut saw_owner = false;
    let mut saw_placeholder = false;
    let mut saw_configured = false;
    let values = [
        owner.owning_team.as_deref(),
        owner.maintainer.as_ref().map(ActorId::as_str),
    ];
    for value in values.into_iter().flatten() {
        saw_owner = true;
        if is_placeholder_governance_value(value) {
            saw_placeholder = true;
        } else {
            saw_configured = true;
        }
    }
    classify_configured_placeholder(saw_owner, saw_configured, saw_placeholder)
}

fn escalation_metadata_posture(owner: &workflow_core::OwnershipMetadata) -> FieldPosture {
    match owner.escalation_contact.as_ref().map(ActorId::as_str) {
        None => FieldPosture::Missing,
        Some(value) if is_placeholder_governance_value(value) => FieldPosture::Placeholder,
        Some(_) => FieldPosture::Configured,
    }
}

fn push_owner_escalation_issues(
    issues: &mut Vec<OwnershipEscalationIssue>,
    target_kind: OwnershipEscalationTargetKind,
    target_ordinal: usize,
    owner_posture: FieldPosture,
    escalation_posture: FieldPosture,
) {
    match owner_posture {
        FieldPosture::Missing => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::MissingOwner,
        )),
        FieldPosture::Placeholder => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::PlaceholderOwner,
        )),
        _ => {}
    }
    match escalation_posture {
        FieldPosture::Missing => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::MissingEscalation,
        )),
        FieldPosture::Placeholder => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::PlaceholderEscalation,
        )),
        _ => {}
    }
}

fn push_lifecycle_issue(
    issues: &mut Vec<OwnershipEscalationIssue>,
    target_kind: OwnershipEscalationTargetKind,
    target_ordinal: usize,
    lifecycle_status: workflow_core::LifecycleStatus,
) {
    match lifecycle_status {
        workflow_core::LifecycleStatus::Experimental => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::LifecycleExperimental,
        )),
        workflow_core::LifecycleStatus::Deprecated => issues.push(OwnershipEscalationIssue::new(
            target_kind,
            target_ordinal,
            OwnershipEscalationIssueCode::LifecycleDeprecated,
        )),
        workflow_core::LifecycleStatus::Stable => {}
    }
}

fn workflow_requires_responsible_context(definition: &workflow_core::WorkflowDefinition) -> bool {
    !definition.approval_requirements.is_empty()
        || !definition.escalation_policy_refs.is_empty()
        || definition
            .steps
            .iter()
            .any(|step| step.approval_policy.is_some())
}

fn skill_requires_responsible_context(definition: &workflow_core::SkillDefinition) -> bool {
    !definition.adapter_requirements.is_empty()
        || matches!(
            definition.approval_sensitivity,
            workflow_core::ApprovalSensitivity::Medium | workflow_core::ApprovalSensitivity::High
        )
}

fn first_run_sections(scaffold_present: bool) -> Result<Vec<WorkReportSection>, WorkflowOsError> {
    let scaffold_summary = if scaffold_present {
        "First-run governance scaffold was detected and validated; no workflow run was executed."
    } else {
        "A valid Workflow OS project was detected; first-run governance scaffold was not detected."
    };
    let definitions = [
        (WorkReportSectionKind::WorkPerformed, scaffold_summary),
        (
            WorkReportSectionKind::EvidenceConsidered,
            "Evidence is not available yet; first-run mode did not execute adapters, checks, or provider reads.",
        ),
        (
            WorkReportSectionKind::DecisionsMade,
            "No runtime decisions were made; recommended workflow candidates are review-only.",
        ),
        (
            WorkReportSectionKind::PolicyGatesEvaluated,
            "Project validation passed; no runtime policy gate was evaluated.",
        ),
        (
            WorkReportSectionKind::Approvals,
            "No approval was requested, granted, denied, or recorded by first-run mode.",
        ),
        (
            WorkReportSectionKind::ValidationAndQualityChecks,
            "Static Workflow OS project validation passed; local commands and external checks were skipped.",
        ),
        (
            WorkReportSectionKind::SideEffects,
            "Side effects are none, skipped, and unsupported in first-run mode.",
        ),
        (
            WorkReportSectionKind::IncompleteOrDeferredWork,
            "Command execution, provider reads, evidence capture, workflow execution, and report artifacts are deferred.",
        ),
        (
            WorkReportSectionKind::KnownLimitations,
            "This is a report-ready context, not a terminal WorkReport from a completed workflow run.",
        ),
        (
            WorkReportSectionKind::Risks,
            "Review-only recommendations may be incomplete until real project evidence and checks are supplied.",
        ),
        (
            WorkReportSectionKind::OperatorHandoffNotes,
            "Next step is to review the scaffold, then run the governed workflow explicitly if desired.",
        ),
    ];
    definitions
        .into_iter()
        .map(|(kind, summary)| WorkReportSection::new(kind, Some(summary.to_owned()), Vec::new()))
        .collect()
}

fn first_run_incomplete_work() -> Result<Vec<WorkReportIncompleteWorkDisclosure>, WorkflowOsError> {
    Ok(vec![
        WorkReportIncompleteWorkDisclosure::new(
            "No workflow run was started and no runtime events were appended.",
            Vec::new(),
        )?,
        WorkReportIncompleteWorkDisclosure::new(
            "No repository commands, tests, provider reads, or local check handlers were executed.",
            Vec::new(),
        )?,
        WorkReportIncompleteWorkDisclosure::new(
            "No WorkReport artifact was written; report artifact generation remains separately scoped.",
            Vec::new(),
        )?,
    ])
}

fn first_run_known_limitations() -> Result<Vec<WorkReportKnownLimitation>, WorkflowOsError> {
    Ok(vec![
        WorkReportKnownLimitation::new(
            "First-run mode validates the Workflow OS project envelope but does not inspect raw repository contents.",
            Vec::new(),
        )?,
        WorkReportKnownLimitation::new(
            "Workflow recommendations are bounded operator hints, not automatically registered workflows.",
            Vec::new(),
        )?,
    ])
}

fn first_run_risks() -> Result<Vec<WorkReportRisk>, WorkflowOsError> {
    Ok(vec![
        WorkReportRisk::new(
            "A scaffold can be mistaken for executed governance unless operators review the explicit skipped sections.",
            Vec::new(),
        )?,
        WorkReportRisk::new(
            "Real evidence, local checks, and approvals are still required before relying on governed outcomes.",
            Vec::new(),
        )?,
    ])
}

fn first_run_handoff_notes() -> Result<Vec<WorkReportHandoffNote>, WorkflowOsError> {
    Ok(vec![
        WorkReportHandoffNote::new(
            "Review AGENTS.md and .workflow-os/agent-harness-prompt.md with the agent or maintainer.",
            Vec::new(),
        )?,
        WorkReportHandoffNote::new(
            "When ready, run `workflow-os --mock-all-local-skills run local/first-run-governance` explicitly.",
            Vec::new(),
        )?,
    ])
}

fn first_run_recommendations(repo_metadata: &SafeRepoMetadata) -> Vec<&'static str> {
    let mut recommendations = vec![
        "formalize a repo implementation workflow with evidence and final report obligations",
        "formalize a PR review workflow before merge-sensitive changes",
        "formalize a release readiness workflow before public release or package publishing",
    ];
    if repo_metadata.typescript_detected() {
        recommendations.push(
            "review TypeScript package metadata and decide required build, test, lint, and typecheck obligations",
        );
    } else if repo_metadata.npm_package_present() {
        recommendations
            .push("review package metadata and decide required package validation obligations");
    }
    if repo_metadata.rust_detected() {
        recommendations.push(
            "review Rust metadata and decide required fmt, clippy, test, and release obligations",
        );
    }
    if repo_metadata.python_detected() {
        recommendations.push(
            "review Python metadata and decide required test, lint, typecheck, and packaging obligations",
        );
    }
    if repo_metadata.go_detected() {
        recommendations.push(
            "review Go metadata and decide required test, vet, build, and module obligations",
        );
    }
    if repo_metadata.github_actions_detected() {
        recommendations
            .push("review GitHub Actions workflow presence and decide CI evidence obligations");
    }
    recommendations
}

fn first_run_recommendation_next_actions(
    recommendations: &[WorkflowDiscoveryRecommendation],
) -> Vec<&'static str> {
    let mut actions =
        vec!["review_only: recommendations are not active workflows until authored and reviewed"];
    if recommendation_present(recommendations, "first_run.assign_ownership") {
        actions.push("start_with: first_run.assign_ownership");
    }
    if let Some(workflow_id) = first_present_recommendation(
        recommendations,
        &[
            "first_run.typescript_implementation",
            "first_run.rust_implementation",
            "first_run.python_implementation",
            "first_run.go_implementation",
            "first_run.repo_implementation",
        ],
    ) {
        actions.push(match workflow_id {
            "first_run.typescript_implementation" => {
                "workflow_candidate: first_run.typescript_implementation"
            }
            "first_run.rust_implementation" => "workflow_candidate: first_run.rust_implementation",
            "first_run.python_implementation" => {
                "workflow_candidate: first_run.python_implementation"
            }
            "first_run.go_implementation" => "workflow_candidate: first_run.go_implementation",
            _ => "workflow_candidate: first_run.repo_implementation",
        });
    }
    if let Some(validation_id) = first_present_recommendation(
        recommendations,
        &[
            "first_run.package_validation_obligations",
            "first_run.rust_validation_obligations",
            "first_run.python_validation_obligations",
            "first_run.go_validation_obligations",
            "first_run.github_actions_ci_evidence",
            "first_run.evidence_check_requirements",
        ],
    ) {
        actions.push(match validation_id {
            "first_run.package_validation_obligations" => {
                "validation_candidate: first_run.package_validation_obligations"
            }
            "first_run.rust_validation_obligations" => {
                "validation_candidate: first_run.rust_validation_obligations"
            }
            "first_run.python_validation_obligations" => {
                "validation_candidate: first_run.python_validation_obligations"
            }
            "first_run.go_validation_obligations" => {
                "validation_candidate: first_run.go_validation_obligations"
            }
            "first_run.github_actions_ci_evidence" => {
                "validation_candidate: first_run.github_actions_ci_evidence"
            }
            _ => "validation_candidate: first_run.evidence_check_requirements",
        });
    }
    if recommendation_present(recommendations, "first_run.side_effect_posture") {
        actions.push("safety_candidate: first_run.side_effect_posture");
    }
    if recommendation_present(recommendations, "first_run.report_handoff_obligations") {
        actions.push("closure_candidate: first_run.report_handoff_obligations");
    }
    actions
}

fn recommendation_present(
    recommendations: &[WorkflowDiscoveryRecommendation],
    id: &'static str,
) -> bool {
    recommendations
        .iter()
        .any(|recommendation| recommendation.id == id)
}

fn first_present_recommendation(
    recommendations: &[WorkflowDiscoveryRecommendation],
    ordered_ids: &[&'static str],
) -> Option<&'static str> {
    ordered_ids
        .iter()
        .copied()
        .find(|id| recommendation_present(recommendations, id))
}

fn first_run_authoring_command_guidance(
    recommendations: &[WorkflowDiscoveryRecommendation],
) -> Option<&WorkflowDiscoveryRecommendation> {
    let selected_id = first_present_recommendation(
        recommendations,
        &[
            "first_run.typescript_implementation",
            "first_run.rust_implementation",
            "first_run.python_implementation",
            "first_run.go_implementation",
            "first_run.repo_implementation",
            "first_run.package_validation_obligations",
            "first_run.rust_validation_obligations",
            "first_run.python_validation_obligations",
            "first_run.go_validation_obligations",
            "first_run.github_actions_ci_evidence",
            "first_run.assign_ownership",
            "first_run.report_handoff_obligations",
        ],
    )?;
    recommendations
        .iter()
        .find(|recommendation| recommendation.id == selected_id)
}

fn first_run_workflow_discovery_recommendations(
    governance_posture: &GovernanceFieldPosture,
    ownership_escalation_check: &OwnershipEscalationCheck,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
    repo_metadata: &SafeRepoMetadata,
) -> Vec<WorkflowDiscoveryRecommendation> {
    let mut recommendations =
        workflow_discovery_create_workflow_recommendations(spec_field_coverage_check);
    recommendations.extend(workflow_discovery_metadata_recommendations(
        repo_metadata,
        spec_field_coverage_check,
    ));
    recommendations.extend(workflow_discovery_assign_ownership_recommendation(
        ownership_escalation_check,
        spec_field_coverage_check,
    ));
    recommendations.extend(workflow_discovery_evidence_check_recommendation(
        governance_posture,
        spec_field_coverage_check,
    ));
    recommendations.push(workflow_discovery_side_effect_recommendation(
        governance_posture,
        spec_field_coverage_check,
    ));
    recommendations.push(workflow_discovery_report_handoff_recommendation(
        spec_field_coverage_check,
    ));
    recommendations
}

fn workflow_discovery_metadata_recommendations(
    repo_metadata: &SafeRepoMetadata,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> Vec<WorkflowDiscoveryRecommendation> {
    let mut recommendations = Vec::new();
    let package_metadata = repo_metadata.package_json.as_ref();
    if repo_metadata.typescript_detected() {
        recommendations.push(workflow_discovery_metadata_recommendation(
            "first_run.typescript_implementation",
            WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            "typescript_implementation_workflow",
            &[
                "repo_metadata.package_json_present",
                "repo_metadata.typescript_detected",
            ],
            metadata_implementation_coverage_codes(),
            spec_field_coverage_check,
        ));
    }
    if package_metadata.is_some_and(|metadata| {
        metadata.has_script("test")
            || metadata.has_script("build")
            || metadata.has_script("lint")
            || metadata.has_script("typecheck")
    }) {
        recommendations.push(workflow_discovery_metadata_recommendation(
            "first_run.package_validation_obligations",
            WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements,
            "add_package_validation_obligations",
            &[
                "repo_metadata.package_json_present",
                "repo_metadata.common_scripts_detected",
            ],
            metadata_validation_coverage_codes(),
            spec_field_coverage_check,
        ));
    }
    if repo_metadata.rust_detected() {
        recommendations.extend(workflow_discovery_ecosystem_pair(
            "first_run.rust_implementation",
            "rust_implementation_workflow",
            "first_run.rust_validation_obligations",
            "add_rust_validation_obligations",
            "repo_metadata.cargo_toml_present",
            spec_field_coverage_check,
        ));
    }
    if repo_metadata.python_detected() {
        recommendations.extend(workflow_discovery_ecosystem_pair(
            "first_run.python_implementation",
            "python_implementation_workflow",
            "first_run.python_validation_obligations",
            "add_python_validation_obligations",
            "repo_metadata.pyproject_toml_present",
            spec_field_coverage_check,
        ));
    }
    if repo_metadata.go_detected() {
        recommendations.extend(workflow_discovery_ecosystem_pair(
            "first_run.go_implementation",
            "go_implementation_workflow",
            "first_run.go_validation_obligations",
            "add_go_validation_obligations",
            "repo_metadata.go_mod_present",
            spec_field_coverage_check,
        ));
    }
    if repo_metadata.github_actions_detected() {
        recommendations.push(workflow_discovery_metadata_recommendation(
            "first_run.github_actions_ci_evidence",
            WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements,
            "add_github_actions_ci_evidence_obligations",
            &["repo_metadata.github_actions_present"],
            &[
                "spec_field.workflow.audit_observability_disclosed",
                "spec_field.tests.not_automatically_executed",
            ],
            spec_field_coverage_check,
        ));
    }
    recommendations
}

fn workflow_discovery_ecosystem_pair(
    implementation_id: &'static str,
    implementation_summary: &'static str,
    validation_id: &'static str,
    validation_summary: &'static str,
    rationale_code: &'static str,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> [WorkflowDiscoveryRecommendation; 2] {
    [
        workflow_discovery_metadata_recommendation(
            implementation_id,
            WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            implementation_summary,
            &[rationale_code],
            metadata_implementation_coverage_codes(),
            spec_field_coverage_check,
        ),
        workflow_discovery_metadata_recommendation(
            validation_id,
            WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements,
            validation_summary,
            &[rationale_code],
            metadata_validation_coverage_codes(),
            spec_field_coverage_check,
        ),
    ]
}

fn workflow_discovery_metadata_recommendation(
    id: &'static str,
    kind: WorkflowDiscoveryRecommendationKind,
    summary: &'static str,
    rationale_codes: &[&'static str],
    coverage_candidates: &[&'static str],
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> WorkflowDiscoveryRecommendation {
    WorkflowDiscoveryRecommendation {
        id,
        kind,
        target: WorkflowDiscoveryRecommendationTarget::project(),
        status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
        summary,
        rationale_codes: rationale_codes.to_vec(),
        coverage_codes: matching_coverage_codes(spec_field_coverage_check, coverage_candidates),
        ownership_issue_codes: Vec::new(),
        next_action: workflow_discovery_next_action(kind),
    }
}

fn workflow_discovery_next_action(kind: WorkflowDiscoveryRecommendationKind) -> &'static str {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => "review_and_author_workflow_spec",
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            "replace_placeholder_owner_and_escalation"
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            "define_evidence_and_validation_obligations"
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            "define_side_effect_posture_before_writes"
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            "define_report_and_handoff_obligations"
        }
    }
}

fn metadata_implementation_coverage_codes() -> &'static [&'static str] {
    &[
        "spec_field.workflow.steps_enforced_supported_local_paths",
        "spec_field.tests.not_automatically_executed",
    ]
}

fn metadata_validation_coverage_codes() -> &'static [&'static str] {
    &[
        "spec_field.test.identity_target_validated",
        "spec_field.tests.not_automatically_executed",
    ]
}

fn workflow_discovery_create_workflow_recommendations(
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> Vec<WorkflowDiscoveryRecommendation> {
    vec![
        WorkflowDiscoveryRecommendation {
            id: FIRST_RUN_REPO_IMPLEMENTATION_RECOMMENDATION_ID,
            kind: WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            target: WorkflowDiscoveryRecommendationTarget::project(),
            status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
            summary: "repo_implementation_workflow",
            rationale_codes: vec![
                "first_run.report_ready_context",
                "governed_work_pattern.implementation_boundary",
            ],
            coverage_codes: matching_coverage_codes(
                spec_field_coverage_check,
                &[
                    "spec_field.workflow.steps_enforced_supported_local_paths",
                    "spec_field.workflow.policy_requirements_enforced_supported_local_paths",
                    "spec_field.workflow.audit_observability_disclosed",
                ],
            ),
            ownership_issue_codes: Vec::new(),
            next_action: workflow_discovery_next_action(
                WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            ),
        },
        WorkflowDiscoveryRecommendation {
            id: "first_run.pr_review",
            kind: WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            target: WorkflowDiscoveryRecommendationTarget::project(),
            status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
            summary: "pr_review_workflow",
            rationale_codes: vec![
                "first_run.merge_sensitive_work",
                "governed_work_pattern.review_boundary",
            ],
            coverage_codes: matching_coverage_codes(
                spec_field_coverage_check,
                &[
                    "spec_field.workflow.approval_requirements_enforced_supported_local_paths",
                    "spec_field.workflow.audit_observability_disclosed",
                ],
            ),
            ownership_issue_codes: Vec::new(),
            next_action: workflow_discovery_next_action(
                WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            ),
        },
        WorkflowDiscoveryRecommendation {
            id: "first_run.release_readiness",
            kind: WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            target: WorkflowDiscoveryRecommendationTarget::project(),
            status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
            summary: "release_readiness_workflow",
            rationale_codes: vec![
                "first_run.release_sensitive_work",
                "governed_work_pattern.report_closure",
            ],
            coverage_codes: matching_coverage_codes(
                spec_field_coverage_check,
                &[
                    "spec_field.test.identity_target_validated",
                    "spec_field.tests.not_automatically_executed",
                    "spec_field.workflow.audit_observability_disclosed",
                ],
            ),
            ownership_issue_codes: Vec::new(),
            next_action: workflow_discovery_next_action(
                WorkflowDiscoveryRecommendationKind::CreateWorkflow,
            ),
        },
    ]
}

fn workflow_discovery_assign_ownership_recommendation(
    ownership_escalation_check: &OwnershipEscalationCheck,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> Option<WorkflowDiscoveryRecommendation> {
    if ownership_escalation_check.issues.is_empty() {
        return None;
    }
    Some(WorkflowDiscoveryRecommendation {
        id: "first_run.assign_ownership",
        kind: WorkflowDiscoveryRecommendationKind::AssignOwnership,
        target: WorkflowDiscoveryRecommendationTarget::project(),
        status: WorkflowDiscoveryRecommendationStatus::NeedsHumanReview,
        summary: "assign_workflow_stewardship",
        rationale_codes: vec!["ownership_escalation.warnings_present"],
        coverage_codes: matching_coverage_codes(
            spec_field_coverage_check,
            &[
                "spec_field.workflow.owner_disclosed",
                "spec_field.skill.identity_validated",
            ],
        ),
        ownership_issue_codes: unique_ownership_issue_codes(ownership_escalation_check),
        next_action: workflow_discovery_next_action(
            WorkflowDiscoveryRecommendationKind::AssignOwnership,
        ),
    })
}

fn workflow_discovery_evidence_check_recommendation(
    governance_posture: &GovernanceFieldPosture,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> Option<WorkflowDiscoveryRecommendation> {
    if governance_posture.evidence != FieldPosture::NotAvailable
        && governance_posture.checks != FieldPosture::Skipped
    {
        return None;
    }
    Some(WorkflowDiscoveryRecommendation {
        id: "first_run.evidence_check_requirements",
        kind: WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements,
        target: WorkflowDiscoveryRecommendationTarget::project(),
        status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
        summary: "add_evidence_and_check_obligations",
        rationale_codes: vec!["field_evidence.not_available", "field_checks.skipped"],
        coverage_codes: matching_coverage_codes(
            spec_field_coverage_check,
            &[
                "spec_field.project.config_advisory",
                "spec_field.test.identity_target_validated",
                "spec_field.tests.not_automatically_executed",
            ],
        ),
        ownership_issue_codes: Vec::new(),
        next_action: workflow_discovery_next_action(
            WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements,
        ),
    })
}

fn workflow_discovery_side_effect_recommendation(
    governance_posture: &GovernanceFieldPosture,
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> WorkflowDiscoveryRecommendation {
    let rationale = match governance_posture.side_effects {
        FieldPosture::DeclaredUnsupported => "field_side_effects.declared_unsupported",
        _ => "field_side_effects.none_skipped_unsupported",
    };
    WorkflowDiscoveryRecommendation {
        id: "first_run.side_effect_posture",
        kind: WorkflowDiscoveryRecommendationKind::AddSideEffectPosture,
        target: WorkflowDiscoveryRecommendationTarget::project(),
        status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
        summary: "add_side_effect_disclosure",
        rationale_codes: vec![rationale],
        coverage_codes: matching_coverage_codes(
            spec_field_coverage_check,
            &["spec_field.skill.capabilities_adapters_writes_deferred"],
        ),
        ownership_issue_codes: Vec::new(),
        next_action: workflow_discovery_next_action(
            WorkflowDiscoveryRecommendationKind::AddSideEffectPosture,
        ),
    }
}

fn workflow_discovery_report_handoff_recommendation(
    spec_field_coverage_check: &SpecFieldCoverageCheck,
) -> WorkflowDiscoveryRecommendation {
    WorkflowDiscoveryRecommendation {
        id: "first_run.report_handoff_obligations",
        kind: WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations,
        target: WorkflowDiscoveryRecommendationTarget::project(),
        status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
        summary: "add_report_and_handoff_obligations",
        rationale_codes: vec!["first_run.report_ready_context"],
        coverage_codes: matching_coverage_codes(
            spec_field_coverage_check,
            &[
                "spec_field.workflow.audit_observability_disclosed",
                "spec_field.workflow.mappings_advisory",
            ],
        ),
        ownership_issue_codes: Vec::new(),
        next_action: workflow_discovery_next_action(
            WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations,
        ),
    }
}

fn matching_coverage_codes(
    spec_field_coverage_check: &SpecFieldCoverageCheck,
    codes: &[&'static str],
) -> Vec<&'static str> {
    codes
        .iter()
        .copied()
        .filter(|code| {
            spec_field_coverage_check
                .items
                .iter()
                .any(|item| item.code == *code)
        })
        .collect()
}

fn unique_ownership_issue_codes(
    ownership_escalation_check: &OwnershipEscalationCheck,
) -> Vec<&'static str> {
    ownership_escalation_check
        .issues
        .iter()
        .map(|issue| issue.code.label())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

const FIRST_RUN_PROFILE_SCOPE: &str = "first_run_analysis_only";
const FIRST_RUN_PROJECT_VALIDATION_SCOPE: &str = "eligible_governed_project_validation_only";
const FIRST_RUN_REPOSITORY_ENFORCEMENT: &str = "not_established_by_this_inspection";

fn first_run_project_validation_posture(context: &FirstRunReportReadyContext) -> &'static str {
    if context.authoritative_execution.is_some() {
        "configured_not_run"
    } else {
        "not_configured"
    }
}

fn print_first_run_text(context: &FirstRunReportReadyContext, verbose: bool) {
    println!("Workflow OS first-run summary");
    println!("status: ready_for_review");
    println!("what_happened: validated a bounded governance envelope without starting a run");
    println!(
        "what_was_not_done: no workflow run, runtime state, artifacts, local checks, or external writes were created"
    );
    println!(
        "project_validation_path: {}",
        first_run_project_validation_posture(context)
    );
    println!("what_matters_now:");
    println!("  - review the governance findings before treating the repo as configured");
    if context.repo_metadata.typescript_detected() {
        println!("  - detected TypeScript/package metadata can guide implementation and validation workflows");
    } else if context.repo_metadata.npm_package_present() {
        println!("  - detected package metadata can guide validation obligations");
    } else if context.repo_metadata.rust_detected() {
        println!("  - detected Rust metadata can guide implementation and validation workflows");
    } else if context.repo_metadata.python_detected() {
        println!("  - detected Python metadata can guide implementation and validation workflows");
    } else if context.repo_metadata.go_detected() {
        println!("  - detected Go metadata can guide implementation and validation workflows");
    } else if context.repo_metadata.github_actions_detected() {
        println!("  - detected GitHub Actions metadata can guide CI evidence obligations");
    } else {
        println!("  - assign ownership, escalation, evidence, and validation obligations");
    }
    println!("  - the mock first-run workflow is optional and demonstrates approval/audit mechanics only");
    print_first_run_report_guidance("recommended_next_action");
    print_recommendation_next_actions(&context.recommendation_next_actions);
    print_authoring_command_guidance(&context.workflow_discovery_recommendations);
    println!("optional_approval_audit_demo: workflow-os --mock-all-local-skills run local/first-run-governance");
    println!(
        "optional_demo_note: mock skill run demonstrates approval and event history; it is not additional repository analysis"
    );
    println!("detail: run `workflow-os first-run --verbose` for the full posture matrix");
    if verbose {
        println!();
        print_first_run_verbose_text(context);
    }
}

fn print_first_run_verbose_text(context: &FirstRunReportReadyContext) {
    println!();
    println!("Detailed posture:");
    println!("first_run_report_ready: true");
    println!("mode: report_ready_context");
    println!("validation: passed");
    println!("scaffold: {}", presence_label(context.scaffold_present));
    println!("git_repository: {}", presence_label(context.git_present));
    println!(
        "spec_counts: workflows={} skills={} policies={} tests={}",
        context.workflow_count, context.skill_count, context.policy_count, context.test_count
    );
    print_safe_repo_metadata(&context.repo_metadata);
    println!("sections: {}", context.sections.len());
    for section in &context.sections {
        println!("section: {}", section_kind_label(section.kind()));
    }
    println!(
        "incomplete_work_disclosures: {}",
        context.incomplete_work.len()
    );
    println!("known_limitations: {}", context.known_limitations.len());
    println!("risks: {}", context.risks.len());
    println!("handoff_notes: {}", context.handoff_notes.len());
    println!("evidence: not_available");
    println!("checks: skipped");
    println!("side_effects: none_skipped_unsupported");
    println!(
        "governance_profile: {}",
        context.governance_posture.profile.profile_label()
    );
    println!(
        "profile_posture: {}",
        context.governance_posture.profile.posture_label()
    );
    println!("profile_posture_scope: {FIRST_RUN_PROFILE_SCOPE}");
    println!("repository_enforcement: {FIRST_RUN_REPOSITORY_ENFORCEMENT}");
    match context.authoritative_execution {
        Some(configuration) => {
            println!("authoritative_execution: configured_for_eligible_runs");
            println!("authoritative_execution_scope: {FIRST_RUN_PROJECT_VALIDATION_SCOPE}");
            println!(
                "authoritative_execution_profile: {}",
                configuration.profile().label()
            );
            println!("authoritative_execution_local_check_profile: workflow_os_project_validation");
        }
        None => {
            println!("authoritative_execution: not_declared");
        }
    }
    print_first_run_proportional_governance_assessments(
        &context.proportional_governance_assessments,
    );
    println!(
        "ownership: {}",
        context.governance_posture.ownership.label()
    );
    println!(
        "escalation: {}",
        context.governance_posture.escalation.label()
    );
    println!(
        "approvals: {}",
        context.governance_posture.approvals.label()
    );
    println!(
        "policy_gates: {}",
        context.governance_posture.policy_gates.label()
    );
    println!(
        "field_evidence: {}",
        context.governance_posture.evidence.label()
    );
    println!(
        "field_checks: {}",
        context.governance_posture.checks.label()
    );
    println!(
        "field_side_effects: {}",
        context.governance_posture.side_effects.label()
    );
    println!(
        "audit_observability: {}",
        context.governance_posture.audit_observability.label()
    );
    println!("deferred_fields:");
    for field in context.governance_posture.deferred_fields {
        println!("  - {field}");
    }
    print_ownership_escalation_check(&context.ownership_escalation_check);
    print_spec_field_coverage_check(&context.spec_field_coverage_check);
    print_workflow_discovery_recommendations(&context.workflow_discovery_recommendations);
    print_recommendation_next_actions(&context.recommendation_next_actions);
    println!("recommendations:");
    for recommendation in &context.recommendations {
        println!("  - {recommendation}");
    }
    print_first_run_report_guidance("next_step");
}

fn print_first_run_proportional_governance_assessments(
    assessments: &[FirstRunProportionalGovernanceAssessment],
) {
    println!("proportional_governance_assessments: {}", assessments.len());
    println!("proportional_governance_posture: review_only_assessed_not_enforced_not_persisted");
    for assessment in assessments {
        let unknown_facts = assessment
            .unknown_facts
            .iter()
            .map(|fact| governance_unknown_fact_label(*fact))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "proportional_governance_assessment: workflow={} step={} execution={} disclosure={} completeness={} unknown_facts=[{}] algorithm={} input_fingerprint={}",
            assessment.workflow_id,
            assessment.step_id,
            governance_execution_label(assessment.execution),
            governance_disclosure_label(assessment.disclosure),
            governance_completeness_label(assessment.completeness),
            unknown_facts,
            assessment.algorithm,
            assessment.input_fingerprint
        );
    }
}

const fn governance_execution_label(value: GovernanceExecutionDisposition) -> &'static str {
    match value {
        GovernanceExecutionDisposition::Proceed => "proceed",
        GovernanceExecutionDisposition::RequireApproval => "require_approval",
        GovernanceExecutionDisposition::Denied => "denied",
    }
}

const fn governance_disclosure_label(value: GovernanceDisclosureRequirement) -> &'static str {
    match value {
        GovernanceDisclosureRequirement::Quiet => "quiet",
        GovernanceDisclosureRequirement::Visible => "visible",
    }
}

const fn governance_completeness_label(value: GovernanceAssessmentCompleteness) -> &'static str {
    match value {
        GovernanceAssessmentCompleteness::Complete => "complete",
        GovernanceAssessmentCompleteness::Incomplete => "incomplete",
    }
}

const fn governance_unknown_fact_label(value: GovernanceAssessmentUnknownFact) -> &'static str {
    match value {
        GovernanceAssessmentUnknownFact::ActionClass => "action_class",
        GovernanceAssessmentUnknownFact::Authority => "authority",
        GovernanceAssessmentUnknownFact::EvidenceAndChecks => "evidence_and_checks",
        GovernanceAssessmentUnknownFact::Sensitivity => "sensitivity",
        GovernanceAssessmentUnknownFact::SideEffect => "side_effect",
    }
}

fn print_recommendation_next_actions(actions: &[&'static str]) {
    println!("recommendation_next_actions:");
    for action in actions {
        println!("  - {action}");
    }
}

fn print_authoring_command_guidance(recommendations: &[WorkflowDiscoveryRecommendation]) {
    let Some(recommendation) = first_run_authoring_command_guidance(recommendations) else {
        return;
    };
    println!("authoring_command_guidance:");
    println!(
        "  - inspect_recommendation: workflow-os first-run --recommendation {}",
        recommendation.id
    );
    if recommendation.kind == WorkflowDiscoveryRecommendationKind::CreateWorkflow {
        println!(
            "  - preview_authoring: workflow-os author workflow --from-recommendation {} --dry-run",
            recommendation.id
        );
    }
    println!("  - posture: review_only_non_mutating");
    println!("  - help: workflow-os help operator");
}

fn print_suggested_inactive_draft_commands(recommendation: &WorkflowDiscoveryRecommendation) {
    let Some(stem) = recommendation.id.strip_prefix("first_run.") else {
        return;
    };
    let output = format!("workflows/drafts/{}.workflow.yml", stem.replace('_', "-"));
    if validate_author_workflow_output_path(Path::new(&output)).is_err() {
        return;
    }
    println!(
        "preview_draft_command: workflow-os author workflow --from-recommendation {} --output {output} --dry-run",
        recommendation.id
    );
    print_inactive_draft_write_command(recommendation, Path::new(&output));
    println!("draft_write_boundary: explicit_inactive_file_only_no_overwrite");
}

fn print_inactive_draft_write_command(
    recommendation: &WorkflowDiscoveryRecommendation,
    output: &Path,
) {
    println!(
        "explicit_draft_write_command: workflow-os author workflow --from-recommendation {} --output {}",
        recommendation.id,
        output.display()
    );
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GovernedWorkflowDraftProposal {
    source_recommendation_id: &'static str,
    status: &'static str,
    proposed_lifecycle_status: &'static str,
    proposal_kind: &'static str,
    proposed_purpose_code: &'static str,
    required_authoring_decisions: Vec<&'static str>,
    validation_expectations: Vec<&'static str>,
    missing_required_fields: Vec<&'static str>,
    non_goals: Vec<&'static str>,
    privacy_boundary: &'static str,
}

fn governed_workflow_draft_proposal_from_recommendation(
    recommendation: &WorkflowDiscoveryRecommendation,
) -> Result<GovernedWorkflowDraftProposal, WorkflowOsError> {
    validate_authoring_recommendation_id(recommendation.id)?;
    Ok(GovernedWorkflowDraftProposal {
        source_recommendation_id: recommendation.id,
        status: "inactive_review_required",
        proposed_lifecycle_status: "draft",
        proposal_kind: draft_proposal_kind(recommendation.kind),
        proposed_purpose_code: recommendation.summary,
        required_authoring_decisions: draft_required_authoring_decisions(recommendation.kind),
        validation_expectations: draft_validation_expectations(recommendation.kind),
        missing_required_fields: draft_missing_required_fields(recommendation.kind),
        non_goals: draft_non_goals(recommendation.kind),
        privacy_boundary: "bounded_codes_only_no_raw_payloads",
    })
}

fn validate_authoring_recommendation_id(value: &str) -> Result<(), WorkflowOsError> {
    if value.is_empty() || value.len() > 96 {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.unsafe_payload_rejected",
            "recommendation cannot be used for governed workflow draft authoring",
        ));
    }
    if !value.starts_with("first_run.")
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        || looks_secret_like(value)
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.unsafe_payload_rejected",
            "recommendation cannot be used for governed workflow draft authoring",
        ));
    }
    Ok(())
}

fn draft_proposal_kind(kind: WorkflowDiscoveryRecommendationKind) -> &'static str {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => "workflow_draft_proposal",
        WorkflowDiscoveryRecommendationKind::AssignOwnership => "ownership_update_proposal",
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            "evidence_check_obligation_proposal"
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => "side_effect_posture_proposal",
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            "report_handoff_obligation_proposal"
        }
    }
}

fn draft_required_authoring_decisions(
    kind: WorkflowDiscoveryRecommendationKind,
) -> Vec<&'static str> {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => vec![
            "choose_workflow_id",
            "assign_owner",
            "assign_escalation_contact",
            "define_step_boundaries",
            "define_policy_gates",
            "define_evidence_and_check_obligations",
            "define_side_effect_posture",
            "define_report_handoff_posture",
        ],
        WorkflowDiscoveryRecommendationKind::AssignOwnership => vec![
            "assign_owner",
            "assign_escalation_contact",
            "define_authority_context",
            "review_local_vs_enterprise_stewardship",
        ],
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => vec![
            "define_validation_obligations",
            "define_evidence_references",
            "define_check_failure_semantics",
            "review_command_execution_boundary",
        ],
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => vec![
            "define_side_effect_posture",
            "document_unsupported_writes",
            "define_approval_before_write_boundary",
            "review_provider_mutation_boundary",
        ],
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => vec![
            "define_required_report_sections",
            "define_typed_handoff_obligations",
            "define_incomplete_work_disclosures",
            "define_closure_validation",
        ],
    }
}

fn draft_validation_expectations(kind: WorkflowDiscoveryRecommendationKind) -> Vec<&'static str> {
    let mut expectations = vec![
        "validate_project_after_authoring",
        "review_recommendation_detail_before_authoring",
        "confirm_proposal_remains_inactive",
    ];
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => {
            expectations.push("check_workflow_id_conflicts_before_promotion");
            expectations.push("review_policy_evidence_checks_side_effects_and_report_posture");
        }
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            expectations.push("review_owner_and_escalation_placeholders");
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            expectations.push("review_checks_without_executing_commands");
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            expectations.push("confirm_no_write_capability_enabled");
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            expectations.push("review_work_report_and_handoff_requirements");
        }
    }
    expectations
}

fn draft_missing_required_fields(kind: WorkflowDiscoveryRecommendationKind) -> Vec<&'static str> {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => vec![
            "workflow_id",
            "owner",
            "escalation",
            "steps",
            "policy_gates",
            "evidence_checks",
            "side_effects",
            "report_handoff",
        ],
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            vec!["owner", "escalation", "authority_context"]
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            vec![
                "validation_obligations",
                "evidence_references",
                "failure_semantics",
            ]
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            vec!["side_effect_posture", "write_boundary", "approval_boundary"]
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            vec![
                "report_sections",
                "handoff_requirements",
                "closure_validation",
            ]
        }
    }
}

fn draft_non_goals(kind: WorkflowDiscoveryRecommendationKind) -> Vec<&'static str> {
    let mut non_goals = vec![
        "no_file_written",
        "no_workflow_registered",
        "no_command_executed",
        "no_provider_call",
        "no_runtime_state_created",
    ];
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => {
            non_goals.push("no_active_workflow_created");
        }
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            non_goals.push("no_rbac_no_idp_no_paging");
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            non_goals.push("no_check_registered_no_evidence_fabricated");
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            non_goals.push("no_write_enabled_no_side_effect_executed");
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            non_goals.push("no_report_artifact_written_no_handoff_sent");
        }
    }
    non_goals
}

fn looks_secret_like(value: &str) -> bool {
    let lowercase = value.to_ascii_lowercase();
    lowercase.contains("authorization")
        || lowercase.contains("bearer")
        || lowercase.contains("credential")
        || lowercase.contains("password")
        || lowercase.contains("private_key")
        || lowercase.contains("api_token")
        || lowercase.contains("api-token")
        || lowercase.contains("secret")
        || lowercase.contains("token")
}

fn print_first_run_recommendation_detail(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
) {
    println!("Workflow OS first-run recommendation detail");
    println!("id: {}", recommendation.id);
    println!("kind: {}", recommendation.kind.label());
    println!(
        "target: {}#{}",
        recommendation.target.surface.label(),
        recommendation.target.ordinal
    );
    println!("status: {}", recommendation.status.label());
    println!("review_posture: review_only_not_active_workflow");
    println!("summary: {}", recommendation.summary);
    println!(
        "rationale: {}",
        joined_codes(&recommendation.rationale_codes)
    );
    println!(
        "metadata_signals: {}",
        joined_codes(&metadata_signal_codes(recommendation))
    );
    println!("coverage: {}", joined_codes(&recommendation.coverage_codes));
    println!(
        "ownership: {}",
        joined_codes(&recommendation.ownership_issue_codes)
    );
    println!("next_action: {}", recommendation.next_action);
    println!("draft_proposal_status: {}", draft_proposal.status);
    println!("draft_proposal_kind: {}", draft_proposal.proposal_kind);
    println!(
        "proposed_lifecycle_status: {}",
        draft_proposal.proposed_lifecycle_status
    );
    println!(
        "required_authoring_decisions: {}",
        joined_codes(&draft_proposal.required_authoring_decisions)
    );
    println!(
        "validation_expectations: {}",
        joined_codes(&draft_proposal.validation_expectations)
    );
    println!(
        "missing_required_fields: {}",
        joined_codes(&draft_proposal.missing_required_fields)
    );
    println!(
        "authoring_required: {}",
        recommendation_authoring_required(recommendation.kind)
    );
    println!(
        "what_workflow_os_did_not_do: {}",
        recommendation_non_execution_boundary(recommendation.kind)
    );
    println!(
        "draft_non_goals: {}",
        joined_codes(&draft_proposal.non_goals)
    );
    println!("privacy_boundary: {}", draft_proposal.privacy_boundary);
    print_suggested_inactive_draft_commands(recommendation);
}

fn print_author_workflow_dry_run(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
) {
    println!("Workflow OS governed workflow authoring dry-run");
    println!("mode: author_workflow_dry_run");
    println!("status: preview_only");
    println!("source_recommendation_id: {}", recommendation.id);
    println!(
        "source_recommendation_kind: {}",
        recommendation.kind.label()
    );
    println!(
        "source_target: {}#{}",
        recommendation.target.surface.label(),
        recommendation.target.ordinal
    );
    println!("source_summary: {}", recommendation.summary);
    println!("draft_proposal_status: {}", draft_proposal.status);
    println!("draft_proposal_kind: {}", draft_proposal.proposal_kind);
    println!(
        "proposed_lifecycle_status: {}",
        draft_proposal.proposed_lifecycle_status
    );
    println!(
        "proposed_purpose_code: {}",
        draft_proposal.proposed_purpose_code
    );
    println!(
        "required_authoring_decisions: {}",
        joined_codes(&draft_proposal.required_authoring_decisions)
    );
    println!(
        "validation_expectations: {}",
        joined_codes(&draft_proposal.validation_expectations)
    );
    println!(
        "missing_required_fields: {}",
        joined_codes(&draft_proposal.missing_required_fields)
    );
    println!(
        "authoring_required: {}",
        recommendation_authoring_required(recommendation.kind)
    );
    println!("non_mutation:");
    println!("  no_files_written: true");
    println!("  no_workflow_registered: true");
    println!("  no_workflow_promoted: true");
    println!("  no_commands_executed: true");
    println!("  no_providers_called: true");
    println!("  no_runtime_state_created: true");
    println!(
        "draft_non_goals: {}",
        joined_codes(&draft_proposal.non_goals)
    );
    println!("privacy_boundary: {}", draft_proposal.privacy_boundary);
    println!("next_action: review_this_preview_fill_required_authoring_decisions_then_validate_before_promotion");
    print_suggested_inactive_draft_commands(recommendation);
}

fn author_workflow_dry_run_json(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
) -> String {
    format!(
        "{{\"author_workflow_dry_run\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_dry_run\",\"status\":\"preview_only\",\"proposal\":{{\"source_recommendation_id\":\"{}\",\"source_recommendation_kind\":\"{}\",\"source_target\":{{\"surface\":\"{}\",\"ordinal\":{}}},\"source_summary\":\"{}\",\"draft_proposal_status\":\"{}\",\"draft_proposal_kind\":\"{}\",\"proposed_lifecycle_status\":\"{}\",\"proposed_purpose_code\":\"{}\",\"required_authoring_decisions\":{},\"validation_expectations\":{},\"missing_required_fields\":{},\"non_goals\":{},\"privacy_boundary\":\"{}\"}},\"non_mutation\":{{\"files_written\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"next_action\":\"review_this_preview_fill_required_authoring_decisions_then_validate_before_promotion\"}}}}",
        json_escape(recommendation.id),
        recommendation.kind.label(),
        recommendation.target.surface.label(),
        recommendation.target.ordinal,
        json_escape(recommendation.summary),
        draft_proposal.status,
        draft_proposal.proposal_kind,
        draft_proposal.proposed_lifecycle_status,
        json_escape(draft_proposal.proposed_purpose_code),
        json_string_array(&draft_proposal.required_authoring_decisions),
        json_string_array(&draft_proposal.validation_expectations),
        json_string_array(&draft_proposal.missing_required_fields),
        json_string_array(&draft_proposal.non_goals),
        draft_proposal.privacy_boundary,
    )
}

fn validate_author_workflow_output_path(output: &Path) -> Result<PathBuf, WorkflowOsError> {
    let components = output.components().collect::<Vec<_>>();
    let [Component::Normal(workflows), Component::Normal(drafts), Component::Normal(file)] =
        components.as_slice()
    else {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path must be workflows/drafts/<name>.workflow.yml",
        ));
    };
    if workflows.to_str() != Some("workflows") || drafts.to_str() != Some("drafts") {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path must be workflows/drafts/<name>.workflow.yml",
        ));
    }
    let file = file.to_str().ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path must be valid UTF-8",
        )
    })?;
    if !file.ends_with(".workflow.yml") || file == ".workflow.yml" {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path must end with .workflow.yml",
        ));
    }
    if !file
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        || looks_secret_like(file)
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.output_path_rejected",
            "workflow authoring output path was rejected",
        ));
    }
    Ok(PathBuf::from("workflows").join("drafts").join(file))
}

fn proposed_workflow_id_from_output(output: &Path) -> Result<WorkflowId, WorkflowOsError> {
    let file_name = output
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.workflow_id_invalid",
                "workflow authoring output file name was rejected",
            )
        })?;
    let stem = file_name.strip_suffix(".workflow.yml").ok_or_else(|| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.workflow_id_invalid",
            "workflow authoring output file name was rejected",
        )
    })?;
    if stem.is_empty() || looks_secret_like(stem) {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.workflow_id_invalid",
            "workflow authoring draft workflow id was rejected",
        ));
    }
    WorkflowId::new(format!("draft/{stem}")).map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.workflow_id_invalid",
            "workflow authoring draft workflow id was rejected",
        )
    })
}

fn ensure_no_workflow_id_conflict(
    bundle: &workflow_core::ProjectBundle,
    proposed_workflow_id: &WorkflowId,
) -> Result<(), WorkflowOsError> {
    if bundle
        .workflows
        .iter()
        .any(|workflow| workflow.definition.id == *proposed_workflow_id)
    {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.workflow_id_conflict",
            "workflow authoring draft workflow id conflicts with an existing workflow",
        ));
    }
    Ok(())
}

fn write_author_workflow_draft(
    invocation: &Invocation,
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
    output: &Path,
    proposed_workflow_id: &WorkflowId,
) -> Result<(), WorkflowOsError> {
    let absolute = invocation.project_dir.join(output);
    if absolute.exists() {
        return Err(WorkflowOsError::validation(
            "cli.workflow_authoring.output_exists",
            "workflow authoring output file already exists",
        ));
    }
    if let Some(parent) = absolute.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            WorkflowOsError::invalid_state(
                "cli.workflow_authoring.draft_write_failed",
                "workflow authoring draft file could not be written",
            )
        })?;
    }
    let content =
        render_author_workflow_draft(recommendation, draft_proposal, proposed_workflow_id);
    fs::write(&absolute, content).map_err(|_| {
        WorkflowOsError::invalid_state(
            "cli.workflow_authoring.draft_write_failed",
            "workflow authoring draft file could not be written",
        )
    })
}

fn render_author_workflow_draft(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
    proposed_workflow_id: &WorkflowId,
) -> String {
    let display_name = title_from_code(draft_proposal.proposed_purpose_code);
    let mut output = String::new();
    output.push_str("# Workflow OS inactive draft. Review and complete before promotion.\n");
    let _ = writeln!(output, "# source_recommendation_id: {}", recommendation.id);
    let _ = writeln!(
        output,
        "# required_authoring_decisions: {}",
        joined_codes(&draft_proposal.required_authoring_decisions)
    );
    let _ = writeln!(
        output,
        "# validation_expectations: {}",
        joined_codes(&draft_proposal.validation_expectations)
    );
    let _ = writeln!(
        output,
        "# missing_required_fields: {}",
        joined_codes(&draft_proposal.missing_required_fields)
    );
    let _ = writeln!(
        output,
        "# non_goals: {}",
        joined_codes(&draft_proposal.non_goals)
    );
    output.push_str("schema_version: workflowos.dev/v0\n");
    let _ = writeln!(output, "id: {proposed_workflow_id}");
    output.push_str("version: v0\n");
    let _ = writeln!(output, "display_name: {display_name}");
    output.push_str("description: Inactive draft generated from a bounded Workflow OS first-run recommendation. Complete required fields before promotion.\n");
    output.push_str("owner:\n");
    output.push_str("  lifecycle_status: experimental\n");
    output.push_str("autonomy_level: level_1\n");
    output.push_str("disabled_by_default: true\n");
    output.push_str("triggers: []\n");
    output.push_str("steps: []\n");
    output.push_str("cancellation_behavior: stop\n");
    output.push_str("audit_requirements:\n");
    output.push_str("  required: true\n");
    output.push_str("  store_references_only: true\n");
    output.push_str("observability_requirements:\n");
    output.push_str("  tracing: true\n");
    output.push_str("  latency_tracking: true\n");
    output.push_str("tags:\n");
    output.push_str("  - workflow-os-draft\n");
    output.push_str("  - inactive\n");
    output.push_str("  - source-first-run-recommendation\n");
    output
}

fn title_from_code(code: &str) -> String {
    let mut title = String::from("Draft ");
    for (index, part) in code.split('_').filter(|part| !part.is_empty()).enumerate() {
        if index > 0 {
            title.push(' ');
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            title.push(first.to_ascii_uppercase());
            title.push_str(chars.as_str());
        }
    }
    title
}

fn print_author_workflow_file_output_preview(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
    output: &Path,
    proposed_workflow_id: &WorkflowId,
) {
    println!("Workflow OS governed workflow authoring file-output dry-run");
    println!("mode: author_workflow_file_output_dry_run");
    println!("status: preview_only");
    println!("source_recommendation_id: {}", recommendation.id);
    println!("proposed_workflow_id: {proposed_workflow_id}");
    println!("output_path: {}", output.display());
    println!("draft_inactive: true");
    println!("draft_loaded_by_current_project_loader: false");
    println!("files_written: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!(
        "required_authoring_decisions: {}",
        joined_codes(&draft_proposal.required_authoring_decisions)
    );
    println!(
        "missing_required_fields: {}",
        joined_codes(&draft_proposal.missing_required_fields)
    );
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!("next_action: rerun_without_dry_run_to_write_inactive_draft_file_for_review");
    print_inactive_draft_write_command(recommendation, output);
}

fn print_author_workflow_file_output_result(
    recommendation: &WorkflowDiscoveryRecommendation,
    output: &Path,
    proposed_workflow_id: &WorkflowId,
) {
    println!("Workflow OS governed workflow authoring file output");
    println!("mode: author_workflow_file_output");
    println!("status: inactive_draft_written");
    println!("source_recommendation_id: {}", recommendation.id);
    println!("proposed_workflow_id: {proposed_workflow_id}");
    println!("output_path: {}", output.display());
    println!("draft_inactive: true");
    println!("draft_loaded_by_current_project_loader: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!(
        "next_action: review_complete_required_fields_validate_then_plan_promotion_separately"
    );
    println!(
        "preflight_command: workflow-os author workflow preflight --draft {}",
        output.display()
    );
}

const DRAFT_REVIEW_BOUNDARY: &str = "Keep edits in workflows/drafts/ with the normal workflow layout. Preflight and default steward review do not register or activate the candidate. Do not move it into the active directory or change the loader layout.";

fn author_workflow_remediation(blockers: &[String]) -> Vec<(&'static str, &'static str)> {
    // Only fixed, field-level guidance is rendered; do not echo draft values.
    let mut hints = Vec::new();
    for blocker in blockers {
        let hint = match blocker.as_str() {
            "workflow_id_still_draft_namespace" | "active_workflow_id_conflict" | "validation_error:validation.workflow.duplicate_id" => (
                "id",
                "Choose a unique intended workflow ID outside draft/ (for example local/repo-implementation), and keep the file in workflows/drafts/.",
            ),
            "owner_posture_incomplete" => (
                "owner.owning_team, owner.maintainer",
                "Supply the actual accountable team and maintainer actor ID (user/<name> or the configured group); do not invent ownership or reuse a placeholder.",
            ),
            "escalation_posture_incomplete" => (
                "owner.escalation_contact",
                "Supply the actual escalation actor ID. A sole maintainer may choose their own actor when appropriate to the local policy.",
            ),
            "purpose_missing" => (
                "description",
                "Describe the recurring work, intended outcome and boundaries; avoid placeholder text.",
            ),
            "triggers_missing" | "validation_error:validation.workflow.triggers_missing" => (
                "triggers",
                "Declare a trigger suited to the work; a manual trigger uses triggers: [{id: manual-start, kind: manual}]. This does not schedule or run anything.",
            ),
            "steps_missing" | "validation_error:validation.workflow.steps_missing" => (
                "steps",
                "Declare ordered steps with id, skill_ref.id and skill_ref.version from existing skill specs. Map the actual inputs in input_mapping; choose policy_requirements, approval_policy.policy.id as required, and explicit terminal_behavior (for example fail_workflow). Do not invent a skill or weaken policy to pass.",
            ),
            "draft_lifecycle_still_inactive" => (
                "owner.lifecycle_status, disabled_by_default",
                "Decide the intended lifecycle and enabled posture for future promotion. For a genuinely intended runnable low-autonomy candidate, disabled_by_default: false describes that future posture; the draft file stays inactive under the normal layout. Do not lower autonomy or enable disallowed work to pass preflight.",
            ),
            "validation_error:validation.workflow.audit_missing" => (
                "audit_requirements",
                "Declare required: true and the relevant nonempty events list (for example RunCreated and RunCompleted); choose reference-only storage when required by policy.",
            ),
            "validation_error:validation.workflow.cancellation_missing" => (
                "cancellation_behavior",
                "Choose explicit cancellation behavior appropriate to the workflow (for example stop).",
            ),
            "validation_error:validation.workflow.observability_missing" => (
                "observability_requirements",
                "Declare the metrics, tracing or latency tracking applicable to the workflow.",
            ),
            _ => (
                "remaining_validation",
                "Resolve remaining blocker codes against the workflow and referenced specs before another preflight. Do not bypass validation.",
            ),
        };
        if !hints.contains(&hint) {
            hints.push(hint);
        }
    }
    hints
}

fn print_author_workflow_remediation(blockers: &[String]) {
    println!("draft_review_boundary: {DRAFT_REVIEW_BOUNDARY}");
    for (field, guidance) in author_workflow_remediation(blockers) {
        println!("remediation: {field}: {guidance}");
    }
}

fn author_workflow_remediation_json(blockers: &[String]) -> serde_json::Value {
    serde_json::Value::Array(
        author_workflow_remediation(blockers)
            .into_iter()
            .map(|(field, guidance)| serde_json::json!({ "field": field, "guidance": guidance }))
            .collect(),
    )
}

fn print_author_workflow_preflight_result(
    draft: &Path,
    candidate_workflow_id: &WorkflowId,
    status: &str,
    blockers: &[String],
    warnings: &[String],
) {
    println!("Workflow OS governed workflow authoring promotion preflight");
    println!("mode: author_workflow_promotion_preflight");
    println!("status: {status}");
    println!("draft_path: {}", draft.display());
    println!("candidate_workflow_id: {candidate_workflow_id}");
    println!("blockers: {}", joined_dynamic_codes(blockers));
    println!("warnings: {}", joined_dynamic_codes(warnings));
    println!("files_written: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    print_author_workflow_remediation(blockers);
    if blockers.is_empty() {
        println!("next_action: steward_review_required_before_any_future_active_promotion");
        println!(
            "steward_review_command: workflow-os author workflow steward-review --draft {} --decision \"$DECISION\" --reviewer \"$REVIEWER\" --reason \"$REASON\"",
            draft.display()
        );
        println!("review_inputs: set DECISION, REVIEWER, and REASON according to your review; this command does not persist or promote");
    } else {
        println!("next_action: resolve_preflight_blockers_then_rerun_preflight");
        println!(
            "preflight_command: workflow-os author workflow preflight --draft {}",
            draft.display()
        );
    }
}

fn author_workflow_file_output_preview_json(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
    output: &Path,
    proposed_workflow_id: &WorkflowId,
) -> String {
    format!(
        "{{\"author_workflow_file_output_dry_run\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_file_output_dry_run\",\"status\":\"preview_only\",\"source_recommendation_id\":\"{}\",\"proposed_workflow_id\":\"{}\",\"output_path\":\"{}\",\"draft_inactive\":true,\"draft_loaded_by_current_project_loader\":false,\"non_mutation\":{{\"files_written\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"required_authoring_decisions\":{},\"missing_required_fields\":{},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"rerun_without_dry_run_to_write_inactive_draft_file_for_review\"}}}}",
        json_escape(recommendation.id),
        json_escape(proposed_workflow_id.as_str()),
        json_escape(&output.display().to_string()),
        json_string_array(&draft_proposal.required_authoring_decisions),
        json_string_array(&draft_proposal.missing_required_fields),
    )
}

fn author_workflow_preflight_json(
    draft: &Path,
    candidate_workflow_id: &WorkflowId,
    status: &str,
    blockers: &[String],
    warnings: &[String],
    validation_error_codes: &[String],
) -> String {
    format!(
        "{{\"author_workflow_promotion_preflight\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_promotion_preflight\",\"status\":\"{}\",\"draft_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"blockers\":{},\"warnings\":{},\"validation_error_codes\":{},\"remediation\":{},\"draft_review_boundary\":\"{}\",\"non_mutation\":{{\"files_written\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        status,
        json_escape(&draft.display().to_string()),
        json_escape(candidate_workflow_id.as_str()),
        json_string_array_dynamic(blockers),
        json_string_array_dynamic(warnings),
        json_string_array_dynamic(validation_error_codes),
        author_workflow_remediation_json(blockers),
        json_escape(DRAFT_REVIEW_BOUNDARY),
        if blockers.is_empty() {
            "steward_review_required_before_any_future_active_promotion"
        } else {
            "resolve_preflight_blockers_then_rerun_preflight"
        }
    )
}

fn print_author_workflow_draft_status(status: &AuthorWorkflowDraftStatus) {
    println!("Workflow OS governed workflow authoring draft status");
    println!("mode: author_workflow_draft_status");
    println!("status: {}", status.inferred_draft_state);
    println!(
        "status_meaning: {}",
        author_workflow_draft_status_meaning(status)
    );
    println!("draft_path: {}", status.draft_path.display());
    println!(
        "active_workflow_path: {}",
        status.active_workflow_path.display()
    );
    println!("candidate_workflow_id: {}", status.candidate_workflow_id);
    println!("draft_content_hash: {}", status.draft_content_hash);
    println!(
        "matching_active_workflow_path: {}",
        status.matching_active_workflow_path.as_ref().map_or_else(
            || "not_available".to_owned(),
            |path| path.display().to_string()
        )
    );
    println!(
        "active_workflow_id_conflict_status: {}",
        status.active_workflow_id_conflict_status
    );
    print_author_workflow_draft_status_boundary();
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!("next_action: {}", status.recommended_next_action);
}

fn author_workflow_draft_status_meaning(status: &AuthorWorkflowDraftStatus) -> &'static str {
    match status.inferred_draft_state {
        "active_candidate" => "Inactive authoring candidate; no matching active workflow or occupied promotion path was found. This is not an active workflow or approval.",
        "promoted_preserved" => "A matching active workflow exists; this draft is preserved separately for review.",
        _ => "An active workflow or occupied target conflicts with the draft; inspect the active definition before considering promotion.",
    }
}

fn print_author_workflow_draft_status_boundary() {
    println!("files_written: false");
    println!("active_workflow_file_written: false");
    println!("draft_moved: false");
    println!("draft_deleted: false");
    println!("draft_archived: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("approval_persisted: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("report_artifact_written: false");
}

fn author_workflow_draft_status_json(status: &AuthorWorkflowDraftStatus) -> String {
    format!(
        "{{\"author_workflow_draft_status\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_draft_status\",\"status\":\"{}\",\"status_meaning\":\"{}\",\"draft_path\":\"{}\",\"active_workflow_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"draft_content_hash\":\"{}\",\"matching_active_workflow_path\":\"{}\",\"active_workflow_id_conflict_status\":\"{}\",\"boundary\":{{\"files_written\":false,\"active_workflow_file_written\":false,\"draft_moved\":false,\"draft_deleted\":false,\"draft_archived\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"approval_persisted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false,\"report_artifact_written\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        status.inferred_draft_state,
        json_escape(author_workflow_draft_status_meaning(status)),
        json_escape(&status.draft_path.display().to_string()),
        json_escape(&status.active_workflow_path.display().to_string()),
        json_escape(status.candidate_workflow_id.as_str()),
        json_escape(&status.draft_content_hash.to_string()),
        json_escape(
            &status
                .matching_active_workflow_path
                .as_ref()
                .map_or_else(|| "not_available".to_owned(), |path| path.display().to_string())
        ),
        json_escape(status.active_workflow_id_conflict_status),
        json_escape(status.recommended_next_action),
    )
}

fn print_author_workflow_catalog_status(
    index: &WorkflowCatalogIndex,
    catalog_store: &str,
    strict_catalog_coverage: bool,
    catalog_root: Option<&Path>,
) {
    let blocker_count = index.conflict_count_by_severity(WorkflowCatalogConflictSeverity::Blocker);
    let warning_count = index.conflict_count_by_severity(WorkflowCatalogConflictSeverity::Warning);
    let status = if blocker_count == 0 {
        "catalog_status_ready"
    } else {
        "catalog_status_blocked"
    };
    println!("Workflow OS workflow catalog status");
    println!("mode: workflow_catalog_status");
    println!("status: {status}");
    println!("catalog_store: {catalog_store}");
    println!("strict_catalog_coverage: {strict_catalog_coverage}");
    println!("active_workflows: {}", index.active_workflows().len());
    println!("drafts: {}", index.drafts().len());
    println!("archived_drafts: {}", index.archived_drafts().len());
    println!("catalog_records: {}", index.catalog_records().len());
    println!("stewardship_records: {}", index.stewardship_records().len());
    println!("archive_records: {}", index.archive_records().len());
    println!("blocker_conflicts: {blocker_count}");
    println!("warning_conflicts: {warning_count}");
    for conflict in index.conflicts() {
        println!(
            "conflict: severity={} kind={} workflow_id={} source={} source_reference={}",
            catalog_conflict_severity_code(conflict),
            catalog_conflict_kind_code(conflict),
            conflict
                .workflow_id()
                .map_or("not_available", WorkflowId::as_str),
            catalog_conflict_source_code(conflict),
            conflict.source_reference()
        );
    }
    println!("files_written: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("draft_archived: false");
    println!("catalog_records_written: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!(
        "next_action: {}",
        workflow_catalog_status_next_action(blocker_count)
    );
    let root = catalog_root.map_or_else(String::new, |root| {
        format!(" --catalog-root {}", root.display())
    });
    let strict = if strict_catalog_coverage {
        " --strict-catalog-coverage"
    } else {
        ""
    };
    println!(
        "repair_preview_command: workflow-os author workflow catalog-repair --dry-run{root}{strict}"
    );
}

fn author_workflow_catalog_status_json(
    index: &WorkflowCatalogIndex,
    catalog_store: &str,
    strict_catalog_coverage: bool,
) -> String {
    let blocker_count = index.conflict_count_by_severity(WorkflowCatalogConflictSeverity::Blocker);
    let warning_count = index.conflict_count_by_severity(WorkflowCatalogConflictSeverity::Warning);
    let status = if blocker_count == 0 {
        "catalog_status_ready"
    } else {
        "catalog_status_blocked"
    };
    format!(
        "{{\"workflow_catalog_status\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"workflow_catalog_status\",\"status\":\"{}\",\"catalog_store\":\"{}\",\"strict_catalog_coverage\":{},\"active_workflows\":{},\"drafts\":{},\"archived_drafts\":{},\"catalog_records\":{},\"stewardship_records\":{},\"archive_records\":{},\"blocker_conflicts\":{},\"warning_conflicts\":{},\"conflicts\":{},\"boundary\":{{\"files_written\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"draft_archived\":false,\"catalog_records_written\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        status,
        json_escape(catalog_store),
        strict_catalog_coverage,
        index.active_workflows().len(),
        index.drafts().len(),
        index.archived_drafts().len(),
        index.catalog_records().len(),
        index.stewardship_records().len(),
        index.archive_records().len(),
        blocker_count,
        warning_count,
        workflow_catalog_conflicts_json(index.conflicts()),
        workflow_catalog_status_next_action(blocker_count),
    )
}

fn workflow_catalog_conflicts_json(conflicts: &[WorkflowCatalogConflict]) -> String {
    let values = conflicts
        .iter()
        .map(|conflict| {
            format!(
                "{{\"severity\":\"{}\",\"kind\":\"{}\",\"workflow_id\":\"{}\",\"source\":\"{}\",\"source_reference\":\"{}\"}}",
                catalog_conflict_severity_code(conflict),
                catalog_conflict_kind_code(conflict),
                conflict
                    .workflow_id()
                    .map_or("not_available", WorkflowId::as_str),
                catalog_conflict_source_code(conflict),
                json_escape(conflict.source_reference()),
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", values.join(","))
}

fn print_author_workflow_catalog_repair(
    index: &WorkflowCatalogIndex,
    catalog_store: &str,
    strict_catalog_coverage: bool,
    proposals: &[WorkflowCatalogRepairProposal],
) {
    println!("Workflow OS workflow catalog repair dry-run");
    println!("mode: workflow_catalog_repair_dry_run");
    println!("status: {}", workflow_catalog_repair_status(proposals));
    println!("catalog_store: {catalog_store}");
    println!("strict_catalog_coverage: {strict_catalog_coverage}");
    println!("conflicts: {}", index.conflicts().len());
    println!("proposals: {}", proposals.len());
    for proposal in proposals {
        println!(
            "proposal: proposal_id={} action={} conflict={} workflow_id={} source={} source_reference={} safe_for_future_apply={} human_review_required={} summary={}",
            proposal.proposal_id().as_str(),
            catalog_repair_action_kind_code(proposal.action_kind()),
            catalog_conflict_kind_name(proposal.conflict_kind()),
            proposal
                .workflow_id()
                .map_or("not_available", WorkflowId::as_str),
            catalog_conflict_source_name(proposal.conflict_source()),
            proposal.source_reference(),
            proposal.safe_for_future_apply(),
            proposal.human_review_required(),
            proposal.summary(),
        );
    }
    println!("files_written: false");
    println!("catalog_records_written: false");
    println!("catalog_records_deleted: false");
    println!("catalog_records_overwritten: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("draft_archived: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!(
        "next_action: {}",
        workflow_catalog_repair_next_action(proposals)
    );
}

fn author_workflow_catalog_repair_json(
    index: &WorkflowCatalogIndex,
    catalog_store: &str,
    strict_catalog_coverage: bool,
    proposals: &[WorkflowCatalogRepairProposal],
) -> String {
    format!(
        "{{\"workflow_catalog_repair\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"workflow_catalog_repair_dry_run\",\"status\":\"{}\",\"catalog_store\":\"{}\",\"strict_catalog_coverage\":{},\"conflicts\":{},\"proposals\":{},\"boundary\":{{\"files_written\":false,\"catalog_records_written\":false,\"catalog_records_deleted\":false,\"catalog_records_overwritten\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"draft_archived\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        workflow_catalog_repair_status(proposals),
        json_escape(catalog_store),
        strict_catalog_coverage,
        index.conflicts().len(),
        workflow_catalog_repair_proposals_json(proposals),
        workflow_catalog_repair_next_action(proposals),
    )
}

fn workflow_catalog_repair_proposals_json(proposals: &[WorkflowCatalogRepairProposal]) -> String {
    let values = proposals
        .iter()
        .map(|proposal| {
            format!(
                "{{\"proposal_id\":\"{}\",\"action_kind\":\"{}\",\"conflict_kind\":\"{}\",\"workflow_id\":\"{}\",\"source\":\"{}\",\"source_reference\":\"{}\",\"safe_for_future_apply\":{},\"human_review_required\":{},\"summary\":\"{}\"}}",
                json_escape(proposal.proposal_id().as_str()),
                catalog_repair_action_kind_code(proposal.action_kind()),
                catalog_conflict_kind_name(proposal.conflict_kind()),
                proposal
                    .workflow_id()
                    .map_or("not_available", WorkflowId::as_str),
                catalog_conflict_source_name(proposal.conflict_source()),
                json_escape(proposal.source_reference()),
                proposal.safe_for_future_apply(),
                proposal.human_review_required(),
                json_escape(proposal.summary()),
            )
        })
        .collect::<Vec<_>>();
    format!("[{}]", values.join(","))
}

fn print_workflow_catalog_repair_review_result(
    review_id: &str,
    proposal_id: &str,
    decision: WorkflowCatalogRepairProposalDecisionKind,
    catalog_root: &Path,
) {
    println!("Workflow OS workflow catalog repair review");
    println!("mode: workflow_catalog_repair_review_persisted");
    println!("status: repair_review_record_written");
    println!("review_id: {review_id}");
    println!("proposal_id: {proposal_id}");
    println!(
        "decision: {}",
        catalog_repair_review_decision_label(decision)
    );
    println!("storage: local_catalog_repair_review_sidecar");
    println!("catalog_root: {}", catalog_root.display());
    println!("files_written: true");
    println!("repair_review_persisted: true");
    println!("catalog_records_written: false");
    println!("catalog_records_deleted: false");
    println!("catalog_records_overwritten: false");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("draft_archived: false");
    println!("runtime_state_created: false");
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("repair_apply_mode_enabled: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!("next_action: rerun_catalog_repair_dry_run_before_any_future_apply_planning");
}

fn workflow_catalog_repair_review_json(
    review_id: &str,
    proposal_id: &str,
    decision: WorkflowCatalogRepairProposalDecisionKind,
    catalog_root: &Path,
) -> String {
    format!(
        "{{\"workflow_catalog_repair_review\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"workflow_catalog_repair_review_persisted\",\"status\":\"repair_review_record_written\",\"review_id\":\"{}\",\"proposal_id\":\"{}\",\"decision\":\"{}\",\"storage\":\"local_catalog_repair_review_sidecar\",\"catalog_root\":\"{}\",\"boundary\":{{\"files_written\":true,\"repair_review_persisted\":true,\"catalog_records_written\":false,\"catalog_records_deleted\":false,\"catalog_records_overwritten\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"draft_archived\":false,\"runtime_state_created\":false,\"commands_executed\":false,\"providers_called\":false,\"repair_apply_mode_enabled\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"rerun_catalog_repair_dry_run_before_any_future_apply_planning\"}}}}",
        json_escape(review_id),
        json_escape(proposal_id),
        catalog_repair_review_decision_label(decision),
        json_escape(&catalog_root.display().to_string()),
    )
}

fn workflow_catalog_repair_status(proposals: &[WorkflowCatalogRepairProposal]) -> &'static str {
    if proposals.is_empty() {
        "catalog_repair_no_proposals"
    } else {
        "catalog_repair_proposals_ready"
    }
}

fn workflow_catalog_repair_next_action(
    proposals: &[WorkflowCatalogRepairProposal],
) -> &'static str {
    if proposals.is_empty() {
        "no_catalog_repair_proposals_available"
    } else {
        "review_repair_proposals_before_any_future_apply_mode"
    }
}

fn catalog_repair_action_kind_code(action_kind: WorkflowCatalogRepairActionKind) -> &'static str {
    match action_kind {
        WorkflowCatalogRepairActionKind::CreateMissingCatalogRecord => {
            "create_missing_catalog_record"
        }
        WorkflowCatalogRepairActionKind::UpdateCatalogRecordMetadata => {
            "update_catalog_record_metadata"
        }
        WorkflowCatalogRepairActionKind::ReviewCatalogRecordMismatch => {
            "review_catalog_record_mismatch"
        }
        WorkflowCatalogRepairActionKind::ReviewArchiveRecordMismatch => {
            "review_archive_record_mismatch"
        }
        WorkflowCatalogRepairActionKind::ReviewStaleStewardshipDecision => {
            "review_stale_stewardship_decision"
        }
        WorkflowCatalogRepairActionKind::ReviewDuplicateActiveWorkflow => {
            "review_duplicate_active_workflow"
        }
        WorkflowCatalogRepairActionKind::RequiresCatalogStoreCleanup => {
            "requires_catalog_store_cleanup"
        }
        WorkflowCatalogRepairActionKind::NoAutomaticRepairAvailable => {
            "no_automatic_repair_available"
        }
    }
}

fn workflow_catalog_status_next_action(blocker_count: usize) -> &'static str {
    if blocker_count == 0 {
        "review_warnings_then_plan_catalog_integration_or_stewardship_updates"
    } else {
        "resolve_catalog_blockers_before_promotion_or_catalog_enforcement"
    }
}

fn catalog_conflict_severity_code(conflict: &WorkflowCatalogConflict) -> &'static str {
    match conflict.severity() {
        WorkflowCatalogConflictSeverity::Blocker => "blocker",
        WorkflowCatalogConflictSeverity::Warning => "warning",
        WorkflowCatalogConflictSeverity::Info => "info",
    }
}

fn catalog_conflict_kind_code(conflict: &WorkflowCatalogConflict) -> &'static str {
    catalog_conflict_kind_name(conflict.kind())
}

fn catalog_conflict_kind_name(kind: workflow_core::WorkflowCatalogConflictKind) -> &'static str {
    match kind {
        workflow_core::WorkflowCatalogConflictKind::DuplicateActiveWorkflowId => {
            "duplicate_active_workflow_id"
        }
        workflow_core::WorkflowCatalogConflictKind::DuplicateActiveWorkflowPath => {
            "duplicate_active_workflow_path"
        }
        workflow_core::WorkflowCatalogConflictKind::ActiveWorkflowMissingCatalogRecord => {
            "active_workflow_missing_catalog_record"
        }
        workflow_core::WorkflowCatalogConflictKind::CatalogActiveMissingWorkflowFile => {
            "catalog_active_missing_workflow_file"
        }
        workflow_core::WorkflowCatalogConflictKind::CatalogActivePathMismatch => {
            "catalog_active_path_mismatch"
        }
        workflow_core::WorkflowCatalogConflictKind::CatalogActiveHashMismatch => {
            "catalog_active_hash_mismatch"
        }
        workflow_core::WorkflowCatalogConflictKind::DraftStewardshipHashMismatch => {
            "draft_stewardship_hash_mismatch"
        }
        workflow_core::WorkflowCatalogConflictKind::ArchiveRecordMissingArchivedDraft => {
            "archive_record_missing_archived_draft"
        }
        workflow_core::WorkflowCatalogConflictKind::ArchivePathMismatch => "archive_path_mismatch",
        workflow_core::WorkflowCatalogConflictKind::ArchiveHashMismatch => "archive_hash_mismatch",
        workflow_core::WorkflowCatalogConflictKind::MissingOwner => "missing_owner",
        workflow_core::WorkflowCatalogConflictKind::MissingEscalationContact => {
            "missing_escalation_contact"
        }
        workflow_core::WorkflowCatalogConflictKind::MissingLatestStewardshipDecision => {
            "missing_latest_stewardship_decision"
        }
        workflow_core::WorkflowCatalogConflictKind::MissingSideEffectPosture => {
            "missing_side_effect_posture"
        }
    }
}

fn catalog_conflict_source_code(conflict: &WorkflowCatalogConflict) -> &'static str {
    catalog_conflict_source_name(conflict.source())
}

fn catalog_conflict_source_name(
    source: workflow_core::WorkflowCatalogConflictSource,
) -> &'static str {
    match source {
        workflow_core::WorkflowCatalogConflictSource::ActiveWorkflow => "active_workflow",
        workflow_core::WorkflowCatalogConflictSource::Draft => "draft",
        workflow_core::WorkflowCatalogConflictSource::ArchivedDraft => "archived_draft",
        workflow_core::WorkflowCatalogConflictSource::CatalogRecord => "catalog_record",
        workflow_core::WorkflowCatalogConflictSource::StewardshipRecord => "stewardship_record",
        workflow_core::WorkflowCatalogConflictSource::ArchiveRecord => "archive_record",
    }
}

fn emit_author_workflow_archive_draft_result(
    invocation: &Invocation,
    draft_status: &AuthorWorkflowDraftStatus,
    archive_path: &Path,
    reviewer: &ActorId,
    status: &'static str,
    archived: bool,
    persisted_archive: Option<&PersistedAuthorWorkflowArchiveRecord>,
) {
    if invocation.json {
        println!(
            "{}",
            author_workflow_archive_draft_json(
                draft_status,
                archive_path,
                reviewer,
                status,
                archived,
                persisted_archive,
            )
        );
    } else {
        print_author_workflow_archive_draft_result(
            draft_status,
            archive_path,
            reviewer,
            status,
            archived,
            persisted_archive,
        );
    }
}

fn print_author_workflow_archive_draft_result(
    draft_status: &AuthorWorkflowDraftStatus,
    archive_path: &Path,
    reviewer: &ActorId,
    status: &'static str,
    archived: bool,
    persisted_archive: Option<&PersistedAuthorWorkflowArchiveRecord>,
) {
    println!("Workflow OS governed workflow authoring draft archive");
    println!("mode: author_workflow_draft_archive");
    println!("status: {status}");
    println!("prior_draft_status: {}", draft_status.inferred_draft_state);
    println!("draft_path: {}", draft_status.draft_path.display());
    println!("archive_path: {}", archive_path.display());
    println!(
        "active_workflow_path: {}",
        draft_status.active_workflow_path.display()
    );
    println!(
        "candidate_workflow_id: {}",
        draft_status.candidate_workflow_id
    );
    println!("draft_content_hash: {}", draft_status.draft_content_hash);
    println!(
        "matching_active_workflow_path: {}",
        draft_status
            .matching_active_workflow_path
            .as_ref()
            .map_or_else(
                || "not_available".to_owned(),
                |path| path.display().to_string()
            )
    );
    println!(
        "active_workflow_id_conflict_status: {}",
        draft_status.active_workflow_id_conflict_status
    );
    println!("reviewer: {reviewer}");
    println!("reason_status: provided");
    println!("files_written: {archived}");
    println!("active_workflow_file_written: false");
    println!("draft_moved: {archived}");
    println!("draft_deleted: false");
    println!("draft_archived: {archived}");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("approval_persisted: false");
    println!(
        "archive_record_persistence_requested: {}",
        persisted_archive.is_some()
    );
    println!(
        "archive_records_written: {}",
        archived && persisted_archive.is_some()
    );
    if let Some(persisted) = persisted_archive {
        println!("archive_record_id: {}", persisted.record_id.as_str());
        println!("catalog_root: {}", persisted.catalog_root.display());
        println!(
            "stewardship_decision_id: {}",
            persisted
                .stewardship_decision_id
                .as_ref()
                .map_or("not_available", |decision_id| decision_id.as_str())
        );
        println!(
            "stewardship_decision_verified: {}",
            persisted.stewardship_decision_id.is_some()
        );
    }
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("report_artifact_written: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!(
        "next_action: {}",
        author_workflow_archive_draft_next_action(status, archived)
    );
    if archived {
        println!("validate_command: workflow-os validate");
    }
}

fn author_workflow_archive_draft_json(
    draft_status: &AuthorWorkflowDraftStatus,
    archive_path: &Path,
    reviewer: &ActorId,
    status: &'static str,
    archived: bool,
    persisted_archive: Option<&PersistedAuthorWorkflowArchiveRecord>,
) -> String {
    let archive_record_id = persisted_archive.map_or_else(
        || "null".to_owned(),
        |persisted| format!("\"{}\"", json_escape(persisted.record_id.as_str())),
    );
    let catalog_root = persisted_archive.map_or_else(
        || "null".to_owned(),
        |persisted| {
            format!(
                "\"{}\"",
                json_escape(&persisted.catalog_root.display().to_string())
            )
        },
    );
    let stewardship_decision_id = persisted_archive
        .and_then(|persisted| persisted.stewardship_decision_id.as_ref())
        .map_or_else(
            || "null".to_owned(),
            |decision_id| format!("\"{}\"", json_escape(decision_id.as_str())),
        );
    let stewardship_decision_verified =
        persisted_archive.is_some_and(|persisted| persisted.stewardship_decision_id.is_some());
    format!(
        "{{\"author_workflow_draft_archive\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_draft_archive\",\"status\":\"{}\",\"prior_draft_status\":\"{}\",\"draft_path\":\"{}\",\"archive_path\":\"{}\",\"active_workflow_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"draft_content_hash\":\"{}\",\"matching_active_workflow_path\":\"{}\",\"active_workflow_id_conflict_status\":\"{}\",\"reviewer\":\"{}\",\"reason_status\":\"provided\",\"boundary\":{{\"files_written\":{},\"active_workflow_file_written\":false,\"draft_moved\":{},\"draft_deleted\":false,\"draft_archived\":{},\"workflow_registered\":false,\"workflow_promoted\":false,\"approval_persisted\":false,\"archive_record_persistence_requested\":{},\"archive_records_written\":{},\"archive_record_id\":{},\"catalog_root\":{},\"stewardship_decision_id\":{},\"stewardship_decision_verified\":{},\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false,\"report_artifact_written\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        status,
        json_escape(draft_status.inferred_draft_state),
        json_escape(&draft_status.draft_path.display().to_string()),
        json_escape(&archive_path.display().to_string()),
        json_escape(&draft_status.active_workflow_path.display().to_string()),
        json_escape(draft_status.candidate_workflow_id.as_str()),
        json_escape(&draft_status.draft_content_hash.to_string()),
        json_escape(
            &draft_status
                .matching_active_workflow_path
                .as_ref()
                .map_or_else(|| "not_available".to_owned(), |path| path.display().to_string())
        ),
        json_escape(draft_status.active_workflow_id_conflict_status),
        json_escape(reviewer.as_str()),
        archived,
        archived,
        archived,
        persisted_archive.is_some(),
        archived && persisted_archive.is_some(),
        archive_record_id,
        catalog_root,
        stewardship_decision_id,
        stewardship_decision_verified,
        json_escape(author_workflow_archive_draft_next_action(status, archived)),
    )
}

fn author_workflow_archive_draft_next_action(status: &'static str, archived: bool) -> &'static str {
    if archived {
        "run_validate_to_confirm_project_remains_valid"
    } else if status == "archive_dry_run" {
        "rerun_without_dry_run_to_archive_eligible_draft"
    } else {
        "inspect_draft_status_before_archive"
    }
}

fn print_author_workflow_steward_review_blocked(
    draft: &Path,
    candidate_workflow_id: &WorkflowId,
    blockers: &[String],
    warnings: &[String],
) {
    println!("Workflow OS governed workflow authoring steward review preview");
    println!("mode: author_workflow_steward_review_preview");
    println!("status: review_blocked");
    println!("draft_path: {}", draft.display());
    println!("candidate_workflow_id: {candidate_workflow_id}");
    println!("preflight_status: blocked");
    println!("blockers: {}", joined_dynamic_codes(blockers));
    println!("warnings: {}", joined_dynamic_codes(warnings));
    print_author_workflow_steward_review_non_mutation();
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    print_author_workflow_remediation(blockers);
    println!("next_action: resolve_preflight_blockers_then_rerun_steward_review");
    println!(
        "preflight_command: workflow-os author workflow preflight --draft {}",
        draft.display()
    );
}

fn print_author_workflow_steward_review_result(
    review: &WorkflowDraftStewardReviewResult,
    persisted: Option<&PersistedAuthorWorkflowStewardship>,
) {
    let card = review.card();
    if persisted.is_some() {
        println!("Workflow OS governed workflow authoring steward review persistence");
        println!("mode: author_workflow_steward_review_persisted");
    } else {
        println!("Workflow OS governed workflow authoring steward review preview");
        println!("mode: author_workflow_steward_review_preview");
    }
    println!(
        "status: {}",
        steward_review_status_label(review.authorization())
    );
    println!("draft_path: {}", card.draft_path());
    println!("candidate_workflow_id: {}", card.candidate_workflow_id());
    println!("draft_content_hash: {}", card.draft_content_hash());
    println!(
        "preflight_status: {}",
        preflight_status_label(card.preflight_status())
    );
    println!(
        "warnings: {}",
        joined_dynamic_codes(card.preflight_warnings())
    );
    println!(
        "decision: {}",
        steward_review_decision_label(review.decision())
    );
    println!("reviewer: {}", review.reviewer());
    println!("owner_summary: {}", card.owner_summary());
    println!("escalation_summary: {}", card.escalation_summary());
    println!("policy_summary: {}", card.policy_summary());
    println!(
        "evidence_report_summary: {}",
        card.evidence_report_summary()
    );
    println!("side_effect_summary: {}", card.side_effect_summary());
    println!("approval_allows: {}", card.approval_allows());
    println!(
        "approval_does_not_allow: {}",
        card.approval_does_not_allow()
    );
    print_author_workflow_steward_review_boundary(persisted);
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
    println!("next_action: {}", card.next_action());
    if let Some(persisted) = persisted {
        if review.authorization() == WorkflowDraftStewardReviewAuthorization::AuthorizedForPromotion
        {
            println!(
                "promotion_preview_command: workflow-os author workflow promote --draft {} --reviewer \"$REVIEWER\" --reason \"$REASON\" --persist-catalog-record --catalog-root {} --stewardship-decision-id {} --dry-run",
                card.draft_path(),
                persisted.catalog_root.display(),
                persisted.decision_id,
            );
        }
    } else {
        println!(
            "explicit_stewardship_record_command: workflow-os author workflow steward-review --draft {} --decision \"$DECISION\" --reviewer \"$REVIEWER\" --reason \"$REASON\" --persist-stewardship",
            card.draft_path()
        );
    }
}

fn print_author_workflow_steward_review_non_mutation() {
    print_author_workflow_steward_review_boundary(None);
}

fn print_author_workflow_steward_review_boundary(
    persisted: Option<&PersistedAuthorWorkflowStewardship>,
) {
    let catalog_record_written = persisted.is_some();
    println!("files_written: {catalog_record_written}");
    println!("workflow_files_written: false");
    println!("catalog_records_written: {catalog_record_written}");
    println!("workflow_registered: false");
    println!("workflow_promoted: false");
    println!("approval_persisted: false");
    println!("stewardship_persisted: {catalog_record_written}");
    if let Some(persisted) = persisted {
        println!("stewardship_decision_id: {}", persisted.decision_id);
        println!("catalog_root: {}", persisted.catalog_root.display());
    }
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
}

fn author_workflow_steward_review_blocked_json(
    draft: &Path,
    candidate_workflow_id: &WorkflowId,
    blockers: &[String],
    warnings: &[String],
    validation_error_codes: &[String],
) -> String {
    format!(
        "{{\"author_workflow_steward_review_preview\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_steward_review_preview\",\"status\":\"review_blocked\",\"draft_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"preflight_status\":\"blocked\",\"blockers\":{},\"warnings\":{},\"validation_error_codes\":{},\"remediation\":{},\"draft_review_boundary\":\"{}\",\"non_mutation\":{{\"files_written\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"approval_persisted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"resolve_preflight_blockers_then_rerun_steward_review\"}}}}",
        json_escape(&draft.display().to_string()),
        json_escape(candidate_workflow_id.as_str()),
        json_string_array_dynamic(blockers),
        json_string_array_dynamic(warnings),
        json_string_array_dynamic(validation_error_codes),
        author_workflow_remediation_json(blockers),
        json_escape(DRAFT_REVIEW_BOUNDARY),
    )
}

fn author_workflow_steward_review_json(
    review: &WorkflowDraftStewardReviewResult,
    persisted: Option<&PersistedAuthorWorkflowStewardship>,
) -> String {
    let card = review.card();
    let (mode, files_written, decision_id, catalog_root) = if let Some(persisted) = persisted {
        (
            "author_workflow_steward_review_persisted",
            "true",
            format!("\"{}\"", json_escape(persisted.decision_id.as_str())),
            format!(
                "\"{}\"",
                json_escape(&persisted.catalog_root.display().to_string())
            ),
        )
    } else {
        (
            "author_workflow_steward_review_preview",
            "false",
            "null".to_owned(),
            "null".to_owned(),
        )
    };
    format!(
        "{{\"author_workflow_steward_review\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"{}\",\"status\":\"{}\",\"draft_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"draft_content_hash\":\"{}\",\"preflight_status\":\"{}\",\"warnings\":{},\"decision\":\"{}\",\"reviewer\":\"{}\",\"owner_summary\":\"{}\",\"escalation_summary\":\"{}\",\"policy_summary\":\"{}\",\"evidence_report_summary\":\"{}\",\"side_effect_summary\":\"{}\",\"approval_allows\":\"{}\",\"approval_does_not_allow\":\"{}\",\"boundary\":{{\"files_written\":{},\"workflow_files_written\":false,\"catalog_records_written\":{},\"workflow_registered\":false,\"workflow_promoted\":false,\"approval_persisted\":false,\"stewardship_persisted\":{},\"stewardship_decision_id\":{},\"catalog_root\":{},\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        mode,
        steward_review_status_label(review.authorization()),
        json_escape(card.draft_path()),
        json_escape(card.candidate_workflow_id().as_str()),
        json_escape(&card.draft_content_hash().to_string()),
        preflight_status_label(card.preflight_status()),
        json_string_array_dynamic(card.preflight_warnings()),
        steward_review_decision_label(review.decision()),
        json_escape(review.reviewer().as_str()),
        json_escape(card.owner_summary()),
        json_escape(card.escalation_summary()),
        json_escape(card.policy_summary()),
        json_escape(card.evidence_report_summary()),
        json_escape(card.side_effect_summary()),
        json_escape(card.approval_allows()),
        json_escape(card.approval_does_not_allow()),
        files_written,
        files_written,
        files_written,
        decision_id,
        catalog_root,
        json_escape(card.next_action()),
    )
}

fn print_author_workflow_active_promotion_blocked(
    draft: &Path,
    active_path: &Path,
    candidate_workflow_id: &WorkflowId,
    blockers: &[String],
    warnings: &[String],
) {
    println!("Workflow OS governed workflow active promotion");
    println!("mode: author_workflow_active_promotion");
    println!("status: active_promotion_blocked");
    println!("draft_path: {}", draft.display());
    println!("active_workflow_path: {}", active_path.display());
    println!("candidate_workflow_id: {candidate_workflow_id}");
    println!("preflight_status: blocked");
    println!("blockers: {}", joined_dynamic_codes(blockers));
    println!("warnings: {}", joined_dynamic_codes(warnings));
    println!("pre_write_active_context_validated: false");
    print_author_workflow_active_promotion_boundary(false, None);
    println!("next_action: resolve_preflight_blockers_then_rerun_active_promotion");
}

fn print_author_workflow_active_promotion_result(
    review: &WorkflowDraftStewardReviewResult,
    active_path: &Path,
    status: &str,
    file_written: bool,
    persisted_catalog: Option<&PersistedAuthorWorkflowCatalogRecord>,
) {
    let card = review.card();
    println!("Workflow OS governed workflow active promotion");
    println!(
        "mode: {}",
        if file_written {
            "author_workflow_active_promotion"
        } else {
            "author_workflow_active_promotion_dry_run"
        }
    );
    println!("status: {status}");
    println!("draft_path: {}", card.draft_path());
    println!("active_workflow_path: {}", active_path.display());
    println!("candidate_workflow_id: {}", card.candidate_workflow_id());
    println!("draft_content_hash: {}", card.draft_content_hash());
    println!(
        "preflight_status: {}",
        preflight_status_label(card.preflight_status())
    );
    println!(
        "warnings: {}",
        joined_dynamic_codes(card.preflight_warnings())
    );
    println!("decision: approved_for_promotion");
    println!("reviewer: {}", review.reviewer());
    println!("pre_write_active_context_validated: true");
    println!(
        "post_write_project_validation: {}",
        if file_written {
            "passed"
        } else {
            "not_run_dry_run"
        }
    );
    print_author_workflow_active_promotion_boundary(file_written, persisted_catalog);
    println!(
        "next_action: {}",
        if file_written {
            "run_workflow_os_validate_then_review_active_workflow_before_runtime_use"
        } else {
            "rerun_without_dry_run_to_write_active_workflow_file"
        }
    );
    if file_written {
        println!("validate_command: workflow-os validate");
        let catalog = persisted_catalog.map_or_else(String::new, |persisted| {
            format!(" --catalog-root {}", persisted.catalog_root.display())
        });
        let archive_record = persisted_catalog
            .and_then(|persisted| persisted.stewardship_decision_id.as_ref())
            .map_or_else(String::new, |decision| {
                format!(" --persist-archive-record{catalog} --stewardship-decision-id {decision}")
            });
        println!("catalog_status_command: workflow-os author workflow catalog-status{catalog}");
        println!(
            "archive_preview_command: workflow-os author workflow archive-draft --draft {} --reviewer \"$REVIEWER\" --reason \"$REASON\"{archive_record} --dry-run",
            card.draft_path()
        );
    }
}

fn print_author_workflow_active_promotion_boundary(
    file_written: bool,
    persisted_catalog: Option<&PersistedAuthorWorkflowCatalogRecord>,
) {
    println!("files_written: {file_written}");
    println!("active_workflow_file_written: {file_written}");
    println!("draft_preserved: true");
    println!("workflow_promoted: {file_written}");
    println!("approval_persisted: false");
    println!(
        "catalog_record_persistence_requested: {}",
        persisted_catalog.is_some()
    );
    println!(
        "catalog_records_written: {}",
        file_written && persisted_catalog.is_some()
    );
    if let Some(persisted) = persisted_catalog {
        println!("catalog_record_id: {}", persisted.record_id.as_str());
        println!("catalog_root: {}", persisted.catalog_root.display());
        println!(
            "stewardship_decision_id: {}",
            persisted
                .stewardship_decision_id
                .as_ref()
                .map_or("not_available", |decision_id| decision_id.as_str())
        );
        println!(
            "stewardship_decision_verified: {}",
            persisted.stewardship_decision_id.is_some()
        );
    }
    println!("commands_executed: false");
    println!("providers_called: false");
    println!("runtime_state_created: false");
    println!("report_artifact_written: false");
    println!("privacy_boundary: bounded_codes_only_no_raw_payloads");
}

fn author_workflow_active_promotion_blocked_json(
    draft: &Path,
    active_path: &Path,
    candidate_workflow_id: &WorkflowId,
    blockers: &[String],
    warnings: &[String],
    validation_error_codes: &[String],
) -> String {
    format!(
        "{{\"author_workflow_active_promotion\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_active_promotion\",\"status\":\"active_promotion_blocked\",\"draft_path\":\"{}\",\"active_workflow_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"preflight_status\":\"blocked\",\"blockers\":{},\"warnings\":{},\"validation_error_codes\":{},\"pre_write_active_context_validated\":false,\"boundary\":{{\"files_written\":false,\"active_workflow_file_written\":false,\"draft_preserved\":true,\"workflow_promoted\":false,\"approval_persisted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false,\"report_artifact_written\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"resolve_preflight_blockers_then_rerun_active_promotion\"}}}}",
        json_escape(&draft.display().to_string()),
        json_escape(&active_path.display().to_string()),
        json_escape(candidate_workflow_id.as_str()),
        json_string_array_dynamic(blockers),
        json_string_array_dynamic(warnings),
        json_string_array_dynamic(validation_error_codes),
    )
}

fn author_workflow_active_promotion_json(
    review: &WorkflowDraftStewardReviewResult,
    active_path: &Path,
    status: &str,
    file_written: bool,
    persisted_catalog: Option<&PersistedAuthorWorkflowCatalogRecord>,
) -> String {
    let card = review.card();
    let catalog_record_id = persisted_catalog.map_or_else(
        || "null".to_owned(),
        |persisted| format!("\"{}\"", json_escape(persisted.record_id.as_str())),
    );
    let catalog_root = persisted_catalog.map_or_else(
        || "null".to_owned(),
        |persisted| {
            format!(
                "\"{}\"",
                json_escape(&persisted.catalog_root.display().to_string())
            )
        },
    );
    let stewardship_decision_id = persisted_catalog
        .and_then(|persisted| persisted.stewardship_decision_id.as_ref())
        .map_or_else(
            || "null".to_owned(),
            |decision_id| format!("\"{}\"", json_escape(decision_id.as_str())),
        );
    let stewardship_decision_verified =
        persisted_catalog.is_some_and(|persisted| persisted.stewardship_decision_id.is_some());
    format!(
        "{{\"{}\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"{}\",\"status\":\"{}\",\"draft_path\":\"{}\",\"active_workflow_path\":\"{}\",\"candidate_workflow_id\":\"{}\",\"draft_content_hash\":\"{}\",\"preflight_status\":\"{}\",\"warnings\":{},\"decision\":\"approved_for_promotion\",\"reviewer\":\"{}\",\"pre_write_active_context_validated\":true,\"post_write_project_validation\":\"{}\",\"boundary\":{{\"files_written\":{},\"active_workflow_file_written\":{},\"draft_preserved\":true,\"workflow_promoted\":{},\"approval_persisted\":false,\"catalog_record_persistence_requested\":{},\"catalog_records_written\":{},\"catalog_record_id\":{},\"catalog_root\":{},\"stewardship_decision_id\":{},\"stewardship_decision_verified\":{},\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false,\"report_artifact_written\":false}},\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\",\"next_action\":\"{}\"}}}}",
        if file_written {
            "author_workflow_active_promotion"
        } else {
            "author_workflow_active_promotion_dry_run"
        },
        if file_written {
            "author_workflow_active_promotion"
        } else {
            "author_workflow_active_promotion_dry_run"
        },
        status,
        json_escape(card.draft_path()),
        json_escape(&active_path.display().to_string()),
        json_escape(card.candidate_workflow_id().as_str()),
        json_escape(&card.draft_content_hash().to_string()),
        preflight_status_label(card.preflight_status()),
        json_string_array_dynamic(card.preflight_warnings()),
        json_escape(review.reviewer().as_str()),
        if file_written { "passed" } else { "not_run_dry_run" },
        file_written,
        file_written,
        file_written,
        persisted_catalog.is_some(),
        file_written && persisted_catalog.is_some(),
        catalog_record_id,
        catalog_root,
        stewardship_decision_id,
        stewardship_decision_verified,
        if file_written {
            "run_workflow_os_validate_then_review_active_workflow_before_runtime_use"
        } else {
            "rerun_without_dry_run_to_write_active_workflow_file"
        },
    )
}

fn author_workflow_file_output_result_json(
    recommendation: &WorkflowDiscoveryRecommendation,
    output: &Path,
    proposed_workflow_id: &WorkflowId,
) -> String {
    format!(
        "{{\"author_workflow_file_output\":{{\"schema_version\":\"workflowos.dev/v0\",\"mode\":\"author_workflow_file_output\",\"status\":\"inactive_draft_written\",\"source_recommendation_id\":\"{}\",\"proposed_workflow_id\":\"{}\",\"output_path\":\"{}\",\"draft_inactive\":true,\"draft_loaded_by_current_project_loader\":false,\"workflow_registered\":false,\"workflow_promoted\":false,\"commands_executed\":false,\"providers_called\":false,\"runtime_state_created\":false,\"next_action\":\"review_complete_required_fields_validate_then_plan_promotion_separately\"}}}}",
        json_escape(recommendation.id),
        json_escape(proposed_workflow_id.as_str()),
        json_escape(&output.display().to_string()),
    )
}

fn metadata_signal_codes(recommendation: &WorkflowDiscoveryRecommendation) -> Vec<&'static str> {
    recommendation
        .rationale_codes
        .iter()
        .copied()
        .filter(|code| code.starts_with("repo_metadata."))
        .collect()
}

fn recommendation_authoring_required(kind: WorkflowDiscoveryRecommendationKind) -> &'static str {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => {
            "author_and_review_workflow_spec_with_owner_policy_evidence_checks_side_effects_and_report_posture"
        }
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            "replace_placeholder_stewardship_and_escalation_fields_before_treating_governance_as_configured"
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            "define_validation_and_evidence_obligations_before_treating_checks_as_enforced"
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            "decide_and_document_side_effect_posture_before_any_write_capability"
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            "define_report_and_handoff_obligations_before_treating_work_as_closed"
        }
    }
}

fn recommendation_non_execution_boundary(
    kind: WorkflowDiscoveryRecommendationKind,
) -> &'static str {
    match kind {
        WorkflowDiscoveryRecommendationKind::CreateWorkflow => {
            "no_workflow_generated_no_file_written_no_command_executed"
        }
        WorkflowDiscoveryRecommendationKind::AssignOwnership => {
            "no_rbac_no_idp_no_paging_no_escalation_notification"
        }
        WorkflowDiscoveryRecommendationKind::AddEvidenceCheckRequirements => {
            "no_check_registered_no_check_executed_no_evidence_fabricated"
        }
        WorkflowDiscoveryRecommendationKind::AddSideEffectPosture => {
            "no_write_enabled_no_provider_mutation_no_side_effect_executed"
        }
        WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations => {
            "no_report_artifact_written_no_runtime_state_created_no_handoff_sent"
        }
    }
}

fn print_safe_repo_metadata(metadata: &SafeRepoMetadata) {
    println!("safe_repo_metadata:");
    println!(
        "  package_json: {}",
        presence_label(metadata.package_json.is_some())
    );
    if let Some(package_json) = &metadata.package_json {
        println!(
            "  package_manager: {}",
            package_json.package_manager.unwrap_or("not_available")
        );
        println!(
            "  package_scripts: {}",
            joined_codes(&package_json.common_script_keys)
        );
        println!(
            "  typescript: {}",
            presence_label(!package_json.typescript_markers.is_empty())
        );
        println!(
            "  typescript_markers: {}",
            joined_codes(&package_json.typescript_markers)
        );
    }
    println!(
        "  cargo_toml: {}",
        presence_label(metadata.ecosystem_files.contains(&"cargo_toml"))
    );
    println!(
        "  cargo_lock: {}",
        presence_label(metadata.cargo_lock_present)
    );
    println!(
        "  pyproject_toml: {}",
        presence_label(metadata.ecosystem_files.contains(&"pyproject_toml"))
    );
    println!(
        "  python_lock_files: {}",
        joined_codes(&metadata.python_lock_files)
    );
    println!(
        "  go_mod: {}",
        presence_label(metadata.ecosystem_files.contains(&"go_mod"))
    );
    println!("  go_sum: {}", presence_label(metadata.go_sum_present));
    println!("  github_workflows: {}", metadata.github_workflow_count);
    println!(
        "  source_dirs: {}",
        joined_codes(&metadata.conventional_source_dirs)
    );
    println!(
        "  test_dirs: {}",
        joined_codes(&metadata.conventional_test_dirs)
    );
    println!(
        "  workflow_os_scaffold_dirs: {}",
        joined_codes(&metadata.workflow_os_scaffold_dirs)
    );
    println!(
        "  readme: {}",
        presence_label(metadata.repo_documents.contains(&"readme"))
    );
    println!(
        "  license: {}",
        presence_label(metadata.repo_documents.contains(&"license"))
    );
    println!(
        "  contributing: {}",
        presence_label(metadata.repo_documents.contains(&"contributing"))
    );
    println!(
        "  security_policy: {}",
        presence_label(metadata.repo_documents.contains(&"security_policy"))
    );
}

fn print_ownership_escalation_check(check: &OwnershipEscalationCheck) {
    println!("ownership_escalation_check: {}", check.status_label());
    println!("ownership_escalation_findings: {}", check.issues.len());
    println!(
        "ownership_missing_owner: {}",
        check.count(OwnershipEscalationIssueCode::MissingOwner)
    );
    println!(
        "ownership_placeholder_owner: {}",
        check.count(OwnershipEscalationIssueCode::PlaceholderOwner)
    );
    println!(
        "escalation_missing_contact: {}",
        check.count(OwnershipEscalationIssueCode::MissingEscalation)
    );
    println!(
        "escalation_placeholder_contact: {}",
        check.count(OwnershipEscalationIssueCode::PlaceholderEscalation)
    );
    println!("lifecycle_warnings: {}", check.lifecycle_warning_count());
    println!(
        "authority_context_warnings: {}",
        check.count(OwnershipEscalationIssueCode::AuthorityContextRequired)
    );
    for issue in &check.issues {
        println!(
            "ownership_escalation_finding: target={}#{} code={} severity=warning",
            issue.target_kind.label(),
            issue.target_ordinal,
            issue.code.label()
        );
    }
}

fn print_spec_field_coverage_check(check: &SpecFieldCoverageCheck) {
    println!("spec_field_coverage_check: {}", check.status_label());
    println!(
        "spec_field_coverage_enforced: {}",
        check.count(SpecFieldCoverageCategory::Enforced)
    );
    println!(
        "spec_field_coverage_validated: {}",
        check.count(SpecFieldCoverageCategory::Validated)
    );
    println!(
        "spec_field_coverage_disclosed: {}",
        check.count(SpecFieldCoverageCategory::Disclosed)
    );
    println!(
        "spec_field_coverage_advisory: {}",
        check.count(SpecFieldCoverageCategory::Advisory)
    );
    println!(
        "spec_field_coverage_deferred: {}",
        check.count(SpecFieldCoverageCategory::Deferred)
    );
    for item in &check.items {
        println!(
            "spec_field_coverage_item: surface={} field={} posture={} code={}",
            item.surface.label(),
            item.field,
            item.posture,
            item.code
        );
    }
}

fn print_workflow_discovery_recommendations(recommendations: &[WorkflowDiscoveryRecommendation]) {
    println!(
        "workflow_discovery_recommendations: {}",
        recommendations.len()
    );
    for recommendation in recommendations {
        println!(
            "workflow_discovery_recommendation: id={} kind={} target={}#{} status={} summary={} rationale={} coverage={} ownership={} next_action={}",
            recommendation.id,
            recommendation.kind.label(),
            recommendation.target.surface.label(),
            recommendation.target.ordinal,
            recommendation.status.label(),
            recommendation.summary,
            joined_codes(&recommendation.rationale_codes),
            joined_codes(&recommendation.coverage_codes),
            joined_codes(&recommendation.ownership_issue_codes),
            recommendation.next_action
        );
    }
}

fn first_run_json(context: &FirstRunReportReadyContext) -> String {
    let sections = context
        .sections
        .iter()
        .map(|section| format!("\"{}\"", section_kind_label(section.kind())))
        .collect::<Vec<_>>()
        .join(",");
    let recommendations = context
        .recommendations
        .iter()
        .map(|recommendation| format!("\"{}\"", json_escape(recommendation)))
        .collect::<Vec<_>>()
        .join(",");
    let deferred_fields = context
        .governance_posture
        .deferred_fields
        .iter()
        .map(|field| format!("\"{}\"", json_escape(field)))
        .collect::<Vec<_>>()
        .join(",");
    let ownership_escalation_issues = context
        .ownership_escalation_check
        .issues
        .iter()
        .map(|issue| {
            format!(
                "{{\"target\":\"{}\",\"ordinal\":{},\"code\":\"{}\",\"severity\":\"warning\"}}",
                issue.target_kind.label(),
                issue.target_ordinal,
                issue.code.label()
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let spec_field_coverage = spec_field_coverage_check_json(&context.spec_field_coverage_check);
    let workflow_discovery_recommendations =
        workflow_discovery_recommendations_json(&context.workflow_discovery_recommendations);
    let recommendation_next_actions = json_string_array(&context.recommendation_next_actions);
    let safe_repo_metadata = safe_repo_metadata_json(&context.repo_metadata);
    let proportional_governance_assessments =
        first_run_proportional_governance_json(&context.proportional_governance_assessments);
    let authoritative_execution =
        first_run_authoritative_execution_json(context.authoritative_execution);
    format!(
        "{{\"first_run_report_ready\":true,\"mode\":\"report_ready_context\",\"validation\":\"passed\",\"scaffold_present\":{},\"git_repository_present\":{},\"spec_counts\":{{\"workflows\":{},\"skills\":{},\"policies\":{},\"tests\":{}}},\"safe_repo_metadata\":{},\"sections\":[{}],\"incomplete_work_disclosures\":{},\"known_limitations\":{},\"risks\":{},\"handoff_notes\":{},\"evidence\":\"not_available\",\"checks\":\"skipped\",\"side_effects\":\"none_skipped_unsupported\",\"governance_profile\":\"{}\",\"profile_posture\":\"{}\",\"profile_posture_scope\":\"{FIRST_RUN_PROFILE_SCOPE}\",\"repository_enforcement\":\"{FIRST_RUN_REPOSITORY_ENFORCEMENT}\",\"project_validation_path\":\"{}\",\"authoritative_execution\":{},\"proportional_governance_assessments\":{},\"governance_field_posture\":{{\"ownership\":\"{}\",\"escalation\":\"{}\",\"approvals\":\"{}\",\"policy_gates\":\"{}\",\"evidence\":\"{}\",\"checks\":\"{}\",\"side_effects\":\"{}\",\"audit_observability\":\"{}\",\"deferred_fields\":[{}]}},\"ownership_escalation_check\":{{\"status\":\"{}\",\"findings\":{},\"missing_owner\":{},\"placeholder_owner\":{},\"missing_escalation\":{},\"placeholder_escalation\":{},\"lifecycle_warnings\":{},\"authority_context_warnings\":{},\"issues\":[{}]}},\"spec_field_coverage_check\":{},\"workflow_discovery_recommendations\":{},\"recommendation_next_actions\":{},\"recommendations\":[{}]}}",
        context.scaffold_present,
        context.git_present,
        context.workflow_count,
        context.skill_count,
        context.policy_count,
        context.test_count,
        safe_repo_metadata,
        sections,
        context.incomplete_work.len(),
        context.known_limitations.len(),
        context.risks.len(),
        context.handoff_notes.len(),
        context.governance_posture.profile.profile_label(),
        context.governance_posture.profile.posture_label(),
        first_run_project_validation_posture(context),
        authoritative_execution,
        proportional_governance_assessments,
        context.governance_posture.ownership.label(),
        context.governance_posture.escalation.label(),
        context.governance_posture.approvals.label(),
        context.governance_posture.policy_gates.label(),
        context.governance_posture.evidence.label(),
        context.governance_posture.checks.label(),
        context.governance_posture.side_effects.label(),
        context.governance_posture.audit_observability.label(),
        deferred_fields,
        context.ownership_escalation_check.status_label(),
        context.ownership_escalation_check.issues.len(),
        context
            .ownership_escalation_check
            .count(OwnershipEscalationIssueCode::MissingOwner),
        context
            .ownership_escalation_check
            .count(OwnershipEscalationIssueCode::PlaceholderOwner),
        context
            .ownership_escalation_check
            .count(OwnershipEscalationIssueCode::MissingEscalation),
        context
            .ownership_escalation_check
            .count(OwnershipEscalationIssueCode::PlaceholderEscalation),
        context.ownership_escalation_check.lifecycle_warning_count(),
        context
            .ownership_escalation_check
            .count(OwnershipEscalationIssueCode::AuthorityContextRequired),
        ownership_escalation_issues,
        spec_field_coverage,
        workflow_discovery_recommendations,
        recommendation_next_actions,
        recommendations
    )
}

fn first_run_authoritative_execution_json(
    configuration: Option<AuthoritativeExecutionConfiguration>,
) -> serde_json::Value {
    match configuration {
        Some(configuration) => serde_json::json!({
            "declared": true,
            "supported": true,
            "enforced": true,
            "enforcement_scope": FIRST_RUN_PROJECT_VALIDATION_SCOPE,
            "profile": configuration.profile().label(),
            "local_check_profile": "workflow_os_project_validation",
            "local_check_ran_in_this_command": false,
        }),
        None => serde_json::json!({
            "declared": false,
            "supported": false,
            "enforced": false,
            "enforcement_scope": null,
            "local_check_ran_in_this_command": false,
        }),
    }
}

fn first_run_proportional_governance_json(
    assessments: &[FirstRunProportionalGovernanceAssessment],
) -> String {
    let items = assessments
        .iter()
        .map(|assessment| {
            let unknown_facts = assessment
                .unknown_facts
                .iter()
                .map(|fact| governance_unknown_fact_label(*fact))
                .collect::<Vec<_>>();
            format!(
                "{{\"workflow_id\":\"{}\",\"step_id\":\"{}\",\"execution\":\"{}\",\"disclosure\":\"{}\",\"completeness\":\"{}\",\"unknown_facts\":{},\"algorithm\":\"{}\",\"input_fingerprint\":\"{}\",\"decision_posture\":\"assessed_not_enforced\",\"persistence_posture\":\"not_persisted\"}}",
                json_escape(&assessment.workflow_id),
                json_escape(&assessment.step_id),
                governance_execution_label(assessment.execution),
                governance_disclosure_label(assessment.disclosure),
                governance_completeness_label(assessment.completeness),
                json_string_array(&unknown_facts),
                assessment.algorithm,
                assessment.input_fingerprint
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"status\":\"review_only\",\"count\":{},\"items\":[{}]}}",
        assessments.len(),
        items
    )
}

fn workflow_discovery_recommendations_json(
    recommendations: &[WorkflowDiscoveryRecommendation],
) -> String {
    let items = recommendations
        .iter()
        .map(|recommendation| {
            format!(
                "{{\"id\":\"{}\",\"kind\":\"{}\",\"target\":{{\"surface\":\"{}\",\"ordinal\":{}}},\"status\":\"{}\",\"summary\":\"{}\",\"rationale_codes\":{},\"coverage_codes\":{},\"ownership_issue_codes\":{},\"next_action\":\"{}\"}}",
                json_escape(recommendation.id),
                recommendation.kind.label(),
                recommendation.target.surface.label(),
                recommendation.target.ordinal,
                recommendation.status.label(),
                json_escape(recommendation.summary),
                json_string_array(&recommendation.rationale_codes),
                json_string_array(&recommendation.coverage_codes),
                json_string_array(&recommendation.ownership_issue_codes),
                recommendation.next_action
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"status\":\"review_only\",\"count\":{},\"items\":[{}]}}",
        recommendations.len(),
        items
    )
}

fn first_run_recommendation_detail_json(
    recommendation: &WorkflowDiscoveryRecommendation,
    draft_proposal: &GovernedWorkflowDraftProposal,
) -> String {
    format!(
        "{{\"first_run_recommendation_detail\":{{\"id\":\"{}\",\"kind\":\"{}\",\"target\":{{\"surface\":\"{}\",\"ordinal\":{}}},\"status\":\"{}\",\"review_posture\":\"review_only_not_active_workflow\",\"summary\":\"{}\",\"rationale_codes\":{},\"metadata_signals\":{},\"coverage_codes\":{},\"ownership_issue_codes\":{},\"next_action\":\"{}\",\"draft_proposal\":{{\"source_recommendation_id\":\"{}\",\"status\":\"{}\",\"proposed_lifecycle_status\":\"{}\",\"proposal_kind\":\"{}\",\"proposed_purpose_code\":\"{}\",\"required_authoring_decisions\":{},\"validation_expectations\":{},\"missing_required_fields\":{},\"non_goals\":{},\"privacy_boundary\":\"{}\"}},\"authoring_required\":\"{}\",\"what_workflow_os_did_not_do\":\"{}\",\"privacy_boundary\":\"bounded_codes_only_no_raw_payloads\"}}}}",
        json_escape(recommendation.id),
        recommendation.kind.label(),
        recommendation.target.surface.label(),
        recommendation.target.ordinal,
        recommendation.status.label(),
        json_escape(recommendation.summary),
        json_string_array(&recommendation.rationale_codes),
        json_string_array(&metadata_signal_codes(recommendation)),
        json_string_array(&recommendation.coverage_codes),
        json_string_array(&recommendation.ownership_issue_codes),
        recommendation.next_action,
        json_escape(draft_proposal.source_recommendation_id),
        draft_proposal.status,
        draft_proposal.proposed_lifecycle_status,
        draft_proposal.proposal_kind,
        json_escape(draft_proposal.proposed_purpose_code),
        json_string_array(&draft_proposal.required_authoring_decisions),
        json_string_array(&draft_proposal.validation_expectations),
        json_string_array(&draft_proposal.missing_required_fields),
        json_string_array(&draft_proposal.non_goals),
        draft_proposal.privacy_boundary,
        recommendation_authoring_required(recommendation.kind),
        recommendation_non_execution_boundary(recommendation.kind)
    )
}

fn safe_repo_metadata_json(metadata: &SafeRepoMetadata) -> String {
    let package_json = if let Some(package_json) = &metadata.package_json {
        format!(
            "{{\"present\":true,\"package_manager\":\"{}\",\"common_script_keys\":{},\"typescript_detected\":{},\"typescript_markers\":{}}}",
            json_escape(package_json.package_manager.unwrap_or("not_available")),
            json_string_array(&package_json.common_script_keys),
            !package_json.typescript_markers.is_empty(),
            json_string_array(&package_json.typescript_markers)
        )
    } else {
        "{\"present\":false,\"package_manager\":\"not_available\",\"common_script_keys\":[],\"typescript_detected\":false,\"typescript_markers\":[]}".to_string()
    };
    format!(
        "{{\"package_json\":{},\"cargo_toml_present\":{},\"cargo_lock_present\":{},\"pyproject_toml_present\":{},\"python_lock_files\":{},\"go_mod_present\":{},\"go_sum_present\":{},\"github_workflow_count\":{},\"github_actions_detected\":{},\"conventional_source_dirs\":{},\"conventional_test_dirs\":{},\"workflow_os_scaffold_dirs\":{},\"readme_present\":{},\"license_present\":{},\"contributing_present\":{},\"security_policy_present\":{}}}",
        package_json,
        metadata.ecosystem_files.contains(&"cargo_toml"),
        metadata.cargo_lock_present,
        metadata.ecosystem_files.contains(&"pyproject_toml"),
        json_string_array(&metadata.python_lock_files),
        metadata.ecosystem_files.contains(&"go_mod"),
        metadata.go_sum_present,
        metadata.github_workflow_count,
        metadata.github_actions_detected(),
        json_string_array(&metadata.conventional_source_dirs),
        json_string_array(&metadata.conventional_test_dirs),
        json_string_array(&metadata.workflow_os_scaffold_dirs),
        metadata.repo_documents.contains(&"readme"),
        metadata.repo_documents.contains(&"license"),
        metadata.repo_documents.contains(&"contributing"),
        metadata.repo_documents.contains(&"security_policy")
    )
}

fn spec_field_coverage_check_json(check: &SpecFieldCoverageCheck) -> String {
    let items = check
        .items
        .iter()
        .map(|item| {
            format!(
                "{{\"surface\":\"{}\",\"field\":\"{}\",\"category\":\"{}\",\"posture\":\"{}\",\"code\":\"{}\"}}",
                item.surface.label(),
                json_escape(item.field),
                item.category.label(),
                json_escape(item.posture),
                json_escape(item.code)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"status\":\"{}\",\"enforced\":{},\"validated\":{},\"disclosed\":{},\"advisory\":{},\"deferred\":{},\"items\":[{}]}}",
        check.status_label(),
        check.count(SpecFieldCoverageCategory::Enforced),
        check.count(SpecFieldCoverageCategory::Validated),
        check.count(SpecFieldCoverageCategory::Disclosed),
        check.count(SpecFieldCoverageCategory::Advisory),
        check.count(SpecFieldCoverageCategory::Deferred),
        items
    )
}

fn joined_codes(codes: &[&'static str]) -> String {
    if codes.is_empty() {
        "none".to_string()
    } else {
        codes.join("|")
    }
}

fn joined_dynamic_codes(codes: &[String]) -> String {
    if codes.is_empty() {
        "none".to_string()
    } else {
        codes.join("|")
    }
}

fn json_string_array(values: &[&'static str]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", json_escape(value)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn json_string_array_dynamic(values: &[String]) -> String {
    format!(
        "[{}]",
        values
            .iter()
            .map(|value| format!("\"{}\"", json_escape(value)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn presence_label(present: bool) -> &'static str {
    if present {
        "present"
    } else {
        "not_detected"
    }
}

fn section_kind_label(kind: WorkReportSectionKind) -> &'static str {
    match kind {
        WorkReportSectionKind::WorkPerformed => "work_performed",
        WorkReportSectionKind::EvidenceConsidered => "evidence_considered",
        WorkReportSectionKind::DecisionsMade => "decisions_made",
        WorkReportSectionKind::PolicyGatesEvaluated => "policy_gates_evaluated",
        WorkReportSectionKind::Approvals => "approvals",
        WorkReportSectionKind::ValidationAndQualityChecks => "validation_and_quality_checks",
        WorkReportSectionKind::SideEffects => "side_effects",
        WorkReportSectionKind::IncompleteOrDeferredWork => "incomplete_or_deferred_work",
        WorkReportSectionKind::KnownLimitations => "known_limitations",
        WorkReportSectionKind::Risks => "risks",
        WorkReportSectionKind::OperatorHandoffNotes => "operator_handoff_notes",
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ScaffoldKind {
    Plain,
    ManagedBlock,
}

fn repo_governance_scaffold_files(
    agent: AgentHarnessFlavor,
    authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
) -> Vec<(&'static str, String, ScaffoldKind)> {
    vec![
        (
            "workflow-os.yml",
            repo_governance_manifest(authoritative_governance),
            ScaffoldKind::Plain,
        ),
        (
            "workflows/first-run-governance.workflow.yml",
            repo_governance_workflow(authoritative_governance),
            ScaffoldKind::Plain,
        ),
        (
            "workflows/first-run-report-artifact.workflow.yml",
            repo_governance_artifact_workflow(authoritative_governance),
            ScaffoldKind::Plain,
        ),
        (
            "skills/first-run-report.skill.yml",
            repo_governance_skill(),
            ScaffoldKind::Plain,
        ),
        (
            "skills/first-run-report-artifact.skill.yml",
            repo_governance_artifact_skill(),
            ScaffoldKind::Plain,
        ),
        (
            "policies/default-governance.policy.yml",
            repo_governance_policy(),
            ScaffoldKind::Plain,
        ),
        (
            "policies/local.policy.yml",
            repo_governance_local_policy(),
            ScaffoldKind::Plain,
        ),
        (
            "policies/observe-and-report.policy.yml",
            repo_governance_observe_policy(),
            ScaffoldKind::Plain,
        ),
        (
            "tests/first-run-governance.test.yml",
            repo_governance_test(),
            ScaffoldKind::Plain,
        ),
        (
            "tests/first-run-report-artifact.test.yml",
            repo_governance_artifact_test(),
            ScaffoldKind::Plain,
        ),
        (
            ".workflow-os/README.md",
            repo_governance_setup_note(),
            ScaffoldKind::Plain,
        ),
        (
            "AGENTS.md",
            agent_harness_agents_file(agent, true),
            ScaffoldKind::ManagedBlock,
        ),
        (
            ".workflow-os/agent-harness-prompt.md",
            agent_harness_prompt_file(agent),
            ScaffoldKind::ManagedBlock,
        ),
    ]
}

fn plain_scaffold_file_content(
    path: &Path,
    generated: &str,
    force: bool,
    label: &'static str,
) -> Result<String, WorkflowOsError> {
    if !path.exists() || force {
        return Ok(generated.to_owned());
    }
    let existing = fs::read_to_string(path).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.init_repo_governance.read_failed",
            format!("failed to read existing {label}"),
        )
    })?;
    if existing == generated {
        return Ok(existing);
    }
    Err(WorkflowOsError::new(
        WorkflowOsErrorKind::InvalidState,
        "cli.init_repo_governance.file_exists",
        format!("{label} already exists; rerun with --force to replace it"),
    ))
}

fn repo_governance_manifest(
    authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
) -> String {
    let governance = if authoritative_governance.is_enabled() {
        "governance:
  authoritative_execution:
    profile: observe_and_report
    local_check_profile: workflow_os_project_validation
"
    } else {
        ""
    };
    format!(
        r"schema_version: workflowos.dev/v0
project:
  id: local/existing-repo
  name: Existing Repo Governed Work
  description: Minimal local governance envelope for agent-assisted work in this repository.
{governance}layout:
  workflows: workflows
  skills: skills
  policies: policies
  tests: tests
config:
  - environment: local
    vars:
      - name: governance_mode
        value: first-run
"
    )
}

fn print_scaffold_authoritative_governance_posture(
    selection: AuthoritativeGovernanceScaffoldSelection,
) {
    if selection.is_enabled() {
        println!("authoritative_execution: enabled");
        println!("authoritative_execution_profile: observe_and_report");
        println!("authoritative_execution_local_check_profile: workflow_os_project_validation");
    } else {
        println!("authoritative_execution: disabled");
    }
}

fn repo_governance_workflow(
    authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
) -> String {
    let workflow = r"schema_version: workflowos.dev/v0
id: local/first-run-governance
version: v0
display_name: First-Run Governed Work
description: Map the initial governed-work posture for this repository and require human approval before the mock report step.
owner:
  owning_team: local-maintainers
  maintainer: local-maintainer
  escalation_contact: local-maintainer
  lifecycle_status: stable
autonomy_level: level_2
triggers:
  - id: manual-start
    kind: manual
state_model:
  type: inline
  states:
    - scoped
    - approved
    - reported
steps:
  - id: first-run-report
    skill_ref:
      id: local/first-run-report
      version: v0
    input_mapping:
      - from:
          type: literal
          value: first-run-governed-work
        to: task
    policy_requirements:
      - id: local/allow
    idempotency_key_strategy:
      type: derived
    approval_policy:
      policy:
        id: default/governed-work
    timeout:
      duration: 5m
    terminal_behavior: fail_workflow
approval_requirements:
  - id: human-first-run-review
    reason: Human review is required before accepting the first-run governed-work report posture.
    expires_after:
      duration: 30m
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
    - PolicyDecisionRecorded
    - ApprovalRequested
    - ApprovalGranted
    - SkillInvocationSucceeded
  store_references_only: true
observability_requirements:
  metrics:
    - workflow_latency
    - policy_decision_count
    - approval_wait_time
    - skill_latency
  tracing: true
  latency_tracking: true
tags:
  - first-run
  - governed-work-pattern
  - local-first
";
    if !authoritative_governance.is_enabled() {
        return workflow.to_owned();
    }
    workflow.replace(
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
    )
}

fn repo_governance_skill() -> String {
    r"schema_version: workflowos.dev/v0
id: local/first-run-report
version: v0
display_name: First-Run Governance Report
description: Generated first-run report skill; mockable for the demo path and handled by a bounded trusted local analyzer only through the explicit artifact command.
owner:
  owning_team: local-maintainers
  maintainer: local-maintainer
  escalation_contact: local-maintainer
  lifecycle_status: stable
input_contract:
  fields:
    - name: task
      field_type: string
      description: Non-secret governed-work task label.
  required:
    - task
output_contract:
  fields:
    - name: summary
      field_type: string
      description: Bounded first-run governance summary.
  required:
    - summary
allowed_capabilities:
  - name: local.read
failure_modes:
  - code: insufficient_context
    description: Required non-secret context is missing.
    retryable: false
evaluation_criteria:
  - name: governed_work_pattern_posture
    description: Summary should disclose goal, context, evidence, checks, approvals, side effects, risks, and deferred workflow recommendations.
retry_compatibility: requires_policy
approval_sensitivity: medium
audit_requirements:
  required: true
  events:
    - SkillInvocationRequested
    - SkillInvocationSucceeded
  store_references_only: true
observability_requirements:
  metrics:
    - skill_latency
  tracing: true
  latency_tracking: true
tags:
  - first-run
  - report-posture
  - local-first
"
    .to_owned()
}

fn repo_governance_artifact_workflow(
    authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
) -> String {
    let workflow = r"schema_version: workflowos.dev/v0
id: local/first-run-report-artifact
version: v0
display_name: First-Run Governed Report Artifact
description: Produce one bounded local first-run WorkReport artifact under Core-derived proportional governance.
owner:
  owning_team: local-maintainers
  maintainer: local-maintainer
  escalation_contact: local-maintainer
  lifecycle_status: stable
autonomy_level: level_1
triggers:
  - id: explicit-local-artifact-request
    kind: manual
state_model:
  type: inline
  states:
    - scoped
    - reported
steps:
  - id: first-run-report
    skill_ref:
      id: local/first-run-report-artifact
      version: v0
    input_mapping:
      - from:
          type: literal
          value: first-run-governed-report-artifact
        to: task
    policy_requirements:
      - id: default/observe-and-report
      - id: local/allow
    idempotency_key_strategy:
      type: derived
    timeout:
      duration: 5m
    terminal_behavior: fail_workflow
cancellation_behavior: stop
audit_requirements:
  required: true
  events:
    - RunCreated
    - PolicyDecisionRecorded
    - SkillInvocationSucceeded
  store_references_only: true
observability_requirements:
  metrics:
    - workflow_latency
    - policy_decision_count
    - skill_latency
  tracing: true
  latency_tracking: true
tags:
  - first-run
  - governed-report-artifact
  - local-first
";
    if !authoritative_governance.is_enabled() {
        return workflow.to_owned();
    }
    workflow.replace(
        "    idempotency_key_strategy:\n      type: derived\n",
        r"    local_check_requirements:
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
    idempotency_key_strategy:
      type: derived
",
    )
}

fn repo_governance_artifact_skill() -> String {
    r"schema_version: workflowos.dev/v0
id: local/first-run-report-artifact
version: v0
display_name: First-Run Governed Report Artifact
description: Bounded trusted local analyzer used only by the explicit first-run artifact command.
owner:
  owning_team: local-maintainers
  maintainer: local-maintainer
  escalation_contact: local-maintainer
  lifecycle_status: stable
input_contract:
  fields:
    - name: task
      field_type: string
      description: Non-secret governed-work task label.
  required:
    - task
output_contract:
  fields:
    - name: summary
      field_type: string
      description: Bounded first-run governance summary.
  required:
    - summary
allowed_capabilities:
  - name: local.read
failure_modes:
  - code: insufficient_context
    description: Required non-secret context is missing.
    retryable: false
evaluation_criteria:
  - name: governed_work_pattern_posture
    description: Summary discloses bounded analysis, validation, local artifact posture, and deferred work.
retry_compatibility: requires_policy
approval_sensitivity: low
audit_requirements:
  required: true
  events:
    - SkillInvocationRequested
    - SkillInvocationSucceeded
  store_references_only: true
observability_requirements:
  metrics:
    - skill_latency
  tracing: true
  latency_tracking: true
tags:
  - first-run
  - governed-report-artifact
  - local-first
"
    .to_owned()
}

fn repo_governance_policy() -> String {
    r"schema_version: workflowos.dev/v0
id: default/governed-work
name: Default Governed Work Policy
description: Conservative local policy requiring approval before first-run governed work.
rules:
  - id: require-human-approval
    effect: require_approval
"
    .to_owned()
}

fn repo_governance_local_policy() -> String {
    r"schema_version: workflowos.dev/v0
id: local/allow
name: Local Allow Policy
description: Conservative local policy requirement for first-run governed work.
rules:
  - id: allow-local-read
    effect: allow_local
"
    .to_owned()
}

fn repo_governance_observe_policy() -> String {
    r"schema_version: workflowos.dev/v0
id: default/observe-and-report
name: Observe And Report Policy
description: Allow the exact bounded local report operation while Core derives proportional governance from current facts.
rules:
  - id: allow-bounded-local-report
    effect: allow_local
"
    .to_owned()
}

fn repo_governance_test() -> String {
    r"schema_version: workflowos.dev/v0
id: local/first-run-governance-basic
name: First-run governed work validates and pauses for approval
target:
  id: local/first-run-governance
  version: v0
assertions:
  - id: approval-required
    description: First-run governed work requires human approval before report posture is accepted.
  - id: no-real-command-execution
    description: The generated project uses a mockable local skill placeholder and does not enable arbitrary command execution.
  - id: report-posture
    description: The generated workflow tees up evidence, checks, side-effect disclosure, risks, and workflow recommendation posture.
"
    .to_owned()
}

fn repo_governance_artifact_test() -> String {
    r"schema_version: workflowos.dev/v0
id: local/first-run-report-artifact-basic
name: First-run report artifact remains bounded and proportionally governed
target:
  id: local/first-run-report-artifact
  version: v0
assertions:
  - id: no-declared-human-gate
    description: The artifact contract declares no human approval minimum; Core derives the route from current facts.
  - id: authoritative-project-validation
    description: The artifact contract requires fresh authoritative Workflow OS project validation.
  - id: no-external-capability
    description: The bounded analyzer declares no provider, network, command, or external write capability.
  - id: local-report-only
    description: The explicit command may create durable local run state and one create-only WorkReport artifact.
"
    .to_owned()
}

fn repo_governance_setup_note() -> String {
    r"# Workflow OS Existing Repo Governance

This repository has been scaffolded as a local Workflow OS project.

The first-run workflow is:

```sh
workflow-os validate
workflow-os first-run
workflow-os first-run --write-report-artifact
workflow-os --mock-all-local-skills run local/first-run-governance
```

The report command starts a new analysis each time. Save the printed run ID. Use the result's inspect command to read history or exact_retry to retry the same completed run, not to check changed files.

This scaffold applies the default Governed Work Pattern posture: bounded goal, context, evidence, checks, approval, side-effect disclosure, risks, skipped work, final report closure, and future workflow recommendations.

Current boundaries:

- The generated skill remains a mockable placeholder for ordinary `run`; only `first-run --write-report-artifact` registers the exact bounded trusted analysis handler.
- `--mock-all-local-skills` is a local preview convenience, not proof of real command execution.
- Workflow OS governs; agents or humans execute unsupported repository work.
- The explicit artifact path writes local governed run state and one WorkReport artifact only. This scaffold does not execute arbitrary shell commands, write to providers, create branches, open PRs, rerun CI, publish reports, host agents, enable recursive agents, or enable Level 3/4 autonomy.
"
    .to_owned()
}

fn scaffold_file_content(
    path: &Path,
    generated: &str,
    force: bool,
    label: &'static str,
) -> Result<String, WorkflowOsError> {
    if !path.exists() || force {
        return Ok(generated.to_owned());
    }
    let existing = fs::read_to_string(path).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.init_agent_harness.read_failed",
            "failed to read existing scaffold target",
        )
    })?;
    let generated_block = managed_block(generated)?;
    if let Some(updated) = replace_managed_block(&existing, generated_block.as_str()) {
        return Ok(updated);
    }
    if label == "AGENTS.md" {
        return Ok(append_managed_block(&existing, generated_block.as_str()));
    }
    Err(WorkflowOsError::new(
        WorkflowOsErrorKind::InvalidState,
        "cli.init_agent_harness.unmanaged_file",
        format!("{label} has unmanaged content; rerun with --force to replace it"),
    ))
}

fn apply_scaffold_target(
    path: &Path,
    label: &str,
    content: &str,
    force: bool,
    dry_run: bool,
) -> Result<(), WorkflowOsError> {
    if fs::metadata(path).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.len() == content.len() as u64
            && fs::read(path).is_ok_and(|existing| existing == content.as_bytes())
    }) {
        println!("unchanged: {label}");
        return Ok(());
    }
    if dry_run {
        println!("would_write: {label}");
    }
    if label == "AGENTS.md" {
        print_agent_harness_preservation_notice(path, force, dry_run);
    }
    if !dry_run {
        write_scaffold_file(path, content)?;
        println!("created_or_updated: {label}");
    }
    Ok(())
}

fn write_scaffold_file(path: &Path, content: &str) -> Result<(), WorkflowOsError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::InvalidState,
                "cli.init_agent_harness.create_dir_failed",
                "failed to create scaffold directory",
            )
        })?;
    }
    fs::write(path, content).map_err(|_| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "cli.init_agent_harness.write_failed",
            "failed to write scaffold file",
        )
    })
}

fn replace_managed_block(existing: &str, replacement_block: &str) -> Option<String> {
    let begin = existing.find(AGENT_HARNESS_BEGIN)?;
    let end_start = existing.find(AGENT_HARNESS_END)?;
    if end_start < begin {
        return None;
    }
    let end = end_start + AGENT_HARNESS_END.len();
    let mut output = String::new();
    output.push_str(&existing[..begin]);
    output.push_str(replacement_block);
    output.push_str(&existing[end..]);
    Some(output)
}

fn append_managed_block(existing: &str, replacement_block: &str) -> String {
    let mut output = existing.to_owned();
    if !output.ends_with('\n') {
        output.push('\n');
    }
    if !output.ends_with("\n\n") {
        output.push('\n');
    }
    output.push_str(replacement_block);
    if !output.ends_with('\n') {
        output.push('\n');
    }
    output
}

fn print_agent_harness_preservation_notice(path: &Path, force: bool, dry_run: bool) {
    if !path.exists() {
        return;
    }
    let existing = fs::read_to_string(path).unwrap_or_default();
    let has_managed_block =
        existing.contains(AGENT_HARNESS_BEGIN) && existing.contains(AGENT_HARNESS_END);
    if force {
        if dry_run {
            println!("would_replace_existing_agent_guidance: AGENTS.md");
        } else {
            println!("replaced_existing_agent_guidance: AGENTS.md");
        }
    } else if has_managed_block {
        if dry_run {
            println!("would_update_managed_agent_guidance: AGENTS.md");
        } else {
            println!("updated_managed_agent_guidance: AGENTS.md");
        }
    } else if dry_run {
        println!("would_preserve_unmanaged_agent_guidance: AGENTS.md");
        println!("would_append_managed_agent_guidance: AGENTS.md");
    } else {
        println!("preserved_unmanaged_agent_guidance: AGENTS.md");
        println!("appended_managed_agent_guidance: AGENTS.md");
    }
}

fn managed_block(content: &str) -> Result<String, WorkflowOsError> {
    let begin = content.find(AGENT_HARNESS_BEGIN).ok_or_else(|| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::Internal,
            "cli.init_agent_harness.template_invalid",
            "generated scaffold template is invalid",
        )
    })?;
    let end_start = content.find(AGENT_HARNESS_END).ok_or_else(|| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::Internal,
            "cli.init_agent_harness.template_invalid",
            "generated scaffold template is invalid",
        )
    })?;
    let end = end_start + AGENT_HARNESS_END.len();
    Ok(content[begin..end].to_owned())
}

fn agent_harness_agents_file(
    agent: AgentHarnessFlavor,
    repo_governance_setup_note_available: bool,
) -> String {
    let local_guidance = if repo_governance_setup_note_available {
        "- Read `.workflow-os/README.md` and `.workflow-os/agent-harness-prompt.md` before governed work."
    } else {
        "- Read `.workflow-os/agent-harness-prompt.md` before governed work."
    };
    format!(
        r"# Workflow OS Agent Instructions

{begin}
Agent executes. Workflow OS governs.

Audience: {audience}

Before changing this repository:
- Read this repository's engineering standard or contribution guide if one exists.
{local_guidance}
- Validate project state before implementation when the phase requires it.
- Start or resume the relevant governed workflow when required by the user or sprint plan.
- Treat approval checkpoints as mandatory governed boundaries.
- Stay inside the approved phase scope and call out deferred work explicitly.

Do not invent or hand-edit workflow state, approvals, evidence, audit events, work reports, validation results, or command outputs.

Unsupported in this scaffold:
- automatic workflow execution;
- automatic approval decisions;
- automatic local check execution or handler registration;
- automatic report artifact generation outside the explicit `workflow-os first-run --write-report-artifact` path;
- write-capable adapters;
- hosted or distributed execution;
- higher-autonomy operation.

Use the repository-local `.workflow-os/agent-harness-prompt.md` for the current local agent loop.
{end}
",
        begin = AGENT_HARNESS_BEGIN,
        end = AGENT_HARNESS_END,
        audience = agent.audience_label(),
        local_guidance = local_guidance,
    )
}

fn agent_harness_prompt_file(agent: AgentHarnessFlavor) -> String {
    format!(
        r"# Workflow OS Agent Harness Prompt

{begin}
Agent executes. Workflow OS governs.

Use Workflow OS as the governing layer for this repository.

Agent profile: {audience}

Before implementing:
- read the engineering standard and active phase documentation;
- validate the project when required;
- use the governed workflow as the source of truth for phase scope, approvals, checks, and reports.

While working:
- do not bypass validation, policy, approvals, or failed checks;
- do not mutate Workflow OS state files by hand;
- do not replace deterministic governance with model self-review;
- do not invent workflow state, approvals, evidence, audit events, work reports, validation results, or command outputs;
- do not claim unsupported runtime, write, hosted, or higher-autonomy capabilities.

When finished, report:
- scope completed;
- scope explicitly not completed;
- validation commands and results;
- remaining limitations;
- recommended next phase.
{end}
",
        begin = AGENT_HARNESS_BEGIN,
        end = AGENT_HARNESS_END,
        audience = agent.audience_label(),
    )
}

fn local_backend(invocation: &Invocation) -> Result<LocalStateBackend, WorkflowOsError> {
    LocalStateBackend::new(invocation.state_dir())
}

fn local_registry(invocation: &Invocation) -> Result<LocalSkillRegistry, WorkflowOsError> {
    if !invocation.mock_all_local_skills {
        return Ok(LocalSkillRegistry::new());
    }
    let project_dir = &invocation.project_dir;
    let load_result = load_project(project_dir);
    let Some(bundle) = load_result.bundle else {
        return Err(WorkflowOsError::validation(
            "cli.project.load_failed",
            "project could not be loaded for local skill registration",
        )
        .with_diagnostics(load_result.diagnostics));
    };
    let mut registry = LocalSkillRegistry::new();
    for skill in bundle.skills {
        if is_github_read_only_skill(&skill.definition) {
            registry.register(
                skill.definition.id,
                skill.definition.version,
                Box::new(CliGitHubReadOnlyFixtureHandler {
                    project_dir: project_dir.clone(),
                }),
            );
        } else if is_jira_read_only_skill(&skill.definition) {
            registry.register(
                skill.definition.id,
                skill.definition.version,
                Box::new(CliJiraReadOnlyFixtureHandler {
                    project_dir: project_dir.clone(),
                }),
            );
        } else if is_ci_read_only_skill(&skill.definition) {
            registry.register(
                skill.definition.id,
                skill.definition.version,
                Box::new(CliCiReadOnlyFixtureHandler {
                    project_dir: project_dir.clone(),
                }),
            );
        } else if skill.definition.adapter_requirements.is_empty()
            && skill.definition.id.as_str().starts_with("local/")
        {
            registry.register(
                skill.definition.id,
                skill.definition.version,
                Box::new(CliLocalSkillHandler),
            );
        }
    }
    Ok(registry)
}

fn is_github_read_only_skill(skill: &SkillDefinition) -> bool {
    skill.adapter_requirements.iter().any(|adapter| {
        adapter.adapter_id.as_str() == "symbolic/github-read-only"
            && adapter
                .capabilities
                .iter()
                .any(|capability| capability == "external.read")
    })
}

fn is_jira_read_only_skill(skill: &SkillDefinition) -> bool {
    skill.adapter_requirements.iter().any(|adapter| {
        adapter.adapter_id.as_str() == "symbolic/jira-read-only"
            && adapter
                .capabilities
                .iter()
                .any(|capability| capability == "external.read")
    })
}

fn is_ci_read_only_skill(skill: &SkillDefinition) -> bool {
    skill.adapter_requirements.iter().any(|adapter| {
        matches!(
            adapter.adapter_id.as_str(),
            "symbolic/ci-read-only" | "symbolic/github-actions-read-only"
        ) && adapter
            .capabilities
            .iter()
            .any(|capability| capability == "external.read")
    })
}

struct CliLocalSkillHandler;

impl SkillHandler for CliLocalSkillHandler {
    fn invoke(&self, input: SkillInput) -> Result<SkillOutput, WorkflowOsError> {
        let mut values = BTreeMap::new();
        let summary = input
            .values
            .get("request")
            .cloned()
            .or_else(|| input.values.values().next().cloned())
            .unwrap_or_else(|| "completed".to_owned());
        values.insert("summary".to_owned(), summary);
        if input.skill_id.as_str().starts_with("local/check-") {
            values.insert("local_check_status".to_owned(), "mocked".to_owned());
        }
        Ok(SkillOutput::new(
            values,
            Some(format!("mock-local-cli-output/{}", input.run_id)),
        ))
    }
}

struct CliGitHubReadOnlyFixtureHandler {
    project_dir: PathBuf,
}

impl SkillHandler for CliGitHubReadOnlyFixtureHandler {
    fn invoke(&self, input: SkillInput) -> Result<SkillOutput, WorkflowOsError> {
        let owner = required_input(&input, "owner", "GitHub")?;
        let repo = required_input(&input, "repo", "GitHub")?;
        let pull_number = required_input(&input, "pull_number", "GitHub")?;
        let reference = input
            .values
            .get("ref")
            .cloned()
            .unwrap_or_else(|| "main".to_owned());
        let fixture_root = self.project_dir.join("fixtures").join("github");
        let client = github_fixture_client(&fixture_root, &owner, &repo, &pull_number, &reference)?;
        let config = GitHubReadOnlyConfig::fixture().map_err(adapter_error)?;
        let adapter = GitHubReadOnlyAdapter::new(config, client);

        let mut metadata = BTreeMap::from([
            ("owner".to_owned(), owner.clone()),
            ("repo".to_owned(), repo.clone()),
            ("pull_number".to_owned(), pull_number.clone()),
            ("ref".to_owned(), reference),
        ]);
        let mut pr_request = github_read_request(
            github_actions::PULL_REQUEST_METADATA,
            ActorId::new("system/github-read-only-example")?,
            input.correlation_id.clone(),
            metadata.clone(),
            AdapterOperationMode::Fixture,
            fixture_policy_precheck("policy.fixture.github_read"),
        )
        .map_err(adapter_error)?;
        attach_run_scope(&mut pr_request, &input);
        let pr = adapter
            .read_pull_request_metadata(
                &pr_request,
                &owner,
                &repo,
                parse_pull_number(&pull_number)?,
            )
            .map_err(adapter_error)?;

        metadata.insert("action".to_owned(), "changed-files".to_owned());
        let mut files_request = github_read_request(
            github_actions::PULL_REQUEST_CHANGED_FILES,
            ActorId::new("system/github-read-only-example")?,
            input.correlation_id.clone(),
            metadata,
            AdapterOperationMode::Fixture,
            fixture_policy_precheck("policy.fixture.github_read"),
        )
        .map_err(adapter_error)?;
        attach_run_scope(&mut files_request, &input);
        let files = adapter
            .read_pull_request_changed_files(
                &files_request,
                &owner,
                &repo,
                parse_pull_number(&pull_number)?,
            )
            .map_err(adapter_error)?;

        let mut values = BTreeMap::new();
        values.insert(
            "summary".to_owned(),
            format!(
                "review-context: {}; {}; adapter_contract_telemetry_records=2",
                pr.response.summary, files.response.summary
            ),
        );
        Ok(SkillOutput::new(
            values,
            Some(format!(
                "github-read-only-fixture/{owner}/{repo}/pull/{pull_number}"
            )),
        )
        .with_adapter_telemetry(vec![
            AdapterTelemetryRecord::new(pr.invocation, pr.observability),
            AdapterTelemetryRecord::new(files.invocation, files.observability),
        ]))
    }
}

struct CliJiraReadOnlyFixtureHandler {
    project_dir: PathBuf,
}

impl SkillHandler for CliJiraReadOnlyFixtureHandler {
    fn invoke(&self, input: SkillInput) -> Result<SkillOutput, WorkflowOsError> {
        let issue_key = required_input(&input, "issue_key", "Jira")?;
        let fixture_root = self.project_dir.join("fixtures").join("jira");
        let client = jira_fixture_client(&fixture_root, &issue_key)?;
        let config = JiraReadOnlyConfig::fixture().map_err(adapter_error)?;
        let adapter = JiraReadOnlyAdapter::new(config, client);

        let metadata = BTreeMap::from([("issue_key".to_owned(), issue_key.clone())]);
        let mut issue_request = jira_read_request(
            jira_actions::ISSUE_METADATA,
            ActorId::new("system/jira-read-only-example")?,
            input.correlation_id.clone(),
            metadata.clone(),
            AdapterOperationMode::Fixture,
            fixture_policy_precheck("policy.fixture.jira_read"),
        )
        .map_err(adapter_error)?;
        attach_run_scope(&mut issue_request, &input);
        let issue = adapter
            .read_issue_metadata(&issue_request, &issue_key)
            .map_err(adapter_error)?;

        let mut description_request = jira_read_request(
            jira_actions::ISSUE_DESCRIPTION,
            ActorId::new("system/jira-read-only-example")?,
            input.correlation_id.clone(),
            metadata.clone(),
            AdapterOperationMode::Fixture,
            fixture_policy_precheck("policy.fixture.jira_read"),
        )
        .map_err(adapter_error)?;
        attach_run_scope(&mut description_request, &input);
        let description = adapter
            .read_issue_description(&description_request, &issue_key)
            .map_err(adapter_error)?;

        let mut comments_request = jira_read_request(
            jira_actions::ISSUE_COMMENTS,
            ActorId::new("system/jira-read-only-example")?,
            input.correlation_id.clone(),
            metadata,
            AdapterOperationMode::Fixture,
            fixture_policy_precheck("policy.fixture.jira_read"),
        )
        .map_err(adapter_error)?;
        attach_run_scope(&mut comments_request, &input);
        let comments = adapter
            .read_issue_comments(&comments_request, &issue_key)
            .map_err(adapter_error)?;

        let mut values = BTreeMap::new();
        values.insert(
            "summary".to_owned(),
            format!(
                "intake-quality: {}; {}; {}; adapter_contract_telemetry_records=3",
                issue.response.summary, description.response.summary, comments.response.summary
            ),
        );
        Ok(SkillOutput::new(
            values,
            Some(format!("jira-read-only-fixture/issue/{issue_key}")),
        )
        .with_adapter_telemetry(vec![
            AdapterTelemetryRecord::new(issue.invocation, issue.observability),
            AdapterTelemetryRecord::new(description.invocation, description.observability),
            AdapterTelemetryRecord::new(comments.invocation, comments.observability),
        ]))
    }
}

struct CliCiReadOnlyFixtureHandler {
    project_dir: PathBuf,
}

impl SkillHandler for CliCiReadOnlyFixtureHandler {
    fn invoke(&self, input: SkillInput) -> Result<SkillOutput, WorkflowOsError> {
        let owner = required_input(&input, "owner", "CI")?;
        let repo = required_input(&input, "repo", "CI")?;
        let run_id = required_input(&input, "ci_run_id", "CI")?;
        let job_id = required_input(&input, "job_id", "CI")?;
        let reference = input
            .values
            .get("ref")
            .cloned()
            .unwrap_or_else(|| "main".to_owned());
        let fixture_root = self.project_dir.join("fixtures").join("github-actions");
        let client = ci_fixture_client(&fixture_root, &owner, &repo, &run_id, &job_id, &reference)?;
        let config = GitHubActionsReadOnlyConfig::fixture().map_err(adapter_error)?;
        let adapter = GitHubActionsReadOnlyAdapter::new(config, client);

        let metadata = BTreeMap::from([
            ("owner".to_owned(), owner.clone()),
            ("repo".to_owned(), repo.clone()),
            ("run_id".to_owned(), run_id.clone()),
            ("job_id".to_owned(), job_id.clone()),
            ("ref".to_owned(), reference),
        ]);
        let run_request =
            ci_fixture_request(ci_actions::WORKFLOW_RUN_METADATA, &input, metadata.clone())?;
        let run = adapter
            .read_workflow_run_metadata(&run_request, &owner, &repo, &run_id)
            .map_err(adapter_error)?;

        let jobs_request =
            ci_fixture_request(ci_actions::JOB_STATUS_SUMMARY, &input, metadata.clone())?;
        let jobs = adapter
            .read_workflow_jobs(&jobs_request, &owner, &repo, &run_id)
            .map_err(adapter_error)?;

        let failure_request =
            ci_fixture_request(ci_actions::FAILURE_SUMMARY, &input, metadata.clone())?;
        let failure = adapter
            .read_failure_summary(&failure_request, &owner, &repo, &run_id)
            .map_err(adapter_error)?;

        let log_request = ci_fixture_request(ci_actions::LOG_REFERENCE, &input, metadata.clone())?;
        let log_reference = adapter
            .read_log_reference(&log_request, &owner, &repo, &run_id)
            .map_err(adapter_error)?;

        let excerpt_request = ci_fixture_request(ci_actions::LOG_EXCERPT, &input, metadata)?;
        let excerpt = adapter
            .read_log_excerpt(&excerpt_request, &owner, &repo, &job_id)
            .map_err(adapter_error)?;

        let mut values = BTreeMap::new();
        values.insert(
            "summary".to_owned(),
            format!(
                "ci-failure-diagnosis: {}; {}; {}; {}; {}; escalation_recommendation=manual_review_if_ambiguous; adapter_contract_telemetry_records=5",
                run.response.summary,
                jobs.response.summary,
                failure.response.summary,
                log_reference.response.summary,
                excerpt.response.summary
            ),
        );
        Ok(SkillOutput::new(
            values,
            Some(format!(
                "github-actions-read-only-fixture/{owner}/{repo}/run/{run_id}"
            )),
        )
        .with_adapter_telemetry(vec![
            AdapterTelemetryRecord::new(run.invocation, run.observability),
            AdapterTelemetryRecord::new(jobs.invocation, jobs.observability),
            AdapterTelemetryRecord::new(failure.invocation, failure.observability),
            AdapterTelemetryRecord::new(log_reference.invocation, log_reference.observability),
            AdapterTelemetryRecord::new(excerpt.invocation, excerpt.observability),
        ]))
    }
}

fn ci_fixture_request(
    action: &'static str,
    input: &SkillInput,
    metadata: BTreeMap<String, String>,
) -> Result<workflow_core::AdapterRequest, WorkflowOsError> {
    let mut request = github_actions_read_request(
        action,
        ActorId::new("system/ci-read-only-example")?,
        input.correlation_id.clone(),
        metadata,
        AdapterOperationMode::Fixture,
        fixture_policy_precheck("policy.fixture.ci_read"),
    )
    .map_err(adapter_error)?;
    attach_run_scope(&mut request, input);
    Ok(request)
}

fn attach_run_scope(request: &mut workflow_core::AdapterRequest, input: &SkillInput) {
    request.run_scope = Some(AdapterRunScope {
        workflow_run_id: input.run_id.clone(),
        workflow_id: input.workflow_id.clone(),
        workflow_version: input.workflow_version.clone(),
        schema_version: input.schema_version.clone(),
        spec_hash: input.spec_hash.clone(),
    });
    request.input_reference = Some(format!(
        "adapter-fixture-input/{}/{}/{}",
        input.run_id, input.step_id, input.skill_id
    ));
}

fn github_fixture_client(
    fixture_root: &Path,
    owner: &str,
    repo: &str,
    pull_number: &str,
    reference: &str,
) -> Result<GitHubFixtureClient, WorkflowOsError> {
    let repo_json = read_fixture(fixture_root, "repository.json")?;
    let pr_json = read_fixture(fixture_root, &format!("pull-{pull_number}.json"))?;
    let files_json = read_fixture(fixture_root, &format!("pull-{pull_number}-files.json"))?;
    let comments_json = read_fixture(fixture_root, &format!("pull-{pull_number}-comments.json"))
        .unwrap_or_else(|_| "[]".to_owned());
    let checks_json = read_fixture(fixture_root, &format!("checks-{reference}.json"))
        .unwrap_or_else(|_| r#"{"check_runs":[]}"#.to_owned());
    let diff = read_fixture(fixture_root, &format!("pull-{pull_number}.diff"))
        .unwrap_or_else(|_| String::new());

    Ok(GitHubFixtureClient::new()
        .with_json(format!("/repos/{owner}/{repo}"), repo_json)
        .with_json(
            format!("/repos/{owner}/{repo}/pulls/{pull_number}"),
            pr_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/pulls/{pull_number}/files"),
            files_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/issues/{pull_number}/comments"),
            comments_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/commits/{reference}/check-runs"),
            checks_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/pulls/{pull_number}.diff"),
            diff,
        ))
}

fn jira_fixture_client(
    fixture_root: &Path,
    issue_key: &str,
) -> Result<JiraFixtureClient, WorkflowOsError> {
    let issue_json = read_jira_fixture(fixture_root, &format!("issue-{issue_key}.json"))?;
    let comments_json =
        read_jira_fixture(fixture_root, &format!("issue-{issue_key}-comments.json"))
            .unwrap_or_else(|_| r#"{"comments":[]}"#.to_owned());

    Ok(JiraFixtureClient::new()
        .with_json(format!("/rest/api/3/issue/{issue_key}"), issue_json)
        .with_json(
            format!("/rest/api/3/issue/{issue_key}/comment"),
            comments_json,
        ))
}

fn ci_fixture_client(
    fixture_root: &Path,
    owner: &str,
    repo: &str,
    run_id: &str,
    job_id: &str,
    reference: &str,
) -> Result<GitHubActionsFixtureClient, WorkflowOsError> {
    let run_json = read_ci_fixture(fixture_root, &format!("run-{run_id}.json"))?;
    let jobs_json = read_ci_fixture(fixture_root, &format!("run-{run_id}-jobs.json"))?;
    let checks_json = read_ci_fixture(fixture_root, &format!("checks-{reference}.json"))
        .unwrap_or_else(|_| r#"{"check_runs":[]}"#.to_owned());
    let logs = read_ci_fixture(fixture_root, &format!("job-{job_id}.log.fixture"))?;

    Ok(GitHubActionsFixtureClient::new()
        .with_json(
            format!("/repos/{owner}/{repo}/actions/runs/{run_id}"),
            run_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/actions/runs/{run_id}/jobs"),
            jobs_json,
        )
        .with_json(
            format!("/repos/{owner}/{repo}/commits/{reference}/check-runs"),
            checks_json,
        )
        .with_text(
            format!("/repos/{owner}/{repo}/actions/jobs/{job_id}/logs"),
            logs,
        ))
}

fn read_fixture(fixture_root: &Path, file_name: &str) -> Result<String, WorkflowOsError> {
    let path = fixture_root.join(file_name);
    fs::read_to_string(&path).map_err(|error| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "github.fixture.missing",
            format!(
                "GitHub read-only fixture is missing or unreadable: {} ({error})",
                path.display()
            ),
        )
    })
}

fn read_jira_fixture(fixture_root: &Path, file_name: &str) -> Result<String, WorkflowOsError> {
    let path = fixture_root.join(file_name);
    fs::read_to_string(&path).map_err(|error| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "jira.fixture.missing",
            format!(
                "Jira read-only fixture is missing or unreadable: {} ({error})",
                path.display()
            ),
        )
    })
}

fn read_ci_fixture(fixture_root: &Path, file_name: &str) -> Result<String, WorkflowOsError> {
    let path = fixture_root.join(file_name);
    fs::read_to_string(&path).map_err(|error| {
        WorkflowOsError::new(
            WorkflowOsErrorKind::InvalidState,
            "ci.fixture.missing",
            format!(
                "CI read-only fixture is missing or unreadable: {} ({error})",
                path.display()
            ),
        )
    })
}

fn required_input(
    input: &SkillInput,
    key: &str,
    boundary: &str,
) -> Result<String, WorkflowOsError> {
    input.values.get(key).cloned().ok_or_else(|| {
        WorkflowOsError::validation(
            format!("{}.input.{key}.required", boundary.to_ascii_lowercase()),
            format!("{boundary} read-only example requires input value {key}"),
        )
    })
}

fn parse_pull_number(value: &str) -> Result<u64, WorkflowOsError> {
    value.parse::<u64>().map_err(|error| {
        WorkflowOsError::validation(
            "github.input.pull_number.invalid",
            format!("pull_number must be an unsigned integer ({error})"),
        )
    })
}

fn adapter_error(error: workflow_core::AdapterError) -> WorkflowOsError {
    WorkflowOsError::new(WorkflowOsErrorKind::InvalidState, error.code, error.message)
}

fn fixture_policy_precheck(reason_code: &str) -> AdapterPolicyPrecheck {
    AdapterPolicyPrecheck::fixture_test_allowed(vec![reason_code.to_owned()])
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Invocation {
    project_dir: PathBuf,
    state_dir: Option<PathBuf>,
    mock_all_local_skills: bool,
    json: bool,
    command: Command,
}

impl Invocation {
    fn parse(args: &[String]) -> Result<Self, WorkflowOsError> {
        let mut project_dir = env::current_dir().map_err(|error| {
            WorkflowOsError::new(
                WorkflowOsErrorKind::Internal,
                "cli.cwd",
                format!("failed to read current directory: {error}"),
            )
        })?;
        let mut state_dir = None;
        let mut mock_all_local_skills = false;
        let mut json = false;
        let mut positional = Vec::new();
        let mut index = 0;
        while index < args.len() {
            match args[index].as_str() {
                "--json" => json = true,
                "--mock-all-local-skills" => mock_all_local_skills = true,
                "--project-dir" | "-p" => {
                    index += 1;
                    project_dir = PathBuf::from(args.get(index).ok_or_else(missing_value)?);
                }
                "--state-dir" => {
                    index += 1;
                    state_dir = Some(PathBuf::from(args.get(index).ok_or_else(missing_value)?));
                }
                "--help" | "-h" if positional.is_empty() => positional.push("help".to_owned()),
                "--version" | "-V" if positional.is_empty() => {
                    positional.push("version".to_owned());
                }
                value => positional.push(value.to_owned()),
            }
            index += 1;
        }
        let command = parse_command(&positional)?;
        Ok(Self {
            project_dir,
            state_dir,
            mock_all_local_skills,
            json,
            command,
        })
    }

    fn state_dir(&self) -> PathBuf {
        self.state_dir
            .clone()
            .unwrap_or_else(|| self.project_dir.join(".workflow-os").join("state"))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Command {
    Validate,
    Run {
        workflow_id: String,
        run_id: Option<String>,
        verbose: bool,
    },
    Status {
        run_id: String,
    },
    NextAction {
        run_id: String,
    },
    Approve {
        run_id: String,
        approval_id: String,
        actor: Option<String>,
        reason: Option<String>,
        deny: bool,
    },
    Inspect {
        run_id: String,
    },
    Doctor,
    DoctorState,
    StateMigrateSqlite {
        destination: PathBuf,
        receipt_output: PathBuf,
        migration_id: String,
        destination_id: String,
        verified_by: String,
        incompatible_older_writers_stopped: bool,
    },
    StateActivateSqlite {
        destination: PathBuf,
        receipt: PathBuf,
    },
    StateUpgradeSqlite {
        database: PathBuf,
    },
    InitAgentHarness {
        output_dir: Option<PathBuf>,
        agent: AgentHarnessFlavor,
        force: bool,
        dry_run: bool,
    },
    InitRepoGovernance {
        output_dir: Option<PathBuf>,
        agent: AgentHarnessFlavor,
        force: bool,
        dry_run: bool,
        authoritative_governance: AuthoritativeGovernanceScaffoldSelection,
    },
    FirstRun {
        verbose: bool,
        recommendation: Option<String>,
        write_report_artifact: bool,
        run_id: Option<String>,
    },
    AuthorWorkflow {
        from_recommendation: Option<String>,
        dry_run: bool,
        output: Option<PathBuf>,
    },
    AuthorWorkflowPreflight {
        draft: PathBuf,
    },
    AuthorWorkflowDraftStatus {
        draft: PathBuf,
    },
    AuthorWorkflowCatalogStatus {
        catalog_root: Option<PathBuf>,
        strict_catalog_coverage: bool,
    },
    AuthorWorkflowCatalogRepair {
        dry_run: bool,
        catalog_root: Option<PathBuf>,
        strict_catalog_coverage: bool,
    },
    AuthorWorkflowCatalogRepairReview {
        dry_run: bool,
        persist_review: bool,
        proposal_id: WorkflowCatalogRepairProposalId,
        review_id: WorkflowCatalogRepairProposalReviewId,
        decision: WorkflowCatalogRepairProposalDecisionKind,
        reviewer: ActorId,
        reason: String,
        catalog_root: Option<PathBuf>,
        strict_catalog_coverage: bool,
    },
    AuthorWorkflowArchiveDraft {
        draft: PathBuf,
        reviewer: ActorId,
        reason: String,
        dry_run: bool,
        persist_archive_record: bool,
        catalog_root: Option<PathBuf>,
        stewardship_decision_id: Option<WorkflowStewardshipDecisionId>,
    },
    AuthorWorkflowStewardReview {
        draft: PathBuf,
        decision: WorkflowDraftStewardReviewDecision,
        reviewer: ActorId,
        reason: String,
        persist_stewardship: bool,
        catalog_root: Option<PathBuf>,
    },
    AuthorWorkflowPromote {
        draft: PathBuf,
        reviewer: ActorId,
        reason: String,
        dry_run: bool,
        persist_catalog_record: bool,
        catalog_root: Option<PathBuf>,
        stewardship_decision_id: Option<WorkflowStewardshipDecisionId>,
    },
    ProviderGitHubPrCommentRecoverySummary {
        summary: PathBuf,
    },
    ProviderGitHubPrCommentInspectSyntheticRecovery {
        run_id: String,
        operation_id: String,
        side_effect_id: String,
    },
    ProviderGitHubPrCommentContinueSandbox {
        request: PathBuf,
    },
    ProviderFixtureAuthority(fixture_authority_cli::FixtureAuthorityCommand),
    DogfoodOperatorReceiptSubmit {
        run_id: String,
        receipt_file: PathBuf,
    },
    DogfoodOperatorReceiptCheck {
        run_id: String,
        receipt_file: PathBuf,
    },
    DogfoodApprovalPresentationPersist {
        run_id: String,
        approval_id: String,
        phase: String,
        work_summary: String,
        approved_scope: String,
        strict_non_goals: String,
        expected_touched_surfaces: String,
        validation_required: String,
        why_now: String,
        presented_by: Option<String>,
    },
    DogfoodApprovalPresentationApprove {
        run_id: String,
        approval_id: String,
        presentation_id: String,
        max_presentation_age_ms: Option<u64>,
        actor: Option<String>,
        reason: Option<String>,
        deny: bool,
    },
    Version,
    Help,
    OperatorHelp,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AgentHarnessFlavor {
    Generic,
    Codex,
    Claude,
}

impl AgentHarnessFlavor {
    fn parse(value: &str) -> Result<Self, WorkflowOsError> {
        match value {
            "generic" => Ok(Self::Generic),
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            _ => Err(usage("agent must be one of: generic, codex, claude")),
        }
    }

    fn audience_label(self) -> &'static str {
        match self {
            Self::Generic => "generic coding agent",
            Self::Codex => "Codex",
            Self::Claude => "Claude Code",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AuthoritativeGovernanceScaffoldSelection {
    Enabled,
    Disabled,
}

impl AuthoritativeGovernanceScaffoldSelection {
    fn parse(args: &[String]) -> Result<Self, WorkflowOsError> {
        let enabled = flag_present(args, "--authoritative-governance");
        let disabled = flag_present(args, "--no-authoritative-governance");
        if enabled && disabled {
            return Err(WorkflowOsError::new(
                WorkflowOsErrorKind::Unsupported,
                "cli.init_repo_governance.authoritative_governance_conflict",
                "authoritative governance scaffold selection is contradictory",
            ));
        }
        Ok(if disabled {
            Self::Disabled
        } else {
            Self::Enabled
        })
    }

    fn is_enabled(self) -> bool {
        self == Self::Enabled
    }
}

fn help_for_command(command: &str) -> Command {
    match command {
        "author" | "provider" | "state" => Command::OperatorHelp,
        _ => Command::Help,
    }
}

fn parse_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    let Some(command) = args.first().map(String::as_str) else {
        return Ok(Command::Help);
    };
    if command_help_requested(args) && is_helpable_command(command) {
        return Ok(help_for_command(command));
    }
    match command {
        "help" if args.get(1).is_some_and(|value| value == "operator") => Ok(Command::OperatorHelp),
        "help" => Ok(Command::Help),
        "version" => Ok(Command::Version),
        "validate" => Ok(Command::Validate),
        "doctor" => match args.get(1).map(String::as_str) {
            None => Ok(Command::Doctor),
            Some("state") => Ok(Command::DoctorState),
            Some(other) => Err(usage(format!("unknown doctor subcommand {other}"))),
        },
        "state" => parse_state_command(args),
        "init-agent-harness" => Ok(Command::InitAgentHarness {
            output_dir: flag_value(args, "--output-dir").map(PathBuf::from),
            agent: flag_value(args, "--agent")
                .as_deref()
                .map(AgentHarnessFlavor::parse)
                .transpose()?
                .unwrap_or(AgentHarnessFlavor::Generic),
            force: flag_present(args, "--force"),
            dry_run: flag_present(args, "--dry-run"),
        }),
        "init-repo-governance" => parse_init_repo_governance_command(args),
        "first-run" => {
            let recommendation = optional_flag_value(args, "--recommendation")?;
            validate_command_options(
                args,
                1,
                &["--recommendation", "--run-id"],
                &["--verbose", "--write-report-artifact"],
            )?;
            Ok(Command::FirstRun {
                verbose: flag_present(args, "--verbose"),
                recommendation,
                write_report_artifact: flag_present(args, "--write-report-artifact"),
                run_id: optional_flag_value(args, "--run-id")?,
            })
        }
        "author" => parse_author_command(args),
        "provider" => parse_provider_command(args),
        "dogfood" => parse_dogfood_command(args),
        "run" => {
            reject_retired_authoritative_runtime_flag(args)?;
            validate_command_options(args, 2, &["--run-id"], &["--verbose"])?;
            let workflow_id = args
                .get(1)
                .ok_or_else(|| usage("run requires <workflow-id>"))?;
            let run_id = flag_value(args, "--run-id");
            Ok(Command::Run {
                workflow_id: workflow_id.clone(),
                run_id,
                verbose: flag_present(args, "--verbose"),
            })
        }
        "status" => Ok(Command::Status {
            run_id: args
                .get(1)
                .ok_or_else(|| usage("status requires <run-id>"))?
                .clone(),
        }),
        "next-action" => {
            validate_command_options(args, 2, &[], &[])?;
            Ok(Command::NextAction {
                run_id: args
                    .get(1)
                    .ok_or_else(|| usage("next-action requires <run-id>"))?
                    .clone(),
            })
        }
        "approve" => {
            reject_retired_authoritative_runtime_flag(args)?;
            validate_command_options(args, 3, &["--actor", "--reason"], &["--deny"])?;
            Ok(Command::Approve {
                run_id: args
                    .get(1)
                    .ok_or_else(|| usage("approve requires <run-id> <approval-id>"))?
                    .clone(),
                approval_id: args
                    .get(2)
                    .ok_or_else(|| usage("approve requires <run-id> <approval-id>"))?
                    .clone(),
                actor: flag_value(args, "--actor"),
                reason: flag_value(args, "--reason"),
                deny: flag_present(args, "--deny"),
            })
        }
        "inspect" => Ok(Command::Inspect {
            run_id: args
                .get(1)
                .ok_or_else(|| usage("inspect requires <run-id>"))?
                .clone(),
        }),
        other => Err(usage(format!("unknown command {other}"))),
    }
}

fn reject_retired_authoritative_runtime_flag(args: &[String]) -> Result<(), WorkflowOsError> {
    if flag_present(args, "--authoritative-governance") {
        return Err(authoritative_cli_error(
            "runtime_flag_retired",
            "--authoritative-governance is available only on init-repo-governance; run and approve use the validated project declaration",
        ));
    }
    Ok(())
}

fn parse_state_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    match args.get(1).map(String::as_str) {
        Some("migrate-sqlite") => {
            validate_command_options(
                args,
                2,
                &[
                    "--destination",
                    "--receipt-output",
                    "--migration-id",
                    "--destination-id",
                    "--verified-by",
                ],
                &["--incompatible-older-writers-stopped"],
            )?;
            Ok(Command::StateMigrateSqlite {
                destination: PathBuf::from(required_flag_value(args, "--destination")?),
                receipt_output: PathBuf::from(required_flag_value(args, "--receipt-output")?),
                migration_id: required_flag_value(args, "--migration-id")?,
                destination_id: required_flag_value(args, "--destination-id")?,
                verified_by: required_flag_value(args, "--verified-by")?,
                incompatible_older_writers_stopped: flag_present(
                    args,
                    "--incompatible-older-writers-stopped",
                ),
            })
        }
        Some("activate-sqlite") => {
            validate_command_options(args, 2, &["--destination", "--receipt"], &[])?;
            Ok(Command::StateActivateSqlite {
                destination: PathBuf::from(required_flag_value(args, "--destination")?),
                receipt: PathBuf::from(required_flag_value(args, "--receipt")?),
            })
        }
        Some("upgrade-sqlite") => {
            validate_command_options(args, 2, &["--database"], &[])?;
            Ok(Command::StateUpgradeSqlite {
                database: PathBuf::from(required_flag_value(args, "--database")?),
            })
        }
        Some(other) => Err(usage(format!("unknown state subcommand {other}"))),
        None => Err(usage("state requires a subcommand")),
    }
}

fn parse_init_repo_governance_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    validate_command_options(
        args,
        1,
        &["--output-dir", "--agent"],
        &[
            "--force",
            "--dry-run",
            "--authoritative-governance",
            "--no-authoritative-governance",
        ],
    )?;
    Ok(Command::InitRepoGovernance {
        output_dir: flag_value(args, "--output-dir").map(PathBuf::from),
        agent: flag_value(args, "--agent")
            .as_deref()
            .map(AgentHarnessFlavor::parse)
            .transpose()?
            .unwrap_or(AgentHarnessFlavor::Generic),
        force: flag_present(args, "--force"),
        dry_run: flag_present(args, "--dry-run"),
        authoritative_governance: AuthoritativeGovernanceScaffoldSelection::parse(args)?,
    })
}

fn current_project_authoritative_execution(
    invocation: &Invocation,
) -> Option<AuthoritativeExecutionConfiguration> {
    let load_result = load_project(&invocation.project_dir);
    load_result.bundle.as_ref().and_then(|bundle| {
        bundle
            .manifest
            .definition
            .governance
            .as_ref()
            .and_then(|governance| governance.authoritative_execution)
    })
}

fn durable_run_authoritative_execution(
    invocation: &Invocation,
    run_id: &WorkflowRunId,
) -> Result<Option<AuthoritativeExecutionConfiguration>, WorkflowOsError> {
    let backend = local_backend(invocation)?;
    let run = backend.rehydrate_run(run_id)?;
    let Some(binding) = run.snapshot.identity.immutable_run_bundle.as_ref() else {
        return Ok(None);
    };
    let manifest = authoritative_immutable_bundle_store(invocation)
        .read_manifest(run_id, binding.bundle_id())?;
    if manifest.run_binding() != *binding {
        return Err(authoritative_cli_error(
            "immutable_bundle_mismatch",
            "authoritative governance activation requires an exact immutable run binding",
        ));
    }
    Ok(manifest
        .execution_posture()
        .authoritative_execution()
        .map(workflow_core::ImmutableRunBundleAuthoritativeExecutionActivation::configuration))
}

fn validate_command_options(
    args: &[String],
    start: usize,
    valued_flags: &[&str],
    boolean_flags: &[&str],
) -> Result<(), WorkflowOsError> {
    let mut index = start;
    while index < args.len() {
        let value = args[index].as_str();
        if valued_flags.contains(&value) {
            index += 1;
            if index >= args.len() || args[index].starts_with("--") {
                return Err(usage(format!("{value} requires a value")));
            }
        } else if !boolean_flags.contains(&value) {
            return Err(usage(format!("unknown or unexpected option {value}")));
        }
        index += 1;
    }
    Ok(())
}

fn parse_dogfood_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
        args.get(3).map(String::as_str),
    ) {
        (Some("operator-receipt"), Some("check"), _) => {
            validate_command_options(args, 3, &["--run-id", "--receipt-file"], &[])?;
            Ok(Command::DogfoodOperatorReceiptCheck {
                run_id: required_flag_value(args, "--run-id")?,
                receipt_file: PathBuf::from(required_flag_value(args, "--receipt-file")?),
            })
        }
        (Some("operator-receipt"), Some("submit"), _) => {
            validate_command_options(args, 3, &["--run-id", "--receipt-file"], &[])?;
            Ok(Command::DogfoodOperatorReceiptSubmit {
                run_id: required_flag_value(args, "--run-id")?,
                receipt_file: PathBuf::from(required_flag_value(args, "--receipt-file")?),
            })
        }
        (Some("approval-presentation"), Some("persist"), _) => {
            Ok(Command::DogfoodApprovalPresentationPersist {
                run_id: flag_value(args, "--run-id")
                    .ok_or_else(|| usage("dogfood approval-presentation persist requires --run-id <run-id>"))?,
                approval_id: flag_value(args, "--approval-id").ok_or_else(|| {
                    usage("dogfood approval-presentation persist requires --approval-id <approval-id>")
                })?,
                phase: flag_value(args, "--phase")
                    .ok_or_else(|| usage("dogfood approval-presentation persist requires --phase <phase>"))?,
                work_summary: flag_value(args, "--work-summary").ok_or_else(|| {
                    usage("dogfood approval-presentation persist requires --work-summary <summary>")
                })?,
                approved_scope: flag_value(args, "--approved-scope").ok_or_else(|| {
                    usage("dogfood approval-presentation persist requires --approved-scope <scope>")
                })?,
                strict_non_goals: flag_value(args, "--strict-non-goals").ok_or_else(|| {
                    usage("dogfood approval-presentation persist requires --strict-non-goals <non-goals>")
                })?,
                expected_touched_surfaces: flag_value(args, "--expected-touched-surfaces")
                    .ok_or_else(|| {
                        usage("dogfood approval-presentation persist requires --expected-touched-surfaces <surfaces>")
                    })?,
                validation_required: flag_value(args, "--validation-required").ok_or_else(|| {
                    usage("dogfood approval-presentation persist requires --validation-required <validation>")
                })?,
                why_now: flag_value(args, "--why-now")
                    .ok_or_else(|| usage("dogfood approval-presentation persist requires --why-now <reason>"))?,
                presented_by: flag_value(args, "--presented-by"),
            })
        }
        (Some("approval-presentation"), Some("approve"), _) => {
            Ok(Command::DogfoodApprovalPresentationApprove {
                run_id: flag_value(args, "--run-id")
                    .ok_or_else(|| usage("dogfood approval-presentation approve requires --run-id <run-id>"))?,
                approval_id: flag_value(args, "--approval-id").ok_or_else(|| {
                    usage("dogfood approval-presentation approve requires --approval-id <approval-id>")
                })?,
                presentation_id: flag_value(args, "--presentation-id").ok_or_else(|| {
                    usage("dogfood approval-presentation approve requires --presentation-id <presentation-id>")
                })?,
                max_presentation_age_ms: optional_u64_flag_value(
                    args,
                    "--max-presentation-age-ms",
                )?,
                actor: flag_value(args, "--actor"),
                reason: flag_value(args, "--reason"),
                deny: flag_present(args, "--deny"),
            })
        }
        (Some(other), _, _) => Err(usage(format!("unknown dogfood subcommand {other}"))),
        (None, _, _) => Err(usage("dogfood requires <subcommand>")),
    }
}

fn optional_u64_flag_value(args: &[String], flag: &str) -> Result<Option<u64>, WorkflowOsError> {
    flag_value(args, flag)
        .map(|value| {
            value
                .parse::<u64>()
                .map_err(|_| usage(format!("{flag} must be a non-negative integer")))
        })
        .transpose()
}

fn parse_provider_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    match (
        args.get(1).map(String::as_str),
        args.get(2).map(String::as_str),
    ) {
        (Some("github-pr-comment"), Some("recovery-summary")) => {
            let summary = flag_value(args, "--summary")
                .or_else(|| flag_value(args, "--lookup-recovery-result"))
                .map(PathBuf::from)
                .ok_or_else(|| {
                    usage("provider github-pr-comment recovery-summary requires --summary <path>")
                })?;
            Ok(Command::ProviderGitHubPrCommentRecoverySummary { summary })
        }
        (Some("github-pr-comment"), Some("continue-sandbox")) => {
            let request = flag_value(args, "--request")
                .map(PathBuf::from)
                .ok_or_else(|| {
                    usage("provider github-pr-comment continue-sandbox requires --request <path>")
                })?;
            Ok(Command::ProviderGitHubPrCommentContinueSandbox { request })
        }
        (Some("github-pr-comment"), Some("inspect-synthetic-recovery")) => {
            parse_synthetic_recovery_inspection(&args[3..])
        }
        (Some("github-pr-comment"), Some(_)) => {
            fixture_authority_cli::parse(&args[2..]).map(Command::ProviderFixtureAuthority)
        }
        (Some(other), _) => Err(usage(format!("unknown provider subcommand {other}"))),
        (None, _) => Err(usage("provider requires <subcommand>")),
    }
}

fn parse_synthetic_recovery_inspection(args: &[String]) -> Result<Command, WorkflowOsError> {
    let invalid = || {
        usage(
        "provider github-pr-comment inspect-synthetic-recovery requires exactly --run-id <id> --operation-id <id> --side-effect-id <id>"
    )
    };
    if args.len() != 6 {
        return Err(invalid());
    }
    let mut run_id = None;
    let mut operation_id = None;
    let mut side_effect_id = None;
    for pair in args.as_chunks::<2>().0 {
        let slot = match pair[0].as_str() {
            "--run-id" => &mut run_id,
            "--operation-id" => &mut operation_id,
            "--side-effect-id" => &mut side_effect_id,
            _ => return Err(invalid()),
        };
        if pair[1].starts_with('-') || slot.replace(pair[1].clone()).is_some() {
            return Err(invalid());
        }
    }
    Ok(Command::ProviderGitHubPrCommentInspectSyntheticRecovery {
        run_id: run_id.ok_or_else(invalid)?,
        operation_id: operation_id.ok_or_else(invalid)?,
        side_effect_id: side_effect_id.ok_or_else(invalid)?,
    })
}

fn parse_author_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    match args.get(1).map(String::as_str) {
        Some("workflow") => parse_author_workflow_command(args),
        Some(other) => Err(usage(format!("unknown author subcommand {other}"))),
        None => Err(usage("author requires <subcommand>")),
    }
}

fn parse_author_workflow_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    match args.get(2).map(String::as_str) {
        Some("catalog-status") => Ok(Command::AuthorWorkflowCatalogStatus {
            catalog_root: flag_value(args, "--catalog-root").map(PathBuf::from),
            strict_catalog_coverage: flag_present(args, "--strict-catalog-coverage"),
        }),
        Some("catalog-repair") if args.get(3).map(String::as_str) == Some("review") => {
            parse_author_workflow_catalog_repair_review_command(args)
        }
        Some("catalog-repair") => Ok(Command::AuthorWorkflowCatalogRepair {
            dry_run: flag_present(args, "--dry-run"),
            catalog_root: flag_value(args, "--catalog-root").map(PathBuf::from),
            strict_catalog_coverage: flag_present(args, "--strict-catalog-coverage"),
        }),
        Some("draft-status") => Ok(Command::AuthorWorkflowDraftStatus {
            draft: flag_value(args, "--draft")
                .map(PathBuf::from)
                .ok_or_else(|| usage("author workflow draft-status requires --draft <path>"))?,
        }),
        Some("archive-draft") => parse_author_workflow_archive_draft_command(args),
        Some("preflight") => Ok(Command::AuthorWorkflowPreflight {
            draft: flag_value(args, "--draft")
                .map(PathBuf::from)
                .ok_or_else(|| usage("author workflow preflight requires --draft <path>"))?,
        }),
        Some("steward-review") => parse_author_workflow_steward_review_command(args),
        Some("promote") => parse_author_workflow_promote_command(args),
        Some(other) if other.starts_with("--") => parse_author_workflow_draft_command(args),
        Some(other) => Err(usage(format!("unknown author workflow subcommand {other}"))),
        None => parse_author_workflow_draft_command(args),
    }
}

fn parse_author_workflow_draft_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    let from_recommendation = optional_flag_value(args, "--from-recommendation")?;
    Ok(Command::AuthorWorkflow {
        from_recommendation,
        dry_run: flag_present(args, "--dry-run"),
        output: flag_value(args, "--output").map(PathBuf::from),
    })
}

fn parse_author_workflow_archive_draft_command(
    args: &[String],
) -> Result<Command, WorkflowOsError> {
    let draft = flag_value(args, "--draft")
        .map(PathBuf::from)
        .ok_or_else(|| usage("author workflow archive-draft requires --draft <path>"))?;
    let reviewer = ActorId::new(
        flag_value(args, "--reviewer")
            .ok_or_else(|| usage("author workflow archive-draft requires --reviewer <actor>"))?,
    )
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.archive_reviewer_invalid",
            "workflow authoring draft archive reviewer was rejected",
        )
    })?;
    let reason = optional_flag_value(args, "--reason")?
        .ok_or_else(|| usage("author workflow archive-draft requires --reason <reason>"))?;
    let persist_archive_record = flag_present(args, "--persist-archive-record");
    let catalog_root = flag_value(args, "--catalog-root").map(PathBuf::from);
    let stewardship_decision_id = optional_flag_value(args, "--stewardship-decision-id")?
        .map(WorkflowStewardshipDecisionId::new)
        .transpose()
        .map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.archive_stewardship_decision_id_invalid",
                "workflow authoring archive stewardship decision id was rejected",
            )
        })?;
    if catalog_root.is_some() && !persist_archive_record {
        return Err(usage(
            "author workflow archive-draft --catalog-root requires --persist-archive-record",
        ));
    }
    if stewardship_decision_id.is_some() && !persist_archive_record {
        return Err(usage(
            "author workflow archive-draft --stewardship-decision-id requires --persist-archive-record",
        ));
    }
    Ok(Command::AuthorWorkflowArchiveDraft {
        draft,
        reviewer,
        reason,
        dry_run: flag_present(args, "--dry-run"),
        persist_archive_record,
        catalog_root,
        stewardship_decision_id,
    })
}

fn parse_author_workflow_catalog_repair_review_command(
    args: &[String],
) -> Result<Command, WorkflowOsError> {
    let proposal_id = WorkflowCatalogRepairProposalId::new(
        optional_flag_value(args, "--proposal-id")?.ok_or_else(|| {
            usage("author workflow catalog-repair review requires --proposal-id <id>")
        })?,
    )
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.proposal_id_invalid",
            "workflow catalog repair review proposal id was rejected",
        )
    })?;
    let review_id = WorkflowCatalogRepairProposalReviewId::new(
        optional_flag_value(args, "--review-id")?.ok_or_else(|| {
            usage("author workflow catalog-repair review requires --review-id <id>")
        })?,
    )
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.review_id_invalid",
            "workflow catalog repair review id was rejected",
        )
    })?;
    let decision =
        parse_catalog_repair_review_decision(&flag_value(args, "--decision").ok_or_else(
            || usage("author workflow catalog-repair review requires --decision <decision>"),
        )?)?;
    let reviewer = ActorId::new(flag_value(args, "--reviewer").ok_or_else(|| {
        usage("author workflow catalog-repair review requires --reviewer <actor>")
    })?)
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_catalog.repair_review.reviewer_invalid",
            "workflow catalog repair review reviewer was rejected",
        )
    })?;
    let reason = optional_flag_value(args, "--reason")?
        .ok_or_else(|| usage("author workflow catalog-repair review requires --reason <reason>"))?;
    Ok(Command::AuthorWorkflowCatalogRepairReview {
        dry_run: flag_present(args, "--dry-run"),
        persist_review: flag_present(args, "--persist-review"),
        proposal_id,
        review_id,
        decision,
        reviewer,
        reason,
        catalog_root: flag_value(args, "--catalog-root").map(PathBuf::from),
        strict_catalog_coverage: flag_present(args, "--strict-catalog-coverage"),
    })
}

fn parse_author_workflow_steward_review_command(
    args: &[String],
) -> Result<Command, WorkflowOsError> {
    let draft = flag_value(args, "--draft")
        .map(PathBuf::from)
        .ok_or_else(|| usage("author workflow steward-review requires --draft <path>"))?;
    let decision =
        parse_steward_review_decision(&flag_value(args, "--decision").ok_or_else(|| {
            usage("author workflow steward-review requires --decision <decision>")
        })?)?;
    let reviewer = ActorId::new(
        flag_value(args, "--reviewer")
            .ok_or_else(|| usage("author workflow steward-review requires --reviewer <actor>"))?,
    )
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.steward_review_reviewer_invalid",
            "workflow authoring steward review reviewer was rejected",
        )
    })?;
    let reason = optional_flag_value(args, "--reason")?
        .ok_or_else(|| usage("author workflow steward-review requires --reason <reason>"))?;
    let persist_stewardship = flag_present(args, "--persist-stewardship");
    let catalog_root = flag_value(args, "--catalog-root").map(PathBuf::from);
    if catalog_root.is_some() && !persist_stewardship {
        return Err(usage(
            "author workflow steward-review --catalog-root requires --persist-stewardship",
        ));
    }
    Ok(Command::AuthorWorkflowStewardReview {
        draft,
        decision,
        reviewer,
        reason,
        persist_stewardship,
        catalog_root,
    })
}

fn parse_author_workflow_promote_command(args: &[String]) -> Result<Command, WorkflowOsError> {
    let draft = flag_value(args, "--draft")
        .map(PathBuf::from)
        .ok_or_else(|| usage("author workflow promote requires --draft <path>"))?;
    let reviewer = ActorId::new(
        flag_value(args, "--reviewer")
            .ok_or_else(|| usage("author workflow promote requires --reviewer <actor>"))?,
    )
    .map_err(|_| {
        WorkflowOsError::validation(
            "cli.workflow_authoring.active_promotion_reviewer_invalid",
            "workflow authoring active promotion reviewer was rejected",
        )
    })?;
    let reason = optional_flag_value(args, "--reason")?
        .ok_or_else(|| usage("author workflow promote requires --reason <reason>"))?;
    let persist_catalog_record = flag_present(args, "--persist-catalog-record");
    let catalog_root = flag_value(args, "--catalog-root").map(PathBuf::from);
    let stewardship_decision_id = optional_flag_value(args, "--stewardship-decision-id")?
        .map(WorkflowStewardshipDecisionId::new)
        .transpose()
        .map_err(|_| {
            WorkflowOsError::validation(
                "cli.workflow_authoring.promotion_stewardship_decision_id_invalid",
                "workflow authoring promotion stewardship decision id was rejected",
            )
        })?;
    if catalog_root.is_some() && !persist_catalog_record {
        return Err(usage(
            "author workflow promote --catalog-root requires --persist-catalog-record",
        ));
    }
    if stewardship_decision_id.is_some() && !persist_catalog_record {
        return Err(usage(
            "author workflow promote --stewardship-decision-id requires --persist-catalog-record",
        ));
    }
    Ok(Command::AuthorWorkflowPromote {
        draft,
        reviewer,
        reason,
        dry_run: flag_present(args, "--dry-run"),
        persist_catalog_record,
        catalog_root,
        stewardship_decision_id,
    })
}

fn is_helpable_command(command: &str) -> bool {
    matches!(
        command,
        "validate"
            | "doctor"
            | "state"
            | "init-agent-harness"
            | "init-repo-governance"
            | "first-run"
            | "author"
            | "provider"
            | "version"
            | "run"
            | "status"
            | "next-action"
            | "approve"
            | "inspect"
    )
}

fn command_help_requested(args: &[String]) -> bool {
    args.iter().skip(1).any(|arg| is_help_arg(arg))
}

fn is_help_arg(value: &str) -> bool {
    matches!(value, "--help" | "-h")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|window| window[0] == flag)
        .map(|window| window[1].clone())
}

fn optional_flag_value(args: &[String], flag: &str) -> Result<Option<String>, WorkflowOsError> {
    if !flag_present(args, flag) {
        return Ok(None);
    }
    let value = flag_value(args, flag).ok_or_else(missing_value)?;
    if value.starts_with("--") {
        return Err(missing_value());
    }
    Ok(Some(value))
}

fn required_flag_value(args: &[String], flag: &str) -> Result<String, WorkflowOsError> {
    optional_flag_value(args, flag)?.ok_or_else(missing_value)
}

fn flag_present(args: &[String], flag: &str) -> bool {
    args.iter().any(|arg| arg == flag)
}

fn version_command(invocation: &Invocation) {
    if invocation.json {
        println!(
            "{{\"name\":\"workflow-os\",\"version\":\"{}\",\"schema_version\":\"workflowos.dev/v0\",\"release_posture\":\"governed_authority_repository_adoption_preview\"}}",
            env!("CARGO_PKG_VERSION")
        );
    } else {
        println!("workflow-os {}", env!("CARGO_PKG_VERSION"));
    }
}

fn print_help() {
    println!("Workflow OS CLI");
    println!();
    println!(
        "Usage: workflow-os [--project-dir <path>] [--state-dir <path>] [--json] [--mock-all-local-skills] <command>"
    );
    println!();
    println!("Install: see README.md in the extracted native archive.");
    println!();
    println!("Local preview:");
    println!("  version                        Show the installed version");
    println!("  init-repo-governance [--dry-run]  Create the existing-repo governance scaffold");
    println!("  init-agent-harness [--dry-run]    Create a documentation scaffold");
    println!("  validate                       Check the project contract");
    println!("  first-run [--verbose]           Show bounded report-ready first-run context");
    println!("  first-run --write-report-artifact  Run the governed local report path");
    println!("  run <workflow-id>               Start a declared workflow");
    println!("  approve <run-id> <approval-id> [--deny] [--actor <actor>] [--reason <reason>]");
    println!("  status <run-id>                 Show the current run status");
    println!("  next-action <run-id>            Inspect the next action without consuming it or changing run state");
    println!("  inspect <run-id>                Read durable run evidence");
    println!(
        "  author workflow                 Work with reviewed workflow drafts; see author --help"
    );
    println!("  doctor state                    Check local state health");
    println!();
    println!("Options:");
    println!("  --json                  Emit experimental preview JSON where implemented");
    println!("  --mock-all-local-skills  Register deterministic mock handlers for local/* skills");
    println!();
    println!("Full reference and experimental commands: workflow-os help operator");
}

fn print_operator_help() {
    println!("Workflow OS CLI: full reference and experimental operator commands");
    println!();
    println!(
        "Usage: workflow-os [--project-dir <path>] [--state-dir <path>] [--json] [--mock-all-local-skills] <command>"
    );
    println!();
    println!("Global options:");
    println!("  --json                  emit experimental preview JSON where implemented");
    println!("  --mock-all-local-skills  register deterministic mock handlers for local/* skills");
    println!();
    println!("Commands:");
    println!("  version");
    println!("  validate");
    println!("  run <workflow-id> [--run-id <run-id>] [--verbose]");
    println!(
        "      authoritative preview uses the closed project-validation profile and Core-derived route"
    );
    println!(
        "      quiet success is concise by default; use --verbose for bounded route, report, and check detail"
    );
    println!("  status <run-id>");
    println!("  next-action <run-id>");
    println!(
        "      preview the bounded current continuation without consuming it or changing run state"
    );
    println!("      recover a pending approval handoff without deciding or re-presenting it");
    println!("  approve <run-id> <approval-id> [--deny] [--actor <actor>] [--reason <reason>]");
    println!("  inspect <run-id>");
    println!("  doctor");
    println!("  doctor state");
    println!(
        "  state migrate-sqlite --destination <path> --receipt-output <path> --migration-id <id> --destination-id <id> --verified-by <actor> --incompatible-older-writers-stopped"
    );
    println!(
        "      guarded one-transaction import into verified inactive staging; preserves filesystem source"
    );
    println!("  state activate-sqlite --destination <path> --receipt <path>");
    println!("  state upgrade-sqlite --database <path>");
    println!(
        "      explicitly marks exact verified staging ready; does not select it automatically"
    );
    println!("  init-agent-harness [--output-dir <path>] [--agent generic|codex|claude] [--force] [--dry-run]");
    println!("      documentation scaffold only; does not run workflows or approve checkpoints");
    println!("  init-repo-governance [--output-dir <path>] [--agent generic|codex|claude] [--authoritative-governance | --no-authoritative-governance] [--force] [--dry-run]");
    println!(
        "      existing-repo governance scaffold only; creates a valid local project envelope"
    );
    println!("      defaults to the closed observe-and-report project-validation path");
    println!("      --no-authoritative-governance generates the legacy undeclared scaffold");
    println!("  first-run");
    println!(
        "      emit a bounded report-ready first-run context; does not run workflows or write artifacts"
    );
    println!("      use first-run --verbose for the full posture matrix");
    println!("      use first-run --recommendation <id> for one bounded recommendation detail");
    println!("      use first-run --write-report-artifact for an explicit governed local WorkReport artifact");
    println!("      optionally add --run-id <id> for deterministic retry of that explicit path");
    println!("  author workflow --from-recommendation <id> --dry-run");
    println!(
        "      preview inactive workflow authoring obligations; writes no files and registers nothing"
    );
    println!("  author workflow --from-recommendation <id> --output workflows/drafts/<name>.workflow.yml [--dry-run]");
    println!("      explicitly write one inactive draft for review, or preview that path with --dry-run; never overwrites");
    println!("  author workflow draft-status --draft workflows/drafts/<name>.workflow.yml");
    println!(
        "      inspect inactive draft active/supersession status; writes no files, promotes nothing, and registers nothing"
    );
    println!("  author workflow catalog-status [--catalog-root .workflow-os/catalog] [--strict-catalog-coverage]");
    println!(
        "      inspect workflow catalog inventory and conflicts; writes no files, promotes nothing, and registers nothing"
    );
    println!("  author workflow catalog-repair --dry-run [--catalog-root .workflow-os/catalog] [--strict-catalog-coverage]");
    println!(
        "      preview workflow catalog repair proposals; writes no files, applies nothing, and registers nothing"
    );
    println!(
        "  author workflow catalog-repair review --dry-run --proposal-id <id> --review-id <id> --decision approved-for-future-apply-planning --reviewer user/<reviewer> --reason <reason> --persist-review [--catalog-root .workflow-os/catalog] [--strict-catalog-coverage]"
    );
    println!(
        "      persist one validated repair proposal review sidecar only; applies no repairs and rewrites nothing"
    );
    println!(
        "  author workflow archive-draft --draft workflows/drafts/<name>.workflow.yml --reviewer user/<reviewer> --reason <reason> [--dry-run] [--persist-archive-record] [--catalog-root .workflow-os/catalog] [--stewardship-decision-id stewardship/<id>]"
    );
    println!(
        "      archive one promoted/superseded inactive draft; with --persist-archive-record writes one local archive metadata record"
    );
    println!("  author workflow preflight --draft workflows/drafts/<name>.workflow.yml");
    println!(
        "      inspect inactive draft promotability; writes no files, promotes nothing, and registers nothing"
    );
    println!(
        "  author workflow steward-review --draft workflows/drafts/<name>.workflow.yml --decision approved-for-promotion --reviewer user/<reviewer> --reason <reason> [--persist-stewardship] [--catalog-root .workflow-os/catalog]"
    );
    println!(
        "      preview steward review by default; with --persist-stewardship writes one catalog stewardship record only"
    );
    println!(
        "  author workflow promote --draft workflows/drafts/<name>.workflow.yml --reviewer user/<reviewer> --reason <reason> [--dry-run] [--persist-catalog-record] [--catalog-root .workflow-os/catalog] [--stewardship-decision-id stewardship/<id>]"
    );
    println!(
        "      explicitly promote one reviewed draft to workflows/; with --persist-catalog-record writes one local workflow catalog record"
    );
    println!("  provider github-pr-comment recovery-summary --summary <path>");
    println!("  provider github-pr-comment continue-sandbox --request <path>");
    println!("  launch-preflight --manifest <absolute-path> --sha256 <digest> [--receiver-descriptors]  verify Linux launch without dispatch");
    println!("  launch-peer-preflight --manifest <absolute-path> --sha256 <digest> [--named-endpoint]  verify the connected Core/signer peer on stdin");
    println!("  launch-recovery-preflight --manifest <absolute-path> --sha256 <digest> --recovery-sha256 <digest>  verify pinned synthetic recovery without dispatch");
    println!("  provider github-pr-comment inspect-synthetic-recovery --run-id <id> --operation-id <id> --side-effect-id <id>");
    fixture_authority_cli::print_help();
    println!(
        "      render a bounded local provider lookup recovery summary; performs no provider calls, repair, event append, or artifact writes"
    );
}

fn print_approval_summary(
    invocation: &Invocation,
    run: &WorkflowRun,
    decision: ApprovalDecisionKind,
) {
    if invocation.json {
        println!("{}", approval_result_json(run, decision));
    } else {
        println!("decision: {}", approval_decision_label(decision));
        print_run_summary(invocation, run);
    }
}

fn print_run_summary(invocation: &Invocation, run: &WorkflowRun) {
    if invocation.json {
        println!("{}", run_status_json(run));
    } else {
        println!("run_id: {}", run.snapshot.identity.run_id);
        println!("schema_version: {}", run.snapshot.identity.schema_version);
        println!("status: {:?}", run.snapshot.status);
        if let Some(approval) = run.snapshot.approval_requests.last() {
            if run.snapshot.status == WorkflowRunStatus::WaitingForApproval {
                println!("approval_id: {}", approval.approval_id);
            }
        }
    }
}

fn print_diagnostics_text(diagnostics: &[Diagnostic]) {
    for diagnostic in diagnostics {
        println!("{diagnostic}");
    }
}

fn print_diagnostics_json(diagnostics: &[Diagnostic]) {
    println!("{}", diagnostics_json(diagnostics));
}

fn current_step(run: &WorkflowRun) -> Option<String> {
    run.snapshot
        .approval_requests
        .last()
        .and_then(|approval| approval.step_id.as_ref().map(ToString::to_string))
        .or_else(|| {
            run.snapshot
                .skill_invocations
                .last()
                .map(|invocation| invocation.step_id.to_string())
        })
}

fn format_event(kind: &WorkflowRunEventKind, name: WorkflowRunEventKindName) -> String {
    match kind {
        WorkflowRunEventKind::SkillInvocationSucceeded { output_ref, .. } => {
            format!(
                "SkillInvocationSucceeded output_ref={}",
                redact_option(output_ref.as_ref())
            )
        }
        WorkflowRunEventKind::ApprovalGranted(decision)
        | WorkflowRunEventKind::ApprovalDenied(decision)
            if decision.proof_marker.is_some() =>
        {
            format!("{name:?} approval_proof_marker=present")
        }
        _ => format!("{name:?}"),
    }
}

fn redact_option(value: Option<&String>) -> String {
    value.map_or_else(
        || "none".to_owned(),
        |value| {
            let lower = value.to_ascii_lowercase();
            if lower.contains("secret") || lower.contains("token") || lower.contains("password") {
                "[REDACTED]".to_owned()
            } else {
                value.clone()
            }
        },
    )
}

fn run_status_json(run: &WorkflowRun) -> String {
    format!(
        "{{\"run_id\":\"{}\",\"workflow_id\":\"{}\",\"schema_version\":\"{}\",\"status\":\"{:?}\",\"current_step\":{},\"terminal\":{}}}",
        json_escape(run.snapshot.identity.run_id.as_str()),
        json_escape(run.snapshot.identity.workflow_id.as_str()),
        json_escape(run.snapshot.identity.schema_version.as_str()),
        run.snapshot.status,
        json_string_option(current_step(run).as_deref()),
        run.snapshot.status.is_terminal()
    )
}

fn append_github_repository_metadata_json_fields(rendered: &str) -> String {
    let Some(prefix) = rendered.strip_suffix('}') else {
        return rendered.to_owned();
    };
    format!(
        "{prefix},\"provider_operation\":\"github.repository.metadata\",\"provider_mode\":\"fixture\",\"live_transport\":\"disabled\",\"report_posture\":\"bounded_terminal_event_reference\"}}"
    )
}

fn approval_result_json(run: &WorkflowRun, decision: ApprovalDecisionKind) -> String {
    format!(
        "{{\"decision\":\"{}\",\"run_id\":\"{}\",\"workflow_id\":\"{}\",\"schema_version\":\"{}\",\"status\":\"{:?}\",\"current_step\":{},\"terminal\":{}}}",
        approval_decision_label(decision),
        json_escape(run.snapshot.identity.run_id.as_str()),
        json_escape(run.snapshot.identity.workflow_id.as_str()),
        json_escape(run.snapshot.identity.schema_version.as_str()),
        run.snapshot.status,
        json_string_option(current_step(run).as_deref()),
        run.snapshot.status.is_terminal()
    )
}

fn approval_decision_label(decision: ApprovalDecisionKind) -> &'static str {
    match decision {
        ApprovalDecisionKind::Granted => "granted",
        ApprovalDecisionKind::Denied => "denied",
    }
}

fn inspect_json(
    run: &WorkflowRun,
    adapter_audit: &[workflow_core::AdapterRuntimeAuditRecord],
    adapter_observability: &[workflow_core::AdapterRuntimeObservabilityRecord],
    report_artifacts: &[workflow_core::WorkReportArtifactRecord],
    local_check_assurance: &[LocalCheckEvidenceAssuranceProjection],
) -> String {
    let events = run
        .events
        .iter()
        .map(|event| {
            let proof_marker = approval_proof_marker_json(&event.kind);
            format!(
                "{{\"sequence\":{},\"event_id\":\"{}\",\"schema_version\":\"{}\",\"kind\":\"{:?}\"{}}}",
                event.sequence_number.get(),
                json_escape(event.event_id.as_str()),
                json_escape(event.schema_version.as_str()),
                event.kind(),
                proof_marker
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let report_artifacts = report_artifacts
        .iter()
        .map(|artifact| {
            let metadata = artifact.metadata();
            let (citation_count, missing_citation_count, local_check_citation_count) =
                report_artifact_citation_counts(artifact);
            let local_check_references = report_artifact_local_check_references(artifact)
                .iter()
                .map(|reference| format!("\"{}\"", json_escape(reference)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"report_id\":\"{}\",\"workflow_id\":\"{}\",\"workflow_version\":\"{}\",\"schema_version\":\"{}\",\"spec_hash\":\"{}\",\"run_id\":\"{}\",\"terminal_status\":\"{}\",\"generated_at\":\"{}\",\"sensitivity\":\"{}\",\"body_commitment_read_posture\":\"{}\",\"section_count\":{},\"citation_count\":{},\"missing_citation_count\":{},\"local_check_citation_count\":{},\"local_check_references\":[{}]}}",
                json_escape(metadata.report_id().as_str()),
                json_escape(metadata.workflow_id().as_str()),
                json_escape(metadata.workflow_version().as_str()),
                json_escape(metadata.schema_version().as_str()),
                json_escape(metadata.spec_hash().as_str()),
                json_escape(metadata.run_id().as_str()),
                work_report_status_label(metadata.terminal_run_status()),
                metadata.generated_at(),
                work_report_sensitivity_label(metadata.sensitivity()),
                work_report_body_commitment_read_posture_label(
                    metadata.body_commitment_posture(),
                ),
                artifact.work_report().sections().len(),
                citation_count,
                missing_citation_count,
                local_check_citation_count,
                local_check_references,
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let local_check_assurance = local_check_assurance
        .iter()
        .map(|projection| {
            format!(
                "{{\"result_id\":\"{}\",\"result_status\":\"{}\",\"producer\":\"{}\",\"execution\":\"{}\",\"attestation\":\"{}\",\"external_verifiability\":\"{}\",\"projection_fingerprint\":\"{}\"}}",
                json_escape(projection.result_id().as_str()),
                projection.result_status(),
                local_check_assurance_producer_label(projection.producer_posture()),
                local_check_assurance_execution_label(projection.execution_posture()),
                local_check_assurance_attestation_label(projection.attestation_posture()),
                local_check_assurance_external_verifiability_label(
                    projection.external_verifiability(),
                ),
                projection.projection_fingerprint(),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"run_id\":\"{}\",\"schema_version\":\"{}\",\"workflow_version\":\"{}\",\"spec_hash\":\"{}\",\"status\":\"{:?}\",\"events\":[{}],\"approvals\":{},\"retries\":{},\"escalations\":{},\"adapter_audit_records\":{},\"adapter_observability_records\":{},\"local_check_evidence_assurance\":[{}],\"work_report_artifacts\":[{}]}}",
        json_escape(run.snapshot.identity.run_id.as_str()),
        json_escape(run.snapshot.identity.schema_version.as_str()),
        json_escape(run.snapshot.identity.workflow_version.as_str()),
        json_escape(run.snapshot.identity.spec_content_hash.as_str()),
        run.snapshot.status,
        events,
        run.snapshot.approval_requests.len(),
        run.snapshot.retries.len(),
        run.snapshot.escalations.len(),
        adapter_audit.len(),
        adapter_observability.len(),
        local_check_assurance,
        report_artifacts
    )
}

fn print_local_check_evidence_assurance(projections: &[LocalCheckEvidenceAssuranceProjection]) {
    if projections.is_empty() {
        return;
    }
    println!("local_check_evidence_assurance: {}", projections.len());
    for projection in projections {
        println!(
            "  result_id={} status={} producer={} execution={} attestation={} external_verifiability={} projection_fingerprint={}",
            projection.result_id(),
            projection.result_status(),
            local_check_assurance_producer_label(projection.producer_posture()),
            local_check_assurance_execution_label(projection.execution_posture()),
            local_check_assurance_attestation_label(projection.attestation_posture()),
            local_check_assurance_external_verifiability_label(
                projection.external_verifiability(),
            ),
            projection.projection_fingerprint(),
        );
    }
}

fn local_check_assurance_producer_label(value: LocalCheckEvidenceProducerPosture) -> &'static str {
    match value {
        LocalCheckEvidenceProducerPosture::OperatorSelectedContentBound => {
            "operator_selected_content_bound"
        }
        LocalCheckEvidenceProducerPosture::RegisteredContentBound => "registered_content_bound",
    }
}

fn local_check_assurance_execution_label(
    value: LocalCheckEvidenceExecutionPosture,
) -> &'static str {
    match value {
        LocalCheckEvidenceExecutionPosture::TrustedHostObserved => "trusted_host_observed",
    }
}

fn local_check_assurance_attestation_label(
    value: LocalCheckEvidenceAttestationPosture,
) -> &'static str {
    match value {
        LocalCheckEvidenceAttestationPosture::Unattested => "unattested",
        LocalCheckEvidenceAttestationPosture::KernelAcceptedLocalProcess => {
            "kernel_accepted_local_process"
        }
    }
}

fn local_check_assurance_external_verifiability_label(
    value: LocalCheckEvidenceExternalVerifiabilityPosture,
) -> &'static str {
    match value {
        LocalCheckEvidenceExternalVerifiabilityPosture::Unavailable => "unavailable",
    }
}

fn report_artifact_citation_counts(
    artifact: &workflow_core::WorkReportArtifactRecord,
) -> (usize, usize, usize) {
    let citations = artifact
        .work_report()
        .sections()
        .iter()
        .flat_map(WorkReportSection::citations)
        .collect::<Vec<_>>();
    (
        citations.len(),
        citations
            .iter()
            .filter(|citation| citation.missing())
            .count(),
        citations
            .iter()
            .filter(|citation| citation.citation_kind() == WorkReportCitationKind::LocalCheckResult)
            .count(),
    )
}

fn report_artifact_local_check_references(
    artifact: &workflow_core::WorkReportArtifactRecord,
) -> Vec<&str> {
    let mut references = artifact
        .work_report()
        .sections()
        .iter()
        .flat_map(WorkReportSection::citations)
        .filter_map(|citation| match citation.target() {
            WorkReportCitationTarget::LocalCheckResult { reference } => Some(reference.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();
    references.sort_unstable();
    references.dedup();
    references
}

fn work_report_status_label(status: workflow_core::WorkReportStatus) -> &'static str {
    match status {
        workflow_core::WorkReportStatus::Completed => "completed",
        workflow_core::WorkReportStatus::Failed => "failed",
        workflow_core::WorkReportStatus::Canceled => "canceled",
        workflow_core::WorkReportStatus::Escalated => "escalated",
        workflow_core::WorkReportStatus::Blocked => "blocked",
    }
}

fn work_report_body_commitment_read_posture_label(
    posture: WorkReportBodyCommitmentPosture,
) -> &'static str {
    match posture {
        WorkReportBodyCommitmentPosture::AvailableUnanchored => "available_unanchored",
        WorkReportBodyCommitmentPosture::PersistedEnvelopeAnchor => {
            "verified_persisted_envelope_anchor"
        }
        WorkReportBodyCommitmentPosture::LegacyUnverified => "legacy_unverified",
    }
}

fn work_report_sensitivity_label(sensitivity: WorkReportSensitivity) -> &'static str {
    match sensitivity {
        WorkReportSensitivity::Public => "public",
        WorkReportSensitivity::Internal => "internal",
        WorkReportSensitivity::Confidential => "confidential",
        WorkReportSensitivity::Regulated => "regulated",
        WorkReportSensitivity::Secret => "secret",
        WorkReportSensitivity::Unknown => "unknown",
    }
}

fn approval_proof_marker_json(kind: &WorkflowRunEventKind) -> String {
    let marker = match kind {
        WorkflowRunEventKind::ApprovalGranted(decision)
        | WorkflowRunEventKind::ApprovalDenied(decision) => decision.proof_marker.as_ref(),
        _ => None,
    };
    marker.map_or_else(String::new, |marker| {
        let proof_age_ms = marker
            .proof_age_ms()
            .map_or_else(|| "null".to_owned(), |value| value.to_string());
        let freshness_limit_ms = marker
            .proof_freshness_limit_ms()
            .map_or_else(|| "null".to_owned(), |value| value.to_string());
        format!(
            ",\"approval_proof_marker\":{{\"status\":\"present\",\"enforcement_mode\":\"{}\",\"presentation_id\":\"{}\",\"presentation_content_hash\":\"{}\",\"proof_validated_at\":\"{}\",\"proof_validation_policy\":\"{}\",\"proof_age_ms\":{},\"proof_freshness_limit_ms\":{},\"proof_record_sensitivity\":\"{}\"}}",
            approval_proof_enforcement_mode_label(marker.enforcement_mode()),
            json_escape(marker.presentation_id().as_str()),
            json_escape(marker.presentation_content_hash().as_str()),
            marker.proof_validated_at(),
            approval_proof_validation_policy_label(marker.proof_validation_policy()),
            proof_age_ms,
            freshness_limit_ms,
            approval_presentation_sensitivity_label(marker.proof_record_sensitivity()),
        )
    })
}

fn approval_proof_enforcement_mode_label(
    mode: workflow_core::ApprovalDecisionProofEnforcementMode,
) -> &'static str {
    match mode {
        workflow_core::ApprovalDecisionProofEnforcementMode::ApprovalPresentationRequired => {
            "approval_presentation_required"
        }
    }
}

fn approval_proof_validation_policy_label(
    policy: workflow_core::ApprovalDecisionProofValidationPolicy,
) -> &'static str {
    match policy {
        workflow_core::ApprovalDecisionProofValidationPolicy::ApprovalPresentationRequestMatch => {
            "approval_presentation_request_match"
        }
    }
}

fn approval_presentation_sensitivity_label(
    sensitivity: workflow_core::ApprovalPresentationSensitivity,
) -> &'static str {
    match sensitivity {
        workflow_core::ApprovalPresentationSensitivity::Public => "public",
        workflow_core::ApprovalPresentationSensitivity::Internal => "internal",
        workflow_core::ApprovalPresentationSensitivity::Confidential => "confidential",
        workflow_core::ApprovalPresentationSensitivity::Restricted => "restricted",
    }
}

fn diagnostics_json(diagnostics: &[Diagnostic]) -> String {
    let values = diagnostics
        .iter()
        .map(|diagnostic| {
            let source = diagnostic.source_location().map_or_else(
                || "null".to_owned(),
                |source| {
                    format!(
                        "{{\"file\":\"{}\",\"line\":{},\"column\":{},\"path\":{}}}",
                        json_escape(&source.file_path().display().to_string()),
                        option_u32(source.line()),
                        option_u32(source.column()),
                        json_string_option(source.document_path())
                    )
                },
            );
            format!(
                "{{\"severity\":\"{}\",\"code\":\"{}\",\"message\":\"{}\",\"source\":{}}}",
                diagnostic.severity(),
                json_escape(diagnostic.code()),
                json_escape(diagnostic.message()),
                source
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{values}]")
}

fn backend_health_json(health: &BackendHealthCheck) -> String {
    format!(
        "{{\"healthy\":{},\"backend\":\"{}\",\"message\":\"{}\"}}",
        health.healthy,
        json_escape(&health.backend),
        json_escape(&health.message)
    )
}

fn state_inspection_json(inspection: &LocalStateInspection) -> String {
    let issues = inspection
        .issues
        .iter()
        .map(state_issue_json)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"healthy\":{},\"backend\":\"{}\",\"root\":\"{}\",\"issues\":[{}]}}",
        inspection.healthy,
        json_escape(&inspection.backend),
        json_escape(&inspection.root.display().to_string()),
        issues
    )
}

fn state_issue_json(issue: &LocalStateIssue) -> String {
    format!(
        "{{\"severity\":\"{}\",\"code\":\"{}\",\"message\":\"{}\",\"path\":{},\"run_id\":{},\"sequence_number\":{},\"event_id\":{}}}",
        issue.severity.as_str(),
        json_escape(&issue.code),
        json_escape(&issue.message),
        json_string_option(issue.path.as_ref().map(|path| path.display().to_string()).as_deref()),
        json_string_option(
            issue
                .run_id
                .as_ref()
                .map(std::string::ToString::to_string)
                .as_deref(),
        ),
        issue
            .sequence_number
            .map_or_else(|| "null".to_owned(), |sequence| sequence.get().to_string()),
        json_string_option(
            issue
                .event_id
                .as_ref()
                .map(std::string::ToString::to_string)
                .as_deref(),
        )
    )
}

fn format_state_issue(issue: &LocalStateIssue) -> String {
    let mut output = format!(
        "{}[{}]: {}",
        state_issue_severity_label(issue.severity),
        issue.code,
        issue.message
    );
    if let Some(path) = &issue.path {
        let _ = write!(output, " path={}", path.display());
    }
    if let Some(run_id) = &issue.run_id {
        let _ = write!(output, " run_id={run_id}");
    }
    if let Some(sequence) = issue.sequence_number {
        let _ = write!(output, " sequence={}", sequence.get());
    }
    if let Some(event_id) = &issue.event_id {
        let _ = write!(output, " event_id={event_id}");
    }
    output
}

fn state_issue_severity_label(severity: LocalStateIssueSeverity) -> &'static str {
    match severity {
        LocalStateIssueSeverity::Error => "error",
        LocalStateIssueSeverity::Warning => "warning",
    }
}

fn json_string_option(value: Option<&str>) -> String {
    value.map_or_else(
        || "null".to_owned(),
        |value| format!("\"{}\"", json_escape(value)),
    )
}

fn option_u32(value: Option<u32>) -> String {
    value.map_or_else(|| "null".to_owned(), |value| value.to_string())
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0c}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character <= '\u{1f}' => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let value = character as usize;
                escaped.push_str("\\u00");
                escaped.push(char::from(HEX[value >> 4]));
                escaped.push(char::from(HEX[value & 0x0f]));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

fn terminal_escape(value: &str) -> String {
    value.chars().flat_map(char::escape_default).collect()
}

fn status_word(ok: bool) -> &'static str {
    if ok {
        "ok"
    } else {
        "failed"
    }
}

fn schema_status_word(available: bool) -> &'static str {
    if available {
        "ok"
    } else {
        "unavailable_optional"
    }
}

fn exit_code_for_error(error: &WorkflowOsError) -> i32 {
    match error.kind() {
        WorkflowOsErrorKind::Validation | WorkflowOsErrorKind::Parse => EXIT_VALIDATION,
        WorkflowOsErrorKind::Unsupported => EXIT_USAGE,
        WorkflowOsErrorKind::PolicyDenied
        | WorkflowOsErrorKind::InvalidState
        | WorkflowOsErrorKind::Security
        | WorkflowOsErrorKind::Internal => EXIT_RUNTIME,
    }
}

fn missing_value() -> WorkflowOsError {
    usage("flag requires a value")
}

fn usage(message: impl Into<String>) -> WorkflowOsError {
    WorkflowOsError::new(WorkflowOsErrorKind::Unsupported, "cli.usage", message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_check_assurance_producer_labels_cover_public_postures() {
        assert_eq!(
            local_check_assurance_producer_label(
                LocalCheckEvidenceProducerPosture::OperatorSelectedContentBound,
            ),
            "operator_selected_content_bound"
        );
        assert_eq!(
            local_check_assurance_producer_label(
                LocalCheckEvidenceProducerPosture::RegisteredContentBound,
            ),
            "registered_content_bound"
        );
    }

    #[test]
    fn inspect_reference_escaping_keeps_terminal_and_json_output_single_record_safe() {
        let reference = "local-check/line\ncarriage\rtab\tcontrol\u{0001}/\\/\"";

        assert_eq!(
            terminal_escape(reference),
            "local-check/line\\ncarriage\\rtab\\tcontrol\\u{1}/\\\\/\\\""
        );
        assert_eq!(
            json_escape(reference),
            "local-check/line\\ncarriage\\rtab\\tcontrol\\u0001/\\\\/\\\""
        );
    }

    #[test]
    fn first_run_project_reload_honors_durable_contract_identity(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let root = env::temp_dir().join(format!(
            "workflow-os-first-run-contract-reload-{}",
            WorkflowRunId::generate().as_str()
        ));
        for (relative_path, content, _) in repo_governance_scaffold_files(
            AgentHarnessFlavor::Codex,
            AuthoritativeGovernanceScaffoldSelection::Enabled,
        ) {
            let path = root.join(relative_path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, content)?;
        }
        for relative_path in [
            "workflows/first-run-report-artifact.workflow.yml",
            "skills/first-run-report-artifact.skill.yml",
            "policies/observe-and-report.policy.yml",
            "tests/first-run-report-artifact.test.yml",
        ] {
            fs::remove_file(root.join(relative_path))?;
        }
        let invocation = Invocation::parse(&[
            "--project-dir".to_owned(),
            root.display().to_string(),
            "validate".to_owned(),
        ])?;

        let legacy = load_valid_first_run_project(&invocation, FIRST_RUN_DEMO_WORKFLOW_ID)?;
        assert!(legacy
            .workflows
            .iter()
            .any(|workflow| workflow.definition.id.as_str() == FIRST_RUN_DEMO_WORKFLOW_ID));

        let Err(error) = load_valid_first_run_project(&invocation, FIRST_RUN_ARTIFACT_WORKFLOW_ID)
        else {
            return Err("new-contract identity accepted a pre-upgrade scaffold".into());
        };
        assert_eq!(
            error.code(),
            "cli.first_run.artifact.contract_upgrade_required"
        );

        fs::remove_dir_all(root)?;
        Ok(())
    }

    fn continuation_preview_fixture() -> serde_json::Result<GovernedContinuationBrief> {
        let root_hash = workflow_core::SpecContentHash::from_bytes("preview bundle");
        let governance_hash = workflow_core::SpecContentHash::from_bytes("preview governance");
        serde_json::from_value(serde_json::json!({
            "algorithm": "workflow-os/governed-continuation/v1",
            "binding": {
                "run_id": "run-preview",
                "immutable_run_bundle": {
                    "bundle_id": "bundle/run-preview",
                    "bundle_version": "v1",
                    "root_hash": root_hash.as_str(),
                },
                "last_sequence_number": 8,
                "last_event_id": "event-preview",
                "step_id": "review",
                "invocation_idempotency_key": "skill-invocation/preview",
                "governance_commitment": governance_hash.as_str(),
            },
            "run_status": "running",
            "allowed_next_action": "invoke_current_step_skill",
        }))
    }

    #[test]
    fn next_action_human_rendering_is_explicitly_non_authoritative(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let output = render_next_action_human(&continuation_preview_fixture()?);

        assert!(output.contains("Workflow OS governed continuation preview"));
        assert!(output.contains("authoritative: false"));
        assert!(output.contains("consumed: false"));
        assert!(output.contains("allowed_next_action: invoke_current_step_skill"));
        assert!(output.contains("this preview grants no authority"));
        Ok(())
    }

    #[test]
    fn next_action_json_rendering_preserves_bounded_brief_shape(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let output = render_next_action_json(&continuation_preview_fixture()?)?;
        let value: serde_json::Value = serde_json::from_str(&output)?;

        assert_eq!(value["algorithm"], "workflow-os/governed-continuation/v1");
        assert_eq!(value["run_status"], "running");
        assert_eq!(value["allowed_next_action"], "invoke_current_step_skill");
        assert!(value.get("authority_granted").is_none());
        assert!(value.get("raw_payload").is_none());
        Ok(())
    }

    fn test_recommendation(
        id: &'static str,
        kind: WorkflowDiscoveryRecommendationKind,
    ) -> WorkflowDiscoveryRecommendation {
        WorkflowDiscoveryRecommendation {
            id,
            kind,
            target: WorkflowDiscoveryRecommendationTarget::project(),
            status: WorkflowDiscoveryRecommendationStatus::ReviewOnly,
            summary: "test_summary_code",
            rationale_codes: vec!["first_run.report_ready_context"],
            coverage_codes: vec!["spec_field.workflow.steps_enforced_supported_local_paths"],
            ownership_issue_codes: Vec::new(),
            next_action: workflow_discovery_next_action(kind),
        }
    }

    #[test]
    fn governed_workflow_draft_proposal_is_inactive_and_bounded() -> Result<(), WorkflowOsError> {
        let recommendation = test_recommendation(
            "first_run.typescript_implementation",
            WorkflowDiscoveryRecommendationKind::CreateWorkflow,
        );

        let proposal = governed_workflow_draft_proposal_from_recommendation(&recommendation)?;

        assert_eq!(proposal.source_recommendation_id, recommendation.id);
        assert_eq!(proposal.status, "inactive_review_required");
        assert_eq!(proposal.proposed_lifecycle_status, "draft");
        assert_eq!(proposal.proposal_kind, "workflow_draft_proposal");
        assert_eq!(proposal.proposed_purpose_code, "test_summary_code");
        assert!(proposal
            .required_authoring_decisions
            .contains(&"assign_owner"));
        assert!(proposal
            .required_authoring_decisions
            .contains(&"define_side_effect_posture"));
        assert!(proposal
            .validation_expectations
            .contains(&"check_workflow_id_conflicts_before_promotion"));
        assert!(proposal.missing_required_fields.contains(&"workflow_id"));
        assert!(proposal.non_goals.contains(&"no_file_written"));
        assert!(proposal.non_goals.contains(&"no_active_workflow_created"));
        assert_eq!(
            proposal.privacy_boundary,
            "bounded_codes_only_no_raw_payloads"
        );
        Ok(())
    }

    #[test]
    fn governed_workflow_draft_proposal_rejects_secret_like_recommendation_id(
    ) -> Result<(), WorkflowOsError> {
        let secret_id = "first_run.secret-token-workflow";
        let recommendation = test_recommendation(
            secret_id,
            WorkflowDiscoveryRecommendationKind::CreateWorkflow,
        );

        let Err(error) = governed_workflow_draft_proposal_from_recommendation(&recommendation)
        else {
            return Err(WorkflowOsError::validation(
                "test.expected_error",
                "secret-like recommendation id should be rejected",
            ));
        };

        assert_eq!(
            error.code(),
            "cli.workflow_authoring.unsafe_payload_rejected"
        );
        assert!(!error.to_string().contains(secret_id));
        Ok(())
    }

    #[test]
    fn side_effect_draft_proposal_does_not_enable_writes() -> Result<(), WorkflowOsError> {
        let recommendation = test_recommendation(
            "first_run.side_effect_posture",
            WorkflowDiscoveryRecommendationKind::AddSideEffectPosture,
        );

        let proposal = governed_workflow_draft_proposal_from_recommendation(&recommendation)?;

        assert_eq!(proposal.proposal_kind, "side_effect_posture_proposal");
        assert!(proposal
            .required_authoring_decisions
            .contains(&"document_unsupported_writes"));
        assert!(proposal
            .non_goals
            .contains(&"no_write_enabled_no_side_effect_executed"));
        assert!(proposal
            .validation_expectations
            .contains(&"confirm_no_write_capability_enabled"));
        Ok(())
    }

    #[test]
    fn report_handoff_draft_proposal_requires_closure_obligations() -> Result<(), WorkflowOsError> {
        let recommendation = test_recommendation(
            "first_run.report_handoff_obligations",
            WorkflowDiscoveryRecommendationKind::AddReportHandoffObligations,
        );

        let proposal = governed_workflow_draft_proposal_from_recommendation(&recommendation)?;

        assert_eq!(proposal.proposal_kind, "report_handoff_obligation_proposal");
        assert!(proposal
            .required_authoring_decisions
            .contains(&"define_required_report_sections"));
        assert!(proposal
            .missing_required_fields
            .contains(&"handoff_requirements"));
        assert!(proposal
            .non_goals
            .contains(&"no_report_artifact_written_no_handoff_sent"));
        Ok(())
    }
}
