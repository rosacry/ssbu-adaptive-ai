use adaptive_core::identity::{OpponentIdentity, PlayerSlot};

use crate::{
    control::{RuntimeFrameInputPhase, RuntimeHookApplicationState, RuntimeHookInputBuffer},
    coordinator::CoordinatorEvent,
    hook_bridge::{
        HookFrameAppliedResult, HookFrameIngestResult, HookFrameSource, HookSemanticSource,
        ingest_global_frame_and_apply_to_target, ingest_global_frame_with_runtime_suggestion,
        ingest_global_match_observation_and_apply_to_target,
        ingest_global_match_observation_with_runtime_suggestion, ingest_global_semantic_observation,
    },
    hooks::{HookKind, HookProcessingMode},
    observer::{MatchObservation, SemanticObservation},
    plugin::PluginError,
    session::{RuntimeActionCommand, RuntimeActionSuggestion},
};
#[cfg(target_arch = "aarch64")]
use crate::hook_bridge::{
    ingest_global_match_observation_capture_only,
    ingest_global_match_observation_runtime_summary_only,
};

#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_EXPECTED_OPPONENT_SLOT: Option<PlayerSlot> = Some(PlayerSlot::P1);
#[cfg(not(target_arch = "aarch64"))]
#[allow(dead_code)]
const LIVE_UPDATE_ACTION_EXPECTED_OPPONENT_SLOT: Option<PlayerSlot> = None;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookControlMode {
    Passthrough,
    OverrideApplied,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookRuntimeControlResult {
    pub mode: HookControlMode,
    pub events: Vec<CoordinatorEvent>,
    pub runtime_suggestion: Option<RuntimeActionSuggestion>,
    pub runtime_command: Option<RuntimeActionCommand>,
    pub runtime_active_command: Option<RuntimeActionCommand>,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
}

impl HookRuntimeControlResult {
    pub fn override_applied(&self) -> bool {
        matches!(self.mode, HookControlMode::OverrideApplied)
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
        self.applied_runtime_hook_application_state
            .as_ref()
            .and_then(|state| state.frame_output.hook_input_decision.phase)
    }
}

#[allow(dead_code)]
fn passthrough_control_result() -> HookRuntimeControlResult {
    HookRuntimeControlResult {
        mode: HookControlMode::Passthrough,
        events: Vec::new(),
        runtime_suggestion: None,
        runtime_command: None,
        runtime_active_command: None,
        applied_runtime_hook_application_state: None,
    }
}

#[allow(dead_code)]
fn live_update_action_slot_contract_satisfied_for_expected_slot(
    opponent_identity: &OpponentIdentity,
    expected_slot: Option<PlayerSlot>,
) -> bool {
    match expected_slot {
        Some(slot) => opponent_identity.slot == slot,
        None => true,
    }
}

#[allow(dead_code)]
fn live_update_action_slot_contract_satisfied(opponent_identity: &OpponentIdentity) -> bool {
    live_update_action_slot_contract_satisfied_for_expected_slot(
        opponent_identity,
        LIVE_UPDATE_ACTION_EXPECTED_OPPONENT_SLOT,
    )
}

#[allow(dead_code)]
fn live_update_action_expected_layout_label(expected_slot: Option<PlayerSlot>) -> &'static str {
    match expected_slot {
        Some(PlayerSlot::P1) => "adaptive_ai=P2 opponent=P1",
        Some(PlayerSlot::P2) => "adaptive_ai=P1 opponent=P2",
        Some(PlayerSlot::P3) => "adaptive_ai!=P3 opponent=P3",
        Some(PlayerSlot::P4) => "adaptive_ai!=P4 opponent=P4",
        None => "adaptive_ai=unconstrained opponent=unconstrained",
    }
}

