use std::{
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};

use adaptive_core::identity::OpponentIdentity;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

use crate::{
    config::PluginConfig,
    coordinator::{
        CoordinatorEvent, MatchContext, MatchPhase, ObservedEvent, ObservedFrame,
        TelemetryCoordinator,
    },
    plugin::{AdaptiveAiPlugin, PluginError},
    RawEventTick, RawFrameTick,
};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MatchObservation {
    #[serde(with = "time::serde::rfc3339")]
    pub observed_at: OffsetDateTime,
    pub phase: MatchPhase,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_identity: OpponentIdentity,
    pub tick: RawFrameTick,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SemanticObservation {
    pub phase: MatchPhase,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_identity: OpponentIdentity,
    pub tick: RawEventTick,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "record_type", rename_all = "snake_case")]
pub enum ObservationRecord {
    Frame(MatchObservation),
    Semantic(SemanticObservation),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ObservationReplaySummary {
    pub total_records: usize,
    pub frame_records: usize,
    pub semantic_records: usize,
    pub match_starts: usize,
    pub match_ends: usize,
    pub frame_updates: usize,
    pub runtime_decisions: usize,
    pub runtime_commands: usize,
    pub event_learns: usize,
    pub ended_habit_updates: usize,
    pub last_match_id: Option<String>,
    pub last_runtime_action_id: Option<String>,
    pub last_runtime_command_action_id: Option<String>,
}

#[derive(Debug, Error)]
pub enum ObservationReadError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error on line {line}: {source}")]
    Serde {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
}

#[derive(Debug, Error)]
pub enum ReplayObservationError {
    #[error("observation read error: {0}")]
    Read(#[from] ObservationReadError),
    #[error("plugin error: {0}")]
    Plugin(#[from] PluginError),
}

#[derive(Debug, Error)]
pub enum ObservationTraceError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug)]
struct ActiveObservationTrace {
    path: PathBuf,
    writer: BufWriter<File>,
}

#[derive(Debug)]
pub struct ObservationTraceRecorder {
    root: PathBuf,
    next_trace_id: u64,
    active_trace: Option<ActiveObservationTrace>,
}

impl ObservationTraceRecorder {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            next_trace_id: 0,
            active_trace: None,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn active_path(&self) -> Option<&Path> {
        self.active_trace.as_ref().map(|trace| trace.path.as_path())
    }

    pub fn record(&mut self, record: &ObservationRecord) -> Result<(), ObservationTraceError> {
        let phase = observation_phase(record);

        if phase == MatchPhase::InGame && self.active_trace.is_none() {
            let path = self.next_path(record);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            self.active_trace = Some(ActiveObservationTrace {
                writer: BufWriter::new(File::create(&path)?),
                path,
            });
        }

        let should_close = phase != MatchPhase::InGame;
        if let Some(trace) = self.active_trace.as_mut() {
            serde_json::to_writer(&mut trace.writer, record)?;
            trace.writer.write_all(b"\n")?;
            if should_close {
                trace.writer.flush()?;
            }
        }

        if should_close {
            self.active_trace = None;
        }

        Ok(())
    }

    fn next_path(&mut self, record: &ObservationRecord) -> PathBuf {
        self.next_trace_id += 1;
        let session_dir = self.root.join(format!(
            "session-{}",
            observation_timestamp(record).unix_timestamp_nanos()
        ));
        session_dir.join(format!("observation-{:06}.jsonl", self.next_trace_id))
    }
}

pub struct ObservationPipeline {
    config: PluginConfig,
    coordinator: TelemetryCoordinator,
}

impl ObservationPipeline {
    pub fn from_config(config: PluginConfig) -> Self {
        let coordinator = TelemetryCoordinator::new(AdaptiveAiPlugin::from_config(config.clone()));

        Self { config, coordinator }
    }

    pub fn config(&self) -> &PluginConfig {
        &self.config
    }

    pub fn coordinator(&self) -> &TelemetryCoordinator {
        &self.coordinator
    }

    pub fn coordinator_mut(&mut self) -> &mut TelemetryCoordinator {
        &mut self.coordinator
    }

    pub fn ingest_match_observation(
        &mut self,
        observation: MatchObservation,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        self.coordinator.ingest_frame(ObservedFrame {
            observed_at: observation.observed_at,
            context: MatchContext::from_config(
                &self.config,
                observation.phase,
                observation.stage,
                observation.ai_character,
                &observation.opponent_identity,
            ),
            tick: observation.tick,
        })
    }

    pub fn ingest_semantic_observation(
        &mut self,
        observation: SemanticObservation,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        self.coordinator.ingest_event(ObservedEvent {
            context: MatchContext::from_config(
                &self.config,
                observation.phase,
                observation.stage,
                observation.ai_character,
                &observation.opponent_identity,
            ),
            tick: observation.tick,
        })
    }

    pub fn ingest_record(
        &mut self,
        record: ObservationRecord,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        match record {
            ObservationRecord::Frame(observation) => self.ingest_match_observation(observation),
            ObservationRecord::Semantic(observation) => self.ingest_semantic_observation(observation),
        }
    }
}

pub fn read_jsonl_observation_records(
    path: impl AsRef<Path>,
) -> Result<Vec<ObservationRecord>, ObservationReadError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut records = Vec::new();

