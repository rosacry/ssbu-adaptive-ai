use crate::{
    control::{
        RuntimeControlState, RuntimeFrameInputPhase, RuntimeHookApplicationState,
        RuntimeHookFrameOutput, RuntimeHookInputBuffer,
    },
    coordinator::CoordinatorEvent,
    hook_bridge::{HookFrameSource, HookSemanticSource},
    hook_runtime::{
        HookRuntimeFrameResult, HookRuntimeSemanticResult, process_runtime_hook_frame_with_target,
        process_runtime_hook_semantic, process_runtime_match_observation_with_target,
        process_runtime_semantic_observation,
    },
    hooks::{
        HookDescriptor, HookKind, HookProcessingMode, find_requested_hook_descriptor,
        requested_hook_descriptor,
    },
    observer::{MatchObservation, SemanticObservation},
    plugin::PluginError,
    session::{RuntimeActionCommand, RuntimeActionSuggestion},
};

#[derive(Clone, Debug, PartialEq)]
pub struct HookExecutionSummary {
    pub kind: HookKind,
    pub processing_mode: HookProcessingMode,
    pub handled: bool,
    pub event_count: usize,
    pub override_applied: bool,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HookExecutionResult {
    Frame {
        result: HookRuntimeFrameResult,
        summary: HookExecutionSummary,
    },
    Semantic {
        result: HookRuntimeSemanticResult,
        summary: HookExecutionSummary,
    },
    Lifecycle {
        summary: HookExecutionSummary,
    },
}

impl HookExecutionResult {
    pub fn summary(&self) -> &HookExecutionSummary {
        match self {
            HookExecutionResult::Frame { summary, .. }
            | HookExecutionResult::Semantic { summary, .. }
            | HookExecutionResult::Lifecycle { summary } => summary,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookDispatchResult {
    pub summary: HookExecutionSummary,
    pub events: Vec<CoordinatorEvent>,
    pub runtime_suggestion: Option<RuntimeActionSuggestion>,
    pub runtime_command: Option<RuntimeActionCommand>,
    pub runtime_active_command: Option<RuntimeActionCommand>,
    pub runtime_control_state: Option<RuntimeControlState>,
    pub runtime_hook_frame_output: Option<RuntimeHookFrameOutput>,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
}

impl HookDispatchResult {
    pub fn handled(&self) -> bool {
        self.summary.handled
    }

    pub fn override_applied(&self) -> bool {
        self.summary.override_applied
    }

    pub fn action_id(&self) -> Option<&str> {
        self.applied_runtime_hook_application_state
            .as_ref()
            .and_then(|state| {
                state
                    .frame_output
                    .hook_input_decision
                    .action_id
                    .as_deref()
            })
            .or_else(|| {
                self.runtime_hook_frame_output
                    .as_ref()
                    .and_then(|output| output.hook_input_decision.action_id.as_deref())
            })
            .or_else(|| {
                self.runtime_command
                    .as_ref()
                    .map(|command| command.action_id.as_str())
            })
            .or_else(|| {
                self.runtime_active_command
                    .as_ref()
                    .map(|command| command.action_id.as_str())
            })
    }

    pub fn phase(&self) -> Option<RuntimeFrameInputPhase> {
        self.summary.phase
    }
}

impl From<HookExecutionResult> for HookDispatchResult {
    fn from(execution: HookExecutionResult) -> Self {
        match execution {
            HookExecutionResult::Frame { result, summary } => {
                let mut dispatch = Self {
                    summary,
                    events: Vec::new(),
                    runtime_suggestion: None,
                    runtime_command: None,
                    runtime_active_command: None,
                    runtime_control_state: None,
                    runtime_hook_frame_output: None,
                    applied_runtime_hook_application_state: None,
                };

                if let Some(observed) = result.observed_frame {
                    dispatch.events = observed.events;
                    dispatch.runtime_suggestion = observed.runtime_suggestion;
                    dispatch.runtime_command = observed.runtime_command;
                    dispatch.runtime_active_command = observed.runtime_active_command;
                    dispatch.runtime_control_state = observed.runtime_control_state;
                    dispatch.runtime_hook_frame_output = observed.runtime_hook_frame_output;
                    dispatch.applied_runtime_hook_application_state =
                        observed.runtime_hook_application_state;
                }

                if let Some(control) = result.control_result {
                    dispatch.events = control.events;
                    dispatch.runtime_suggestion = control.runtime_suggestion;
                    dispatch.runtime_command = control.runtime_command;
                    dispatch.runtime_active_command = control.runtime_active_command;
                    dispatch.applied_runtime_hook_application_state =
                        control.applied_runtime_hook_application_state;

                    if dispatch.runtime_control_state.is_none() {
                        dispatch.runtime_control_state = dispatch
                            .applied_runtime_hook_application_state
                            .as_ref()
                            .and_then(|state| state.frame_output.control_state.clone());
                    }

                    if dispatch.runtime_hook_frame_output.is_none() {
                        dispatch.runtime_hook_frame_output = dispatch
                            .applied_runtime_hook_application_state
                            .as_ref()
                            .map(|state| state.frame_output.clone());
                    }
                }

                dispatch
            }
            HookExecutionResult::Semantic { result, summary } => Self {
                summary,
                events: result.events,
                runtime_suggestion: None,
                runtime_command: None,
                runtime_active_command: None,
                runtime_control_state: None,
                runtime_hook_frame_output: None,
                applied_runtime_hook_application_state: None,
            },
            HookExecutionResult::Lifecycle { summary } => Self {
                summary,
                events: Vec::new(),
                runtime_suggestion: None,
                runtime_command: None,
                runtime_active_command: None,
                runtime_control_state: None,
                runtime_hook_frame_output: None,
                applied_runtime_hook_application_state: None,
            },
        }
    }
}

pub enum HookExecutionPayload<'a> {
    Frame {
        source: &'a dyn HookFrameSource,
        target: &'a mut dyn RuntimeHookInputBuffer,
    },
    Semantic {
        source: &'a dyn HookSemanticSource,
    },
    Lifecycle,
}

impl HookExecutionPayload<'_> {
    pub fn processing_mode(&self) -> HookProcessingMode {
        match self {
            HookExecutionPayload::Frame { .. } => HookProcessingMode::ObserveFrame,
            HookExecutionPayload::Semantic { .. } => HookProcessingMode::ObserveSemantic,
            HookExecutionPayload::Lifecycle => HookProcessingMode::LifecycleOnly,
        }
    }
}

fn payload_matches_processing_mode(
    payload: &HookExecutionPayload<'_>,
    processing_mode: HookProcessingMode,
) -> bool {
    let payload_mode = payload.processing_mode();
    match processing_mode {
        HookProcessingMode::ApplyRuntimeControl => payload_mode == HookProcessingMode::ObserveFrame,
        _ => payload_mode == processing_mode,
    }
}

pub fn run_runtime_frame_hook_with_target<S, T>(
    kind: HookKind,
    source: &S,
    target: &mut T,
) -> Result<HookExecutionResult, PluginError>
where
    S: HookFrameSource + ?Sized,
    T: RuntimeHookInputBuffer + ?Sized,
{
    let frame_index = source.frame_tick().frame_index;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!("hook_runner: before process_runtime_hook_frame_with_target kind={kind:?}"),
    );
    let result = process_runtime_hook_frame_with_target(kind, source, target)?;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!("hook_runner: after process_runtime_hook_frame_with_target kind={kind:?}"),
    );
    let summary = HookExecutionSummary {
        kind: result.kind,
        processing_mode: result.processing_mode,
        handled: result.observed_frame.is_some() || result.control_result.is_some(),
        event_count: result
            .observed_frame
            .as_ref()
            .map(|frame| frame.events.len())
            .or_else(|| {
                result
                    .control_result
                    .as_ref()
                    .map(|control| control.events.len())
            })
            .unwrap_or(0),
        override_applied: result.override_applied(),
        action_id: result.action_id().map(str::to_string),
        phase: result
            .control_result
            .as_ref()
            .and_then(|control| control.phase()),
    };

