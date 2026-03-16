pub mod coordinator;
pub mod config;
pub mod control;
pub mod deploy;
pub mod driver;
pub mod extractor;
pub mod hook_callback;
pub mod hooks;
pub mod hook_bridge;
pub mod hook_runtime;
pub mod hook_runner;
pub mod hook_stub;
#[cfg(target_arch = "aarch64")]
mod live_update_action;
pub use hooks::{
    HookBindingMode, HookBindingPlan, HookDescriptor, HookExecutionRoute, HookInstallAttempt, HookInstallOutcome,
    HookRegistrarAction,
    SkylineEngineCallbackContract, SkylineEngineCallbackRequirement, SkylineEngineCallbackSet,
    SkylineTypedEngineContextContract, SkylineTypedEngineContextKind,
    HookInstallStatus, HookInstallStrategy, HookInstallTarget, HookKind, HookProcessingMode,
    HookStubEntrypoint, HookStubPayloadKind, SkylineReplacementStubAbi,
    REQUESTED_HOOKS, REQUESTED_HOOK_INSTALL_TARGETS, REQUESTED_HOOK_BINDING_PLANS,
    find_requested_hook_descriptor,
    find_requested_hook_binding_plan, find_requested_hook_install_target, find_requested_hook_registrar_action,
    install_requested_hooks,
    install_requested_hooks_for_current_target, install_requested_hooks_with_report,
    requested_hook_binding_plan, requested_hook_descriptor, requested_hook_install_target,
    requested_hook_registrar_action,
};
pub mod observer;
pub mod plugin;
pub mod session;
pub mod skyline_install;
pub mod skyline_ffi;
pub mod skyline_stub;

