use adaptive_core::telemetry::MatchMetadata;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{
    config::{PluginConfig, RuntimeCandidateSourceMode},
    plugin::{AdaptiveAiPlugin, PluginError},
    RawEventTick, RawFrameTick,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchPhase {
    Menu,
    Loading,
    InGame,
    Results,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchContext {
    pub phase: MatchPhase,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_character: Option<String>,
    pub opponent_key: String,
}

impl MatchContext {
    pub fn from_config(
        config: &PluginConfig,
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: &adaptive_core::identity::OpponentIdentity,
    ) -> Self {
        Self {
            phase,
            stage,
            ai_character,
            opponent_character: opponent_identity.character.clone(),
            opponent_key: config.resolve_opponent_key(opponent_identity),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ObservedFrame {
    pub observed_at: OffsetDateTime,
    pub context: MatchContext,
    pub tick: RawFrameTick,
}

#[derive(Clone, Debug)]
pub struct ObservedEvent {
    pub context: MatchContext,
    pub tick: RawEventTick,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CoordinatorEvent {
    MatchStarted { match_id: String },
    FrameCaptured { updates: usize },
    RuntimeDecisionSelected {
        action_id: String,
        available_at_frame: u64,
        source_mode: RuntimeCandidateSourceMode,
    },
    RuntimeCommandReady {
        action_id: String,
        available_at_frame: u64,
        committed_until_frame: u64,
        source_mode: RuntimeCandidateSourceMode,
    },
    EventCaptured { learned: bool },
    MatchEnded {
        match_id: String,
        habit_updates: usize,
    },
}

/// Minimum number of InGame frames that must be captured in a session before a
/// non-InGame observation can trigger `end_match()`.  This prevents the
/// Loading↔InGame boundary oscillation from creating thousands of empty sessions
/// during the brief transition period when `frame_index` flickers between 0 and
/// a small positive value.
const MIN_FRAMES_BEFORE_END_MATCH: u64 = 30;

pub struct TelemetryCoordinator {
    plugin: AdaptiveAiPlugin,
    match_counter: u64,
    session_frame_count: u64,
}

impl TelemetryCoordinator {
    pub fn new(plugin: AdaptiveAiPlugin) -> Self {
        Self {
            plugin,
            match_counter: 0,
            session_frame_count: 0,
        }
    }

    pub fn plugin(&self) -> &AdaptiveAiPlugin {
        &self.plugin
    }

    pub fn plugin_mut(&mut self) -> &mut AdaptiveAiPlugin {
        &mut self.plugin
    }

    pub fn ingest_frame(
        &mut self,
        frame: ObservedFrame,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        if !self.plugin.config().auto_capture_enabled {
            return Ok(Vec::new());
        }

        let ObservedFrame {
            observed_at,
            context,
            tick,
        } = frame;
        let mut events = Vec::new();

        match context.phase {
            MatchPhase::InGame => {
                crate::skyline_stub::append_live_update_action_frame_trace(
                    tick.frame_index,
                    "coordinator: ingest_frame entered InGame branch",
                );
                if !self.plugin.has_active_session() {
                    if self.plugin.config().diagnostic.skip_start_match {
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            tick.frame_index,
                            "coordinator: diagnostic skip before start_match",
                        );
                        return Ok(events);
                    }
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        tick.frame_index,
                        "coordinator: before start_match",
                    );
                    let metadata = self.metadata_from_context(&context, observed_at);
                    let match_id = metadata.match_id.clone();
                    self.plugin.start_match(metadata)?;
                    self.session_frame_count = 0;
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        tick.frame_index,
                        "coordinator: after start_match",
                    );
                    events.push(CoordinatorEvent::MatchStarted { match_id });
                }

                if self.plugin.config().diagnostic.skip_capture_frame {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        tick.frame_index,
                        "coordinator: diagnostic skip after start_match before capture_frame",
                    );
                    return Ok(events);
                }

                let frame_index = tick.frame_index;
                let has_embedded_decision = tick.ai_decision.is_some();
                crate::skyline_stub::append_live_update_action_frame_trace(
                    frame_index,
                    "coordinator: before capture_frame",
                );
                let updates = self.plugin.capture_frame(tick, observed_at)?;
                self.session_frame_count += 1;
                crate::skyline_stub::append_live_update_action_frame_trace(
                    frame_index,
                    &format!("coordinator: after capture_frame updates={updates}"),
                );
                events.push(CoordinatorEvent::FrameCaptured { updates });
                if self.plugin.config().diagnostic.skip_post_capture_runtime_flow {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "coordinator: diagnostic skip after capture_frame before runtime flow",
                    );
                    return Ok(events);
                }
                crate::skyline_stub::append_live_update_action_frame_trace(
                    frame_index,
                    "coordinator: before initial maybe_claim_runtime_command",
                );
                if let Some(command_event) = self.maybe_claim_runtime_command(frame_index)? {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "coordinator: initial maybe_claim_runtime_command produced event",
                    );
                    events.push(command_event);
                }
                if !has_embedded_decision {
                    if !self.plugin.config().diagnostic.skip_runtime_decision_selection {
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            "coordinator: before maybe_select_runtime_decision",
                        );
                        if let Some(decision_event) =
                            self.maybe_select_runtime_decision(frame_index)?
                        {
                            crate::skyline_stub::append_live_update_action_frame_trace(
                                frame_index,
                                "coordinator: maybe_select_runtime_decision produced event",
                            );
                            events.push(decision_event);
                        }
                        crate::skyline_stub::append_live_update_action_frame_trace(
                            frame_index,
                            "coordinator: before final maybe_claim_runtime_command",
                        );
                        if let Some(command_event) = self.maybe_claim_runtime_command(frame_index)? {
                            crate::skyline_stub::append_live_update_action_frame_trace(
                                frame_index,
                                "coordinator: final maybe_claim_runtime_command produced event",
                            );
                            events.push(command_event);
                        }
                    }
                }
                crate::skyline_stub::append_live_update_action_frame_trace(
                    frame_index,
                    &format!("coordinator: ingest_frame complete events={}", events.len()),
                );
            }
            MatchPhase::Results | MatchPhase::Menu => {
                if self.plugin.has_active_session() {
                    let summary = self.plugin.end_match()?;
                    self.session_frame_count = 0;
                    events.push(CoordinatorEvent::MatchEnded {
                        match_id: summary.match_id,
                        habit_updates: summary.habit_updates,
                    });
                }
            }
            MatchPhase::Loading => {
                // Only end a session on Loading if enough frames have been
                // captured — this prevents the Loading↔InGame oscillation
                // during match transitions from creating thousands of empty
                // sessions.
                if self.plugin.has_active_session()
                    && self.session_frame_count >= MIN_FRAMES_BEFORE_END_MATCH
                {
                    let summary = self.plugin.end_match()?;
                    self.session_frame_count = 0;
                    events.push(CoordinatorEvent::MatchEnded {
                        match_id: summary.match_id,
                        habit_updates: summary.habit_updates,
                    });
                }
            }
        }

        Ok(events)
    }

    pub fn ingest_event(
        &mut self,
        event: ObservedEvent,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        if !self.plugin.config().auto_capture_enabled {
            return Ok(Vec::new());
        }

        let mut events = Vec::new();

        if event.context.phase != MatchPhase::InGame {
            let should_end = self.plugin.has_active_session()
                && (event.context.phase != MatchPhase::Loading
                    || self.session_frame_count >= MIN_FRAMES_BEFORE_END_MATCH);
            if should_end {
                let summary = self.plugin.end_match()?;
                self.session_frame_count = 0;
                events.push(CoordinatorEvent::MatchEnded {
                    match_id: summary.match_id,
                    habit_updates: summary.habit_updates,
                });
            }

            return Ok(events);
        }

        if !self.plugin.has_active_session() {
            let metadata = self.metadata_from_context(&event.context, event.tick.observed_at);
            let match_id = metadata.match_id.clone();
            self.plugin.start_match(metadata)?;
            self.session_frame_count = 0;
            events.push(CoordinatorEvent::MatchStarted { match_id });
        }

        let learned = self.plugin.capture_event(event.tick)?;
        events.push(CoordinatorEvent::EventCaptured { learned });
        Ok(events)
    }

    fn metadata_from_context(
        &mut self,
        context: &MatchContext,
        observed_at: OffsetDateTime,
    ) -> MatchMetadata {
        self.match_counter += 1;

        MatchMetadata {
            session_id: format!("session-{}", observed_at.unix_timestamp_nanos()),
            match_id: format!("match-{:06}", self.match_counter),
            started_at: observed_at,
            stage: context.stage.clone(),
            ai_character: context.ai_character.clone(),
            opponent_character: context.opponent_character.clone(),
            opponent_key: context.opponent_key.clone(),
        }
    }

    fn maybe_select_runtime_decision(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<CoordinatorEvent>, PluginError> {
        let source_mode = self.plugin.effective_runtime_candidate_source_mode();
        let decision = self.plugin.select_runtime_action(frame_index, &[])?;
        Ok(runtime_decision_event(source_mode, &decision))
    }

    fn maybe_claim_runtime_command(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<CoordinatorEvent>, PluginError> {
        Ok(self
            .plugin
            .claim_runtime_action_command(frame_index)?
            .map(|command| CoordinatorEvent::RuntimeCommandReady {
                action_id: command.action_id,
                available_at_frame: command.available_at_frame,
                committed_until_frame: command.committed_until_frame,
                source_mode: command.source_mode,
            }))
    }
}

fn runtime_decision_event(
    source_mode: RuntimeCandidateSourceMode,
    decision: &adaptive_core::policy::PolicyDecision,
) -> Option<CoordinatorEvent> {
    let adaptive_core::realism::SchedulingOutcome::Scheduled(scheduled) = &decision.scheduling else {
        return None;
    };

    Some(CoordinatorEvent::RuntimeDecisionSelected {
        action_id: scheduled.action_id.clone(),
        available_at_frame: scheduled.available_at_frame,
        source_mode,
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use adaptive_core::{
        identity::{OpponentIdentity, PlayerSlot, ProfileKeyMode},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{CombatantId, FacingDirection, Situation, StageRegion},
    };
    use time::macros::datetime;

    use super::*;
    use crate::{RawFighterState, RawSemanticEvent};

    #[test]
    fn coordinator_auto_starts_and_finishes_match_from_phase_changes() {
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin = AdaptiveAiPlugin::new(temp.path());
        let mut coordinator = TelemetryCoordinator::new(plugin);

        let warmup = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::Menu,
                1,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.016 UTC),
            ))
            .expect("menu frame");
        let start = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                2,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.032 UTC),
            ))
            .expect("start frame");
        let learned = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                3,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                datetime!(2026-03-06 00:00:00.048 UTC),
            ))
            .expect("learn frame");
        let finish = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::Results,
                4,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.064 UTC),
            ))
            .expect("results frame");

        assert!(warmup.is_empty());
        assert!(matches!(
            start.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 }
            ]
        ));
        assert!(matches!(
            learned.as_slice(),
            [CoordinatorEvent::FrameCaptured { updates: 1 }]
        ));
        assert!(matches!(
            finish.as_slice(),
            [CoordinatorEvent::MatchEnded {
                habit_updates: 1,
                ..
            }]
        ));

        let profile_path = coordinator
            .plugin()
            .data_root()
            .join("profiles")
            .join("player1_default.json");
        let profile = fs::read_to_string(profile_path).expect("profile");
        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn coordinator_can_start_from_explicit_event_when_match_is_active() {
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin = AdaptiveAiPlugin::new(temp.path());
        let mut coordinator = TelemetryCoordinator::new(plugin);
        let events = coordinator
            .ingest_event(ObservedEvent {
                context: context(MatchPhase::InGame),
                tick: crate::RawEventTick {
                    frame_index: 10,
                    observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                    subject: CombatantId::Opponent,
                    event: RawSemanticEvent::HabitObservation {
                        habit: adaptive_core::habits::HabitKind::LandingShieldRate,
                        occurred: true,
                    },
                },
            })
            .expect("event");

        assert!(matches!(
            events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::EventCaptured { learned: true }
            ]
        ));
    }

    #[test]
    fn coordinator_respects_auto_capture_disable_flag() {
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin = AdaptiveAiPlugin::from_config(crate::config::PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: false,
            write_frame_telemetry: true,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        });
        let mut coordinator = TelemetryCoordinator::new(plugin);

        let events = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                1,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.016 UTC),
            ))
            .expect("ingest frame");

        assert!(events.is_empty());
        assert!(!coordinator.plugin().has_active_session());
    }

    #[test]
    fn coordinator_auto_selects_runtime_action_when_manifest_generated_mode_is_active() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = crate::config::PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        let plugin = AdaptiveAiPlugin::from_config(config);
        let mut coordinator = TelemetryCoordinator::new(plugin);

        let events = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                1,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.016 UTC),
            ))
            .expect("ingest frame");

        assert!(matches!(
            events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 },
                CoordinatorEvent::RuntimeDecisionSelected {
                    action_id,
                    source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                    ..
                }
            ] if action_id == "frame_trap_jab"
        ));
        assert_eq!(
            coordinator
                .plugin()
                .last_runtime_decision()
                .and_then(|decision| decision.chosen_action_id.as_deref()),
            Some("frame_trap_jab")
        );
    }

    #[test]
    fn coordinator_emits_runtime_command_when_scheduled_action_becomes_active() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = crate::config::PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        let plugin = AdaptiveAiPlugin::from_config(config);
        let mut coordinator = TelemetryCoordinator::new(plugin);

        let start = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                1,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:00.016 UTC),
            ))
            .expect("start frame");
        assert!(start.iter().any(|event| matches!(
            event,
            CoordinatorEvent::RuntimeDecisionSelected { action_id, .. } if action_id == "frame_trap_jab"
        )));

        let available_at_frame = match coordinator.plugin().last_runtime_decision() {
            Some(adaptive_core::policy::PolicyDecision {
                scheduling:
                    adaptive_core::realism::SchedulingOutcome::Scheduled(scheduled),
                ..
            }) => scheduled.available_at_frame,
            _ => panic!("expected scheduled runtime decision"),
        };

        let active = coordinator
            .ingest_frame(observed_frame(
                MatchPhase::InGame,
                available_at_frame,
                fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                datetime!(2026-03-06 00:00:01.000 UTC),
            ))
            .expect("active frame");

        assert!(active.iter().any(|event| matches!(
            event,
            CoordinatorEvent::RuntimeCommandReady {
                action_id,
                available_at_frame: command_frame,
                source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                ..
            } if action_id == "frame_trap_jab" && *command_frame == available_at_frame
        )));
    }

    #[test]
    fn context_can_be_built_from_plugin_config_and_identity() {
        let config = PluginConfig {
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            ..PluginConfig::default()
        };
        let identity = OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("10ros".to_string()),
            character: Some("Mario".to_string()),
        };
        let context = MatchContext::from_config(
            &config,
            MatchPhase::InGame,
            Some("battlefield".to_string()),
            Some("Captain Falcon".to_string()),
            &identity,
        );

        assert_eq!(context.opponent_character.as_deref(), Some("Mario"));
        assert_eq!(context.opponent_key, "10ros_mario");
    }

    fn observed_frame(
        phase: MatchPhase,
        frame_index: u64,
        ai: RawFighterState,
        opponent: RawFighterState,
        observed_at: OffsetDateTime,
    ) -> ObservedFrame {
        ObservedFrame {
            observed_at,
            context: context(phase),
            tick: RawFrameTick {
                frame_index,
                match_time_ms: frame_index * 16,
                fighters: vec![ai, opponent],
                ai_decision: None,
            },
        }
    }

    fn context(phase: MatchPhase) -> MatchContext {
        MatchContext {
            phase,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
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
            integration_ready_regions: vec![
                StateSignalRegion {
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
                },
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x3000,
                    base_address_hex: "0x3000".to_string(),
                    end_address: 0x4200,
                    end_address_hex: "0x4200".to_string(),
                    signatures: vec!["sig_b".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.87,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(12),
                    live_total_differing_byte_count: Some(40),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x3010,
                        address_hex: "0x3010".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.87,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(12),
                        live_total_differing_byte_count: Some(40),
                    }],
                },
            ],
            live_watch_regions: vec![StateSignalRegion {
                role: "watch_live".to_string(),
                base_address: 0x5000,
                base_address_hex: "0x5000".to_string(),
                end_address: 0x5800,
                end_address_hex: "0x5800".to_string(),
                signatures: vec!["sig_watch".to_string()],
                selection_reason: "watch".to_string(),
                classifications: vec!["watch_live".to_string()],
                model_score: 0.74,
                decision: "watch_live".to_string(),
                reason: "keep watching".to_string(),
                live_changed_transition_count: Some(8),
                live_total_differing_byte_count: Some(32),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x08,
                    offset_hex: "0x08".to_string(),
                    address: 0x5008,
                    address_hex: "0x5008".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.74,
                    decision: "watch_live".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(32),
                }],
            }],
        }
    }
}