    Ok(HookExecutionResult::Frame { result, summary })
}

pub fn run_runtime_match_observation_hook_with_target<T>(
    kind: HookKind,
    observation: MatchObservation,
    target: &mut T,
) -> Result<HookExecutionResult, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    let result = process_runtime_match_observation_with_target(kind, observation, target)?;
    let summary = HookExecutionSummary {
        kind: result.kind,
        processing_mode: result.processing_mode,
        handled: result.observed_frame.is_some() || result.control_result.is_some(),
        event_count: result
            .observed_frame
            .as_ref()
            .map(|frame| frame.events.len())
            .or_else(|| {
                result
                    .control_result
                    .as_ref()
                    .map(|control| control.events.len())
            })
            .unwrap_or(0),
        override_applied: result.override_applied(),
        action_id: result.action_id().map(str::to_string),
        phase: result
            .control_result
            .as_ref()
            .and_then(|control| control.phase()),
    };

    Ok(HookExecutionResult::Frame { result, summary })
}

pub fn run_runtime_semantic_hook<S>(
    kind: HookKind,
    source: &S,
) -> Result<HookExecutionResult, PluginError>
where
    S: HookSemanticSource + ?Sized,
{
    let result = process_runtime_hook_semantic(kind, source)?;
    let summary = HookExecutionSummary {
        kind: result.kind,
        processing_mode: result.processing_mode,
        handled: result.handled(),
        event_count: result.events.len(),
        override_applied: false,
        action_id: None,
        phase: None,
    };

    Ok(HookExecutionResult::Semantic { result, summary })
}