pub use hook_callback::{
    HookCallbackDirective, HookCallbackEventSink, HookCallbackResult, HookCallbackStatus,
    emit_hook_callback_events,
    run_hook_descriptor_callback, run_hook_descriptor_callback_with_event_sink,
    run_main_hook_callback, run_requested_hook_kind_callback,
    run_requested_hook_kind_callback_with_event_sink, run_requested_hook_symbol_callback,
    run_requested_hook_symbol_callback_with_event_sink,
    run_runtime_frame_hook_callback_with_target,
    run_runtime_frame_hook_callback_with_target_and_sink,
    run_runtime_hook_callback, run_runtime_lifecycle_hook_callback,
    run_runtime_lifecycle_hook_callback_with_event_sink,
    run_runtime_hook_callback_with_event_sink, run_runtime_semantic_hook_callback,
    run_runtime_semantic_hook_callback_with_event_sink,
    run_select_action_hook_callback_with_target,
    run_select_action_hook_callback_with_target_and_sink,
    run_update_action_hook_callback_with_target,
    run_update_action_hook_callback_with_target_and_sink,
    run_update_interrupt_hook_callback, run_update_interrupt_hook_callback_with_sink,
    run_main_hook_callback_with_sink,
};
pub use hook_bridge::{
    HookFrameAppliedResult, HookFrameIngestResult, ingest_global_frame_and_apply_to_target,
    ingest_global_frame_with_runtime_suggestion, ingest_global_match_observation,
    ingest_global_match_observation_and_apply_to_target,
    ingest_global_match_observation_with_runtime_suggestion, ingest_global_semantic_observation,
};
pub use hook_runtime::{
    HookControlMode, HookRuntimeControlResult, apply_runtime_control_for_hook_frame,
    apply_runtime_control_for_match_observation, HookRuntimeFrameResult,
    HookRuntimeSemanticResult, process_runtime_hook_semantic,
    process_runtime_hook_frame_with_target, process_runtime_match_observation_with_target,
    process_runtime_semantic_observation,
};
pub use hook_runner::{
    HookDispatchResult, HookExecutionPayload, HookExecutionResult, HookExecutionSummary,
    dispatch_hook_descriptor, dispatch_requested_hook_kind, dispatch_requested_hook_symbol,
    dispatch_runtime_hook, execute_hook_descriptor, execute_requested_hook_kind,
    execute_requested_hook_symbol, execute_runtime_hook,
    run_runtime_frame_hook_with_target,
    run_runtime_lifecycle_hook, run_runtime_match_observation_hook_with_target,
    run_runtime_semantic_hook, run_runtime_semantic_observation_hook,
};
pub use hook_stub::{
    HookStubPayload, HookStubResult, run_hook_descriptor_stub, run_main_hook_stub,
    run_hook_install_target_stub,
    run_requested_hook_kind_stub, run_requested_hook_symbol_stub,
    run_requested_hook_install_target_stub,
    run_hook_stub_entrypoint,
    run_runtime_frame_hook_stub_with_target, run_runtime_hook_stub,
    run_runtime_lifecycle_hook_stub, run_runtime_semantic_hook_stub,
    run_select_action_hook_stub_with_target, run_update_action_hook_stub_with_target,
    run_update_interrupt_hook_stub,
};
pub use plugin::{
    HookEngineCallbackRegistration, HookInstallBatchReconcileResult, HookInstallBringupResult,
    HookInstallEntry, HookInstallReconcileResult,
    HookInstallRefreshResult, HookInstallReport, HookInstallTransitionEntry,
    clear_global_requested_hook_engine_callbacks,
    clear_global_requested_hook_engine_callbacks_and_reconcile,
    clear_global_requested_hook_engine_callbacks_and_refresh_single_hook_state,
    clear_global_requested_hook_engine_callbacks_and_refresh_state,
    global_claim_runtime_applied_control_state,
    global_claim_runtime_applied_input_sample,
    global_apply_claim_runtime_hook_frame_output,
    global_apply_current_runtime_hook_frame_output,
    global_claim_runtime_hook_application_state,
    global_claim_runtime_hook_frame_output,
    global_claim_runtime_hook_input_field_patch,
    global_claim_runtime_hook_input_decision,
    global_claim_runtime_hook_input_override_packet,
    global_claim_runtime_input_recipe,
    global_claim_runtime_resolved_input_plan,
    global_claim_runtime_frame_input_override,
    global_claim_runtime_action_command, global_runtime_action_suggestion,
    global_claim_runtime_control_state,
    global_current_runtime_action_command, global_current_runtime_control_dispatch,
    global_current_runtime_control_intent, global_current_runtime_input_recipe,
    global_current_runtime_applied_control_state,
    global_current_runtime_applied_input_sample,
    global_current_runtime_hook_application_state,
    global_current_runtime_hook_frame_output,
    global_current_runtime_hook_input_field_patch,
    global_current_runtime_hook_input_decision,
    global_current_runtime_hook_input_override_packet,
    global_current_runtime_resolved_input_plan, global_current_runtime_frame_input_override,
    global_current_runtime_control_state,
    install_global_hook,
    install_global_hook_entry,
    install_global_hook_for_symbol,
    invoke_global_hook_entry_with_owned_raw_context,
    invoke_global_hook_for_symbol_with_owned_raw_context,
    invoke_global_hook_with_owned_raw_context,
    invoke_global_select_action_hook_entry_with_typed_context,
    invoke_global_select_action_hook_for_symbol_with_typed_context,
    invoke_global_update_action_hook_entry_with_typed_context,
    invoke_global_update_action_hook_for_symbol_with_typed_context,
    invoke_global_update_interrupt_hook_entry_with_typed_context,
    invoke_global_update_interrupt_hook_for_symbol_with_typed_context,
    latest_global_runtime_decision,
    reconcile_global_hook_install_state,
    reconcile_global_hook_install_entry,
    reconcile_global_hook_install_state_for_symbol,
    reconcile_global_hook_install_states_for_symbols,
    reconcile_global_live_install_ready_hooks,
    reconcile_global_live_install_ready_entries,
    refresh_global_hook_install_report,
    refresh_global_single_hook_install_state,
    refresh_global_single_hook_install_state_for_symbol,
    refresh_global_hook_install_state,
    register_global_requested_hook_engine_callbacks,
    register_global_requested_hook_engine_callbacks_and_reconcile,
    register_global_requested_hook_engine_callback_registrations_and_reconcile,
    register_global_requested_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile,
    register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks,
    register_global_requested_hook_engine_callback_registrations_for_entries_and_reconcile,
    register_global_requested_hook_engine_callbacks_for_entry_and_reconcile,
    register_global_requested_hook_engine_callbacks_and_reconcile_for_symbol,
    register_global_requested_hook_engine_callbacks_and_refresh_single_hook_state,
    register_global_requested_hook_engine_callbacks_and_refresh_state,
    register_global_select_action_typed_engine_context,
    register_global_select_action_typed_engine_context_and_bringup_callback_blocked_hooks,
    register_global_select_action_typed_engine_context_and_reconcile,
    register_global_select_action_typed_engine_context_and_refresh_single_hook_state,
    register_global_select_action_typed_engine_context_and_refresh_state,
    register_global_update_action_typed_engine_context,
    register_global_update_action_typed_engine_context_and_bringup_callback_blocked_hooks,
    register_global_update_action_typed_engine_context_and_reconcile,
    register_global_update_action_typed_engine_context_and_refresh_single_hook_state,
    register_global_update_action_typed_engine_context_and_refresh_state,
    register_global_update_interrupt_typed_engine_context,
    register_global_update_interrupt_typed_engine_context_and_bringup_callback_blocked_hooks,
    register_global_update_interrupt_typed_engine_context_and_reconcile,
    register_global_update_interrupt_typed_engine_context_and_refresh_single_hook_state,
    register_global_update_interrupt_typed_engine_context_and_refresh_state,
    clear_global_requested_hook_engine_callbacks_for_entry_and_reconcile,
    clear_global_requested_hook_engine_callbacks_and_reconcile_for_symbol,
    select_global_runtime_action,
    global_claim_runtime_control_dispatch, global_claim_runtime_control_intent,
};
pub use control::{
    RuntimeAppliedControlState, RuntimeAppliedHookFrameOutput, RuntimeAppliedInputSample, RuntimeControlDispatch,
    RuntimeControlIntent, RuntimeControlPrimitive, RuntimeControlProfile,
    RuntimeFrameInputOverride, RuntimeFrameInputPhase, RuntimeHookApplicationState, RuntimeHookFrameOutput,
    RuntimeHookInputDecision, RuntimeHookInputFieldPatch,
    RuntimeHookInputMode, RuntimeHookInputOverridePacket, RuntimeInputApplicationMode,
    RuntimeInputRecipe, RuntimeMovementDirective, RuntimeResolvedInputPlan,
    RuntimeStickMode, RuntimeControlState, RuntimeHookInputBuffer, RuntimeHookInputTarget,
    apply_runtime_hook_frame_output, apply_runtime_hook_frame_output_to_target,
    apply_runtime_hook_frame_output_to_target_with_state,
    apply_runtime_hook_input_field_patch,
    apply_runtime_hook_input_override_packet,
    runtime_hook_application_state_from_applied_frame_output,
};
pub use session::{RuntimeActionCommand, RuntimeActionSuggestion, RuntimeSuggestionState};
pub use skyline_install::{
    CompositeSkylineHookBindingResolver,
    EngineCallbackAwareSkylineHookInstaller, ResolvedSkylineHookBinder,
    SkylineHookBindingResolver, SkylineStubAddressResolver, SkylineSymbolAddressResolver,
    DryRunSkylineHookBinder, HostUnsupportedSkylineHookBinder, REQUESTED_SKYLINE_INSTALL_REQUESTS,
    SkylineResolvedHookBinding, SkylineResolvedHookInstaller,
    SkylineHookBinder,
    SkylineInstallAttempt, SkylineInstallReport, SkylineInstallRequest,
    find_requested_skyline_install_request, install_requested_hook_with_skyline_binder,
    install_requested_hooks_with_skyline_binder, install_requested_skyline_hook_for_current_target,
    install_requested_skyline_hooks_for_current_target, requested_skyline_install_request,
};
pub use skyline_ffi::{
    SkylineAllHookBatchBringupStateSummary, SkylineAllHookCapabilitySummary,
    SkylineEngineCallbackSetFfi, SkylineFfiErrorKind, SkylineFfiStatus,
    SkylineHookBatchBringupSummary,
    SkylineHookBringupSummary, SkylineHookCallbackStatusFfi, SkylineAllHookInstallStateSummary,
    SkylineHookCapabilitySummary,
    SkylineHookInstallStateSummary, SkylineHookInvocationSummary, SkylineHookRunSummary,
    SkylineRequestedHookKindFfi,
    SkylineRuntimeFrameInputPhaseFfi,
    SkylineTypedEngineContextKindFfi,
    ssbu_adaptive_ai_describe_all_requested_hook_capabilities,
    ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks,
    ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks_and_refresh_all_hook_install_states,
    ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks,
    ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks_and_refresh_all_hook_install_states,
    ssbu_adaptive_ai_bringup_select_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_bringup_registered_requested_hook,
    ssbu_adaptive_ai_bringup_registered_select_action,
    ssbu_adaptive_ai_bringup_registered_update_action,
    ssbu_adaptive_ai_bringup_registered_update_interrupt,
    ssbu_adaptive_ai_bringup_requested_hook_with_raw_engine_callbacks,
    ssbu_adaptive_ai_bringup_update_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_bringup_update_interrupt_with_raw_engine_callbacks,
    ssbu_adaptive_ai_clear_select_action_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_clear_requested_hook_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_clear_update_action_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_clear_update_interrupt_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks,
    ssbu_adaptive_ai_invoke_select_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_invoke_update_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_invoke_update_interrupt_with_raw_engine_callbacks,
    ssbu_adaptive_ai_invoke_registered_requested_hook,
    ssbu_adaptive_ai_invoke_registered_select_action,
    ssbu_adaptive_ai_invoke_registered_update_action,
    ssbu_adaptive_ai_invoke_registered_update_interrupt,
    ssbu_adaptive_ai_refresh_hook_install_state,
    ssbu_adaptive_ai_refresh_all_hook_install_states,
    ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_register_select_action_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_register_update_interrupt_raw_engine_callbacks_and_refresh_state,
    ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks,
    ssbu_adaptive_ai_run_registered_requested_hook,
    ssbu_adaptive_ai_run_registered_select_action,
    ssbu_adaptive_ai_run_registered_update_action,
    ssbu_adaptive_ai_run_registered_update_interrupt,
    ssbu_adaptive_ai_run_select_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_run_update_action_with_raw_engine_callbacks,
    ssbu_adaptive_ai_run_update_interrupt_with_raw_engine_callbacks,
    ssbu_adaptive_ai_requested_hook_engine_callbacks_registered,
};
pub use skyline_stub::{
    clear_select_action_raw_engine_callbacks, clear_update_action_raw_engine_callbacks,
    clear_requested_hook_engine_callbacks,
    clear_update_interrupt_raw_engine_callbacks,
    register_requested_hook_engine_callbacks,
    register_select_action_raw_engine_callbacks, register_update_action_raw_engine_callbacks,
    register_update_interrupt_raw_engine_callbacks,
    register_select_action_typed_engine_context, register_update_action_typed_engine_context,
    register_update_interrupt_typed_engine_context,
    requested_hook_engine_callbacks_registered,
    RequestedHookEngineCallbackRegistrationError, RequestedHookEngineCallbacks,
    requested_raw_hook_context,
    registered_select_action_raw_engine_callbacks, registered_update_action_raw_engine_callbacks,
    registered_update_interrupt_raw_engine_callbacks,
    SkylineFrameHookEngineAdapter, SkylineFrameHookEngineContext, SkylineFrameHookStubInvocation,
    SkylineOwnedFrameHookEngineContext, SkylineOwnedSemanticHookEngineContext,
    SkylineOwnedFrameHookInvocationResult, SkylineOwnedSemanticHookInvocationResult,
    SkylineRequestedHookInvocationResult, SkylineRequestedRawHookContext,
    SkylineOpaqueAiContextCallback, SkylineOpaqueAiContextHeader, SkylineReplacementStubFn,
    SkylineRawFrameHookEngineAdapter, SkylineRawFrameHookEngineCallbacks,
    SkylineRawFrameHookOpaqueContext,
    SkylineRawSemanticHookEngineAdapter, SkylineRawSemanticHookEngineCallbacks,
    SkylineRawSemanticHookOpaqueContext,
    SkylineSelectActionEngineContext, SkylineUpdateActionEngineContext,
    SkylineUpdateInterruptEngineContext, SkylineSemanticHookEngineAdapter,
    SkylineSemanticHookEngineContext, SkylineSemanticHookStubInvocation,
    dispatch_skyline_opaque_ai_context, invoke_select_action_replacement_stub,
    invoke_select_action_replacement_stub_with_engine_adapter,
    invoke_select_action_replacement_stub_with_owned_frame_context,
    invoke_select_action_replacement_stub_with_owned_raw_frame_context,
    invoke_select_action_replacement_stub_with_raw_frame_context,
    invoke_requested_hook_replacement_stub_with_owned_raw_context,
    invoke_requested_hook_with_registered_engine_callbacks,
    invoke_select_action_replacement_stub_with_select_action_context,
    invoke_select_action_replacement_stub_with_typed_frame_context,
    invoke_update_action_replacement_stub, invoke_update_interrupt_replacement_stub,
    invoke_update_action_replacement_stub_with_engine_adapter,
    invoke_update_action_replacement_stub_with_owned_frame_context,
    invoke_update_action_replacement_stub_with_owned_raw_frame_context,
    invoke_update_action_replacement_stub_with_raw_frame_context,
    invoke_update_action_replacement_stub_with_update_action_context,
    invoke_update_action_replacement_stub_with_typed_frame_context,
    invoke_update_interrupt_replacement_stub_with_engine_adapter,
    invoke_update_interrupt_replacement_stub_with_owned_semantic_context,
    invoke_update_interrupt_replacement_stub_with_owned_raw_semantic_context,
    invoke_update_interrupt_replacement_stub_with_raw_semantic_context,
    invoke_update_interrupt_replacement_stub_with_update_interrupt_context,
    invoke_update_interrupt_replacement_stub_with_typed_semantic_context,
    replacement_stub_address_by_export_name,
};

