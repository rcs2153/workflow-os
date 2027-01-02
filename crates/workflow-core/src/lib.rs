#![deny(unsafe_code)]
#![doc = "Canonical Rust core crate for Workflow OS."]
#![doc = ""]
#![doc = "This crate contains the canonical local-first kernel foundation described"]
#![doc = "in the project charter."]

pub(crate) const WORKFLOW_OS_USER_AGENT: &str = concat!("workflow-os/", env!("CARGO_PKG_VERSION"));
pub(crate) const WORKFLOW_OS_DRAFT_PR_USER_AGENT: &str = concat!(
    "workflow-os/",
    env!("CARGO_PKG_VERSION"),
    " draft-pr-sandbox"
);

#[cfg(test)]
mod release_identity_tests {
    use super::{WORKFLOW_OS_DRAFT_PR_USER_AGENT, WORKFLOW_OS_USER_AGENT};

    #[test]
    fn provider_user_agents_derive_from_the_crate_version() {
        assert_eq!(
            WORKFLOW_OS_USER_AGENT,
            format!("workflow-os/{}", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(
            WORKFLOW_OS_DRAFT_PR_USER_AGENT,
            format!("workflow-os/{} draft-pr-sandbox", env!("CARGO_PKG_VERSION"))
        );
    }
}

mod adapters;
mod approval_presentation;
mod audit;
mod authority_receipt;
mod authorized_execution_continuity;
mod authorized_execution_continuity_state;
mod capability_authority;
mod capability_use_authority_receipt;
mod ci;
mod collaborative_approval_authority_receipt;
mod collaborative_approval_authority_receipt_store;
mod collaborative_identity;
mod collaborative_identity_authority_source;
#[allow(dead_code)]
mod continuation_context;
#[allow(dead_code)]
mod continuation_context_collection;
mod current_authority_fact_set;
mod current_authority_proportional_governance;
mod current_authority_source;
mod definitions;
mod diagnostic;
mod dispatch_reservation;
mod durable_state_contract;
mod error;
mod evidence;
mod executor;
mod external_action_authorization;
#[allow(dead_code)]
mod external_action_connector_admission;
#[allow(dead_code)]
mod external_action_fixture_lifecycle;
mod external_action_transition_lifecycle;
mod github;
mod governance_decision_authority_receipt;
mod governance_decision_authority_receipt_store;
mod governance_disclosure;
mod governance_profile;
mod governed_context_access;
mod governed_continuation;
#[allow(dead_code)]
mod governed_obligation_plan;
mod harness;
mod high_assurance_approval;
mod hosted;
mod hosted_project;
mod identifiers;
mod immutable_run_bundle;
mod immutable_run_bundle_builder;
mod immutable_run_bundle_record;
mod immutable_run_bundle_store;
mod jira;
#[allow(dead_code)] // Not reachable until live authority issuance is connected to durable state.
mod live_sandbox_continuation_authority;
mod loader;
mod local_check;
mod local_check_attestation;
mod local_check_declaration;
mod local_check_declaration_set;
mod local_check_evidence_assurance;
mod local_check_execution_binding;
pub mod local_fixture_replacement_authority;
mod observability;
#[allow(dead_code)]
mod operational_execution_window_opening;
mod policy;
mod postgres_state;
mod project;
mod project_approval_route_composition;
mod project_approval_route_persistence;
mod project_approval_routing;
mod proportional_governance;
mod proportional_governance_approval;
mod proportional_governance_assessment;
mod proportional_governance_binding;
mod proportional_governance_immutable_bundle;
mod proportional_governance_runtime_fact_source;
mod proportional_governance_workflow_derivation;
pub mod protected_launch;
mod provider_comment_observation;
mod provider_comment_transport;
mod provider_write;
mod redaction;
mod required_context;
mod required_context_execution_binding;
mod runtime;
mod side_effect;
mod side_effect_discovery;
mod sqlite_state;
mod state;
mod state_migration;
mod timestamp;
mod trusted_host_build_input_discovery;
mod trusted_host_build_input_fixture_discovery;
mod trusted_host_input_observer;
mod trusted_host_input_observer_fixture;
mod trusted_host_live_execution_security;
#[allow(dead_code)]
mod trusted_host_supervisor;
mod trusted_host_workflow_lifecycle;
mod typed_handoff;
mod validation;
mod work_report;
mod workflow_authoring;
mod workflow_catalog;
mod workflow_catalog_index;
mod workflow_catalog_repair;
mod workflow_catalog_store;
mod write_adapter_preflight;

pub use approval_presentation::{
    compute_approval_presentation_content_hash, validate_approval_presentation_approval_id,
    validate_approval_presentation_for_request, ApprovalDecisionProofEnforcementMode,
    ApprovalDecisionProofMarker, ApprovalDecisionProofMarkerDefinition,
    ApprovalDecisionProofValidationPolicy, ApprovalPresentationChannel,
    ApprovalPresentationContentHash, ApprovalPresentationId, ApprovalPresentationRecord,
    ApprovalPresentationRecordDefinition, ApprovalPresentationSensitivity,
    ApprovalPresentationValidationInput,
};
pub use authority_receipt::{
    AuthorityReceipt, AuthorityReceiptClaimVerificationPosture, AuthorityReceiptEffect,
    AuthorityReceiptFreshnessPosture, AuthorityReceiptId, AuthorityReceiptOperationKind,
    AuthorityReceiptRedactionPosture, AuthorityReceiptSignaturePosture, AuthorityReceiptSourceKind,
    AuthorityReceiptValidity, AuthorityReceiptVersion, UnverifiedAuthorityReceipt,
};
pub use authorized_execution_continuity::{
    AuthorizedExecutionActionReference, AuthorizedExecutionAttemptId,
    AuthorizedExecutionAttemptOutcome, AuthorizedExecutionAuthorityPosture,
    AuthorizedExecutionAuthoritySourceReference, AuthorizedExecutionContinuityModelVersion,
    AuthorizedExecutionGateAssessment, AuthorizedExecutionGateAssessmentDefinition,
    AuthorizedExecutionGateBlocker, AuthorizedExecutionGateReadiness,
    AuthorizedExecutionResourceReference, AuthorizedExecutionResumeDisposition,
    AuthorizedExecutionWaitCondition, AuthorizedExecutionWaitConditionDefinition,
    AuthorizedExecutionWaitConditionId, AuthorizedExecutionWaitConditionKind,
    AuthorizedExecutionWaitStatus, AuthorizedExecutionWakeTriggerKind, AuthorizedExecutionWindow,
    AuthorizedExecutionWindowDefinition, AuthorizedExecutionWindowId,
    AuthorizedExecutionWindowStatus, AuthorizedExecutionYield,
    AuthorizedExecutionYieldBindingVerification, AuthorizedExecutionYieldDefinition,
    AuthorizedExecutionYieldReason,
};
pub use authorized_execution_continuity_state::{
    AuthorizedExecutionContinuityOperationKind, AuthorizedExecutionContinuityOperationSupport,
    AuthorizedExecutionContinuityOperationSupportEntry,
    AuthorizedExecutionContinuityProjectionCursor,
    AuthorizedExecutionContinuityProjectionDisposition,
    AuthorizedExecutionContinuityProjectionEvent,
    AuthorizedExecutionContinuityProjectionRejectionKind,
    AuthorizedExecutionContinuityProjectionResultKind,
    AuthorizedExecutionContinuityProjectionSnapshot,
    AuthorizedExecutionContinuityProjectionVersion, AuthorizedExecutionContinuityStateContract,
    AuthorizedExecutionContinuityStateContractProvider,
    AuthorizedExecutionContinuityStateContractV2,
    AuthorizedExecutionContinuityStateContractV2Provider,
    AuthorizedExecutionContinuityStateContractV2Version,
    AuthorizedExecutionContinuityStateContractVersion, AuthorizedExecutionContinuitySupportScope,
};
pub use capability_authority::{
    project_capability_request_for_review, project_step_scoped_capabilities,
    resolve_capability_authority, CapabilityAvailability, CapabilityAvailabilityRecord,
    CapabilityDelegationPosture, CapabilityGrant, CapabilityGrantDefinition, CapabilityGrantId,
    CapabilityGrantLifecycle, CapabilityGrantRequirements, CapabilityGrantScope,
    CapabilityReference, CapabilityRequest, CapabilityRequestAuthorityPosture,
    CapabilityRequestDefinition, CapabilityRequestId, CapabilityRequestPurpose,
    CapabilityRequestReviewAction, CapabilityRequestReviewProjection, CapabilityResolution,
    CapabilityResolutionContext, CapabilityResolutionInput, CapabilityResolutionPosture,
    CapabilityResolutionReason, CapabilityResourceKind, CapabilityResourceScope,
    StepScopedCapabilityProjection, StepScopedCapabilityProjectionEntry,
    StepScopedCapabilityProjectionInput,
};
pub use capability_use_authority_receipt::{
    CapabilityUseAuthorityReceipt, CapabilityUseAuthorityReceiptClaimVerificationPosture,
    CapabilityUseAuthorityReceiptId, CapabilityUseAuthorityReceiptOperationKind,
    CapabilityUseAuthorityReceiptVersion, UnverifiedCapabilityUseAuthorityReceipt,
};
pub use collaborative_approval_authority_receipt::{
    CollaborativeApprovalAuthorityReceipt, CollaborativeApprovalAuthorityReceiptCapability,
    CollaborativeApprovalAuthorityReceiptClaimVerificationPosture,
    CollaborativeApprovalAuthorityReceiptEffect, CollaborativeApprovalAuthorityReceiptId,
    CollaborativeApprovalAuthorityReceiptValidity, CollaborativeApprovalAuthorityReceiptVersion,
    CollaborativeApprovalAuthoritySourceModelVersion,
    UnverifiedCollaborativeApprovalAuthorityReceipt,
};
pub use collaborative_approval_authority_receipt_store::{
    CollaborativeApprovalAuthorityReceiptWriteOutcome,
    PersistedCollaborativeApprovalAuthorityReceiptRecord,
};
pub use collaborative_identity::{
    reconcile_collaborative_project_grant_revocation,
    validate_collaborative_authority_projection_claim, validate_collaborative_identity_binding_set,
    CollaborativeActiveGrantReference, CollaborativeAuthorityProjectionClaim,
    CollaborativeAuthorityProjectionClaimCommitment, CollaborativeAuthorityProjectionClaimInput,
    CollaborativeAuthorityProjectionClaimPosture, CollaborativeExternalSubjectCommitment,
    CollaborativeIdentityAudienceCommitment, CollaborativeIdentityIssuerCommitment,
    CollaborativeIdentityProviderId, CollaborativeIdentityProviderLifecycle,
    CollaborativeIdentityProviderRegistration, CollaborativeIdentityProviderRegistrationVersion,
    CollaborativePrincipalIdentityBinding, CollaborativePrincipalIdentityBindingId,
    CollaborativePrincipalIdentityBindingLifecycle, CollaborativePrincipalLifecycle,
    CollaborativePrincipalRecord, CollaborativePrincipalRevision, CollaborativeProjectGrant,
    CollaborativeProjectGrantCommitment, CollaborativeProjectGrantDefinition,
    CollaborativeProjectGrantId, CollaborativeProjectGrantRevision,
    CollaborativeProjectGrantRevocation, CollaborativeProjectGrantRevocationCommitment,
    CollaborativeProjectGrantRevocationDefinition, CollaborativeProjectGrantRevocationId,
    CollaborativeProjectGrantRevocationReason, CollaborativeProjectGrantRevocationReconciliation,
    UnverifiedCollaborativeAuthorityProjectionClaim,
};
pub use collaborative_identity_authority_source::{
    CollaborativeIdentityAuthorityMatchPosture, CollaborativeIdentityAuthorityQuery,
    CollaborativeIdentityAuthorityRevisionActivation,
    CollaborativeIdentityAuthorityRevisionCandidate, CollaborativeIdentityAuthoritySourceRead,
    CollaborativeIdentityAuthoritySourceRequestVersion,
    COLLABORATIVE_IDENTITY_AUTHORITY_FACT_FAMILIES,
};
pub use current_authority_fact_set::{
    AuthorityFactCompletenessPosture, AuthorityFactSourceBinding, AuthorityFactSourceKind,
    CurrentAuthorityFactSet, CurrentAuthorityFactSetInput, CurrentAuthorityFactSetVersion,
    CurrentAuthorityQuery, CurrentAuthorityQuerySet,
};
pub use current_authority_source::{
    CurrentAuthorityFactFamily, CurrentAuthoritySourceCompleteness,
    CurrentAuthoritySourceConsistency, CurrentAuthoritySourceContractVersion,
    CurrentAuthoritySourceFactCount, CurrentAuthoritySourceFailure,
    CurrentAuthoritySourceFailureKind, CurrentAuthoritySourceFailurePosture,
    CurrentAuthoritySourceFreshness, CurrentAuthoritySourceGeneration, CurrentAuthoritySourceId,
    CurrentAuthoritySourceKind, CurrentAuthoritySourceModelVersion,
    CurrentAuthoritySourceReadWindow, CurrentAuthoritySourceRegistration,
    CurrentAuthoritySourceRegistrationInput, CurrentAuthoritySourceRequest,
    CurrentAuthoritySourceRequestInput, CurrentAuthoritySourceSnapshot,
    CurrentAuthoritySourceSnapshotId, CurrentAuthoritySourceSnapshotInput,
    CurrentAuthoritySourceWatermark,
};
pub use definitions::{
    AdapterRequirement, ApprovalPolicyRef, ApprovalRequirement, ApprovalSensitivity,
    AuditRequirements, AutonomyLevel, CancellationBehavior, CapabilityRequirement,
    ConditionalBranchDefinition, ContractExample, ContractExampleValue, ContractField,
    ContractFieldType, DataContract, DocumentationMetadata, DurationSpec, EscalationPolicyRef,
    EvaluationCriterion, FailureMode, IdempotencyKeyStrategy, LifecycleStatus, MappingExpression,
    ObservabilityRequirements, OwnershipMetadata, PolicyReference, RedactionBehavior,
    ReportArtifactRequirements, RetryCompatibility, RetryPolicyRef, SkillDefinition,
    SkillReference, SkillSpecDocument, StateModelDefinition, StepDefinition, TerminalBehavior,
    TimeoutBehavior, TimeoutPolicy, TriggerDefinition, TriggerKind, ValueMapping,
    WorkflowDefinition, WorkflowSpecDocument,
};
pub(crate) use diagnostic::with_spec_file_evidence_from_source_location;
pub use diagnostic::{Diagnostic, DiagnosticSeverity, SourceLocation};
pub use durable_state_contract::{
    run_durable_state_conformance, DurableLeaseSemantics, DurableRevision, DurableStateBackendKind,
    DurableStateCapability, DurableStateConflictKind, DurableStateConformanceFixture,
    DurableStateConformanceOutcome, DurableStateConformanceReport, DurableStateConformanceResult,
    DurableStateConformanceScenario, DurableStateContractProvider, DurableStateContractVersion,
    DurableStateSchemaMetadata, DurableStateSchemaPosture, DurableStateSemanticContract,
    DurableStateSupport, DurableStateTransactionKind, DurableStateTransactionSupport,
};
pub use error::{WorkflowOsError, WorkflowOsErrorKind};
pub use evidence::{
    ApprovalReferenceId, EvidenceKind, EvidenceMetadata, EvidenceRedactionMetadata,
    EvidenceReference, EvidenceReferenceId, EvidenceReferenceRequiredFields,
    EvidenceReferenceTarget, EvidenceRetentionHint, EvidenceScope, EvidenceSensitivity,
    EvidenceSourceComponent, ValidationReferenceId,
};
#[cfg(feature = "trusted-host-application-spi")]
#[doc(hidden)]
pub use executor::{
    admit_trusted_host_local_application_operation,
    admit_trusted_host_three_step_no_write_operation,
    admit_trusted_host_two_step_no_write_operation, compose_trusted_host_terminal_work_report,
    compose_trusted_host_three_step_terminal_work_report,
    compose_trusted_host_two_step_terminal_work_report,
    persist_trusted_host_terminal_work_report_artifact,
    persist_trusted_host_three_step_terminal_work_report_artifact,
    persist_trusted_host_two_step_terminal_work_report_artifact,
    TrustedHostLocalApplicationAdmissionOutcome, TrustedHostLocalApplicationAdmissionRequest,
    TrustedHostLocalApplicationBlockReason, TrustedHostLocalApplicationWaitReason,
    TrustedHostTerminalWorkReportArtifactPosture, TrustedHostTerminalWorkReportArtifactResult,
    TrustedHostThreeStepNoWriteAdmissionRequest, TrustedHostThreeStepNoWriteProfileRegistry,
    TrustedHostTwoStepNoWriteAdmissionRequest, TrustedHostTwoStepNoWriteProfileRegistry,
};
#[cfg(feature = "trusted-host-application-spi")]
#[doc(hidden)]
pub use executor::{
    check_github_repository_metadata_fixture_approval_context,
    decide_github_repository_metadata_fixture_approval, execute_github_repository_metadata_fixture,
    GitHubRepositoryMetadataFixtureExecutionPosture,
    GitHubRepositoryMetadataFixtureExecutionRequest,
    GitHubRepositoryMetadataFixtureExecutionResult, GitHubRepositoryMetadataFixtureReview,
};
pub use executor::{
    compose_github_pr_comment_live_sandbox_event_proof,
    compose_github_pr_comment_live_sandbox_runtime,
    compose_github_pr_comment_live_sandbox_runtime_with_approval_authority,
    compose_github_pr_comment_provider_write_runtime,
    compose_github_pr_comment_provider_write_with_artifact_gates,
    compose_governance_authority_receipt_decision_report,
    decide_approval_with_core_owned_authoritative_explicit_local_check_profile_governance_report,
    decide_approval_with_current_runtime_facts_governance_reassessment,
    decide_approval_with_current_runtime_facts_governance_reassessment_and_presentation,
    decide_approval_with_current_runtime_facts_governance_reassessment_presentation_and_authority_receipt,
    decide_approval_with_governance_authority_receipt_report_artifact,
    decide_approval_with_governance_reassessment,
    decide_approval_with_high_assurance_report_artifact_and_projected_proof_markers,
    decide_approval_with_report_artifact_and_projected_proof_markers,
    decide_collaborative_project_approval_with_presentation,
    decide_hosted_dispatch_approval_with_presentation,
    decide_selected_project_validation_approval_envelope,
    decide_selected_project_validation_approval_report_artifact,
    decide_selected_project_validation_approval_with_resolved_context,
    execute_selected_project_validation_governance_report,
    execute_with_core_owned_authoritative_explicit_local_check_profile_governance_report,
    execute_with_current_runtime_facts_governance_assessment_binding,
    execute_with_github_pr_comment_provider_write,
    execute_with_github_pr_comment_provider_write_presentation_gate,
    execute_with_governance_assessment_binding, execute_with_hosted_no_write_dispatch,
    execute_with_immutable_run_bundle, execute_with_immutable_run_bundle_and_resolved_context,
    execute_with_report_and_side_effect_discovery,
    execute_with_report_artifact_and_projected_proof_markers,
    execute_with_report_artifact_and_proof_marker_gates,
    execute_with_report_artifact_and_side_effect_gates, github_pr_comment_fixture_approval_action,
    github_pr_comment_fixture_opening_event_id, issue_local_fixture_replacement_grant,
    load_github_pr_comment_proposed_side_effect_event_input,
    persist_authoritative_governance_report_artifact,
    persist_governance_authority_receipt_report_artifact,
    prepare_github_pr_comment_fixture_continuation_window, preview_governed_continuation,
    reassess_selected_project_validation_governance_with_resolved_context,
    reconcile_existing_authoritative_governance_report_artifact,
    route_authoritative_explicit_local_check_profile_governance,
    route_core_owned_authoritative_explicit_local_check_profile_governance,
    route_selected_project_validation_governance,
    route_selected_project_validation_governance_with_resolved_context,
    route_selected_project_validation_governance_with_resolved_context_reference,
    validate_github_pr_comment_fixture_continuation,
    validate_local_fixture_replacement_continuation, ApprovalPresentationDefaultEnforcementMode,
    ApprovalPresentationDefaultEnforcementPolicy, ApprovalPresentationSensitiveActionPosture,
    AuthoritativeDocsCheckReportReferenceInputs, AuthoritativeGovernanceArtifactPersistenceInput,
    AuthoritativeGovernanceArtifactPersistenceResult, AuthoritativeGovernanceArtifactPosture,
    AuthoritativeGovernanceReportPosture, CollaborativeProjectApprovalDecisionRequest,
    CollaborativeProjectApprovalDecisionResult,
    GitHubPrCommentFixtureContinuationValidationRequest,
    GitHubPrCommentFixtureContinuationValidationResult,
    GitHubPrCommentLiveSandboxApprovalAuthorityCompositionRequest,
    GitHubPrCommentLiveSandboxApprovalAuthorityCompositionResult,
    GitHubPrCommentLiveSandboxEventProofAppendPolicy,
    GitHubPrCommentLiveSandboxEventProofCompositionParts,
    GitHubPrCommentLiveSandboxEventProofCompositionRequest,
    GitHubPrCommentLiveSandboxEventProofCompositionResult,
    GitHubPrCommentLiveSandboxEventProofStatus, GitHubPrCommentLiveSandboxRuntimeCompositionParts,
    GitHubPrCommentLiveSandboxRuntimeCompositionRequest,
    GitHubPrCommentLiveSandboxRuntimeCompositionResult,
    GitHubPrCommentProviderWriteArtifactGatedCompositionParts,
    GitHubPrCommentProviderWriteArtifactGatedCompositionRequest,
    GitHubPrCommentProviderWriteArtifactGatedCompositionResult,
    GitHubPrCommentProviderWriteRuntimeCompositionParts,
    GitHubPrCommentProviderWriteRuntimeCompositionRequest,
    GitHubPrCommentProviderWriteRuntimeCompositionResult,
    GitHubPullRequestCommentProviderWriteDisclosurePosture,
    GitHubPullRequestCommentProviderWriteGateClarity,
    GitHubPullRequestCommentProviderWriteGateState,
    GitHubPullRequestCommentProviderWriteReportDisclosure,
    GitHubPullRequestCommentSideEffectAppendInput, GovernanceDisclosureDeliveryHandler,
    HostedNoWriteDispatchInputs, LocalApprovalDecisionRequest,
    LocalApprovalPresentationDecisionRequest, LocalApprovalPresentationDefaultDecisionRequest,
    LocalApprovalPresentationProof, LocalApprovalPresentationResolvedContextDecisionRequest,
    LocalApprovalResumeWithProjectedProofMarkerArtifactRequest,
    LocalAuthoritativeGovernanceApprovalReportDecisionResult, LocalCancellationRequest,
    LocalCoreOwnedAuthoritativeGovernanceApprovalReportDecisionRequest,
    LocalCurrentRuntimeFactsGovernanceApprovalDecisionRequest,
    LocalCurrentRuntimeFactsGovernanceApprovalDecisionResult,
    LocalCurrentRuntimeFactsGovernanceApprovalPresentationDecisionRequest,
    LocalCurrentRuntimeFactsGovernanceAuthorityReceiptDecisionResult,
    LocalExecutionAuthoritativeVisibleGovernanceDependencies, LocalExecutionBeforeReportHookInput,
    LocalExecutionBeforeSkillInvocationCheckpointInputs,
    LocalExecutionBeforeSkillInvocationHookInput, LocalExecutionGitHubPrCommentProviderWriteInputs,
    LocalExecutionGovernanceAssessmentInputs, LocalExecutionGovernanceDisclosureInputs,
    LocalExecutionHookCheckpointInputs, LocalExecutionImmutableRunBundleInputs,
    LocalExecutionProjectedProofMarkerArtifactInputs, LocalExecutionReportArtifactInputs,
    LocalExecutionReportArtifactProofMarkerGateInputs,
    LocalExecutionReportArtifactProviderIntegrationInputs, LocalExecutionReportInputs,
    LocalExecutionRequest, LocalExecutionSideEffectDiscoveryInputs,
    LocalExecutionSideEffectEventInput, LocalExecutionSideEffectLifecycleEventInput,
    LocalExecutionWithAuthoritativeDocsCheckGovernanceRequest,
    LocalExecutionWithAuthoritativeExistingTerminalGovernanceResult,
    LocalExecutionWithAuthoritativeGovernanceReportResult,
    LocalExecutionWithAuthoritativeGovernanceRouteResult,
    LocalExecutionWithCoreOwnedAuthoritativeDocsCheckGovernanceRequest,
    LocalExecutionWithCoreOwnedAuthoritativeGovernanceReportRequest,
    LocalExecutionWithCurrentRuntimeFactsGovernanceRequest,
    LocalExecutionWithCurrentRuntimeFactsGovernanceResult,
    LocalExecutionWithGitHubPrCommentProviderWriteParts,
    LocalExecutionWithGitHubPrCommentProviderWritePresentationGateRequest,
    LocalExecutionWithGitHubPrCommentProviderWriteRequest,
    LocalExecutionWithGitHubPrCommentProviderWriteResult,
    LocalExecutionWithGovernanceAssessmentRequest, LocalExecutionWithGovernanceAssessmentResult,
    LocalExecutionWithHostedDispatchRequest, LocalExecutionWithImmutableRunBundleRequest,
    LocalExecutionWithImmutableRunBundleResult,
    LocalExecutionWithProjectedProofMarkerArtifactParts,
    LocalExecutionWithProjectedProofMarkerArtifactResult,
    LocalExecutionWithReportAndSideEffectDiscoveryRequest, LocalExecutionWithReportArtifactParts,
    LocalExecutionWithReportArtifactRequest, LocalExecutionWithReportArtifactResult,
    LocalExecutionWithReportRequest, LocalExecutionWithReportResult,
    LocalExecutionWithResolvedContextCommitmentRequest, LocalExecutor,
    LocalGovernanceAssessmentApprovalDecisionRequest,
    LocalGovernanceAuthorityReceiptArtifactDecisionInput,
    LocalGovernanceAuthorityReceiptArtifactWriteInput,
    LocalGovernanceAuthorityReceiptArtifactWriteParts,
    LocalGovernanceAuthorityReceiptArtifactWritePosture,
    LocalGovernanceAuthorityReceiptArtifactWriteResult, LocalGovernanceAuthorityReceiptReportInput,
    LocalGovernanceAuthorityReceiptReportResult, LocalHighAssuranceApprovalDecisionRequest,
    LocalHighAssuranceApprovalDecisionWithDisclosureResult,
    LocalHighAssuranceApprovalPresentationDecisionRequest,
    LocalHighAssuranceApprovalResumeWithProjectedProofMarkerArtifactRequest,
    LocalSelectedProjectValidationApprovalEnvelopeInput,
    LocalSelectedProjectValidationApprovalEnvelopeResult,
    LocalSelectedProjectValidationApprovalGateKind,
    LocalSelectedProjectValidationArtifactDecisionInput,
    LocalSelectedProjectValidationArtifactGateResult,
    LocalSelectedProjectValidationGovernanceReportRequest,
    LocalSelectedProjectValidationGovernanceRequest,
    LocalSelectedProjectValidationResolvedContextApprovalInput,
    LocalSelectedProjectValidationResolvedContextApprovalResult,
    LocalSelectedProjectValidationResolvedContextReassessmentInput,
    LocalSelectedProjectValidationResolvedContextReassessmentResult,
    LocalSelectedProjectValidationResolvedContextRequest,
    LocalSelectedProjectValidationResolvedContextRouteResult, LocalSkillRegistry,
    LocalTimeoutPolicy, SkillHandler, SkillInput, SkillOutput,
};
pub use external_action_authorization::{
    compute_external_action_approval_scope_commitment, derive_external_action_successor_binding,
    ExternalActionAuthorizationProjection, ExternalActionAuthorizationProjectionDefinition,
    ExternalActionAuthorizationProjectionId, ExternalActionAuthorizationProjectionVersion,
    ExternalActionEvidencePredicate, ExternalActionEvidencePredicateKind,
    ExternalActionPayloadClass, ExternalActionSuccessorBinding, ExternalActionSuccessorBindingId,
    ExternalActionTransition, ExternalActionTransitionKind, ExternalConnectorKind,
    GitHubExternalActionResourceBinding,
};
pub use external_action_transition_lifecycle::{
    ExternalActionTransitionLifecycleAppendOutcome, ExternalActionTransitionLifecycleCommand,
    ExternalActionTransitionLifecycleCursor, ExternalActionTransitionLifecycleEvent,
    ExternalActionTransitionLifecycleEventKind,
    ExternalActionTransitionLifecycleInitializationOutcome,
    ExternalActionTransitionLifecycleOutcome, ExternalActionTransitionLifecycleRefusalKind,
    ExternalActionTransitionLifecycleSnapshot, ExternalActionTransitionLifecycleStatus,
    ExternalActionTransitionOperation, ExternalActionTransitionOperationId,
    ExternalActionWaitResolutionProof, LocalExternalActionTransitionLifecycleStore,
};
pub use governance_decision_authority_receipt::{
    GovernanceDecisionAuthorityReceipt, GovernanceDecisionAuthorityReceiptClaimVerificationPosture,
    GovernanceDecisionAuthorityReceiptEffect, GovernanceDecisionAuthorityReceiptFreshnessPosture,
    GovernanceDecisionAuthorityReceiptId, GovernanceDecisionAuthorityReceiptOperationKind,
    GovernanceDecisionAuthorityReceiptRedactionPosture,
    GovernanceDecisionAuthorityReceiptSignaturePosture, GovernanceDecisionAuthorityReceiptValidity,
    GovernanceDecisionAuthorityReceiptVersion, UnverifiedGovernanceDecisionAuthorityReceipt,
};
pub use governance_decision_authority_receipt_store::{
    GovernanceDecisionAuthorityReceiptRecordStore, GovernanceDecisionAuthorityReceiptWriteOutcome,
    LocalGovernanceDecisionAuthorityReceiptRecordStore,
    PersistedGovernanceDecisionAuthorityReceiptRecord,
};
pub use governance_disclosure::{
    GovernanceDisclosureAcknowledgement, GovernanceDisclosureDeliveryId,
    GovernanceDisclosureDeliveryReceipt, GovernanceDisclosureDeliveryRequest,
    GovernanceDisclosureDeliveryStatus, GovernanceDisclosureDeliveryVersion,
    GovernanceDisclosureHumanObservation, GovernanceDisclosureRedactionPosture,
    GovernanceDisclosureSensitivity, GovernanceDisclosureSurface, GovernanceDisclosureSurfaceKind,
};
pub use governed_context_access::{
    project_step_scoped_context, GovernedContextAccessLevel, GovernedContextAvailability,
    GovernedContextBoundedMetadata, GovernedContextProjection, GovernedContextProjectionCandidate,
    GovernedContextProjectionEntry, GovernedContextProjectionGap,
    GovernedContextProjectionGapReason, GovernedContextProjectionInput, GovernedContextReference,
    GovernedContextReferenceKind, GovernedContextReferenceTarget,
};
pub use identifiers::{
    ActorId, AdapterId, AdapterOperationId, CorrelationId, EventId, IdempotencyKey, IntegrationId,
    OrganizationId, PolicyId, ProjectId, SchemaVersion, SkillAttemptId, SkillId, SkillInvocationId,
    SkillVersion, SpecContentHash, StepId, WorkflowId, WorkflowRunId, WorkflowVersion,
};
pub use immutable_run_bundle::{
    ImmutableRunBundleAuthoritativeExecutionActivation, ImmutableRunBundleBinding,
    ImmutableRunBundleDefinitionKind, ImmutableRunBundleDefinitionReference,
    ImmutableRunBundleExecutionPosture, ImmutableRunBundleHandlerPosture,
    ImmutableRunBundleHandlerReference, ImmutableRunBundleId, ImmutableRunBundleManifest,
    ImmutableRunBundleReferencePosture, ImmutableRunBundleSensitivity, ImmutableRunBundleVersion,
};
pub use immutable_run_bundle_builder::{
    build_immutable_run_bundle, build_immutable_run_bundle_with_local_check_declarations,
    ImmutableRunBundleBuildRequest, ImmutableRunBundleBuildResult,
};
pub use immutable_run_bundle_record::{
    ImmutableRunBundleCanonicalDefinition, ImmutableRunBundleDefinitionEncoding,
    ImmutableRunBundleDefinitionRecord,
};
pub use immutable_run_bundle_store::{
    ImmutableRunBundlePublishOutcome, ImmutableRunBundleStore, LocalImmutableRunBundleStore,
    StoredImmutableRunBundle,
};
pub use loader::{load_project, LoadedSpec, ProjectBundle, ProjectLoadResult};
pub use operational_execution_window_opening::{
    OperationalExecutionOperationBinding, OperationalExecutionWindowOpeningOperationId,
    OperationalExecutionWindowOpeningProjectionCursor,
    OperationalExecutionWindowOpeningProjectionEvent,
    OperationalExecutionWindowOpeningProjectionSnapshot,
    OperationalExecutionWindowOpeningReceiptId, OperationalExecutionWindowOpeningVersion,
};
pub use policy::{
    Action, Capability, ConservativePolicyEngine, PolicyDecision, PolicyEffect,
    PolicyEffectParseError, PolicyEffectSet, PolicyEvaluationContext, PolicyViolation,
};
pub use postgres_state::{
    HostedConflictDispositionKind, HostedConflictDispositionRecord,
    HostedConflictDispositionRequest, HostedCreationConflictObservation,
    PostgresAuthoritativeProjectionRequest, PostgresClaimHostedWorkItemRequest,
    PostgresClaimedHostedWorkItem, PostgresCollaborativeApprovalDecisionCommit,
    PostgresCommitHostedReceiptProjectionRequest, PostgresCommitHostedReceiptRequest,
    PostgresCommitHostedUnreceiptedProjectionRequest, PostgresConnectionFactory,
    PostgresCreateHostedWorkItemRequest, PostgresDispatchHostedSkillRequest, PostgresFencedLease,
    PostgresHostedQueueMetricsSnapshot, PostgresHostedReceiptCommitResult,
    PostgresHostedWorkItemCreateResult, PostgresLeaseAcquireRequest, PostgresLeaseKey,
    PostgresNoTlsConnectionFactory, PostgresRecordApprovalDecisionRequest,
    PostgresRecordCollaborativeApprovalDecisionRequest, PostgresRecordExternalOutcomeRequest,
    PostgresReserveIntentRequest, PostgresRevisionedRecord, PostgresSharedRunConsumerRequest,
    PostgresSharedRunConsumerResult, PostgresStateBackend, PostgresStateHealthReport,
    PostgresStateIntegrityPlan, PostgresStateIntegrityResult,
    PostgresTransitionHostedWorkItemRequest, PostgresTransitionSideEffectRequest,
};
pub use project::{
    canonical_yaml_content_hash, parse_policy_spec_yaml, parse_project_manifest_yaml,
    parse_skill_spec_yaml, parse_test_spec_yaml, parse_workflow_spec_yaml,
    AuthoritativeExecutionConfiguration, ConfigOverlay, ConfigVar, EnvironmentRef,
    GitHubRepositoryMetadataReadConfiguration, GitHubRepositoryMetadataResource, PolicyRuleShell,
    PolicySpecDocument, ProjectGovernanceConfiguration, ProjectLayout, ProjectManifest,
    ProjectMetadata, ProviderReadConfiguration, ReferenceResolutionRules, SpecReference,
    TestAssertionShell, TestSpecDocument, SUPPORTED_SCHEMA_VERSION,
};
pub use project_approval_route_composition::{
    compose_authenticated_project_approval_route, HostedProjectResourceBindingReader,
    ProjectApprovalRouteAuthenticatedCompositionRequest,
};
pub use project_approval_route_persistence::{
    HostedAuthorityRegistryRevision, InMemoryProjectApprovalRouteStoreFixture,
    ProjectApprovalAuthoritySnapshotCommitment, ProjectApprovalAuthorityViewCommitment,
    ProjectApprovalAuthorityViewCommitmentAlgorithm, ProjectApprovalRouteCreateResult,
    ProjectApprovalRouteLogicalSubjectId, ProjectApprovalRouteRecord,
    ProjectApprovalRouteRecordVersion, ProjectApprovalRouteSourceCommitment,
    ProjectApprovalRouteSourceCommitmentAlgorithm, ProjectApprovalRouteSourceCommitmentInput,
    ProjectApprovalRouteStore,
};
pub use project_approval_routing::{
    resolve_project_approval_route, ProjectApprovalNotificationPosture, ProjectApprovalRoute,
    ProjectApprovalRouteId, ProjectApprovalRouteInput, ProjectApprovalRouteStatus,
    ProjectApprovalRoutingReason,
};
pub use proportional_governance::{
    project_proportional_governance_decision, select_proportional_governance,
    GovernanceActionRequirement, GovernanceDecisionPosture, GovernanceDecisionReason,
    GovernanceDisclosureObligation, GovernanceDisclosureRequirement,
    GovernanceExecutionDisposition, GovernanceExecutionRequirement, GovernancePersistencePosture,
    GovernancePostureRequirement, GovernanceRiskClass, ProportionalGovernanceDecision,
    ProportionalGovernanceDecisionInput, ProportionalGovernanceDecisionProjection,
};
pub use proportional_governance_approval::{
    GovernanceApprovalBinding, GovernanceApprovalBindingId, GovernanceApprovalBindingVersion,
};
pub use proportional_governance_assessment::{
    assess_proportional_governance_workload, GovernanceAssessmentCompleteness,
    GovernanceAssessmentUnknownFact, GovernanceWorkloadActionClass,
    GovernanceWorkloadAssessmentAlgorithm, GovernanceWorkloadAuthorityPosture,
    GovernanceWorkloadEvidenceCheckPosture, GovernanceWorkloadSensitivity,
    GovernanceWorkloadSideEffectPosture, ProportionalGovernanceWorkloadAssessment,
    ProportionalGovernanceWorkloadAssessmentInput,
};
pub use proportional_governance_binding::{
    GovernanceAssessmentBinding, GovernanceAssessmentBindingVersion,
    GovernanceAssessmentSetAlgorithm, GovernanceAssessmentSourceAlgorithm,
    GovernanceAssessmentSourceBinding, GovernanceAssessmentSourceKind,
};
pub use proportional_governance_immutable_bundle::{
    assess_immutable_bundle_governance, ImmutableBundleGovernanceAssessmentRequest,
    ImmutableBundleGovernanceAssessmentSet, ImmutableBundleStepGovernanceAssessment,
    StepGovernanceRuntimeFacts,
};
pub use proportional_governance_runtime_fact_source::{
    assess_immutable_bundle_governance_from_current_facts, GovernanceRuntimeFactAssessment,
    GovernanceRuntimeFactAssessmentRequest, GovernanceRuntimeFactObservation,
    GovernanceRuntimeFactObservationDefinition, GovernanceRuntimeFactSnapshot,
    GovernanceRuntimeFactSnapshotBinding, GovernanceRuntimeFactSnapshotBindingVersion,
    GovernanceRuntimeFactSnapshotId, GovernanceRuntimeFactSource,
    GovernanceRuntimeFactSourceContractVersion, GovernanceRuntimeFactSourceId,
    GovernanceRuntimeFactSourceRegistration, GovernanceRuntimeFactSourceRegistrationDefinition,
    GovernanceRuntimeFactSourceRequest,
};
pub use proportional_governance_workflow_derivation::{
    derive_workflow_step_governance_assessment_input, WorkflowStepGovernanceDerivationRequest,
};
pub use provider_write::{
    assess_provider_write_sandbox_readiness,
    compose_and_persist_github_pr_comment_proposed_side_effect_record,
    compose_github_pr_comment_proposed_side_effect_event,
    compose_github_pr_comment_proposed_side_effect_record,
    execute_github_draft_pull_request_mutation, github_com_draft_pull_request_http_provider,
    github_pr_comment_preflight_definition, integrate_github_pr_comment_provider_lookup_recovery,
    load_github_pr_comment_proposed_side_effect_event,
    orchestrate_github_pr_comment_no_provider_outcome, orchestrate_github_pr_comment_provider_call,
    orchestrate_github_pr_comment_write_attempt_without_provider_call,
    reconcile_github_pr_comment_provider_lookup, reconcile_github_pr_comment_provider_write,
    summarize_github_pr_comment_provider_lookup_operator_recovery,
    validate_and_orchestrate_github_pr_comment_live_sandbox,
    validate_github_pr_comment_fixture_write, GitHubDraftPullRequestContent,
    GitHubDraftPullRequestCreateOutcome, GitHubDraftPullRequestDisclosure,
    GitHubDraftPullRequestLookupResult, GitHubDraftPullRequestMutationInput,
    GitHubDraftPullRequestMutationResult, GitHubDraftPullRequestMutationStatus,
    GitHubDraftPullRequestObservation, GitHubDraftPullRequestProvider,
    GitHubDraftPullRequestProviderRequest, GitHubDraftPullRequestRefObservation,
    GitHubDraftPullRequestTarget, GitHubPullRequestCommentFixture,
    GitHubPullRequestCommentFixtureDefinition, GitHubPullRequestCommentHttpProvider,
    GitHubPullRequestCommentHttpRequest, GitHubPullRequestCommentHttpResponse,
    GitHubPullRequestCommentHttpTransport, GitHubPullRequestCommentLiveSandboxValidationInput,
    GitHubPullRequestCommentLiveSandboxValidationResult, GitHubPullRequestCommentLookupHttpClient,
    GitHubPullRequestCommentLookupHttpRequest, GitHubPullRequestCommentLookupHttpResponse,
    GitHubPullRequestCommentLookupHttpTransport, GitHubPullRequestCommentNoProviderOutcome,
    GitHubPullRequestCommentNoProviderOutcomeOrchestrationInput,
    GitHubPullRequestCommentNoProviderOutcomeOrchestrationResult,
    GitHubPullRequestCommentPreflightDefinitionInput, GitHubPullRequestCommentPreflightedWrite,
    GitHubPullRequestCommentProvider, GitHubPullRequestCommentProviderAuth,
    GitHubPullRequestCommentProviderCallInput,
    GitHubPullRequestCommentProviderCallOrchestrationError,
    GitHubPullRequestCommentProviderCallOrchestrationInput,
    GitHubPullRequestCommentProviderCallOrchestrationResult,
    GitHubPullRequestCommentProviderCallRequest, GitHubPullRequestCommentProviderLookupClient,
    GitHubPullRequestCommentProviderLookupObservation,
    GitHubPullRequestCommentProviderLookupObservationDefinition,
    GitHubPullRequestCommentProviderLookupOperatorRecoveryActionPosture,
    GitHubPullRequestCommentProviderLookupOperatorRecoveryGate,
    GitHubPullRequestCommentProviderLookupOperatorRecoveryNextAction,
    GitHubPullRequestCommentProviderLookupOperatorRecoverySignal,
    GitHubPullRequestCommentProviderLookupOperatorRecoverySummary,
    GitHubPullRequestCommentProviderLookupOutcome,
    GitHubPullRequestCommentProviderLookupReconciliationInput,
    GitHubPullRequestCommentProviderLookupReconciliationNextAction,
    GitHubPullRequestCommentProviderLookupReconciliationPosture,
    GitHubPullRequestCommentProviderLookupReconciliationResult,
    GitHubPullRequestCommentProviderLookupRecoveryIntegrationInput,
    GitHubPullRequestCommentProviderLookupRecoveryIntegrationResult,
    GitHubPullRequestCommentProviderLookupRequest, GitHubPullRequestCommentProviderLookupResponse,
    GitHubPullRequestCommentProviderLookupResponseDefinition,
    GitHubPullRequestCommentProviderWriteReconciliationCandidate,
    GitHubPullRequestCommentProviderWriteReconciliationInput,
    GitHubPullRequestCommentProviderWriteReconciliationStatus,
    GitHubPullRequestCommentSideEffectEventContext, GitHubPullRequestCommentSideEffectRecordInput,
    GitHubPullRequestCommentTarget, GitHubPullRequestCommentWriteAttemptOrchestrationInput,
    GitHubPullRequestCommentWriteAttemptOrchestrationResult, GitHubPullRequestCommentWriteMode,
    GitHubPullRequestCommentWriteOutcome, GitHubPullRequestCommentWriteRequest,
    GitHubPullRequestCommentWriteRequestDefinition, GitHubPullRequestCommentWriteResponse,
    GitHubPullRequestCommentWriteResponseDefinition, ProviderWriteSandboxApprovalPosture,
    ProviderWriteSandboxAuthPosture, ProviderWriteSandboxEventProofPosture,
    ProviderWriteSandboxProviderLocalPosture, ProviderWriteSandboxReadinessDecision,
    ProviderWriteSandboxReadinessInput, ProviderWriteSandboxReadinessIssue,
    ProviderWriteSandboxReadinessResult, ProviderWriteSandboxSideEffectPosture,
    ProviderWriteSandboxTargetClassification, ProviderWriteSandboxTargetPosture,
    ProviderWriteSandboxTargetProof, ProviderWriteSandboxTargetProofDefinition,
    GITHUB_DRAFT_PULL_REQUEST_CREATE_CAPABILITY,
};
pub use redaction::RedactedValue;
pub use required_context::{
    consume_required_context, RequiredContextConsumptionContext, RequiredContextConsumptionInput,
    RequiredContextConsumptionPosture, RequiredContextConsumptionResult,
    RequiredContextContractBinding, RequiredContextGap, RequiredContextGapReason,
    RequiredContextObligation, RequiredContextRequirement, RequiredContextRequirementId,
    RequiredContextSatisfaction,
};
pub use required_context_execution_binding::{
    RequiredContextExecutionBinding, RequiredContextExecutionBindingInput,
    RequiredContextExecutionBindingVersion,
};
pub use runtime::{
    AgentHarnessHookWorkflowEvent, AgentHarnessHookWorkflowEventDefinition, ApprovalDecision,
    ApprovalDecisionKind, ApprovalRequest, CancellationRecord, EscalationRecord,
    EventSequenceNumber, FailureClass, FailureRecord, RetryRecord, RunRehydration,
    SideEffectWorkflowEvent, SideEffectWorkflowEventDefinition, SkillInvocation,
    SkillInvocationAttempt, StateTransition, WorkflowRun, WorkflowRunEvent, WorkflowRunEventKind,
    WorkflowRunEventKindName, WorkflowRunIdentity, WorkflowRunSnapshot, WorkflowRunStatus,
};
pub use side_effect::{
    transition_side_effect_to_attempted, transition_side_effect_to_attempted_in_store,
    transition_side_effect_to_completed, transition_side_effect_to_completed_in_store,
    transition_side_effect_to_failed, transition_side_effect_to_failed_in_store,
    validate_side_effect_approval_linkage, validate_side_effect_approval_linkage_from_store,
    SideEffectApprovalLinkageFromStoreInput, SideEffectApprovalLinkageFromStoreResult,
    SideEffectApprovalLinkageInput, SideEffectApprovalLinkageResult,
    SideEffectApprovalLinkageStoreLoadMode, SideEffectAttemptTransitionInput,
    SideEffectAttemptTransitionStoreInput, SideEffectAuthority, SideEffectAuthorityDecision,
    SideEffectCapability, SideEffectCompleteTransitionInput,
    SideEffectCompleteTransitionStoreInput, SideEffectFailTransitionInput,
    SideEffectFailTransitionStoreInput, SideEffectId, SideEffectIdempotencyBinding,
    SideEffectIdempotencyScope, SideEffectLifecycleState, SideEffectLifecycleTransitionResult,
    SideEffectMissingRecordPolicy, SideEffectOutcomeReference, SideEffectOutcomeReferenceKind,
    SideEffectRecord, SideEffectRecordDefinition, SideEffectReference, SideEffectReferenceKind,
    SideEffectSensitivity, SideEffectTargetKind, SideEffectTargetReference,
};
pub use side_effect_discovery::{
    discover_side_effect_references, discover_side_effect_references_from_store,
    SideEffectDiscoveryInput, SideEffectDiscoveryReference, SideEffectDiscoveryResult,
    SideEffectDiscoverySource, SideEffectStoreBackedDiscoveryInput,
};
pub use sqlite_state::{
    FilesystemToSqliteMigrationInput, SqliteStateBackend, StateMigrationVerificationReceipt,
    SyntheticSandboxCompletionProofSource, SyntheticSandboxRecoveryInspection,
    SyntheticSandboxRecoveryPosture,
};
#[cfg(feature = "trusted-host-application-spi")]
pub use sqlite_state::{
    TrustedHostLocalApplicationCancellationHandle,
    TrustedHostLocalApplicationContinuationStopReason, TrustedHostLocalApplicationEntryStopReason,
    TrustedHostLocalApplicationFailure, TrustedHostLocalApplicationOutcome,
    TrustedHostLocalApplicationPreparedSession, TrustedHostLocalApplicationSession,
};
pub use state::{
    AdapterTelemetryStore, ApprovalPresentationRecordStore, ApprovalStore, BackendHealthCheck,
    EventLogStore, IdempotencyResult, IdempotencyStore, IdempotencyWrite, LocalStateBackend,
    LocalStateInspection, LocalStateIssue, LocalStateIssueSeverity,
    LocalStateMigrationExclusiveGuard, LockLease, LockStore, PolicyAuditStore, ProjectStateRecord,
    ProjectStateStore, RunSnapshotStore, SideEffectRecordStore, StateBackend,
    WorkReportArtifactLocationExpectation, WorkReportArtifactLocatorClass, WorkReportArtifactStore,
};
pub use state_migration::{
    StateMigrationAttempt, StateMigrationCompatibilityFinding, StateMigrationDestination,
    StateMigrationDestinationId, StateMigrationDestinationPosture, StateMigrationDigest,
    StateMigrationDisposition, StateMigrationFindingCode, StateMigrationFindingSeverity,
    StateMigrationGuardProtocolVersion, StateMigrationId, StateMigrationImporterTransactionVersion,
    StateMigrationInventory, StateMigrationInventoryVersion, StateMigrationPlan,
    StateMigrationPlanStep, StateMigrationPlanVersion, StateMigrationRecordCount,
    StateMigrationRecordFamily, StateMigrationResumePolicy, StateMigrationSource,
    StateMigrationVerificationRequirement, StateMigrationWriterCompatibility,
    StateMigrationWriterCompatibilityPosture, StateMigrationWriterGuardAcquisitionOutcome,
    StateMigrationWriterGuardBoundary, StateMigrationWriterGuardCapability,
    StateMigrationWriterGuardMode, StateMigrationWriterGuardReleasePolicy,
    StateMigrationWriterProtocolVersion,
};
pub use timestamp::Timestamp;
pub use trusted_host_build_input_discovery::{
    TrustedHostBuildInputDiscoveryContractVersion, TrustedHostBuildInputDiscoveryRequest,
    TrustedHostBuildInputDiscoveryRequestDefinition, TrustedHostBuildInputDiscoveryResult,
    TrustedHostBuildInputDiscoveryResultDefinition, TrustedHostBuildInputHostObligation,
    TrustedHostBuildInputHostObligationKind, TrustedHostBuildInputHostObligationPosture,
    TrustedHostBuildInputSelectionPosture, TrustedHostBuildInputUnsupportedReason,
    TrustedHostStaticGraphCompleteness,
};
pub use trusted_host_build_input_fixture_discovery::{
    discover_trusted_host_build_inputs_from_fixture, TrustedHostBuildInputFixtureDiscovery,
    TrustedHostBuildInputFixtureDiscoveryInput, TrustedHostBuildInputFixtureDiscoveryLimits,
    TrustedHostBuildInputFixtureDiscoveryLimitsDefinition,
};
pub use trusted_host_input_observer::{
    TrustedHostInputObservationContractVersion, TrustedHostInputObservationFact,
    TrustedHostInputObservationFactDefinition, TrustedHostInputObservationMethod,
    TrustedHostInputObservationPosture, TrustedHostInputObservationProducer,
    TrustedHostInputObservationProducerAssurance, TrustedHostInputObservationProducerDefinition,
    TrustedHostInputObservationProducerId, TrustedHostInputObservationProducerKind,
    TrustedHostInputObservationProducerVersion, TrustedHostInputObservationReason,
    TrustedHostInputObservationRequest, TrustedHostInputObservationRequestDefinition,
    TrustedHostInputObservationResult, TrustedHostInputObservationResultDefinition,
};
pub use trusted_host_input_observer_fixture::{
    observe_trusted_host_inputs_from_fixture, TrustedHostInputObservationFixture,
};
#[cfg(feature = "trusted-host-application-spi")]
pub use trusted_host_live_execution_security::assess_trusted_host_local_cargo_composition_security;
pub use trusted_host_live_execution_security::{
    BuildTimeInputCompletenessPosture, BuildTimeInputDiscoveryMethod, BuildTimeInputKind,
    BuildTimeInputKindCount, BuildTimeInputManifest, BuildTimeInputManifestDefinition,
    TrustedHostAttemptStartPosture, TrustedHostLiveExecutionBinding,
    TrustedHostLiveExecutionSecurityAssessment, TrustedHostLiveExecutionSecurityDisposition,
    TrustedHostLiveExecutionSecurityObservations,
    TrustedHostLiveExecutionSecurityObservationsDefinition,
    TrustedHostLiveExecutionSecurityProfile, TrustedHostLiveExecutionSecurityReason,
    TrustedHostLiveExecutionSecurityRequirements,
    TrustedHostLiveExecutionSecurityRequirementsDefinition, TrustedHostObservationPosture,
    TrustedHostProcessTreeObservation, TrustedHostProcessTreeTerminality,
    TrustedHostResourceBudgetObservation, TrustedHostRootAccess, TrustedHostRootBindingRequirement,
    TrustedHostRootObservation, TrustedHostRootObservationDefinition,
    TrustedHostRootObservationMethod, TrustedHostRootRequirement, TrustedHostRootRole,
    TrustedHostSecurityAffirmation, TrustedHostTransientWriteObservation,
    TrustedHostTransientWriteObservationDefinition, TrustedHostTransientWriteObservationPosture,
};
pub use typed_handoff::{
    TypedHandoff, TypedHandoffContract, TypedHandoffContractDefinition, TypedHandoffContractId,
    TypedHandoffContractVersion, TypedHandoffDefinition, TypedHandoffEndpoint,
    TypedHandoffEndpointKind, TypedHandoffFailureSemantics, TypedHandoffId, TypedHandoffReference,
    TypedHandoffReferenceTarget, TypedHandoffStatus, TypedHandoffTextItem,
};
pub use validation::{
    validate_loaded_project, validate_loaded_project_with_capability, validate_project_bundle,
    validate_project_bundle_with_capability, ProjectValidationCapability, ValidationResult,
};
pub use work_report::{
    classify_github_pr_comment_provider_event_proof_recovery,
    derive_approval_proof_marker_audit_projection, derive_approval_proof_marker_report_citations,
    derive_governance_decision_authority_receipt_report_citation,
    derive_workflow_report_artifact_approval_proof_marker_gate_policy,
    derive_workflow_report_artifact_gate_policy, expose_terminal_local_work_report_result,
    generate_terminal_local_work_report,
    generate_terminal_local_work_report_with_authority_receipt,
    generate_terminal_local_work_report_with_side_effect_discovery,
    persist_approval_proof_marker_projections_for_run,
    validate_github_pr_comment_provider_report_artifact_event_proof_gate,
    validate_github_pr_comment_report_artifact_citations,
    validate_work_report_artifact_approval_proof_marker_gate,
    validate_work_report_artifact_approval_proof_marker_gate_from_store,
    validate_work_report_artifact_authority_receipt_integrity,
    validate_work_report_artifact_side_effect_integrity,
    write_github_pr_comment_report_artifact_from_explicit_context,
    write_github_pr_comment_report_artifact_with_citations,
    write_report_artifact_with_explicit_integrations,
    write_work_report_artifact_with_governance_gates,
    write_work_report_artifact_with_side_effect_integrity_and_approval_linkage,
    ApprovalProofMarkerAuditDecision, ApprovalProofMarkerAuditProjectionInput,
    ApprovalProofMarkerAuditProjectionRecord, ApprovalProofMarkerAuditProjectionRecordId,
    ApprovalProofMarkerAuditProjectionResult, ApprovalProofMarkerAuditProjectionStoreHealth,
    ApprovalProofMarkerAuditProjectionStoreInput, ApprovalProofMarkerAuditProjectionStoreRecord,
    ApprovalProofMarkerAuditProjectionStoreRecordDefinition, ApprovalProofMarkerAuditStatus,
    ApprovalProofMarkerCitationInput, ApprovalProofMarkerCitationResult,
    ApprovalProofMarkerProjectionPersistenceDisposition,
    ApprovalProofMarkerProjectionPersistenceInput, ApprovalProofMarkerProjectionPersistencePolicy,
    ApprovalProofMarkerProjectionPersistenceRecordResult,
    ApprovalProofMarkerProjectionPersistenceResult,
    GitHubPullRequestCommentProviderEventProofRecoveryInput,
    GitHubPullRequestCommentProviderEventProofRecoveryNextAction,
    GitHubPullRequestCommentProviderEventProofRecoveryPosture,
    GitHubPullRequestCommentProviderEventProofRecoveryResult,
    GitHubPullRequestCommentProviderReportArtifactEventProofGatePolicy,
    GitHubPullRequestCommentProviderReportArtifactEventProofGateResult,
    GitHubPullRequestCommentReportArtifactCitationInput,
    GitHubPullRequestCommentReportArtifactCitationPolicy,
    GitHubPullRequestCommentReportArtifactCitationResult,
    GitHubPullRequestCommentReportArtifactIntegrationInput,
    GitHubPullRequestCommentReportArtifactWriteInput,
    GitHubPullRequestCommentReportArtifactWriteResult,
    GovernanceDecisionAuthorityReceiptCitationInput, LocalApprovalProofMarkerAuditProjectionStore,
    ReportArtifactWriteIntegrationInput, ReportArtifactWriteIntegrationResult,
    ReportArtifactWriteProviderIntegration, ReportArtifactWriteProviderIntegrationResult,
    TerminalLocalWorkReportAuthorityReceiptInput, TerminalLocalWorkReportInput,
    TerminalLocalWorkReportResult, TerminalLocalWorkReportSideEffectDiscoveryInput,
    TerminalReportApprovalProofMarkerCitationPolicy, WorkReport,
    WorkReportArtifactApprovalProofMarkerGateInput,
    WorkReportArtifactApprovalProofMarkerGatePolicy,
    WorkReportArtifactApprovalProofMarkerGateResult,
    WorkReportArtifactApprovalProofMarkerRequirement,
    WorkReportArtifactApprovalProofMarkerStoreGateInput,
    WorkReportArtifactAuthorityReceiptIntegrityInput,
    WorkReportArtifactAuthorityReceiptIntegrityResult, WorkReportArtifactGovernedWriteInput,
    WorkReportArtifactGovernedWriteResult, WorkReportArtifactHighAssuranceDisclosureGateResult,
    WorkReportArtifactHighAssuranceDisclosurePolicy, WorkReportArtifactHighAssuranceRequirement,
    WorkReportArtifactMetadata, WorkReportArtifactProofMarkerGovernedWriteInput,
    WorkReportArtifactProofMarkerGovernedWriteResult, WorkReportArtifactRecord,
    WorkReportArtifactRequirement, WorkReportArtifactRequirementDefinition,
    WorkReportArtifactSideEffectIntegrityInput, WorkReportArtifactSideEffectIntegrityResult,
    WorkReportArtifactUnsupportedApprovalProofMarkerRequirement,
    WorkReportArtifactUnsupportedHighAssuranceRequirement, WorkReportBodyCommitment,
    WorkReportBodyCommitmentPosture, WorkReportBodyCommitmentVersion, WorkReportCitation,
    WorkReportCitationDefinition, WorkReportCitationKind, WorkReportCitationRequirement,
    WorkReportCitationTarget, WorkReportContract, WorkReportContractDefinition,
    WorkReportContractId, WorkReportContractVersion, WorkReportDefinition,
    WorkReportDisclosureKind, WorkReportDisclosureRequirements, WorkReportGenerationContext,
    WorkReportHandoffNote, WorkReportHighAssuranceApprovalDecision,
    WorkReportHighAssuranceApprovalDisclosure, WorkReportHighAssuranceApprovalDisclosureDefinition,
    WorkReportHighAssuranceExpirationPosture, WorkReportHighAssuranceRequesterApproverPosture,
    WorkReportHighAssuranceRevocationPosture, WorkReportId, WorkReportIncompleteWorkDisclosure,
    WorkReportKnownLimitation, WorkReportRedactionPolicy, WorkReportRisk, WorkReportSection,
    WorkReportSectionKind, WorkReportSectionRequirement, WorkReportSensitivity,
    WorkReportStableReference, WorkReportStatus, WorkflowReportArtifactGateDerivation,
    WorkflowReportArtifactGateDerivationInput, WorkflowReportArtifactProofMarkerDerivationMode,
    WorkflowReportArtifactProofMarkerGateDerivation,
    WorkflowReportArtifactProofMarkerGateDerivationInput,
};
pub use workflow_authoring::{
    review_workflow_draft_for_promotion, WorkflowDraftPromotionPreflightStatus,
    WorkflowDraftStewardReviewAuthorization, WorkflowDraftStewardReviewBoundary,
    WorkflowDraftStewardReviewCard, WorkflowDraftStewardReviewDecision,
    WorkflowDraftStewardReviewInput, WorkflowDraftStewardReviewResult,
};
pub use workflow_catalog::{
    WorkflowArchiveRecord, WorkflowArchiveRecordDefinition, WorkflowArchiveRecordId,
    WorkflowCatalogRecord, WorkflowCatalogRecordDefinition, WorkflowCatalogRecordId,
    WorkflowLifecycleStatus, WorkflowStewardshipDecisionId, WorkflowStewardshipDecisionKind,
    WorkflowStewardshipRecord, WorkflowStewardshipRecordDefinition,
};
pub use workflow_catalog_index::{
    build_workflow_catalog_index, WorkflowCatalogActiveWorkflowSummary,
    WorkflowCatalogArchivedDraftSummary, WorkflowCatalogConflict, WorkflowCatalogConflictKind,
    WorkflowCatalogConflictSeverity, WorkflowCatalogConflictSource, WorkflowCatalogDraftSummary,
    WorkflowCatalogIndex, WorkflowCatalogIndexInput,
};
pub use workflow_catalog_repair::{
    propose_workflow_catalog_repairs, review_workflow_catalog_repair_proposal,
    validate_workflow_catalog_repair_proposal_review_matches, WorkflowCatalogRepairActionKind,
    WorkflowCatalogRepairProposal, WorkflowCatalogRepairProposalDecisionKind,
    WorkflowCatalogRepairProposalId, WorkflowCatalogRepairProposalReview,
    WorkflowCatalogRepairProposalReviewId, WorkflowCatalogRepairProposalReviewInput,
};
pub use workflow_catalog_store::{LocalWorkflowCatalogStore, WorkflowCatalogStoreHealth};
pub use write_adapter_preflight::{
    preflight_adapter_write, AdapterWriteCapability, AdapterWritePolicyDecision,
    AdapterWritePreflightDecision, AdapterWritePreflightRequest,
    AdapterWritePreflightRequestDefinition, AdapterWriteReadinessPolicy,
    AdapterWriteReadinessPolicyDefinition, AdapterWriteTarget, AdapterWriteTargetKind,
};

/// Human-readable name for the canonical Rust core crate.
pub const CRATE_NAME: &str = "workflow-core";

/// Current pre-release maturity marker for the core crate.
pub const MATURITY: &str = "foundation";
pub use adapters::{
    AdapterAction, AdapterCapability, AdapterCapabilityDiscovery, AdapterDryRun, AdapterError,
    AdapterErrorKind, AdapterEvent, AdapterEventSource, AdapterHealth, AdapterHealthCheck,
    AdapterIdempotencyStrategy, AdapterInvocationRecord, AdapterKind, AdapterObservabilityRecord,
    AdapterOperationMode, AdapterPolicyPrecheck, AdapterPolicyPrecheckProvenance,
    AdapterReadOperation, AdapterRedactionPolicy, AdapterRedactionStrategy, AdapterRequest,
    AdapterResponse, AdapterResponseSize, AdapterResponseStatus, AdapterRunScope,
    AdapterRuntimeAuditRecord, AdapterRuntimeObservabilityRecord, AdapterTelemetryRecord,
    AdapterTimeoutPolicy, AdapterWriteOperation,
};
pub use audit::{
    AuditEvent, AuditSink, FailingAuditSink, LocalAuditSink, LocalStructuredLogger,
    PolicyAuditRecord, PolicyAuditScope, RedactionDisposition, RedactionFieldState,
    RedactionMetadata, StructuredLogRecord, StructuredLogger,
};
pub use ci::{
    ci_actions, github_actions_read_request, GitHubActionsFixtureClient, GitHubActionsHttpResponse,
    GitHubActionsLiveReadOnlyClient, GitHubActionsReadOnlyAdapter, GitHubActionsReadOnlyClient,
    GitHubActionsReadOnlyConfig, GitHubActionsReadOutcome,
};
pub use github::{
    github_actions, github_read_request, GitHubFixtureClient, GitHubHttpResponse,
    GitHubLiveReadOnlyClient, GitHubReadOnlyAdapter, GitHubReadOnlyClient, GitHubReadOnlyConfig,
    GitHubReadOutcome,
};
pub use governance_profile::{
    GovernanceProfileDisclosure, GovernanceProfilePosture, GovernanceStrictnessProfile,
};
pub use governed_continuation::{
    GovernedContinuationBinding, GovernedContinuationBrief, GovernedNextAction,
};
pub use harness::{
    execute_runtime_agent_harness_hook, execute_runtime_agent_harness_hook_failed_closed,
    invoke_agent_harness_hook, invoke_agent_harness_hook_failed_closed,
    AgentHarnessHookAuditRecord, AgentHarnessHookAuditRecordDefinition, AgentHarnessHookContract,
    AgentHarnessHookContractDefinition, AgentHarnessHookContractId,
    AgentHarnessHookContractVersion, AgentHarnessHookDisclosure,
    AgentHarnessHookDisclosureDefinition, AgentHarnessHookDisclosureId,
    AgentHarnessHookDisclosureKind, AgentHarnessHookDisclosureReference,
    AgentHarnessHookDisclosureSeverity, AgentHarnessHookFailureSemantics,
    AgentHarnessHookInputRequirement, AgentHarnessHookInvocationId,
    AgentHarnessHookInvocationInput, AgentHarnessHookInvocationResult,
    AgentHarnessHookInvocationResultDefinition, AgentHarnessHookInvocationStatus,
    AgentHarnessHookKind, AgentHarnessHookNamedReference, AgentHarnessHookOutputRequirement,
    AgentHarnessHookReference, AgentHarnessHookSideEffectAllowance, HarnessApprovalRequirement,
    HarnessAuthorityScope, HarnessContextRequirement, HarnessContract, HarnessContractDefinition,
    HarnessContractId, HarnessContractVersion, HarnessEvidenceRequirement, HarnessExecutionPolicy,
    HarnessFailureSemantics, HarnessHandoffRequirement, HarnessInputRequirement,
    HarnessOutputRequirement, HarnessSideEffectAllowance, HarnessToolAllowance, HarnessToolKind,
    RuntimeAgentHarnessHookInput, RuntimeAgentHarnessHookResult,
};
pub use high_assurance_approval::{
    discover_high_assurance_approval_disclosure, validate_high_assurance_approval_decision,
    HighAssuranceApprovalControl, HighAssuranceApprovalControlDefinition,
    HighAssuranceApprovalControlId, HighAssuranceApprovalControlVersion,
    HighAssuranceApprovalDecisionValidationInput, HighAssuranceApprovalDecisionValidationResult,
    HighAssuranceApprovalDenialBehavior, HighAssuranceApprovalDisclosureDiscoveryInput,
    HighAssuranceApprovalDisclosureDiscoveryResult,
    HighAssuranceApprovalDisclosureNotAvailableReason, HighAssuranceApprovalExpirationPolicy,
    HighAssuranceApprovalReportDisclosure, HighAssuranceApprovalRequiredReference,
    HighAssuranceApprovalRequiredReferenceTarget, HighAssuranceApprovalRevocationPolicy,
    HighAssuranceApprovalSuppliedReference, HighAssuranceProtectedActionKind,
    HighAssuranceRequesterApproverRule,
};
pub use hosted::{
    hosted_event_history_revision, invoke_hosted_execution_provider, HostedCatalogEntryId,
    HostedExecutionAttempt, HostedExecutionAttemptPosture, HostedExecutionAttemptStatus,
    HostedExecutionAttestation, HostedExecutionBudget, HostedExecutionCleanupPosture,
    HostedExecutionControlPosture, HostedExecutionEnforcementMode, HostedExecutionErrorCategory,
    HostedExecutionId, HostedExecutionInvocationError, HostedExecutionObservationSummary,
    HostedExecutionPolicyBinding, HostedExecutionPolicyId, HostedExecutionPolicyRevision,
    HostedExecutionProvider, HostedExecutionProviderId, HostedExecutionProviderVersion,
    HostedExecutionReceipt, HostedExecutionReference, HostedExecutionReferenceKind,
    HostedExecutionRequest, HostedExecutionRequestFingerprint, HostedExecutionStatus,
    HostedSkillDispatch, HostedTerminalReportArtifact, HostedTerminalResultProjection,
    HostedUnreceiptedOutcome, HostedUnreceiptedResultProjection, HostedWorkItem, HostedWorkItemId,
    HostedWorkItemStatus,
};
pub use hosted_project::{
    HostedPrincipalBinding, HostedPrincipalKind, HostedPrincipalRegistry,
    HostedProjectAccessDecision, HostedProjectCapability, HostedProjectCatalogVersion,
    HostedProjectGrant, HostedProjectResourceBinding, HostedProjectResourceBindingStatus,
    HostedProjectResourceKind, HostedProjectScope,
};
pub use jira::{
    jira_actions, jira_read_request, JiraFixtureClient, JiraHttpResponse, JiraLiveReadOnlyClient,
    JiraReadOnlyAdapter, JiraReadOnlyClient, JiraReadOnlyConfig, JiraReadOutcome,
};
pub use local_check::{
    DocsCheckLocalHandler, ExplicitLocalCheckProfileId, ExplicitLocalCheckProfileSelection,
    LocalCheckCommandContract, LocalCheckCommandContractDefinition, LocalCheckCommandId,
    LocalCheckCommandKind, LocalCheckEnvironmentPolicy, LocalCheckExecutionPosture,
    LocalCheckNetworkPolicy, LocalCheckOutputCapturePolicy, LocalCheckProcessOutput,
    LocalCheckProcessRequest, LocalCheckProcessRunner, LocalCheckRedactionPolicy,
    LocalCheckRegisteredHandler, LocalCheckRegistrationMode, LocalCheckRegistrationProfile,
    LocalCheckRequirementId, LocalCheckResult, LocalCheckResultDefinition, LocalCheckResultId,
    LocalCheckResultRecordedEvent, LocalCheckResultRecordedEventDefinition,
    LocalCheckResultReference, LocalCheckResultReferenceDefinition, LocalCheckResultStatus,
    LocalCheckSideEffectBoundary, LocalCheckSideEffectBoundaryDefinition,
    LocalCheckSideEffectClass, LocalCheckSideEffectKind, LocalCheckWorkingDirectoryPolicy,
    ResolvedExplicitLocalCheckProfile, TestOnlyDocsCheckHandler,
    TestOnlyWorkflowOsValidateDogfoodHandler, WorkflowOsProjectValidationLocalHandler,
};
pub use local_check_attestation::{
    AcceptedLocalCheckAttestation, LocalCheckAttestationAlgorithm, LocalCheckAttestationAssurance,
    LocalCheckAttestationBinding, LocalCheckAttestationBindingDefinition,
    LocalCheckAttestationExitCodePosture, LocalCheckAttestationFreshnessPolicy,
    LocalCheckAttestationId, LocalCheckAttestationRequirement,
    LocalCheckAttestationRequirementDefinition, LocalCheckAttestationSource,
    LocalCheckAttestationVerificationPosture,
};
pub use local_check_declaration::{
    LocalCheckRequirementDeclaration, LocalCheckRequirementDeclarationDefinition,
    LocalCheckRequirementLevel,
};
pub use local_check_declaration_set::{
    resolve_canonical_local_check_declaration_set, CanonicalLocalCheckDeclaration,
    CanonicalLocalCheckDeclarationSetAlgorithm, CanonicalLocalCheckDeclarationSetRecord,
    CanonicalLocalCheckDeclarationSetReference, LocalCheckCommandContractInventory,
    ResolveCanonicalLocalCheckDeclarationSetInput,
};
pub use local_check_evidence_assurance::{
    LocalCheckEvidenceAssuranceMinimum, LocalCheckEvidenceAssuranceProjection,
    LocalCheckEvidenceAssuranceProjectionAlgorithm,
    LocalCheckEvidenceAssuranceProjectionDefinition, LocalCheckEvidenceAttestationPosture,
    LocalCheckEvidenceExecutionPosture, LocalCheckEvidenceExternalVerifiabilityPosture,
    LocalCheckEvidenceProducerPosture,
};
pub use local_check_execution_binding::{
    compute_local_check_command_contract_fingerprint, ImmutableLocalCheckExecutionBinding,
    ImmutableLocalCheckExecutionBindingAlgorithm, ImmutableLocalCheckExecutionBindingDefinition,
    ImmutableLocalCheckHandlerPosture, ImmutableLocalCheckHandlerRegistrationMode,
    ImmutableLocalCheckHandlerSelection,
};
pub use observability::{
    LocalObservabilitySink, ObservabilityEvent, ObservabilityEventKind, ObservabilitySink,
};