impl From<HookFrameAppliedResult> for HookRuntimeControlResult {
    fn from(result: HookFrameAppliedResult) -> Self {
        let mode = if result
            .applied_runtime_hook_application_state
            .as_ref()
            .map(|state| state.frame_output.hook_input_decision.override_applied)
            .unwrap_or(false)
        {
            HookControlMode::OverrideApplied
        } else {
            HookControlMode::Passthrough
        };

        Self {
            mode,
            events: result.ingest_result.events,
            runtime_suggestion: result.ingest_result.runtime_suggestion,
            runtime_command: result.ingest_result.runtime_command,
            runtime_active_command: result.ingest_result.runtime_active_command,
            applied_runtime_hook_application_state: result.applied_runtime_hook_application_state,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookRuntimeFrameResult {
    pub kind: HookKind,
    pub processing_mode: HookProcessingMode,
    pub observed_frame: Option<HookFrameIngestResult>,
    pub control_result: Option<HookRuntimeControlResult>,
}

impl HookRuntimeFrameResult {
    pub fn override_applied(&self) -> bool {
        self.control_result
            .as_ref()
            .map(HookRuntimeControlResult::override_applied)
            .unwrap_or(false)
    }

    pub fn action_id(&self) -> Option<&str> {
        self.control_result
            .as_ref()
            .and_then(HookRuntimeControlResult::action_id)
            .or_else(|| {
                self.observed_frame
                    .as_ref()
                    .and_then(|result| result.runtime_command.as_ref())
                    .map(|command| command.action_id.as_str())
            })
            .or_else(|| {
                self.observed_frame
                    .as_ref()
                    .and_then(|result| result.runtime_active_command.as_ref())
                    .map(|command| command.action_id.as_str())
            })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookRuntimeSemanticResult {
    pub kind: HookKind,
    pub processing_mode: HookProcessingMode,
    pub events: Vec<CoordinatorEvent>,
}

impl HookRuntimeSemanticResult {
    pub fn handled(&self) -> bool {
        !self.events.is_empty()
    }
}

pub fn apply_runtime_control_for_hook_frame<S, T>(
    source: &S,
    target: &mut T,
) -> Result<HookRuntimeControlResult, PluginError>
where
    S: HookFrameSource + ?Sized,
    T: RuntimeHookInputBuffer + ?Sized,
{
    let frame_index = source.frame_tick().frame_index;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        "hook_runtime: before ingest_global_frame_and_apply_to_target",
    );
    let result = ingest_global_frame_and_apply_to_target(source, target);
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "hook_runtime: after ingest_global_frame_and_apply_to_target ok={}",
            result.is_ok()
        ),
    );
    result.map(Into::into)
}

pub fn apply_runtime_control_for_match_observation<T>(
    observation: MatchObservation,
    target: &mut T,
) -> Result<HookRuntimeControlResult, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    ingest_global_match_observation_and_apply_to_target(observation, target).map(Into::into)
}

pub fn process_runtime_hook_frame_with_target<S, T>(
    kind: HookKind,
    source: &S,
    target: &mut T,
) -> Result<HookRuntimeFrameResult, PluginError>
where
    S: HookFrameSource + ?Sized,
    T: RuntimeHookInputBuffer + ?Sized,
{
    let frame_index = source.frame_tick().frame_index;
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!("hook_runtime: process_runtime_hook_frame_with_target mode={:?}", kind.processing_mode()),
    );
    let processing_mode = kind.processing_mode();
    match processing_mode {
        HookProcessingMode::ApplyRuntimeControl => Ok(HookRuntimeFrameResult {
            kind,
            processing_mode,
            observed_frame: None,
            control_result: Some(apply_runtime_control_for_hook_frame(source, target)?),
        }),
        HookProcessingMode::ObserveFrame => Ok(HookRuntimeFrameResult {
            kind,
            processing_mode,
            observed_frame: Some(ingest_global_frame_with_runtime_suggestion(source)?),
            control_result: None,
        }),
        HookProcessingMode::ObserveSemantic | HookProcessingMode::LifecycleOnly => {
            Ok(HookRuntimeFrameResult {
                kind,
                processing_mode,
                observed_frame: None,
                control_result: None,
            })
        }
    }
}