#[cfg(target_arch = "aarch64")]
pub use skyline_install::{
    A64HookFunctionSkylineInstaller, AbiPendingSkylineHookInstaller,
    ExportedTargetSkylineStubAddressResolver, LookupSymbolSkylineSymbolAddressResolver,
    PendingTargetSkylineStubAddressResolver,
};

use std::path::PathBuf;

use adaptive_core::{
    detector::OpponentEventDetector,
    habits::{HabitKind, LedgeOption, RollDirection},
    profile::OpponentProfile,
    profile::OnlineHabitLearner,
    runtime::{MatchRuntime, MatchRuntimeSummary, RuntimeError, RuntimeOptions, RuntimePaths},
    telemetry::{
        AiDecision, CombatantId, FacingDirection, FighterSnapshot, FrameSnapshot, InputSample,
        MatchMetadata, Situation, StageRegion, TelemetryError, TelemetryEvent,
        TelemetryEventKind, TelemetryRecorder, TelemetrySink, Vec2,
    },
};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RawFighterState {
    pub fighter: CombatantId,
    pub character: Option<String>,
    pub position_x: f32,
    pub position_y: f32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub percent: f32,
    pub stock_count: u8,
    pub action: String,
    pub situation: Situation,
    pub hitstun_frames: Option<u16>,
    pub shieldstun_frames: Option<u16>,
    pub invulnerable: bool,
    pub stage_region: StageRegion,
    pub facing: FacingDirection,
    #[serde(default)]
    pub input: Option<InputSample>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RawFrameTick {
    pub frame_index: u64,
    pub match_time_ms: u64,
    pub fighters: Vec<RawFighterState>,
    pub ai_decision: Option<AiDecision>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "event_kind", rename_all = "snake_case")]
