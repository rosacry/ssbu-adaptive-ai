use crate::{
    control::{RuntimeFrameInputPhase, RuntimeHookApplicationState, RuntimeHookInputBuffer},
    coordinator::CoordinatorEvent,
    hook_bridge::{HookFrameSource, HookSemanticSource},
    hook_runner::{
        HookDispatchResult, HookExecutionPayload, dispatch_hook_descriptor,
        dispatch_requested_hook_kind, dispatch_requested_hook_symbol, dispatch_runtime_hook,
        run_runtime_match_observation_hook_with_target,
    },
    hooks::{HookDescriptor, HookKind, HookProcessingMode},
    observer::MatchObservation,
    plugin::PluginError,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookCallbackStatus {
    Unhandled,
    Observed,
    OverrideApplied,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookCallbackDirective {
    pub should_emit_events: bool,
    pub should_apply_override: bool,
    pub should_continue_original: bool,
}

pub trait HookCallbackEventSink {
    fn emit(&mut self, event: CoordinatorEvent);
}

impl<F> HookCallbackEventSink for F
where
    F: FnMut(CoordinatorEvent),
{
    fn emit(&mut self, event: CoordinatorEvent) {
        self(event);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookCallbackResult {
    pub kind: HookKind,
    pub processing_mode: HookProcessingMode,
    pub status: HookCallbackStatus,
    pub event_count: usize,
    pub events: Vec<CoordinatorEvent>,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
}

impl HookCallbackResult {
    pub fn handled(&self) -> bool {
        self.status != HookCallbackStatus::Unhandled
    }

    pub fn override_applied(&self) -> bool {
        self.status == HookCallbackStatus::OverrideApplied
    }

    pub fn should_emit_events(&self) -> bool {
        !self.events.is_empty()
    }

    pub fn should_apply_override(&self) -> bool {
        self.applied_runtime_hook_application_state.is_some() && self.override_applied()
    }

    pub fn action_id(&self) -> Option<&str> {
        self.action_id.as_deref()
    }

    pub fn directive(&self) -> HookCallbackDirective {
        HookCallbackDirective {
            should_emit_events: self.should_emit_events(),
            should_apply_override: self.should_apply_override(),
            should_continue_original: true,
        }
    }
}

impl From<HookDispatchResult> for HookCallbackResult {
    fn from(dispatch: HookDispatchResult) -> Self {
        let status = if dispatch.override_applied() {
            HookCallbackStatus::OverrideApplied
        } else if dispatch.handled() {
            HookCallbackStatus::Observed
        } else {
            HookCallbackStatus::Unhandled
        };
        let action_id = dispatch.action_id().map(str::to_string);
        let phase = dispatch.phase();

        Self {
            kind: dispatch.summary.kind,
            processing_mode: dispatch.summary.processing_mode,
            status,
            event_count: dispatch.events.len(),
            events: dispatch.events,
            action_id,
            phase,
            applied_runtime_hook_application_state: dispatch.applied_runtime_hook_application_state,
        }
    }
}

pub fn run_runtime_hook_callback(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookCallbackResult, PluginError> {
    dispatch_runtime_hook(kind, payload).map(Into::into)
}

pub fn run_hook_descriptor_callback(
    descriptor: HookDescriptor,
    payload: HookExecutionPayload<'_>,
) -> Result<HookCallbackResult, PluginError> {
    dispatch_hook_descriptor(descriptor, payload).map(Into::into)
}

pub fn run_requested_hook_kind_callback(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
) -> Result<HookCallbackResult, PluginError> {
    dispatch_requested_hook_kind(kind, payload).map(Into::into)
}

pub fn run_requested_hook_symbol_callback(
    symbol_name: &str,
    payload: HookExecutionPayload<'_>,
) -> Result<HookCallbackResult, PluginError> {
    dispatch_requested_hook_symbol(symbol_name, payload).map(Into::into)
}

pub fn emit_hook_callback_events<S>(result: &HookCallbackResult, sink: &mut S) -> usize
where
    S: HookCallbackEventSink,
{
    for event in result.events.iter().cloned() {
        sink.emit(event);
    }

    result.events.len()
}

pub fn run_runtime_hook_callback_with_event_sink<S>(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
    sink: &mut S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookCallbackEventSink,
{
    let result = run_runtime_hook_callback(kind, payload)?;
    emit_hook_callback_events(&result, sink);
    Ok(result)
}

pub fn run_hook_descriptor_callback_with_event_sink<S>(
    descriptor: HookDescriptor,
    payload: HookExecutionPayload<'_>,
    sink: &mut S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookCallbackEventSink,
{
    let result = run_hook_descriptor_callback(descriptor, payload)?;
    emit_hook_callback_events(&result, sink);
    Ok(result)
}

pub fn run_requested_hook_kind_callback_with_event_sink<S>(
    kind: HookKind,
    payload: HookExecutionPayload<'_>,
    sink: &mut S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookCallbackEventSink,
{
    let frame_index = if let HookExecutionPayload::Frame { source, .. } = &payload {
        crate::skyline_stub::append_live_update_action_frame_trace(
            source.frame_tick().frame_index,
            format!("hook_callback: before run_requested_hook_kind_callback kind={kind:?}"),
        );
        Some(source.frame_tick().frame_index)
    } else {
        None
    };
    let result = run_requested_hook_kind_callback(kind, payload)?;
    if let Some(frame_index) = frame_index {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("hook_callback: after run_requested_hook_kind_callback kind={kind:?}"),
        );
    }
    emit_hook_callback_events(&result, sink);
    Ok(result)
}

pub fn run_requested_hook_symbol_callback_with_event_sink<S>(
    symbol_name: &str,
    payload: HookExecutionPayload<'_>,
    sink: &mut S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookCallbackEventSink,
{
    let result = run_requested_hook_symbol_callback(symbol_name, payload)?;
    emit_hook_callback_events(&result, sink);
    Ok(result)
}

pub fn run_runtime_frame_hook_callback_with_target<S, T>(
    kind: HookKind,
    source: &S,
    target: &mut T,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
{
    run_runtime_match_observation_hook_with_target(
        kind,
        snapshot_match_observation(source),
        target,
    )
    .map(|execution| HookDispatchResult::from(execution).into())
}

pub fn run_runtime_frame_hook_callback_with_target_and_sink<S, T, E>(
    kind: HookKind,
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let observation = snapshot_match_observation(source);
    let frame_index = observation.tick.frame_index;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!("hook_callback: before run_runtime_match_observation_hook_with_target kind={kind:?}"),
    );
    let result = run_runtime_match_observation_hook_with_target(kind, observation, target)
        .map(|execution| HookDispatchResult::from(execution).into());
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "hook_callback: after run_runtime_match_observation_hook_with_target kind={kind:?} ok={}",
            result.is_ok()
        ),
    );
    if let Ok(result) = &result {
        emit_hook_callback_events(result, sink);
    }
    result
}

pub fn run_runtime_semantic_hook_callback<S>(
    kind: HookKind,
    source: &S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookSemanticSource,
{
    run_requested_hook_kind_callback(kind, HookExecutionPayload::Semantic { source })
}

pub fn run_runtime_semantic_hook_callback_with_event_sink<S, E>(
    kind: HookKind,
    source: &S,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    run_requested_hook_kind_callback_with_event_sink(
        kind,
        HookExecutionPayload::Semantic { source },
        sink,
    )
}

pub fn run_runtime_lifecycle_hook_callback(kind: HookKind) -> Result<HookCallbackResult, PluginError> {
    run_requested_hook_kind_callback(kind, HookExecutionPayload::Lifecycle)
}

pub fn run_runtime_lifecycle_hook_callback_with_event_sink<E>(
    kind: HookKind,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_requested_hook_kind_callback_with_event_sink(kind, HookExecutionPayload::Lifecycle, sink)
}

pub fn run_select_action_hook_callback_with_target<S, T>(
    source: &S,
    target: &mut T,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
{
    run_runtime_frame_hook_callback_with_target(HookKind::SelectAction, source, target)
}

pub fn run_select_action_hook_callback_with_target_and_sink<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    crate::skyline_stub::append_live_aux_hook_trace(format!(
        "select_action: callback begin frame={}",
        source.frame_tick().frame_index
    ));
    let result =
        run_runtime_frame_hook_callback_with_target_and_sink(HookKind::SelectAction, source, target, sink);
    crate::skyline_stub::append_live_aux_hook_trace(format!(
        "select_action: callback end frame={} ok={}",
        source.frame_tick().frame_index,
        result.is_ok()
    ));
    result
}

pub fn run_update_action_hook_callback_with_target<S, T>(
    source: &S,
    target: &mut T,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
{
    run_runtime_match_observation_hook_with_target(
        HookKind::UpdateAction,
        snapshot_match_observation(source),
        target,
    )
    .map(|execution| HookDispatchResult::from(execution).into())
}

pub fn run_update_action_hook_callback_with_target_and_sink<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let observation = snapshot_match_observation(source);
    let result = run_runtime_match_observation_hook_with_target(
        HookKind::UpdateAction,
        observation,
        target,
    )
    .map(|execution| HookDispatchResult::from(execution).into());
    if let Ok(result) = &result {
        emit_hook_callback_events(result, sink);
    }
    result
}

pub fn run_update_interrupt_hook_callback<S>(
    source: &S,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookSemanticSource,
{
    run_runtime_semantic_hook_callback(HookKind::UpdateInterrupt, source)
}

pub fn run_update_interrupt_hook_callback_with_sink<S, E>(
    source: &S,
    sink: &mut E,
) -> Result<HookCallbackResult, PluginError>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    crate::skyline_stub::append_live_aux_hook_trace(format!(
        "update_interrupt: callback begin frame={}",
        source.event_tick().frame_index
    ));
    let result =
        run_runtime_semantic_hook_callback_with_event_sink(HookKind::UpdateInterrupt, source, sink);
    crate::skyline_stub::append_live_aux_hook_trace(format!(
        "update_interrupt: callback end frame={} ok={}",
        source.event_tick().frame_index,
        result.is_ok()
    ));
    result
}

fn snapshot_match_observation<S>(source: &S) -> MatchObservation
where
    S: HookFrameSource + ?Sized,
{
    MatchObservation {
        observed_at: source.observed_at(),
        phase: source.phase(),
        stage: source.stage(),
        ai_character: source.ai_character(),
        opponent_identity: source.opponent_identity(),
        tick: source.frame_tick(),
    }
}

pub fn run_main_hook_callback() -> Result<HookCallbackResult, PluginError> {
    run_runtime_lifecycle_hook_callback(HookKind::Main)
}

pub fn run_main_hook_callback_with_sink<E>(sink: &mut E) -> Result<HookCallbackResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_runtime_lifecycle_hook_callback_with_event_sink(HookKind::Main, sink)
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
        coordinator::MatchPhase,
        hook_bridge::{GLOBAL_HOOK_BRIDGE_TEST_MUTEX, HookFrameSource, HookSemanticSource, configure_global_hook_bridge, ingest_global_frame_with_runtime_suggestion},
    };

    #[test]
    fn frame_callback_reports_observed_select_action() {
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
        let result = run_runtime_frame_hook_callback_with_target(
            HookKind::SelectAction,
            &frame_source(1),
            &mut target,
        )
        .expect("run frame callback");

        assert_eq!(result.status, HookCallbackStatus::Observed);
        assert_eq!(result.event_count, 3);
        assert!(!result.should_apply_override());
        assert_eq!(result.action_id(), None);
    }

    #[test]
    fn frame_callback_reports_override_for_update_action() {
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
        let result = run_runtime_frame_hook_callback_with_target(
            HookKind::UpdateAction,
            &frame_source(activation_frame),
            &mut target,
        )
        .expect("run frame callback");

        assert_eq!(result.status, HookCallbackStatus::OverrideApplied);
        assert!(result.should_apply_override());
        assert_eq!(result.action_id(), Some("frame_trap_jab"));
        assert_eq!(result.phase, Some(RuntimeFrameInputPhase::Activation));
    }

    #[test]
    fn semantic_and_lifecycle_callbacks_report_expected_status() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let semantic = run_runtime_semantic_hook_callback(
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
        .expect("semantic callback");
        assert_eq!(semantic.status, HookCallbackStatus::Observed);
        assert_eq!(semantic.event_count, 2);

        let lifecycle =
            run_runtime_lifecycle_hook_callback(HookKind::Main).expect("lifecycle callback");
        assert_eq!(lifecycle.status, HookCallbackStatus::Unhandled);
        assert_eq!(lifecycle.event_count, 0);
    }

    #[test]
    fn callback_directive_reports_override_and_event_behavior() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let observed = {
            let temp = tempfile::tempdir().expect("temp dir");
            let mut config = PluginConfig::default();
            config.data_root = temp.path().to_path_buf();
            config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
            JsonStateSignalStore::new(config.state_signals_root())
                .save(&runtime_manifest())
                .expect("save manifest");
            configure_global_hook_bridge(config).expect("configure bridge");

            let mut target = idle_input();
            run_select_action_hook_callback_with_target(&frame_source(1), &mut target)
                .expect("select callback")
        };
        assert_eq!(
            observed.directive(),
            HookCallbackDirective {
                should_emit_events: true,
                should_apply_override: false,
                should_continue_original: true,
            }
        );

        let override_result = {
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
            run_update_action_hook_callback_with_target(&frame_source(activation_frame), &mut target)
                .expect("update callback")
        };
        assert_eq!(
            override_result.directive(),
            HookCallbackDirective {
                should_emit_events: true,
                should_apply_override: true,
                should_continue_original: true,
            }
        );
    }

    #[test]
    fn kind_specific_callbacks_route_expected_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let select = {
            let temp = tempfile::tempdir().expect("temp dir");
            let mut config = PluginConfig::default();
            config.data_root = temp.path().to_path_buf();
            config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
            JsonStateSignalStore::new(config.state_signals_root())
                .save(&runtime_manifest())
                .expect("save manifest");
            configure_global_hook_bridge(config).expect("configure bridge");

            let mut target = idle_input();
            run_select_action_hook_callback_with_target(&frame_source(1), &mut target)
                .expect("select callback")
        };
        assert_eq!(select.kind, HookKind::SelectAction);
        assert_eq!(select.status, HookCallbackStatus::Observed);

        let update = {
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
            run_update_action_hook_callback_with_target(&frame_source(activation_frame), &mut target)
                .expect("update callback")
        };
        assert_eq!(update.kind, HookKind::UpdateAction);
        assert_eq!(update.status, HookCallbackStatus::OverrideApplied);

        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");
        let semantic = run_update_interrupt_hook_callback(&MockSemanticSource {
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
        })
        .expect("semantic callback");
        assert_eq!(semantic.kind, HookKind::UpdateInterrupt);
        assert_eq!(semantic.status, HookCallbackStatus::Observed);

        let main = run_main_hook_callback().expect("main callback");
        assert_eq!(main.kind, HookKind::Main);
        assert_eq!(main.status, HookCallbackStatus::Unhandled);
    }

    #[test]
    fn callback_event_sink_emits_frame_and_semantic_events() {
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

        let mut sink = VecEventSink::default();
        let mut target = idle_input();
        let frame = run_select_action_hook_callback_with_target_and_sink(
            &frame_source(1),
            &mut target,
            &mut sink,
        )
        .expect("frame callback");
        assert_eq!(sink.events.len(), frame.event_count);

        let semantic = run_update_interrupt_hook_callback_with_sink(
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
            &mut sink,
        )
        .expect("semantic callback");
        assert_eq!(sink.events.len(), frame.event_count + semantic.event_count);
    }

    #[test]
    fn descriptor_and_symbol_callbacks_route_requested_hooks_and_reject_unknown_symbols() {
        let lifecycle = run_hook_descriptor_callback(
            crate::hooks::requested_hook_descriptor(HookKind::Main),
            HookExecutionPayload::Lifecycle,
        )
        .expect("descriptor lifecycle callback");
        assert_eq!(lifecycle.kind, HookKind::Main);
        assert_eq!(lifecycle.status, HookCallbackStatus::Unhandled);

        let symbol = run_requested_hook_symbol_callback(
            "main",
            HookExecutionPayload::Lifecycle,
        )
        .expect("symbol lifecycle callback");
        assert_eq!(symbol.kind, HookKind::Main);
        assert_eq!(symbol.status, HookCallbackStatus::Unhandled);

        let unknown = run_requested_hook_symbol_callback(
            "unknown_symbol",
            HookExecutionPayload::Lifecycle,
        )
        .expect_err("unknown symbol");
        assert!(matches!(unknown, PluginError::UnknownHookSymbol(symbol) if symbol == "unknown_symbol"));
    }

    #[derive(Default)]
    struct VecEventSink {
        events: Vec<CoordinatorEvent>,
    }

    impl HookCallbackEventSink for VecEventSink {
        fn emit(&mut self, event: CoordinatorEvent) {
            self.events.push(event);
        }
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
