use thiserror::Error;

use crate::{
    control::{
        RuntimeAppliedControlState, RuntimeAppliedHookFrameOutput, RuntimeAppliedInputSample, RuntimeControlDispatch,
        RuntimeControlIntent, RuntimeControlState, RuntimeFrameInputOverride,
        RuntimeHookApplicationState, RuntimeHookFrameOutput, RuntimeHookInputDecision, RuntimeHookInputFieldPatch, RuntimeHookInputOverridePacket,
        RuntimeInputRecipe,
        RuntimeResolvedInputPlan,
    },
    coordinator::CoordinatorEvent,
    extractor::{
        FrameStateView, SemanticStateView, extract_match_observation,
        extract_semantic_observation,
    },
    hook_bridge::{
        HookFrameAppliedResult, HookFrameIngestResult, ingest_global_match_observation_and_apply_to_target,
        ingest_global_match_observation_with_runtime_suggestion,
        ingest_global_semantic_observation,
    },
    plugin::PluginError,
    session::{RuntimeActionCommand, RuntimeActionSuggestion},
};

#[derive(Debug, Error)]
pub enum DriverError<SourceError> {
    #[error("source error: {0}")]
    Source(SourceError),
    #[error("plugin error: {0}")]
    Plugin(#[from] PluginError),
}

pub trait LiveStateReader {
    type Error;
    type FrameView: FrameStateView;
    type SemanticView: SemanticStateView;

    fn read_frame(&mut self) -> Result<Option<Self::FrameView>, Self::Error>;
    fn read_semantic_events(&mut self) -> Result<Vec<Self::SemanticView>, Self::Error>;
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DriverTickSummary {
    pub frame_events: Vec<CoordinatorEvent>,
    pub semantic_events: Vec<CoordinatorEvent>,
    pub runtime_suggestion: Option<RuntimeActionSuggestion>,
    pub runtime_command: Option<RuntimeActionCommand>,
    pub runtime_active_command: Option<RuntimeActionCommand>,
    pub runtime_control_intent: Option<RuntimeControlIntent>,
    pub runtime_control_dispatch: Option<RuntimeControlDispatch>,
    pub runtime_input_recipe: Option<RuntimeInputRecipe>,
    pub runtime_resolved_input_plan: Option<RuntimeResolvedInputPlan>,
    pub runtime_frame_input_override: Option<RuntimeFrameInputOverride>,
    pub runtime_applied_input_sample: Option<RuntimeAppliedInputSample>,
    pub runtime_applied_control_state: Option<RuntimeAppliedControlState>,
    pub runtime_applied_hook_frame_output: Option<RuntimeAppliedHookFrameOutput>,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
    pub runtime_hook_application_state: Option<RuntimeHookApplicationState>,
    pub runtime_hook_input_decision: Option<RuntimeHookInputDecision>,
    pub runtime_hook_input_field_patch: Option<RuntimeHookInputFieldPatch>,
    pub runtime_hook_input_override_packet: Option<RuntimeHookInputOverridePacket>,
    pub runtime_hook_frame_output: Option<RuntimeHookFrameOutput>,
    pub runtime_control_state: Option<RuntimeControlState>,
}

pub struct LiveBridgeDriver<R> {
    reader: R,
}

impl<R> LiveBridgeDriver<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }

    pub fn reader(&self) -> &R {
        &self.reader
    }

    pub fn reader_mut(&mut self) -> &mut R {
        &mut self.reader
    }
}