    for (line_index, line) in reader.lines().enumerate() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        let record =
            serde_json::from_str(&line).map_err(|source| ObservationReadError::Serde {
                line: line_index + 1,
                source,
            })?;
        records.push(record);
    }

    Ok(records)
}

pub fn replay_observation_records(
    pipeline: &mut ObservationPipeline,
    records: impl IntoIterator<Item = ObservationRecord>,
) -> Result<ObservationReplaySummary, PluginError> {
    let mut summary = ObservationReplaySummary::default();

    for record in records {
        summary.total_records += 1;
        match &record {
            ObservationRecord::Frame(_) => summary.frame_records += 1,
            ObservationRecord::Semantic(_) => summary.semantic_records += 1,
        }

        for event in pipeline.ingest_record(record)? {
            match event {
                CoordinatorEvent::MatchStarted { match_id } => {
                    summary.match_starts += 1;
                    summary.last_match_id = Some(match_id);
                }
                CoordinatorEvent::FrameCaptured { updates } => {
                    summary.frame_updates += updates;
                }
                CoordinatorEvent::RuntimeDecisionSelected { action_id, .. } => {
                    summary.runtime_decisions += 1;
                    summary.last_runtime_action_id = Some(action_id);
                }
                CoordinatorEvent::RuntimeCommandReady { action_id, .. } => {
                    summary.runtime_commands += 1;
                    summary.last_runtime_command_action_id = Some(action_id);
                }
                CoordinatorEvent::EventCaptured { learned } => {
                    if learned {
                        summary.event_learns += 1;
                    }
                }
                CoordinatorEvent::MatchEnded {
                    match_id,
                    habit_updates,
                } => {
                    summary.match_ends += 1;
                    summary.ended_habit_updates += habit_updates;
                    summary.last_match_id = Some(match_id);
                }
            }
        }
    }

    Ok(summary)
}

pub fn replay_observation_file(
    pipeline: &mut ObservationPipeline,
    path: impl AsRef<Path>,
) -> Result<ObservationReplaySummary, ReplayObservationError> {
    let records = read_jsonl_observation_records(path)?;
    Ok(replay_observation_records(pipeline, records)?)
}

fn observation_phase(record: &ObservationRecord) -> MatchPhase {
    match record {
        ObservationRecord::Frame(observation) => observation.phase,
        ObservationRecord::Semantic(observation) => observation.phase,
    }
}

fn observation_timestamp(record: &ObservationRecord) -> OffsetDateTime {
    match record {
        ObservationRecord::Frame(observation) => observation.observed_at,
        ObservationRecord::Semantic(observation) => observation.tick.observed_at,
    }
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
    use crate::RawFighterState;

    #[test]
    fn observation_pipeline_uses_identity_based_profile_keys() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config = PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        };
        let mut pipeline = ObservationPipeline::from_config(config);
        let identity = OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Training Partner".to_string()),
            character: Some("Mario".to_string()),
        };

        let start_events = pipeline
            .ingest_match_observation(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity.clone(),
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("start frame");
        let learn_events = pipeline
            .ingest_match_observation(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity,
                tick: RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("learn frame");
        let finish_events = pipeline
            .ingest_match_observation(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.048 UTC),
                phase: MatchPhase::Results,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 3,
                    match_time_ms: 48,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("finish frame");

        assert!(matches!(
            start_events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 }
            ]
        ));
        assert!(matches!(
            learn_events.as_slice(),
            [CoordinatorEvent::FrameCaptured { updates: 1 }]
        ));
        assert!(matches!(
            finish_events.as_slice(),
            [CoordinatorEvent::MatchEnded { .. }]
        ));

        let profile_path = temp.path().join("profiles").join("training_partner_mario.json");
        let profile = fs::read_to_string(profile_path).expect("profile");

        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn replay_observation_records_rebuilds_match_from_records() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config = PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        };
        let mut pipeline = ObservationPipeline::from_config(config);
        let records = vec![
            ObservationRecord::Frame(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            }),
            ObservationRecord::Frame(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                    ],
                    ai_decision: None,
                },
            }),
            ObservationRecord::Frame(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.048 UTC),
                phase: MatchPhase::Results,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 3,
                    match_time_ms: 48,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            }),
        ];

        let summary = replay_observation_records(&mut pipeline, records).expect("replay");
        let profile_path = temp.path().join("profiles").join("training_partner_mario.json");
        let profile = fs::read_to_string(profile_path).expect("profile");

        assert_eq!(summary.total_records, 3);
        assert_eq!(summary.frame_records, 3);
        assert_eq!(summary.semantic_records, 0);
        assert_eq!(summary.match_starts, 1);
        assert_eq!(summary.match_ends, 1);
        assert_eq!(summary.frame_updates, 1);
        assert_eq!(summary.runtime_decisions, 0);
        assert_eq!(summary.ended_habit_updates, 1);
        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn replay_observation_records_counts_runtime_generated_decisions() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        let mut pipeline = ObservationPipeline::from_config(config);
        let records = vec![
            ObservationRecord::Frame(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            }),
            ObservationRecord::Frame(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                phase: MatchPhase::Results,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Training Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            }),
        ];

        let summary = replay_observation_records(&mut pipeline, records).expect("replay");

        assert_eq!(summary.runtime_decisions, 1);
        assert_eq!(summary.runtime_commands, 0);
        assert_eq!(summary.last_runtime_action_id.as_deref(), Some("frame_trap_jab"));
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