pub fn process_runtime_match_observation_with_target<T>(
    kind: HookKind,
    observation: MatchObservation,
    target: &mut T,
) -> Result<HookRuntimeFrameResult, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    let processing_mode = kind.processing_mode();
    match processing_mode {
        HookProcessingMode::ApplyRuntimeControl => {
            #[cfg(target_arch = "aarch64")]
            if kind == HookKind::UpdateAction {
                let frame_index = observation.tick.frame_index;
                if !live_update_action_slot_contract_satisfied(&observation.opponent_identity) {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        format!(
                            "hook_runtime: refusing update_action because opponent_slot={:?} violates expected layout {}",
                            observation.opponent_identity.slot,
                            live_update_action_expected_layout_label(
                                LIVE_UPDATE_ACTION_EXPECTED_OPPONENT_SLOT,
                            )
                        ),
                    );
                    let _ = (observation, target);
                    return Ok(HookRuntimeFrameResult {
                        kind,
                        processing_mode,
                        observed_frame: None,
                        control_result: Some(passthrough_control_result()),
                    });
                }
                let diag_mode = crate::hook_bridge::global_diagnostic_config().match_observation_mode;
                match diag_mode {
                    crate::config::DiagnosticMatchObservationMode::TouchGlobalHookBridgeOnly => {
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            "hook_runtime: before touch_global_hook_bridge_only",
                        );
                        crate::hook_bridge::with_global_hook_bridge(|_bridge| Ok(()))?;
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            "hook_runtime: after touch_global_hook_bridge_only",
                        );
                        let _ = (observation, target);
                        return Ok(HookRuntimeFrameResult {
                            kind,
                            processing_mode,
                            observed_frame: None,
                            control_result: Some(passthrough_control_result()),
                        });
                    }
                    crate::config::DiagnosticMatchObservationMode::CaptureOnly => {
                        let event_count =
                            ingest_global_match_observation_capture_only(observation)?;
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            &format!(
                                "hook_runtime: bridge_capture_only_passthrough event_count={event_count}"
                            ),
                        );
                        let _ = target;
                        return Ok(HookRuntimeFrameResult {
                            kind,
                            processing_mode,
                            observed_frame: None,
                            control_result: Some(passthrough_control_result()),
                        });
                    }
                    crate::config::DiagnosticMatchObservationMode::RuntimeSummary => {
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            "hook_runtime: before bridge_runtime_summary_passthrough",
                        );
                        let summary =
                            ingest_global_match_observation_runtime_summary_only(observation)?;
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            format!(
                                "hook_runtime: after bridge_runtime_summary_passthrough event_count={} suggestion_present={} control_state_present={} hook_application_state_present={}",
                                summary.event_count,
                                summary.runtime_suggestion_present,
                                summary.runtime_control_state_present,
                                summary.runtime_hook_application_state_present
                            ),
                        );
                        let _ = target;
                        return Ok(HookRuntimeFrameResult {
                            kind,
                            processing_mode,
                            observed_frame: None,
                            control_result: Some(passthrough_control_result()),
                        });
                    }
                    crate::config::DiagnosticMatchObservationMode::Full => {}
                }
            }

            Ok(HookRuntimeFrameResult {
                kind,
                processing_mode,
                observed_frame: None,
                control_result: Some(
                    ingest_global_match_observation_and_apply_to_target(observation, target)?.into(),
                ),
            })
        }
        HookProcessingMode::ObserveFrame => Ok(HookRuntimeFrameResult {
            kind,
            processing_mode,
            observed_frame: Some(ingest_global_match_observation_with_runtime_suggestion(
                observation,
            )?),
            control_result: None,
        }),
        HookProcessingMode::ObserveSemantic | HookProcessingMode::LifecycleOnly => {
            Ok(HookRuntimeFrameResult {
                kind,
                processing_mode,
                observed_frame: None,
                control_result: None,
            })
        }
    }
}

pub fn process_runtime_hook_semantic<S>(
    kind: HookKind,
    source: &S,
) -> Result<HookRuntimeSemanticResult, PluginError>
where
    S: HookSemanticSource + ?Sized,
{
    let processing_mode = kind.processing_mode();
    let events = match processing_mode {
        HookProcessingMode::ObserveSemantic => ingest_global_semantic_observation(
            SemanticObservation {
                phase: source.phase(),
                stage: source.stage(),
                ai_character: source.ai_character(),
                opponent_identity: source.opponent_identity(),
                tick: source.event_tick(),
            },
        )?,
        HookProcessingMode::ObserveFrame
        | HookProcessingMode::ApplyRuntimeControl
        | HookProcessingMode::LifecycleOnly => Vec::new(),
    };

    Ok(HookRuntimeSemanticResult {
        kind,
        processing_mode,
        events,
    })
}

