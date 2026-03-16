use std::{collections::BTreeMap, path::Path};

use serde::Serialize;
use thiserror::Error;

use crate::{
    habits::HabitKind,
    profile::{DecayConfig, OnlineHabitLearner, OpponentProfile},
    telemetry::{
        read_jsonl_records, MatchMetadata, TelemetryEvent, TelemetryEventKind, TelemetryReadError,
        TelemetryRecord,
    },
};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CaptureSummary {
    pub metadata: MatchMetadata,
    pub total_frames: usize,
    pub total_events: usize,
    pub first_frame_index: Option<u64>,
    pub last_frame_index: Option<u64>,
    pub event_counts: BTreeMap<String, usize>,
    pub habit_counts: BTreeMap<HabitKind, usize>,
    pub decision_count: usize,
    pub decision_actions: BTreeMap<String, usize>,
    pub decision_tag_counts: BTreeMap<String, usize>,
}

#[derive(Debug, Error)]
pub enum CaptureAnalysisError {
    #[error("telemetry read error: {0}")]
    Read(#[from] TelemetryReadError),
    #[error("capture is missing a match_start record")]
    MissingMatchStart,
}

pub fn summarize_capture(records: &[TelemetryRecord]) -> Result<CaptureSummary, CaptureAnalysisError> {
    let metadata = records
        .iter()
        .find_map(|record| match record {
            TelemetryRecord::MatchStart(metadata) => Some(metadata.clone()),
            _ => None,
        })
        .ok_or(CaptureAnalysisError::MissingMatchStart)?;

    let mut total_frames = 0;
    let mut total_events = 0;
    let mut first_frame_index = None;
    let mut last_frame_index = None;
    let mut event_counts = BTreeMap::new();
    let mut habit_counts = BTreeMap::new();
    let mut decision_count = 0;
    let mut decision_actions = BTreeMap::new();
    let mut decision_tag_counts = BTreeMap::new();

    for record in records {
        match record {
            TelemetryRecord::Frame(frame) => {
                total_frames += 1;
                first_frame_index = Some(first_frame_index.map_or(frame.frame_index, |current: u64| current.min(frame.frame_index)));
                last_frame_index = Some(last_frame_index.map_or(frame.frame_index, |current: u64| current.max(frame.frame_index)));

                if frame.ai_decision.is_some() {
                    record_decision(
                        frame.ai_decision.as_ref().expect("checked decision existence"),
                        &mut decision_count,
                        &mut decision_actions,
                        &mut decision_tag_counts,
                    );
                }
            }
            TelemetryRecord::Event(event) => {
                total_events += 1;
                *event_counts.entry(event_kind_name(&event.kind).to_string()).or_insert(0) += 1;

                match &event.kind {
                    TelemetryEventKind::HabitSample(sample) => {
                        if sample.occurred {
                            *habit_counts.entry(sample.habit).or_insert(0) += 1;
                        }
                    }
                    TelemetryEventKind::RollDirection(sample) => {
                        let habit = match sample.direction {
                            crate::habits::RollDirection::Inward => HabitKind::RollInRate,
                            crate::habits::RollDirection::Outward => HabitKind::RollOutRate,
                        };
                        *habit_counts.entry(habit).or_insert(0) += 1;
                    }
                    TelemetryEventKind::LedgeOption(sample) => {
                        if let Some(habit) = sample.option.tracked_habit() {
                            *habit_counts.entry(habit).or_insert(0) += 1;
                        }
                    }
                    TelemetryEventKind::Decision(_) => {
                        if let TelemetryEventKind::Decision(decision) = &event.kind {
                            record_decision(
                                decision,
                                &mut decision_count,
                                &mut decision_actions,
                                &mut decision_tag_counts,
                            );
                        }
                    }
                }
            }
            TelemetryRecord::MatchStart(_) | TelemetryRecord::MatchEnd(_) => {}
        }
    }

    Ok(CaptureSummary {
        metadata,
        total_frames,
        total_events,
        first_frame_index,
        last_frame_index,
        event_counts,
        habit_counts,
        decision_count,
        decision_actions,
        decision_tag_counts,
    })
}

pub fn summarize_capture_file(path: impl AsRef<Path>) -> Result<CaptureSummary, CaptureAnalysisError> {
    let records = read_jsonl_records(path)?;
    summarize_capture(&records)
}

pub fn rebuild_profile_from_capture(
    records: &[TelemetryRecord],
    decay_config: DecayConfig,
) -> Result<OpponentProfile, CaptureAnalysisError> {
    let metadata = records
        .iter()
        .find_map(|record| match record {
            TelemetryRecord::MatchStart(metadata) => Some(metadata.clone()),
            _ => None,
        })
        .ok_or(CaptureAnalysisError::MissingMatchStart)?;
    let events = records
        .iter()
        .filter_map(|record| match record {
            TelemetryRecord::Event(event) => Some(event),
            _ => None,
        })
        .collect::<Vec<&TelemetryEvent>>();

    let learner = OnlineHabitLearner::new(decay_config);
    let mut profile = OpponentProfile::new(metadata.opponent_key.clone(), metadata.started_at);
    learner.ingest_events(&mut profile, &metadata, events);
    Ok(profile)
}

pub fn rebuild_profile_from_capture_file(
    path: impl AsRef<Path>,
    decay_config: DecayConfig,
) -> Result<OpponentProfile, CaptureAnalysisError> {
    let records = read_jsonl_records(path)?;
    rebuild_profile_from_capture(&records, decay_config)
}

fn event_kind_name(kind: &TelemetryEventKind) -> &'static str {
    match kind {
        TelemetryEventKind::HabitSample(_) => "habit_sample",
        TelemetryEventKind::RollDirection(_) => "roll_direction",
        TelemetryEventKind::LedgeOption(_) => "ledge_option",
        TelemetryEventKind::Decision(_) => "decision",
    }
}