impl<R> LiveBridgeDriver<R>
where
    R: LiveStateReader,
{
    pub fn poll_once(&mut self) -> Result<DriverTickSummary, DriverError<R::Error>> {
        let frame = self.poll_frame()?;
        let semantic_events = self.poll_semantic_events()?;
        Ok(Self::summary_from_frame_result(frame, None, semantic_events))
    }

    pub fn poll_once_and_apply_to_target<T>(
        &mut self,
        target: &mut T,
    ) -> Result<DriverTickSummary, DriverError<R::Error>>
    where
        T: crate::control::RuntimeHookInputBuffer,
    {
        let frame = self.poll_frame_and_apply_to_target(target)?;
        let semantic_events = self.poll_semantic_events()?;
        let applied_runtime_hook_application_state = frame
            .as_ref()
            .and_then(|result| result.applied_runtime_hook_application_state.clone());
        Ok(Self::summary_from_frame_result(
            frame.map(|result| result.ingest_result),
            applied_runtime_hook_application_state,
            semantic_events,
        ))
    }

    fn summary_from_frame_result(
        frame: Option<HookFrameIngestResult>,
        applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
        semantic_events: Vec<CoordinatorEvent>,
    ) -> DriverTickSummary {
        let runtime_suggestion = frame
            .as_ref()
            .and_then(|result| result.runtime_suggestion.clone());
        let runtime_command = frame
            .as_ref()
            .and_then(|result| result.runtime_command.clone());
        let runtime_active_command = frame
            .as_ref()
            .and_then(|result| result.runtime_active_command.clone());
        let runtime_control_intent = frame
            .as_ref()
            .and_then(|result| result.runtime_control_intent.clone());
        let runtime_control_dispatch = frame
            .as_ref()
            .and_then(|result| result.runtime_control_dispatch.clone());
        let runtime_input_recipe = frame
            .as_ref()
            .and_then(|result| result.runtime_input_recipe.clone());
        let runtime_resolved_input_plan = frame
            .as_ref()
            .and_then(|result| result.runtime_resolved_input_plan.clone());
        let runtime_frame_input_override = frame
            .as_ref()
            .and_then(|result| result.runtime_frame_input_override.clone());
        let runtime_applied_input_sample = frame
            .as_ref()
            .and_then(|result| result.runtime_applied_input_sample.clone());
        let runtime_applied_control_state = frame
            .as_ref()
            .and_then(|result| result.runtime_applied_control_state.clone());
        let runtime_applied_hook_frame_output = frame
            .as_ref()
            .and_then(|result| result.runtime_applied_hook_frame_output.clone());
        let runtime_hook_application_state = frame
            .as_ref()
            .and_then(|result| result.runtime_hook_application_state.clone());
        let runtime_hook_input_decision = frame
            .as_ref()
            .and_then(|result| result.runtime_hook_input_decision.clone());
        let runtime_hook_input_field_patch = frame
            .as_ref()
            .and_then(|result| result.runtime_hook_input_field_patch.clone());
        let runtime_hook_input_override_packet = frame
            .as_ref()
            .and_then(|result| result.runtime_hook_input_override_packet.clone());
        let runtime_hook_frame_output = frame
            .as_ref()
            .and_then(|result| result.runtime_hook_frame_output.clone());
        let runtime_control_state = frame
            .as_ref()
            .and_then(|result| result.runtime_control_state.clone());

        DriverTickSummary {
            frame_events: frame
                .as_ref()
                .map(|result| result.events.clone())
                .unwrap_or_default(),
            semantic_events,
            runtime_suggestion,
            runtime_command,
            runtime_active_command,
            runtime_control_intent,
            runtime_control_dispatch,
            runtime_input_recipe,
            runtime_resolved_input_plan,
            runtime_frame_input_override,
            runtime_applied_input_sample,
            runtime_applied_control_state,
            runtime_applied_hook_frame_output,
            applied_runtime_hook_application_state,
            runtime_hook_application_state,
            runtime_hook_input_decision,
            runtime_hook_input_field_patch,
            runtime_hook_input_override_packet,
            runtime_hook_frame_output,
            runtime_control_state,
        }
    }

    pub fn poll_frame(
        &mut self,
    ) -> Result<Option<HookFrameIngestResult>, DriverError<R::Error>> {
        let Some(frame) = self.reader.read_frame().map_err(DriverError::Source)? else {
            return Ok(None);
        };

        let observation = extract_match_observation(&frame);
        Ok(Some(ingest_global_match_observation_with_runtime_suggestion(
            observation,
        )?))
    }

    pub fn poll_frame_and_apply_to_target<T>(
        &mut self,
        target: &mut T,
    ) -> Result<Option<HookFrameAppliedResult>, DriverError<R::Error>>
    where
        T: crate::control::RuntimeHookInputBuffer,
    {
        let Some(frame) = self.reader.read_frame().map_err(DriverError::Source)? else {
            return Ok(None);
        };

        let observation = extract_match_observation(&frame);
        Ok(Some(ingest_global_match_observation_and_apply_to_target(
            observation,
            target,
        )?))
    }

    pub fn poll_semantic_events(&mut self) -> Result<Vec<CoordinatorEvent>, DriverError<R::Error>> {
        let semantic_views = self
            .reader
            .read_semantic_events()
            .map_err(DriverError::Source)?;
        let mut events = Vec::new();

        for semantic in semantic_views {
            events.extend(ingest_global_semantic_observation(
                extract_semantic_observation(&semantic),
            )?);
        }

        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        habits::HabitKind,
        identity::PlayerSlot,
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{CombatantId, FacingDirection, Situation, StageRegion},
    };
    use time::{OffsetDateTime, macros::datetime};

    use super::*;
    use crate::{
        config::PluginConfig,
        coordinator::MatchPhase,
        extractor::{FighterStateSample, ObservationContextView, SemanticEventSample},
        hook_bridge::{GLOBAL_HOOK_BRIDGE_TEST_MUTEX, configure_global_hook_bridge},
        RawSemanticEvent,
    };

    #[test]
    fn live_bridge_driver_polls_frame_and_semantic_sources() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: adaptive_core::identity::ProfileKeyMode::TagAndCharacter,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        })
        .expect("configure bridge");

        let mut driver = LiveBridgeDriver::new(MockReader {
            next_frame: Some(MockFrameView {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield"),
                ai_character: Some("Captain Falcon"),
                opponent_slot: PlayerSlot::P2,
                opponent_tag: Some("Partner"),
                opponent_character: Some("Mario"),
                frame_index: 1,
                match_time_ms: 16,
            }),
            semantic_events: vec![MockSemanticView {
                phase: MatchPhase::InGame,
                stage: Some("battlefield"),
                ai_character: Some("Captain Falcon"),
                opponent_slot: PlayerSlot::P2,
                opponent_tag: Some("Partner"),
                opponent_character: Some("Mario"),
                event: SemanticEventSample {
                    frame_index: 2,
                    observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                    subject: CombatantId::Opponent,
                    event: RawSemanticEvent::HabitObservation {
                        habit: HabitKind::LandingShieldRate,
                        occurred: true,
                    },
                },
            }],
        });

        let summary = driver.poll_once().expect("poll");

        assert!(matches!(
            summary.frame_events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 }
            ]
        ));
        assert!(matches!(
            summary.semantic_events.as_slice(),
            [CoordinatorEvent::EventCaptured { learned: true }]
        ));
        assert_eq!(
            summary.runtime_suggestion.as_ref().map(|suggestion| suggestion.state),
            Some(crate::session::RuntimeSuggestionState::DroppedLowConfidence)
        );
        assert!(summary.runtime_command.is_none());
        assert!(summary.runtime_active_command.is_none());
        assert!(summary.runtime_control_intent.is_none());
        assert!(summary.runtime_control_dispatch.is_none());
        assert!(summary.runtime_input_recipe.is_none());
        assert!(summary.runtime_resolved_input_plan.is_none());
        assert!(summary.runtime_applied_input_sample.is_none());
        assert!(summary.runtime_applied_control_state.is_none());
        assert_eq!(
            summary
                .runtime_hook_input_decision
                .as_ref()
                .map(|decision| decision.override_applied),
            Some(false)
        );
        assert_eq!(
            summary
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.override_applied),
            Some(false)
        );
        assert_eq!(
            summary
                .runtime_hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_override_packet.override_applied),
            Some(false)
        );
        assert!(summary.runtime_control_state.is_none());
    }

    #[test]
    fn live_bridge_driver_handles_empty_frame_tick() {
        let mut driver = LiveBridgeDriver::new(MockReader {
            next_frame: None,
            semantic_events: Vec::new(),
        });

        let frame = driver.poll_frame().expect("poll frame");
        let semantic = driver.poll_semantic_events().expect("semantic");

        assert!(frame.is_none());
        assert!(semantic.is_empty());
    }

    #[test]
    fn live_bridge_driver_surfaces_runtime_suggestion_in_manifest_generated_mode() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut driver = LiveBridgeDriver::new(MockReader {
            next_frame: Some(MockFrameView {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield"),
                ai_character: Some("Captain Falcon"),
                opponent_slot: PlayerSlot::P2,
                opponent_tag: Some("Partner"),
                opponent_character: Some("Mario"),
                frame_index: 1,
                match_time_ms: 16,
            }),
            semantic_events: Vec::new(),
        });

        let summary = driver.poll_once().expect("poll");

        assert!(matches!(
            summary.frame_events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 },
                CoordinatorEvent::RuntimeDecisionSelected { action_id, .. }
            ] if action_id == "frame_trap_jab"
        ));
        assert_eq!(
            summary
                .runtime_suggestion
                .as_ref()
                .and_then(|suggestion| suggestion.action_id.as_deref()),
            Some("frame_trap_jab")
        );
        assert!(summary.runtime_command.is_none());
        assert!(summary.runtime_active_command.is_none());
        assert!(summary.runtime_control_intent.is_none());
        assert!(summary.runtime_control_dispatch.is_none());
        assert!(summary.runtime_input_recipe.is_none());
        assert!(summary.runtime_resolved_input_plan.is_none());
        assert!(summary.runtime_applied_input_sample.is_none());
        assert!(summary.runtime_applied_control_state.is_none());
        assert_eq!(
            summary
                .runtime_hook_input_decision
                .as_ref()
                .map(|decision| decision.override_applied),
            Some(false)
        );
        assert_eq!(
            summary
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.override_applied),
            Some(false)
        );
        assert_eq!(
            summary
                .runtime_hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_override_packet.override_applied),
            Some(false)
        );
        assert!(summary.runtime_control_state.is_none());
    }

    #[test]
    fn live_bridge_driver_surfaces_runtime_command_when_suggestion_becomes_active() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut driver = LiveBridgeDriver::new(MockReader {
            next_frame: Some(MockFrameView {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield"),
                ai_character: Some("Captain Falcon"),
                opponent_slot: PlayerSlot::P2,
                opponent_tag: Some("Partner"),
                opponent_character: Some("Mario"),
                frame_index: 1,
                match_time_ms: 16,
            }),
            semantic_events: Vec::new(),
        });

        let first = driver.poll_once().expect("first poll");
        let available_at_frame = first
            .runtime_suggestion
            .as_ref()
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("scheduled runtime suggestion");
        assert!(first.runtime_command.is_none());

        driver.reader_mut().next_frame = Some(MockFrameView {
            observed_at: datetime!(2026-03-06 00:00:01.000 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield"),
            ai_character: Some("Captain Falcon"),
            opponent_slot: PlayerSlot::P2,
            opponent_tag: Some("Partner"),
            opponent_character: Some("Mario"),
            frame_index: available_at_frame,
            match_time_ms: available_at_frame * 16,
        });

        let second = driver.poll_once().expect("second poll");
        assert_eq!(
            second
                .runtime_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_active_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_control_intent
                .as_ref()
                .map(|intent| intent.profile),
            Some(crate::control::RuntimeControlProfile::ReactivePressure)
        );
        assert_eq!(
            second
                .runtime_control_dispatch
                .as_ref()
                .map(|dispatch| dispatch.remaining_active_frames),
            second
                .runtime_command
                .as_ref()
                .map(|command| command.committed_until_frame.saturating_sub(command.available_at_frame))
        );
        assert_eq!(
            second
                .runtime_input_recipe
                .as_ref()
                .map(|recipe| recipe.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
        assert_eq!(
            second
                .runtime_resolved_input_plan
                .as_ref()
                .map(|plan| plan.input.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
        assert_eq!(
            second
                .runtime_resolved_input_plan
                .as_ref()
                .map(|plan| plan.facing),
            Some(FacingDirection::Right)
        );
        assert_eq!(
            second
                .runtime_resolved_input_plan
                .as_ref()
                .map(|plan| plan.input.left_stick.x),
            Some(0.0)
        );
        assert_eq!(
            second
                .runtime_frame_input_override
                .as_ref()
                .map(|plan| plan.phase),
            Some(crate::control::RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            second
                .runtime_frame_input_override
                .as_ref()
                .map(|plan| plan.input.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
        assert_eq!(
            second
                .runtime_applied_input_sample
                .as_ref()
                .map(|sample| sample.phase),
            Some(crate::control::RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            second
                .runtime_applied_input_sample
                .as_ref()
                .map(|sample| sample.effective_input.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
        assert_eq!(
            second
                .runtime_applied_control_state
                .as_ref()
                .map(|state| state.applied_input_sample.phase),
            Some(crate::control::RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            second
                .runtime_applied_control_state
                .as_ref()
                .and_then(|state| state.control_state.claimed_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_hook_input_decision
                .as_ref()
                .map(|decision| decision.override_applied),
            Some(true)
        );
        assert_eq!(
            second
                .runtime_hook_input_decision
                .as_ref()
                .and_then(|decision| decision.action_id.as_deref()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.override_applied),
            Some(true)
        );
        assert_eq!(
            second
                .runtime_hook_frame_output
                .as_ref()
                .and_then(|output| output.control_state.as_ref())
                .and_then(|state| state.claimed_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_hook_input_override_packet
                .as_ref()
                .and_then(|packet| packet.action_id.as_deref()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.input_to_apply.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
        assert_eq!(
            second
                .runtime_control_state
                .as_ref()
                .and_then(|state| state.active_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .runtime_control_state
                .as_ref()
                .and_then(|state| state.claimed_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );

        driver.reader_mut().next_frame = Some(MockFrameView {
            observed_at: datetime!(2026-03-06 00:00:01.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield"),
            ai_character: Some("Captain Falcon"),
            opponent_slot: PlayerSlot::P2,
            opponent_tag: Some("Partner"),
            opponent_character: Some("Mario"),
            frame_index: available_at_frame + 1,
            match_time_ms: (available_at_frame + 1) * 16,
        });

        let third = driver.poll_once().expect("third poll");
        assert_eq!(
            third
                .runtime_frame_input_override
                .as_ref()
                .map(|plan| plan.phase),
            Some(crate::control::RuntimeFrameInputPhase::Sustain)
        );
        assert_eq!(
            third
                .runtime_frame_input_override
                .as_ref()
                .map(|plan| plan.input.pressed_buttons.clone()),
            Some(Vec::new())
        );
        assert_eq!(
            third
                .runtime_applied_input_sample
                .as_ref()
                .map(|sample| sample.phase),
            Some(crate::control::RuntimeFrameInputPhase::Sustain)
        );
        assert_eq!(
            third
                .runtime_applied_input_sample
                .as_ref()
                .map(|sample| sample.effective_input.pressed_buttons.clone()),
            Some(Vec::new())
        );
        assert_eq!(
            third
                .runtime_applied_control_state
                .as_ref()
                .map(|state| state.applied_input_sample.phase),
            Some(crate::control::RuntimeFrameInputPhase::Sustain)
        );
        assert_eq!(
            third
                .runtime_hook_input_decision
                .as_ref()
                .map(|decision| decision.phase),
            Some(Some(crate::control::RuntimeFrameInputPhase::Sustain))
        );
        assert_eq!(
            third
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.phase),
            Some(Some(crate::control::RuntimeFrameInputPhase::Sustain))
        );
        assert_eq!(
            third
                .runtime_hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_decision.phase),
            Some(Some(crate::control::RuntimeFrameInputPhase::Sustain))
        );
        assert_eq!(
            third
                .runtime_hook_input_override_packet
                .as_ref()
                .map(|packet| packet.input_to_apply.pressed_buttons.clone()),
            Some(Vec::new())
        );
    }

    #[test]
    fn live_bridge_driver_can_apply_runtime_hook_output_to_target_buffer() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut driver = LiveBridgeDriver::new(MockReader {
            next_frame: Some(MockFrameView {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield"),
                ai_character: Some("Captain Falcon"),
                opponent_slot: PlayerSlot::P2,
                opponent_tag: Some("Partner"),
                opponent_character: Some("Mario"),
                frame_index: 1,
                match_time_ms: 16,
            }),
            semantic_events: Vec::new(),
        });

        let first = driver.poll_once().expect("first poll");
        let available_at_frame = first
            .runtime_suggestion
            .as_ref()
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("scheduled runtime suggestion");

        driver.reader_mut().next_frame = Some(MockFrameView {
            observed_at: datetime!(2026-03-06 00:00:01.000 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield"),
            ai_character: Some("Captain Falcon"),
            opponent_slot: PlayerSlot::P2,
            opponent_tag: Some("Partner"),
            opponent_character: Some("Mario"),
            frame_index: available_at_frame,
            match_time_ms: available_at_frame * 16,
        });

        let mut target = adaptive_core::telemetry::InputSample {
            left_stick: adaptive_core::telemetry::StickPosition { x: -0.35, y: 0.0 },
            c_stick: None,
            held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
            pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
        };

        let second = driver
            .poll_once_and_apply_to_target(&mut target)
            .expect("second poll");

        assert_eq!(
            second
                .runtime_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .applied_runtime_hook_application_state
                .as_ref()
                .and_then(|state| state.applied_output.frame_output.hook_input_decision.action_id.as_deref()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .applied_runtime_hook_application_state
                .as_ref()
                .and_then(|state| state.applied_output.frame_output.hook_input_decision.phase),
            Some(crate::control::RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            second
                .applied_runtime_hook_application_state
                .as_ref()
                .map(|state| state.applied_output.override_applied),
            Some(true)
        );
        assert!(target.held_buttons.is_empty());
        assert_eq!(
            target.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    struct MockReader {
        next_frame: Option<MockFrameView>,
        semantic_events: Vec<MockSemanticView>,
    }

    impl LiveStateReader for MockReader {
        type Error = &'static str;
        type FrameView = MockFrameView;
        type SemanticView = MockSemanticView;

        fn read_frame(&mut self) -> Result<Option<Self::FrameView>, Self::Error> {
            Ok(self.next_frame.take())
        }

        fn read_semantic_events(&mut self) -> Result<Vec<Self::SemanticView>, Self::Error> {
            Ok(std::mem::take(&mut self.semantic_events))
        }
    }

    struct MockFrameView {
        observed_at: OffsetDateTime,
        phase: MatchPhase,
        stage: Option<&'static str>,
        ai_character: Option<&'static str>,
        opponent_slot: PlayerSlot,
        opponent_tag: Option<&'static str>,
        opponent_character: Option<&'static str>,
        frame_index: u64,
        match_time_ms: u64,
    }

    impl ObservationContextView for MockFrameView {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<&str> {
            self.stage
        }

        fn ai_character(&self) -> Option<&str> {
            self.ai_character
        }

        fn opponent_slot(&self) -> PlayerSlot {
            self.opponent_slot
        }

        fn opponent_tag(&self) -> Option<&str> {
            self.opponent_tag
        }

        fn opponent_character(&self) -> Option<&str> {
            self.opponent_character
        }
    }

    impl FrameStateView for MockFrameView {
        fn observed_at(&self) -> OffsetDateTime {
            self.observed_at
        }

        fn frame_index(&self) -> u64 {
            self.frame_index
        }

        fn match_time_ms(&self) -> u64 {
            self.match_time_ms
        }

        fn adaptive_ai_state(&self) -> FighterStateSample {
            fighter("Captain Falcon", 10.0, 0.0)
        }

        fn opponent_state(&self) -> FighterStateSample {
            fighter("Mario", 5.0, 15.0)
        }

        fn ai_decision(&self) -> Option<adaptive_core::telemetry::AiDecision> {
            None
        }
    }

    struct MockSemanticView {
        phase: MatchPhase,
        stage: Option<&'static str>,
        ai_character: Option<&'static str>,
        opponent_slot: PlayerSlot,
        opponent_tag: Option<&'static str>,
        opponent_character: Option<&'static str>,
        event: SemanticEventSample,
    }

    impl ObservationContextView for MockSemanticView {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<&str> {
            self.stage
        }

        fn ai_character(&self) -> Option<&str> {
            self.ai_character
        }

        fn opponent_slot(&self) -> PlayerSlot {
            self.opponent_slot
        }

        fn opponent_tag(&self) -> Option<&str> {
            self.opponent_tag
        }

        fn opponent_character(&self) -> Option<&str> {
            self.opponent_character
        }
    }

    impl SemanticStateView for MockSemanticView {
        fn semantic_event(&self) -> SemanticEventSample {
            self.event.clone()
        }
    }

    fn fighter(character: &str, position_x: f32, percent: f32) -> FighterStateSample {
        FighterStateSample {
            character: Some(character.to_string()),
            position_x,
            position_y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            percent,
            stock_count: 3,
            action: "idle".to_string(),
            situation: Situation::Grounded,
            hitstun_frames: None,
            shieldstun_frames: None,
            invulnerable: false,
            stage_region: StageRegion::Center,
            facing: FacingDirection::Right,
            input: Some(adaptive_core::telemetry::InputSample {
                left_stick: adaptive_core::telemetry::StickPosition { x: 0.0, y: 0.0 },
                c_stick: None,
                held_buttons: Vec::new(),
                pressed_buttons: Vec::new(),
            }),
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
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                }],
            }],
            live_watch_regions: vec![],
        }
    }
}