pub fn run_runtime_semantic_observation_hook(
    kind: HookKind,
    observation: SemanticObservation,
) -> Result<HookExecutionResult, PluginError> {
    let result = process_runtime_semantic_observation(kind, observation)?;
    let summary = HookExecutionSummary {
        kind: result.kind,
        processing_mode: result.processing_mode,
        handled: result.handled(),
        event_count: result.events.len(),
        override_applied: false,
        action_id: None,
        phase: None,
    };

    Ok(HookExecutionResult::Semantic { result, summary })
}

pub fn run_runtime_lifecycle_hook(kind: HookKind) -> HookExecutionResult {
    HookExecutionResult::Lifecycle {
        summary: HookExecutionSummary {
            kind,
            processing_mode: kind.processing_mode(),
            handled: false,
            event_count: 0,
            override_applied: false,
            action_id: None,
            phase: None,
        },
    }
}

pub fn execute_runtime_hook(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookExecutionResult, PluginError> {
    match payload {
        HookExecutionPayload::Frame { source, target } => {
            run_runtime_frame_hook_with_target(kind, source, target)
        }
        HookExecutionPayload::Semantic { source } => run_runtime_semantic_hook(kind, source),
        HookExecutionPayload::Lifecycle => Ok(run_runtime_lifecycle_hook(kind)),
    }
}

pub fn execute_hook_descriptor(
    descriptor: HookDescriptor,
    payload: HookExecutionPayload<'_>,
) -> Result<HookExecutionResult, PluginError> {
    let processing_mode = descriptor.processing_mode();
    if !payload_matches_processing_mode(&payload, processing_mode) {
        return Err(PluginError::HookPayloadModeMismatch {
            kind: descriptor.kind,
            processing_mode,
        });
    }

    execute_runtime_hook(descriptor.kind, payload)
}

pub fn execute_requested_hook_kind(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookExecutionResult, PluginError> {
    execute_hook_descriptor(requested_hook_descriptor(kind), payload)
}

pub fn execute_requested_hook_symbol(
    symbol_name: &str,
    payload: HookExecutionPayload<'_>,
) -> Result<HookExecutionResult, PluginError> {
    let descriptor = find_requested_hook_descriptor(symbol_name)
        .ok_or_else(|| PluginError::UnknownHookSymbol(symbol_name.to_string()))?;
    execute_hook_descriptor(descriptor, payload)
}

pub fn dispatch_runtime_hook(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookDispatchResult, PluginError> {
    execute_runtime_hook(kind, payload).map(Into::into)
}

pub fn dispatch_hook_descriptor(
    descriptor: HookDescriptor,
    payload: HookExecutionPayload<'_>,
) -> Result<HookDispatchResult, PluginError> {
    execute_hook_descriptor(descriptor, payload).map(Into::into)
}

pub fn dispatch_requested_hook_kind(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookDispatchResult, PluginError> {
    execute_requested_hook_kind(kind, payload).map(Into::into)
}

pub fn dispatch_requested_hook_symbol(
    symbol_name: &str,
    payload: HookExecutionPayload<'_>,
) -> Result<HookDispatchResult, PluginError> {
    execute_requested_hook_symbol(symbol_name, payload).map(Into::into)
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        habits::HabitKind,
        identity::{OpponentIdentity, PlayerSlot},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{
            CombatantId, DigitalButton, FacingDirection, InputSample, Situation, StageRegion,
            StickPosition,
        },
    };
    use time::macros::datetime;

    use super::*;
    use crate::{
        RawEventTick, RawFighterState, RawFrameTick, RawSemanticEvent,
        config::PluginConfig,
        coordinator::{CoordinatorEvent, MatchPhase},
        hook_bridge::{
            GLOBAL_HOOK_BRIDGE_TEST_MUTEX, HookFrameSource, HookSemanticSource,
            configure_global_hook_bridge, ingest_global_frame_with_runtime_suggestion,
        },
    };

    #[test]
    fn run_runtime_frame_hook_with_target_summarizes_select_action_observation() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut target = idle_input();
        let result =
            run_runtime_frame_hook_with_target(HookKind::SelectAction, &frame_source(1), &mut target)
                .expect("run frame hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::SelectAction);
        assert_eq!(summary.processing_mode, HookProcessingMode::ObserveFrame);
        assert!(summary.handled);
        assert_eq!(summary.event_count, 3);
        assert!(!summary.override_applied);
        assert_eq!(summary.action_id, None);
        assert_eq!(summary.phase, None);
        assert_eq!(target, idle_input());
    }

    #[test]
    fn run_runtime_frame_hook_with_target_summarizes_update_action_override() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut target = InputSample {
            left_stick: StickPosition { x: -0.35, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let result = run_runtime_frame_hook_with_target(
            HookKind::UpdateAction,
            &frame_source(available_at_frame),
            &mut target,
        )
        .expect("run frame hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::UpdateAction);
        assert_eq!(summary.processing_mode, HookProcessingMode::ApplyRuntimeControl);
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert_eq!(summary.action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(summary.phase, Some(RuntimeFrameInputPhase::Activation));
        assert_eq!(target.held_buttons, Vec::<DigitalButton>::new());
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn run_runtime_semantic_hook_summarizes_update_interrupt_events() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let result = run_runtime_semantic_hook(
            HookKind::UpdateInterrupt,
            &MockSemanticSource {
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawEventTick {
                    frame_index: 10,
                    observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                    subject: CombatantId::Opponent,
                    event: RawSemanticEvent::HabitObservation {
                        habit: HabitKind::LandingShieldRate,
                        occurred: true,
                    },
                },
            },
        )
        .expect("run semantic hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::UpdateInterrupt);
        assert_eq!(summary.processing_mode, HookProcessingMode::ObserveSemantic);
        assert!(summary.handled);
        assert_eq!(summary.event_count, 2);
        assert!(!summary.override_applied);
        assert_eq!(summary.action_id, None);
        assert_eq!(summary.phase, None);
        match result {
            HookExecutionResult::Semantic { result, .. } => {
                assert!(matches!(
                    result.events.as_slice(),
                    [
                        CoordinatorEvent::MatchStarted { .. },
                        CoordinatorEvent::EventCaptured { learned: true }
                    ]
                ));
            }
            other => panic!("expected semantic result, got {other:?}"),
        }
    }

    #[test]
    fn run_runtime_lifecycle_hook_returns_unhandled_summary() {
        let result = run_runtime_lifecycle_hook(HookKind::Main);
        let summary = result.summary();

        assert_eq!(summary.kind, HookKind::Main);
        assert_eq!(summary.processing_mode, HookProcessingMode::LifecycleOnly);
        assert!(!summary.handled);
        assert_eq!(summary.event_count, 0);
        assert!(!summary.override_applied);
        assert_eq!(summary.action_id, None);
        assert_eq!(summary.phase, None);
    }

    #[test]
    fn execute_runtime_hook_routes_frame_payloads() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut target = idle_input();
        let result = execute_runtime_hook(
            HookKind::SelectAction,
            HookExecutionPayload::Frame {
                source: &frame_source(1),
                target: &mut target,
            },
        )
        .expect("execute runtime hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::SelectAction);
        assert_eq!(summary.processing_mode, HookProcessingMode::ObserveFrame);
        assert!(summary.handled);
        assert!(!summary.override_applied);
    }

    #[test]
    fn execute_runtime_hook_routes_semantic_payloads() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let result = execute_runtime_hook(
            HookKind::UpdateInterrupt,
            HookExecutionPayload::Semantic {
                source: &MockSemanticSource {
                    phase: MatchPhase::InGame,
                    stage: Some("battlefield".to_string()),
                    ai_character: Some("Captain Falcon".to_string()),
                    opponent_identity: identity(),
                    tick: RawEventTick {
                        frame_index: 10,
                        observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                        subject: CombatantId::Opponent,
                        event: RawSemanticEvent::HabitObservation {
                            habit: HabitKind::LandingShieldRate,
                            occurred: true,
                        },
                    },
                },
            },
        )
        .expect("execute runtime hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::UpdateInterrupt);
        assert_eq!(summary.processing_mode, HookProcessingMode::ObserveSemantic);
        assert!(summary.handled);
        assert_eq!(summary.event_count, 2);
    }

    #[test]
    fn execute_runtime_hook_routes_lifecycle_payloads() {
        let result = execute_runtime_hook(
            HookKind::Main,
            HookExecutionPayload::Lifecycle,
        )
        .expect("execute lifecycle hook");

        let summary = result.summary();
        assert_eq!(summary.kind, HookKind::Main);
        assert_eq!(summary.processing_mode, HookProcessingMode::LifecycleOnly);
        assert!(!summary.handled);
    }

    #[test]
    fn descriptor_and_symbol_execution_validate_payloads_and_resolve_requested_hooks() {
        let lifecycle = execute_hook_descriptor(
            crate::hooks::REQUESTED_HOOKS[3],
            HookExecutionPayload::Lifecycle,
        )
        .expect("execute descriptor lifecycle hook");
        assert_eq!(lifecycle.summary().kind, HookKind::Main);

        let symbol = execute_requested_hook_symbol(
            "main",
            HookExecutionPayload::Lifecycle,
        )
        .expect("execute symbol lifecycle hook");
        assert_eq!(symbol.summary().kind, HookKind::Main);

        let mismatch = execute_hook_descriptor(
            crate::hooks::REQUESTED_HOOKS[2],
            HookExecutionPayload::Lifecycle,
        )
        .expect_err("descriptor payload mismatch");
        assert!(matches!(
            mismatch,
            PluginError::HookPayloadModeMismatch {
                kind: HookKind::UpdateInterrupt,
                processing_mode: HookProcessingMode::ObserveSemantic,
            }
        ));

        let unknown = execute_requested_hook_symbol(
            "unknown_symbol",
            HookExecutionPayload::Lifecycle,
        )
        .expect_err("unknown symbol");
        assert!(matches!(unknown, PluginError::UnknownHookSymbol(symbol) if symbol == "unknown_symbol"));
    }

    #[test]
    fn dispatch_runtime_hook_flattens_select_action_observation() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut target = idle_input();
        let dispatch = dispatch_runtime_hook(
            HookKind::SelectAction,
            HookExecutionPayload::Frame {
                source: &frame_source(1),
                target: &mut target,
            },
        )
        .expect("dispatch frame hook");

        assert!(dispatch.handled());
        assert_eq!(dispatch.events.len(), 3);
        assert!(!dispatch.override_applied());
        assert_eq!(dispatch.action_id(), None);
        assert!(dispatch.runtime_suggestion.is_some());
        assert!(dispatch.runtime_command.is_none());
        assert!(dispatch.applied_runtime_hook_application_state.is_none());
        assert!(dispatch.runtime_hook_frame_output.is_none());
    }

    #[test]
    fn dispatch_runtime_hook_flattens_update_action_override() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let activation_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut target = idle_input();
        let dispatch = dispatch_runtime_hook(
            HookKind::UpdateAction,
            HookExecutionPayload::Frame {
                source: &frame_source(activation_frame),
                target: &mut target,
            },
        )
        .expect("dispatch update hook");

        assert!(dispatch.handled());
        assert!(dispatch.override_applied());
        assert_eq!(dispatch.action_id(), Some("frame_trap_jab"));
        assert_eq!(dispatch.phase(), Some(RuntimeFrameInputPhase::Activation));
        assert_eq!(dispatch.events.len(), 2);
        assert!(dispatch.applied_runtime_hook_application_state.is_some());
    }

    #[test]
    fn dispatch_runtime_hook_flattens_semantic_and_lifecycle_paths() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let semantic = dispatch_runtime_hook(
            HookKind::UpdateInterrupt,
            HookExecutionPayload::Semantic {
                source: &MockSemanticSource {
                    phase: MatchPhase::InGame,
                    stage: Some("battlefield".to_string()),
                    ai_character: Some("Captain Falcon".to_string()),
                    opponent_identity: identity(),
                    tick: RawEventTick {
                        frame_index: 10,
                        observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                        subject: CombatantId::Opponent,
                        event: RawSemanticEvent::HabitObservation {
                            habit: HabitKind::LandingShieldRate,
                            occurred: true,
                        },
                    },
                },
            },
        )
        .expect("dispatch semantic hook");
        assert!(semantic.handled());
        assert_eq!(semantic.events.len(), 2);
        assert_eq!(semantic.action_id(), None);

        let lifecycle = dispatch_runtime_hook(HookKind::Main, HookExecutionPayload::Lifecycle)
            .expect("dispatch lifecycle hook");
        assert!(!lifecycle.handled());
        assert!(lifecycle.events.is_empty());
        assert_eq!(lifecycle.action_id(), None);
    }

    #[test]
    fn descriptor_and_symbol_dispatch_resolve_requested_hooks() {
        let lifecycle = dispatch_hook_descriptor(
            crate::hooks::REQUESTED_HOOKS[3],
            HookExecutionPayload::Lifecycle,
        )
        .expect("dispatch descriptor lifecycle hook");
        assert_eq!(lifecycle.summary.kind, HookKind::Main);
        assert!(!lifecycle.handled());

        let symbol = dispatch_requested_hook_symbol(
            "main",
            HookExecutionPayload::Lifecycle,
        )
        .expect("dispatch symbol lifecycle hook");
        assert_eq!(symbol.summary.kind, HookKind::Main);
        assert!(!symbol.handled());
    }

    #[derive(Clone)]
    struct MockFrameSource {
        observed_at: time::OffsetDateTime,
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        tick: RawFrameTick,
    }

    impl HookFrameSource for MockFrameSource {
        fn observed_at(&self) -> time::OffsetDateTime {
            self.observed_at
        }

        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<String> {
            self.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.opponent_identity.clone()
        }

        fn frame_tick(&self) -> RawFrameTick {
            self.tick.clone()
        }
    }

    #[derive(Clone)]
    struct MockSemanticSource {
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        tick: RawEventTick,
    }

    impl HookSemanticSource for MockSemanticSource {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<String> {
            self.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.opponent_identity.clone()
        }

        fn event_tick(&self) -> RawEventTick {
            self.tick.clone()
        }
    }

    fn frame_source(frame_index: u64) -> MockFrameSource {
        MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index,
                match_time_ms: frame_index * 16,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        }
    }

    fn idle_input() -> InputSample {
        InputSample {
            left_stick: StickPosition { x: -0.5, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        }
    }

    fn identity() -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Partner".to_string()),
            character: Some("Mario".to_string()),
        }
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

    fn runtime_manifest() -> StateSignalManifest {
        StateSignalManifest {
            manifest_version: 1,
            manifest_name: "match_vs_training_runtime_v1".to_string(),
            generated_at: datetime!(2026-03-07 00:00 UTC),
            source_decision_report_path: Some("decision.json".into()),
            baseline_label: "menu_idle_smoke".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            next_action: "begin_runtime_integration".to_string(),
            next_action_rationale: "ready".to_string(),
            integration_ready_regions: vec![StateSignalRegion {
                role: "match_bias".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.95,
                decision: "integrate_now".to_string(),
                reason: "strong live counter".to_string(),
                live_changed_transition_count: Some(14),
                live_total_differing_byte_count: Some(48),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x20,
                    offset_hex: "0x20".to_string(),
                    address: 0x1020,
                    address_hex: "0x1020".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.91,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                }],
            }],
            live_watch_regions: vec![],
        }
    }
}