fn record_decision(
    decision: &crate::telemetry::AiDecision,
    decision_count: &mut usize,
    decision_actions: &mut BTreeMap<String, usize>,
    decision_tag_counts: &mut BTreeMap<String, usize>,
) {
    *decision_count += 1;
    *decision_actions
        .entry(decision.action_id.clone())
        .or_insert(0) += 1;

    for tag in &decision.tags {
        *decision_tag_counts.entry(tag.clone()).or_insert(0) += 1;
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::{
        habits::{HabitKind, LedgeOption},
        telemetry::{
            CombatantId, FrameSnapshot, HabitSample, LedgeOptionSample, MatchSummary,
            TelemetryEvent, TelemetryRecord,
        },
    };

    #[test]
    fn summarize_capture_counts_frames_and_events() {
        let records = sample_records();
        let summary = summarize_capture(&records).expect("summary");

        assert_eq!(summary.total_frames, 1);
        assert_eq!(summary.total_events, 3);
        assert_eq!(summary.first_frame_index, Some(42));
        assert_eq!(summary.last_frame_index, Some(42));
        assert_eq!(summary.event_counts.get("habit_sample"), Some(&1));
        assert_eq!(summary.event_counts.get("decision"), Some(&1));
        assert_eq!(summary.event_counts.get("ledge_option"), Some(&1));
        assert_eq!(summary.habit_counts.get(&HabitKind::NeutralJumpRate), Some(&1));
        assert_eq!(summary.habit_counts.get(&HabitKind::LedgeJumpRate), Some(&1));
        assert_eq!(summary.decision_count, 1);
        assert_eq!(summary.decision_actions.get("dash_attack"), Some(&1));
        assert_eq!(summary.decision_tag_counts.get("policy_selected"), Some(&1));
        assert_eq!(summary.decision_tag_counts.get("state_signal_assisted"), Some(&1));
    }

    #[test]
    fn rebuild_profile_uses_capture_events() {
        let records = sample_records();
        let profile =
            rebuild_profile_from_capture(&records, DecayConfig::default()).expect("profile");

        assert!(profile
            .global_trait(HabitKind::NeutralJumpRate)
            .expect("neutral jump")
            .value
            > 0.99);
        assert!(profile
            .global_trait(HabitKind::LedgeJumpRate)
            .expect("ledge jump")
            .value
            > 0.99);
    }

    fn sample_records() -> Vec<TelemetryRecord> {
        vec![
            TelemetryRecord::MatchStart(MatchMetadata {
                session_id: "session-1".to_string(),
                match_id: "match-001".to_string(),
                started_at: datetime!(2026-03-06 00:00 UTC),
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_character: Some("Mario".to_string()),
                opponent_key: "player1_default".to_string(),
            }),
            TelemetryRecord::Frame(FrameSnapshot {
                frame_index: 42,
                match_time_ms: 700,
                fighters: vec![],
                ai_decision: None,
            }),
            TelemetryRecord::Event(TelemetryEvent {
                frame_index: 42,
                observed_at: datetime!(2026-03-06 00:00:00.700 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            }),
            TelemetryRecord::Event(TelemetryEvent {
                frame_index: 45,
                observed_at: datetime!(2026-03-06 00:00:00.750 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::LedgeOption(LedgeOptionSample {
                    option: LedgeOption::Jump,
                }),
            }),
            TelemetryRecord::Event(TelemetryEvent {
                frame_index: 46,
                observed_at: datetime!(2026-03-06 00:00:00.766 UTC),
                subject: CombatantId::AdaptiveAi,
                kind: TelemetryEventKind::Decision(crate::telemetry::AiDecision {
                    action_id: "dash_attack".to_string(),
                    confidence: 0.8,
                    commitment_frames: 12,
                    tags: vec![
                        "policy_selected".to_string(),
                        "state_signal_assisted".to_string(),
                    ],
                }),
            }),
            TelemetryRecord::MatchEnd(MatchSummary {
                match_id: "match-001".to_string(),
                total_frames: 1,
                total_events: 3,
                finished_at: datetime!(2026-03-06 00:03 UTC),
            }),
        ]
    }
}