pub enum RawSemanticEvent {
    HabitObservation { habit: HabitKind, occurred: bool },
    RollDirection { direction: RollDirection },
    LedgeOption { option: LedgeOption },
    Decision(AiDecision),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RawEventTick {
    pub frame_index: u64,
    #[serde(with = "time::serde::rfc3339")]
    pub observed_at: OffsetDateTime,
    pub subject: CombatantId,
    pub event: RawSemanticEvent,
}

pub struct SkylineTelemetryBridge<S> {
    recorder: TelemetryRecorder<S>,
}

impl<S> SkylineTelemetryBridge<S>
where
    S: TelemetrySink,
{
    pub fn begin(sink: S, metadata: MatchMetadata) -> Result<Self, TelemetryError> {
        Ok(Self {
            recorder: TelemetryRecorder::begin(sink, metadata)?,
        })
    }

    pub fn capture_frame(&mut self, tick: RawFrameTick) -> Result<(), TelemetryError> {
        self.recorder.record_frame(frame_snapshot_from_tick(tick))
    }

    pub fn capture_event(&mut self, tick: RawEventTick) -> Result<(), TelemetryError> {
        self.recorder.record_event(telemetry_event_from_tick(tick))
    }

    pub fn finalize(self) -> Result<S, TelemetryError> {
        self.recorder.finalize()
    }
}

pub struct SkylineSessionRuntime {
    detector: OpponentEventDetector,
    runtime: MatchRuntime,
}

impl SkylineSessionRuntime {
    pub fn start(
        repo_root: impl Into<PathBuf>,
        metadata: MatchMetadata,
        options: RuntimeOptions,
    ) -> Result<Self, RuntimeError> {
        Self::start_with_profile(repo_root, metadata, options, None)
    }

