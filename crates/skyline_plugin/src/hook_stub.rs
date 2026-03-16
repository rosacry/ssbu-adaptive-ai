use crate::{
    control::{RuntimeFrameInputPhase, RuntimeHookApplicationState, RuntimeHookInputBuffer},
    hook_bridge::{HookFrameSource, HookSemanticSource},
    hook_callback::{
        HookCallbackDirective, HookCallbackEventSink, HookCallbackResult, HookCallbackStatus,
        run_main_hook_callback_with_sink, run_runtime_hook_callback_with_event_sink,
        run_select_action_hook_callback_with_target_and_sink,
        run_update_action_hook_callback_with_target_and_sink,
        run_update_interrupt_hook_callback_with_sink,
    },
    hooks::{
        HookDescriptor, HookInstallTarget, HookKind, HookProcessingMode, HookStubEntrypoint,
        HookStubPayloadKind, find_requested_hook_descriptor, requested_hook_descriptor,
        requested_hook_install_target,
    },
    plugin::PluginError,
    hook_runner::HookExecutionPayload,
};

#[derive(Clone, Debug, PartialEq)]
pub struct HookStubResult {
    pub kind: HookKind,
    pub processing_mode: HookProcessingMode,
    pub status: HookCallbackStatus,
    pub directive: HookCallbackDirective,
    pub emitted_event_count: usize,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
}

impl HookStubResult {
    pub fn handled(&self) -> bool {
        self.status != HookCallbackStatus::Unhandled
    }

    pub fn override_applied(&self) -> bool {
        self.status == HookCallbackStatus::OverrideApplied
    }

    pub fn should_continue_original(&self) -> bool {
        self.directive.should_continue_original
    }
}

impl From<HookCallbackResult> for HookStubResult {
    fn from(result: HookCallbackResult) -> Self {
        Self {
            kind: result.kind,
            processing_mode: result.processing_mode,
            status: result.status,
            directive: result.directive(),
            emitted_event_count: result.event_count,
            action_id: result.action_id,
            phase: result.phase,
            applied_runtime_hook_application_state: result.applied_runtime_hook_application_state,
        }
    }
}

pub enum HookStubPayload<'a> {
    Frame {
        source: &'a dyn HookFrameSource,
        target: &'a mut dyn RuntimeHookInputBuffer,
    },
    Semantic {
        source: &'a dyn HookSemanticSource,
    },
    Lifecycle,
}

impl<'a> From<HookStubPayload<'a>> for HookExecutionPayload<'a> {
    fn from(payload: HookStubPayload<'a>) -> Self {
        match payload {
            HookStubPayload::Frame { source, target } => Self::Frame { source, target },
            HookStubPayload::Semantic { source } => Self::Semantic { source },
            HookStubPayload::Lifecycle => Self::Lifecycle,
        }
    }
}

impl HookStubPayload<'_> {
    pub fn processing_mode(&self) -> HookProcessingMode {
        match self {
            HookStubPayload::Frame { .. } => HookProcessingMode::ObserveFrame,
            HookStubPayload::Semantic { .. } => HookProcessingMode::ObserveSemantic,
            HookStubPayload::Lifecycle => HookProcessingMode::LifecycleOnly,
        }
    }

    pub fn payload_kind(&self) -> HookStubPayloadKind {
        match self {
            HookStubPayload::Frame { .. } => HookStubPayloadKind::FrameWithTarget,
            HookStubPayload::Semantic { .. } => HookStubPayloadKind::Semantic,
            HookStubPayload::Lifecycle => HookStubPayloadKind::Lifecycle,
        }
    }
}

pub fn run_hook_descriptor_stub<E>(
    descriptor: HookDescriptor,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    let payload_mode = payload.processing_mode();
    let descriptor_mode = descriptor.processing_mode();
    let matches = match descriptor_mode {
        HookProcessingMode::ApplyRuntimeControl => payload_mode == HookProcessingMode::ObserveFrame,
        _ => payload_mode == descriptor_mode,
    };

    if !matches {
        return Err(PluginError::HookPayloadModeMismatch {
            kind: descriptor.kind,
            processing_mode: descriptor_mode,
        });
    }

    run_runtime_hook_stub(descriptor.kind, payload, sink)
}

pub fn run_requested_hook_kind_stub<E>(
    kind: HookKind,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_hook_descriptor_stub(requested_hook_descriptor(kind), payload, sink)
}

pub fn run_hook_install_target_stub<E>(
    target: HookInstallTarget,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    if payload.payload_kind() != target.stub_payload_kind() {
        return Err(PluginError::HookPayloadModeMismatch {
            kind: target.descriptor.kind,
            processing_mode: target.descriptor.processing_mode(),
        });
    }

    run_hook_stub_entrypoint(target.stub_entrypoint, payload, sink)
}