pub fn process_runtime_semantic_observation(
    kind: HookKind,
    observation: SemanticObservation,
) -> Result<HookRuntimeSemanticResult, PluginError> {
    let processing_mode = kind.processing_mode();
    let events = match processing_mode {
        HookProcessingMode::ObserveSemantic => ingest_global_semantic_observation(observation)?,
        HookProcessingMode::ObserveFrame
        | HookProcessingMode::ApplyRuntimeControl
        | HookProcessingMode::LifecycleOnly => Vec::new(),
    };

    Ok(HookRuntimeSemanticResult {
        kind,
        processing_mode,
        events,
    })
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        identity::{OpponentIdentity, PlayerSlot},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{
            CombatantId, DigitalButton, FacingDirection, InputSample, Situation, StageRegion,
            StickPosition,
        },
    };
    use time::macros::datetime;

    use super::*;
    use adaptive_core::habits::HabitKind;
    use crate::{
        RawEventTick, RawFrameTick, RawFighterState, RawSemanticEvent,
        config::PluginConfig,
        coordinator::MatchPhase,
        hook_bridge::{
            GLOBAL_HOOK_BRIDGE_TEST_MUTEX, configure_global_hook_bridge,
            ingest_global_frame_with_runtime_suggestion,
        },
        hooks::{HookKind, HookProcessingMode},
    };

    #[test]
    fn apply_runtime_control_for_hook_frame_reports_passthrough_before_activation() {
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

        let mut target = InputSample {
            left_stick: StickPosition { x: -0.5, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let result = apply_runtime_control_for_hook_frame(&frame_source(1), &mut target)
            .expect("apply runtime control");

        assert_eq!(result.mode, HookControlMode::Passthrough);
        assert!(!result.override_applied());
        assert_eq!(result.action_id(), None);
        assert_eq!(result.phase(), None);
        assert_eq!(
            target,
            InputSample {
                left_stick: StickPosition { x: -0.5, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Shield],
                pressed_buttons: vec![DigitalButton::Jump],
            }
        );
    }

    #[test]
    fn apply_runtime_control_for_hook_frame_reports_override_when_command_activates() {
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
        let result =
            apply_runtime_control_for_hook_frame(&frame_source(available_at_frame), &mut target)
                .expect("apply runtime control");

        assert_eq!(result.mode, HookControlMode::OverrideApplied);
        assert!(result.override_applied());
        assert_eq!(result.action_id(), Some("frame_trap_jab"));
        assert_eq!(result.phase(), Some(RuntimeFrameInputPhase::Activation));
        assert_eq!(target.held_buttons, Vec::<DigitalButton>::new());
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn process_runtime_hook_frame_with_target_observes_select_action_without_mutating_target() {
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

        let mut target = InputSample {
            left_stick: StickPosition { x: -0.5, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let result =
            process_runtime_hook_frame_with_target(HookKind::SelectAction, &frame_source(1), &mut target)
                .expect("process hook frame");

        assert_eq!(result.kind, HookKind::SelectAction);
        assert_eq!(result.processing_mode, HookProcessingMode::ObserveFrame);
        assert!(result.observed_frame.is_some());
        assert!(result.control_result.is_none());
        assert!(!result.override_applied());
        assert_eq!(
            target,
            InputSample {
                left_stick: StickPosition { x: -0.5, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Shield],
                pressed_buttons: vec![DigitalButton::Jump],
            }
        );
    }

    #[test]
    fn process_runtime_hook_frame_with_target_applies_update_action_control() {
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
        let result = process_runtime_hook_frame_with_target(
            HookKind::UpdateAction,
            &frame_source(available_at_frame),
            &mut target,
        )
        .expect("process hook frame");

        assert_eq!(result.kind, HookKind::UpdateAction);
        assert_eq!(result.processing_mode, HookProcessingMode::ApplyRuntimeControl);
        assert!(result.observed_frame.is_none());
        assert!(result.control_result.is_some());
        assert!(result.override_applied());
        assert_eq!(result.action_id(), Some("frame_trap_jab"));
        assert_eq!(target.held_buttons, Vec::<DigitalButton>::new());
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn process_runtime_hook_frame_with_target_skips_lifecycle_only_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let mut target = InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::new(),
            pressed_buttons: Vec::new(),
        };
        let result =
            process_runtime_hook_frame_with_target(HookKind::Main, &frame_source(1), &mut target)
                .expect("process hook frame");

        assert_eq!(result.kind, HookKind::Main);
        assert_eq!(result.processing_mode, HookProcessingMode::LifecycleOnly);
        assert!(result.observed_frame.is_none());
        assert!(result.control_result.is_none());
        assert!(!result.override_applied());
        assert_eq!(result.action_id(), None);
    }

    #[test]
    fn process_runtime_hook_semantic_handles_update_interrupt() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let result = process_runtime_hook_semantic(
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
        .expect("process semantic hook");

        assert_eq!(result.kind, HookKind::UpdateInterrupt);
        assert_eq!(result.processing_mode, HookProcessingMode::ObserveSemantic);
        assert!(result.handled());
        assert!(matches!(
            result.events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::EventCaptured { learned: true }
            ]
        ));
    }

    #[test]
    fn process_runtime_hook_semantic_ignores_non_semantic_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let result = process_runtime_semantic_observation(
            HookKind::SelectAction,
            SemanticObservation {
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
        .expect("process semantic observation");

        assert_eq!(result.kind, HookKind::SelectAction);
        assert_eq!(result.processing_mode, HookProcessingMode::ObserveFrame);
        assert!(!result.handled());
        assert!(result.events.is_empty());
    }

    #[test]
    fn live_update_action_slot_contract_helper_respects_expected_slot() {
        assert!(live_update_action_slot_contract_satisfied_for_expected_slot(
            &OpponentIdentity {
                slot: PlayerSlot::P1,
                tag: Some("Player".to_string()),
                character: Some("Diddy Kong".to_string()),
            },
            Some(PlayerSlot::P1),
        ));
        assert!(!live_update_action_slot_contract_satisfied_for_expected_slot(
            &OpponentIdentity {
                slot: PlayerSlot::P2,
                tag: Some("CPU".to_string()),
                character: Some("Cloud".to_string()),
            },
            Some(PlayerSlot::P1),
        ));
        assert!(live_update_action_slot_contract_satisfied_for_expected_slot(
            &OpponentIdentity {
                slot: PlayerSlot::P2,
                tag: None,
                character: None,
            },
            None,
        ));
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