    pub fn start_with_profile(
        repo_root: impl Into<PathBuf>,
        metadata: MatchMetadata,
        options: RuntimeOptions,
        profile: Option<OpponentProfile>,
    ) -> Result<Self, RuntimeError> {
        let runtime = MatchRuntime::start_with_profile(
            RuntimePaths::from_root(repo_root),
            metadata,
            OnlineHabitLearner::default(),
            options,
            profile,
        )?;

        Ok(Self {
            detector: OpponentEventDetector::default(),
            runtime,
        })
    }

    pub fn capture_frame(
        &mut self,
        tick: RawFrameTick,
        observed_at: OffsetDateTime,
    ) -> Result<usize, RuntimeError> {
        self.runtime.record_frame_with_detector(
            &mut self.detector,
            frame_snapshot_from_tick(tick),
            observed_at,
        )
    }

    pub fn capture_event(&mut self, tick: RawEventTick) -> Result<bool, RuntimeError> {
        self.runtime.record_event(telemetry_event_from_tick(tick))
    }

    pub fn profile(&self) -> &OpponentProfile {
        self.runtime.profile()
    }

    pub fn metadata(&self) -> &MatchMetadata {
        self.runtime.metadata()
    }

    pub fn finalize(self) -> Result<MatchRuntimeSummary, RuntimeError> {
        self.runtime.finalize()
    }
}

fn frame_snapshot_from_tick(tick: RawFrameTick) -> FrameSnapshot {
    FrameSnapshot {
        frame_index: tick.frame_index,
        match_time_ms: tick.match_time_ms,
        fighters: tick
            .fighters
            .into_iter()
            .map(|fighter| FighterSnapshot {
                fighter: fighter.fighter,
                character: fighter.character,
                position: Vec2 {
                    x: fighter.position_x,
                    y: fighter.position_y,
                },
                velocity: Vec2 {
                    x: fighter.velocity_x,
                    y: fighter.velocity_y,
                },
                percent: fighter.percent,
                stock_count: fighter.stock_count,
                action: fighter.action,
                situation: fighter.situation,
                hitstun_frames: fighter.hitstun_frames,
                shieldstun_frames: fighter.shieldstun_frames,
                invulnerable: fighter.invulnerable,
                stage_region: fighter.stage_region,
                facing: fighter.facing,
                input: fighter.input,
            })
            .collect(),
        ai_decision: tick.ai_decision,
    }
}

fn telemetry_event_from_tick(tick: RawEventTick) -> TelemetryEvent {
    let kind = match tick.event {
        RawSemanticEvent::HabitObservation { habit, occurred } => {
            TelemetryEventKind::HabitSample(adaptive_core::telemetry::HabitSample {
                habit,
                occurred,
            })
        }
        RawSemanticEvent::RollDirection { direction } => {
            TelemetryEventKind::RollDirection(adaptive_core::telemetry::RollDirectionSample {
                direction,
            })
        }
        RawSemanticEvent::LedgeOption { option } => {
            TelemetryEventKind::LedgeOption(adaptive_core::telemetry::LedgeOptionSample { option })
        }
        RawSemanticEvent::Decision(decision) => TelemetryEventKind::Decision(decision),
    };

    TelemetryEvent {
        frame_index: tick.frame_index,
        observed_at: tick.observed_at,
        subject: tick.subject,
        kind,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use time::macros::datetime;

    use super::*;

    #[test]
    fn skyline_session_runtime_persists_segmented_match_data() {
        let temp = tempfile::tempdir().expect("temp dir");
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut runtime =
            SkylineSessionRuntime::start(temp.path(), metadata, RuntimeOptions::default())
                .expect("session runtime");

        let first_updates = runtime
            .capture_frame(
                RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
                datetime!(2026-03-06 00:00:00.016 UTC),
            )
            .expect("first frame");
        let second_updates = runtime
            .capture_frame(
                RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                    ],
                    ai_decision: None,
                },
                datetime!(2026-03-06 00:00:00.032 UTC),
            )
            .expect("second frame");

        assert_eq!(first_updates, 0);
        assert_eq!(second_updates, 1);

        let summary = runtime.finalize().expect("finalize");
        let profile = fs::read_to_string(summary.profile_path).expect("profile");

        assert!(profile.contains("neutral_jump_rate"));
    }

    fn fighter(
        fighter: CombatantId,
        position_x: f32,
        situation: Situation,
        action: &str,
    ) -> RawFighterState {
        RawFighterState {
            fighter,
            character: None,
            position_x,
            position_y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            percent: 0.0,
            stock_count: 3,
            action: action.to_string(),
            situation,
            hitstun_frames: None,
            shieldstun_frames: None,
            invulnerable: false,
            stage_region: StageRegion::Center,
            facing: FacingDirection::Right,
            input: None,
        }
    }
}