pub fn run_requested_hook_install_target_stub<E>(
    kind: HookKind,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_hook_install_target_stub(requested_hook_install_target(kind), payload, sink)
}

pub fn run_requested_hook_symbol_stub<E>(
    symbol_name: &str,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    let descriptor = find_requested_hook_descriptor(symbol_name)
        .ok_or_else(|| PluginError::UnknownHookSymbol(symbol_name.to_string()))?;
    run_hook_descriptor_stub(descriptor, payload, sink)
}

pub fn run_hook_stub_entrypoint<E>(
    entrypoint: HookStubEntrypoint,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    let kind = match entrypoint {
        HookStubEntrypoint::SelectActionWithTarget => HookKind::SelectAction,
        HookStubEntrypoint::UpdateActionWithTarget => HookKind::UpdateAction,
        HookStubEntrypoint::UpdateInterruptSemantic => HookKind::UpdateInterrupt,
        HookStubEntrypoint::MainLifecycle => HookKind::Main,
    };
    let processing_mode = match entrypoint {
        HookStubEntrypoint::SelectActionWithTarget => HookProcessingMode::ObserveFrame,
        HookStubEntrypoint::UpdateActionWithTarget => HookProcessingMode::ApplyRuntimeControl,
        HookStubEntrypoint::UpdateInterruptSemantic => HookProcessingMode::ObserveSemantic,
        HookStubEntrypoint::MainLifecycle => HookProcessingMode::LifecycleOnly,
    };

    if payload.payload_kind() != entrypoint.payload_kind() {
        Err(PluginError::HookPayloadModeMismatch {
            kind,
            processing_mode,
        })
    } else {
        run_runtime_hook_stub(kind, payload, sink)
    }
}

pub fn run_runtime_hook_stub<E>(
    kind: HookKind,
    payload: HookStubPayload<'_>,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_runtime_hook_callback_with_event_sink(kind, payload.into(), sink).map(Into::into)
}

pub fn run_runtime_frame_hook_stub_with_target<S, T, E>(
    kind: HookKind,
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    run_runtime_hook_stub(kind, HookStubPayload::Frame { source, target }, sink)
}

pub fn run_runtime_semantic_hook_stub<S, E>(
    kind: HookKind,
    source: &S,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    run_runtime_hook_stub(kind, HookStubPayload::Semantic { source }, sink)
}

pub fn run_runtime_lifecycle_hook_stub<E>(
    kind: HookKind,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_runtime_hook_stub(kind, HookStubPayload::Lifecycle, sink)
}

pub fn run_select_action_hook_stub_with_target<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    run_select_action_hook_callback_with_target_and_sink(source, target, sink).map(Into::into)
}

pub fn run_update_action_hook_stub_with_target<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let frame_index = source.frame_tick().frame_index;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        "hook_stub: before run_update_action_hook_callback_with_target_and_sink",
    );
    let result = run_update_action_hook_callback_with_target_and_sink(source, target, sink);
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "hook_stub: after run_update_action_hook_callback_with_target_and_sink ok={}",
            result.is_ok()
        ),
    );
    result.map(Into::into)
}

pub fn run_update_interrupt_hook_stub<S, E>(
    source: &S,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    run_update_interrupt_hook_callback_with_sink(source, sink).map(Into::into)
}

pub fn run_main_hook_stub<E>(sink: &mut E) -> Result<HookStubResult, PluginError>
where
    E: HookCallbackEventSink,
{
    run_main_hook_callback_with_sink(sink).map(Into::into)
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        habits::HabitKind,
        identity::{OpponentIdentity, PlayerSlot},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{
            CombatantId, FacingDirection, InputSample, Situation, StageRegion,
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
    fn frame_stub_returns_observed_summary_and_emits_events() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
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
        let result =
            run_select_action_hook_stub_with_target(&frame_source(1), &mut target, &mut sink)
                .expect("run hook stub");

        assert_eq!(result.kind, HookKind::SelectAction);
        assert_eq!(result.status, HookCallbackStatus::Observed);
        assert!(result.should_continue_original());
        assert!(!result.override_applied());
        assert_eq!(sink.events.len(), result.emitted_event_count);
    }

    #[test]
    fn unified_stub_entrypoint_handles_frame_semantic_and_lifecycle_payloads() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");

        {
            let temp = tempfile::tempdir().expect("temp dir");
            let mut config = PluginConfig::default();
            config.data_root = temp.path().to_path_buf();
            config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
            JsonStateSignalStore::new(config.state_signals_root())
                .save(&runtime_manifest())
                .expect("save manifest");
            configure_global_hook_bridge(config).expect("configure bridge");

            let mut events = Vec::new();
            let mut target = idle_input();
            let frame = run_runtime_hook_stub(
                HookKind::SelectAction,
                HookStubPayload::Frame {
                    source: &frame_source(1),
                    target: &mut target,
                },
                &mut |event| events.push(event),
            )
            .expect("frame stub");
            assert_eq!(frame.status, HookCallbackStatus::Observed);
            assert_eq!(events.len(), frame.emitted_event_count);
        }

        {
            let temp = tempfile::tempdir().expect("temp dir");
            configure_global_hook_bridge(PluginConfig {
                data_root: temp.path().to_path_buf(),
                ..PluginConfig::default()
            })
            .expect("configure bridge");

            let mut events = Vec::new();
            let semantic = run_runtime_hook_stub(
                HookKind::UpdateInterrupt,
                HookStubPayload::Semantic {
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
                &mut |event| events.push(event),
            )
            .expect("semantic stub");
            assert_eq!(semantic.status, HookCallbackStatus::Observed);
            assert_eq!(events.len(), semantic.emitted_event_count);

            let lifecycle = run_runtime_hook_stub(
                HookKind::Main,
                HookStubPayload::Lifecycle,
                &mut |_event| {},
            )
            .expect("lifecycle stub");
            assert_eq!(lifecycle.status, HookCallbackStatus::Unhandled);
        }
    }

    #[test]
    fn descriptor_stub_routes_registered_hooks_and_rejects_bad_payloads() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");

        {
            let temp = tempfile::tempdir().expect("temp dir");
            let mut config = PluginConfig::default();
            config.data_root = temp.path().to_path_buf();
            config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
            JsonStateSignalStore::new(config.state_signals_root())
                .save(&runtime_manifest())
                .expect("save manifest");
            configure_global_hook_bridge(config).expect("configure bridge");

            let mut events = Vec::new();
            let mut target = idle_input();
            let result = run_hook_descriptor_stub(
                crate::hooks::REQUESTED_HOOKS[0],
                HookStubPayload::Frame {
                    source: &frame_source(1),
                    target: &mut target,
                },
                &mut |event| events.push(event),
            )
            .expect("descriptor stub");
            assert_eq!(result.kind, HookKind::SelectAction);
            assert_eq!(result.status, HookCallbackStatus::Observed);
        }

        let mismatch = run_hook_descriptor_stub(
            crate::hooks::REQUESTED_HOOKS[2],
            HookStubPayload::Lifecycle,
            &mut |_event| {},
        )
        .expect_err("descriptor mismatch");
        assert!(matches!(
            mismatch,
            PluginError::HookPayloadModeMismatch {
                kind: HookKind::UpdateInterrupt,
                processing_mode: HookProcessingMode::ObserveSemantic,
            }
        ));
    }

    #[test]
    fn requested_hook_symbol_stub_resolves_registered_symbol_and_rejects_unknown() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");

        {
            let temp = tempfile::tempdir().expect("temp dir");
            let mut config = PluginConfig::default();
            config.data_root = temp.path().to_path_buf();
            config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
            JsonStateSignalStore::new(config.state_signals_root())
                .save(&runtime_manifest())
                .expect("save manifest");
            configure_global_hook_bridge(config).expect("configure bridge");

            let mut events = Vec::new();
            let mut target = idle_input();
            let result = run_requested_hook_symbol_stub(
                "select_action",
                HookStubPayload::Frame {
                    source: &frame_source(1),
                    target: &mut target,
                },
                &mut |event| events.push(event),
            )
            .expect("symbol stub");
            assert_eq!(result.kind, HookKind::SelectAction);
            assert_eq!(result.status, HookCallbackStatus::Observed);
        }

        let unknown = run_requested_hook_symbol_stub(
            "unknown_symbol",
            HookStubPayload::Lifecycle,
            &mut |_event| {},
        )
        .expect_err("unknown symbol");
        assert!(matches!(unknown, PluginError::UnknownHookSymbol(symbol) if symbol == "unknown_symbol"));
    }

    #[test]
    fn install_target_and_entrypoint_stubs_route_registered_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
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
        let by_entrypoint = run_hook_stub_entrypoint(
            HookStubEntrypoint::SelectActionWithTarget,
            HookStubPayload::Frame {
                source: &frame_source(1),
                target: &mut target,
            },
            &mut sink,
        )
        .expect("dispatch by entrypoint");
        assert_eq!(by_entrypoint.kind, HookKind::SelectAction);
        assert_eq!(by_entrypoint.status, HookCallbackStatus::Observed);

        let mut target = idle_input();
        let by_install_target = run_hook_install_target_stub(
            requested_hook_install_target(HookKind::SelectAction),
            HookStubPayload::Frame {
                source: &frame_source(1),
                target: &mut target,
            },
            &mut sink,
        )
        .expect("dispatch by install target");
        assert_eq!(by_install_target.kind, HookKind::SelectAction);
        assert_eq!(by_install_target.status, HookCallbackStatus::Observed);
    }

    #[test]
    fn install_target_stub_rejects_payload_kind_mismatch() {
        let mismatch = run_hook_install_target_stub(
            requested_hook_install_target(HookKind::UpdateInterrupt),
            HookStubPayload::Lifecycle,
            &mut |_event| {},
        )
        .expect_err("payload mismatch");

        assert!(matches!(
            mismatch,
            PluginError::HookPayloadModeMismatch {
                kind: HookKind::UpdateInterrupt,
                processing_mode: HookProcessingMode::ObserveSemantic,
            }
        ));
    }

    #[test]
    fn update_action_stub_returns_override_summary() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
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

        let mut sink = VecEventSink::default();
        let mut target = idle_input();
        let result = run_update_action_hook_stub_with_target(
            &frame_source(available_at_frame),
            &mut target,
            &mut sink,
        )
        .expect("run hook stub");

        assert_eq!(result.kind, HookKind::UpdateAction);
        assert_eq!(result.status, HookCallbackStatus::OverrideApplied);
        assert!(result.directive.should_apply_override);
        assert_eq!(result.action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(result.phase, Some(RuntimeFrameInputPhase::Activation));
    }

    #[test]
    fn semantic_and_lifecycle_stubs_return_compact_status() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let mut sink = VecEventSink::default();
        let semantic = run_update_interrupt_hook_stub(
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
        .expect("semantic stub");
        assert_eq!(semantic.status, HookCallbackStatus::Observed);
        assert_eq!(sink.events.len(), semantic.emitted_event_count);

        let lifecycle = run_main_hook_stub(&mut sink).expect("lifecycle stub");
        assert_eq!(lifecycle.status, HookCallbackStatus::Unhandled);
        assert_eq!(lifecycle.emitted_event_count, 0);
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

    fn fighter(
        fighter: CombatantId,
        position_x: f32,
        situation: Situation,
        action: &str,
    ) -> RawFighterState {
        RawFighterState {
            fighter,
            character: Some(match fighter {
                CombatantId::AdaptiveAi => "Captain Falcon".to_string(),
                CombatantId::Opponent => "Mario".to_string(),
            }),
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
            facing: if fighter == CombatantId::AdaptiveAi {
                FacingDirection::Right
            } else {
                FacingDirection::Left
            },
            input: Some(idle_input()),
        }
    }

    fn idle_input() -> InputSample {
        InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::new(),
            pressed_buttons: Vec::new(),
        }
    }

    fn identity() -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Training Mario".to_string()),
            character: Some("Mario".to_string()),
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
            integration_ready_regions: vec![
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x1E3CBCD0000,
                    base_address_hex: "0x1E3CBCD0000".to_string(),
                    end_address: 0x1E3CBCD1000,
                    end_address_hex: "0x1E3CBCD1000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.91,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x120,
                        offset_hex: "0x120".to_string(),
                        address: 0x1E3CBCD0120,
                        address_hex: "0x1E3CBCD0120".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.91,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                },
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x1E3A4C3F000,
                    base_address_hex: "0x1E3A4C3F000".to_string(),
                    end_address: 0x1E3A4C40000,
                    end_address_hex: "0x1E3A4C40000".to_string(),
                    signatures: vec!["sig_b".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.84,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(9),
                    live_total_differing_byte_count: Some(24),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x240,
                        offset_hex: "0x240".to_string(),
                        address: 0x1E3A4C3F240,
                        address_hex: "0x1E3A4C3F240".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.84,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(9),
                        live_total_differing_byte_count: Some(24),
                    }],
                },
            ],
            live_watch_regions: vec![StateSignalRegion {
                role: "watch_live".to_string(),
                base_address: 0x1615ED8F000,
                base_address_hex: "0x1615ED8F000".to_string(),
                end_address: 0x1615ED90000,
                end_address_hex: "0x1615ED90000".to_string(),
                signatures: vec!["sig_watch".to_string()],
                selection_reason: "volatile".to_string(),
                classifications: vec!["watch_live".to_string()],
                model_score: 0.67,
                decision: "watch_live".to_string(),
                reason: "watch for follow-up".to_string(),
                live_changed_transition_count: Some(4),
                live_total_differing_byte_count: Some(8),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x88,
                    offset_hex: "0x88".to_string(),
                    address: 0x1615ED8F088,
                    address_hex: "0x1615ED8F088".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.67,
                    decision: "watch_live".to_string(),
                    live_changed_transition_count: Some(4),
                    live_total_differing_byte_count: Some(8),
                }],
            }],
        }
    }
}
