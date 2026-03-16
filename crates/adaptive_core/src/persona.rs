use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

use crate::telemetry::{
    CombatantId, FrameSnapshot, TelemetryReadError, TelemetryRecord, read_jsonl_records,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PersonaTraitKind {
    Aggression,
    Groundedness,
    Burstiness,
    DefensivePatience,
    OffstageRisk,
    LedgeTrapFocus,
    MovementTempo,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PersonaProfile {
    pub persona_version: u32,
    pub persona_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub source_match_id: String,
    pub source_opponent_key: String,
    pub aggression: f32,
    pub groundedness: f32,
    pub burstiness: f32,
    pub defensive_patience: f32,
    pub offstage_risk: f32,
    pub ledge_trap_focus: f32,
    pub movement_tempo: f32,
    pub confidence: f32,
}

impl PersonaProfile {
    pub const VERSION: u32 = 1;

    pub fn trait_value(&self, kind: PersonaTraitKind) -> f32 {
        match kind {
            PersonaTraitKind::Aggression => self.aggression,
            PersonaTraitKind::Groundedness => self.groundedness,
            PersonaTraitKind::Burstiness => self.burstiness,
            PersonaTraitKind::DefensivePatience => self.defensive_patience,
            PersonaTraitKind::OffstageRisk => self.offstage_risk,
            PersonaTraitKind::LedgeTrapFocus => self.ledge_trap_focus,
            PersonaTraitKind::MovementTempo => self.movement_tempo,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PersonaFitMetrics {
    pub ai_frame_count: usize,
    pub ai_decision_count: usize,
    pub aggressive_decisions: usize,
    pub defensive_decisions: usize,
    pub burst_decisions: usize,
    pub ledge_trap_decisions: usize,
    pub grounded_frames: usize,
    pub airborne_frames: usize,
    pub offstage_frames: usize,
    pub total_speed: f32,
}

#[derive(Debug, Error)]
pub enum PersonaFitError {
    #[error("telemetry read error: {0}")]
    Read(#[from] TelemetryReadError),
    #[error("capture is missing a match_start record")]
    MissingMatchStart,
}

#[derive(Debug, Error)]
pub enum PersonaStoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub trait PersonaStore {
    fn load(&self, persona_name: &str) -> Result<Option<PersonaProfile>, PersonaStoreError>;
    fn save(&self, persona: &PersonaProfile) -> Result<PathBuf, PersonaStoreError>;
    fn list(&self) -> Result<Vec<PathBuf>, PersonaStoreError>;
    fn clear(&self, persona_name: &str) -> Result<(), PersonaStoreError>;
}

#[derive(Clone, Debug)]
pub struct JsonPersonaStore {
    root: PathBuf,
}

impl JsonPersonaStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn persona_path(&self, persona_name: &str) -> PathBuf {
        self.root
            .join(format!("{}.json", sanitize_persona_name(persona_name)))
    }
}

impl PersonaStore for JsonPersonaStore {
    fn load(&self, persona_name: &str) -> Result<Option<PersonaProfile>, PersonaStoreError> {
        let path = self.persona_path(persona_name);
        if !path.exists() {
            return Ok(None);
        }

        let bytes = fs::read(path)?;
        Ok(Some(serde_json::from_slice(&bytes)?))
    }

    fn save(&self, persona: &PersonaProfile) -> Result<PathBuf, PersonaStoreError> {
        fs::create_dir_all(&self.root)?;

        let path = self.persona_path(&persona.persona_name);
        let temp_path = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(persona)?;

        fs::write(&temp_path, bytes)?;

        if path.exists() {
            fs::remove_file(&path)?;
        }

        fs::rename(&temp_path, &path)?;
        Ok(path)
    }

    fn list(&self) -> Result<Vec<PathBuf>, PersonaStoreError> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }

        let mut personas = fs::read_dir(&self.root)?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
            .collect::<Vec<_>>();
        personas.sort();
        Ok(personas)
    }

    fn clear(&self, persona_name: &str) -> Result<(), PersonaStoreError> {
        let path = self.persona_path(persona_name);

        if path.exists() {
            fs::remove_file(path)?;
        }

        Ok(())
    }
}

pub fn fit_persona_from_capture(
    records: &[TelemetryRecord],
    persona_name: impl Into<String>,
) -> Result<PersonaProfile, PersonaFitError> {
    let metadata = records
        .iter()
        .find_map(|record| match record {
            TelemetryRecord::MatchStart(metadata) => Some(metadata.clone()),
            _ => None,
        })
        .ok_or(PersonaFitError::MissingMatchStart)?;
    let metrics = collect_metrics(records);

    Ok(PersonaProfile {
        persona_version: PersonaProfile::VERSION,
        persona_name: persona_name.into(),
        updated_at: OffsetDateTime::now_utc(),
        source_match_id: metadata.match_id.clone(),
        source_opponent_key: metadata.opponent_key.clone(),
        aggression: ratio(metrics.aggressive_decisions, metrics.ai_decision_count),
        groundedness: ratio(metrics.grounded_frames, metrics.grounded_frames + metrics.airborne_frames),
        burstiness: ratio(metrics.burst_decisions, metrics.ai_decision_count),
        defensive_patience: ratio(metrics.defensive_decisions, metrics.ai_decision_count),
        offstage_risk: ratio(metrics.offstage_frames, metrics.ai_frame_count),
        ledge_trap_focus: ratio(metrics.ledge_trap_decisions, metrics.ai_decision_count),
        movement_tempo: normalized_speed(metrics.total_speed, metrics.ai_frame_count),
        confidence: persona_confidence(&metrics),
    })
}

pub fn fit_persona_from_capture_file(
    path: impl AsRef<std::path::Path>,
    persona_name: impl Into<String>,
) -> Result<PersonaProfile, PersonaFitError> {
    let records = read_jsonl_records(path)?;
    fit_persona_from_capture(&records, persona_name)
}

fn collect_metrics(records: &[TelemetryRecord]) -> PersonaFitMetrics {
    let mut metrics = PersonaFitMetrics {
        ai_frame_count: 0,
        ai_decision_count: 0,
        aggressive_decisions: 0,
        defensive_decisions: 0,
        burst_decisions: 0,
        ledge_trap_decisions: 0,
        grounded_frames: 0,
        airborne_frames: 0,
        offstage_frames: 0,
        total_speed: 0.0,
    };

    for record in records {
        match record {
            TelemetryRecord::Frame(frame) => collect_frame_metrics(frame, &mut metrics),
            TelemetryRecord::Event(event) => {
                if let crate::telemetry::TelemetryEventKind::Decision(decision) = &event.kind {
                    metrics.ai_decision_count += 1;
                    classify_decision(&decision.action_id, &decision.tags, &mut metrics);
                }
            }
            TelemetryRecord::MatchStart(_) | TelemetryRecord::MatchEnd(_) => {}
        }
    }

    metrics
}

fn collect_frame_metrics(frame: &FrameSnapshot, metrics: &mut PersonaFitMetrics) {
    if let Some(ai) = frame.fighters.iter().find(|fighter| fighter.fighter == CombatantId::AdaptiveAi) {
        metrics.ai_frame_count += 1;
        metrics.total_speed += (ai.velocity.x.powi(2) + ai.velocity.y.powi(2)).sqrt();

        match ai.situation {
            crate::telemetry::Situation::Grounded => metrics.grounded_frames += 1,
            crate::telemetry::Situation::Airborne => metrics.airborne_frames += 1,
            crate::telemetry::Situation::Offstage | crate::telemetry::Situation::HangingLedge => {
                metrics.offstage_frames += 1
            }
            crate::telemetry::Situation::Hitstun | crate::telemetry::Situation::Shieldstun => {}
        }
    }

    if let Some(decision) = &frame.ai_decision {
        metrics.ai_decision_count += 1;
        classify_decision(&decision.action_id, &decision.tags, metrics);
    }
}

fn classify_decision(action_id: &str, tags: &[String], metrics: &mut PersonaFitMetrics) {
    let action = action_id.to_ascii_lowercase();
    let normalized_tags = tags
        .iter()
        .map(|tag| tag.to_ascii_lowercase())
        .collect::<Vec<_>>();

    if contains_any(&action, &normalized_tags, &["attack", "aerial", "special", "smash", "grab", "pressure"]) {
        metrics.aggressive_decisions += 1;
    }
    if contains_any(&action, &normalized_tags, &["shield", "guard", "retreat", "dash_back", "defend", "wait"]) {
        metrics.defensive_decisions += 1;
    }
    if contains_any(&action, &normalized_tags, &["burst", "dash_attack", "dash_grab", "overshoot"]) {
        metrics.burst_decisions += 1;
    }
    if contains_any(&action, &normalized_tags, &["ledge", "trap", "getup", "corner"]) {
        metrics.ledge_trap_decisions += 1;
    }
}

fn contains_any(action: &str, tags: &[String], keywords: &[&str]) -> bool {
    keywords.iter().any(|keyword| {
        action.contains(keyword) || tags.iter().any(|tag| tag.contains(keyword))
    })
}

fn ratio(numerator: usize, denominator: usize) -> f32 {
    if denominator == 0 {
        0.0
    } else {
        (numerator as f32 / denominator as f32).clamp(0.0, 1.0)
    }
}

fn normalized_speed(total_speed: f32, frame_count: usize) -> f32 {
    if frame_count == 0 {
        return 0.0;
    }

    (total_speed / frame_count as f32 / 3.0).clamp(0.0, 1.0)
}

fn persona_confidence(metrics: &PersonaFitMetrics) -> f32 {
    let decision_confidence = (metrics.ai_decision_count as f32 / 32.0).clamp(0.0, 1.0);
    let frame_confidence = (metrics.ai_frame_count as f32 / 600.0).clamp(0.0, 1.0);

    ((decision_confidence * 0.6) + (frame_confidence * 0.4)).clamp(0.0, 1.0)
}

fn sanitize_persona_name(value: &str) -> String {
    let sanitized = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();
    let trimmed = sanitized.trim_matches('_');

    if trimmed.is_empty() {
        "persona".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::telemetry::{
        AiDecision, FacingDirection, FighterSnapshot, FrameSnapshot, MatchMetadata, MatchSummary,
        Situation, StageRegion, TelemetryRecord, Vec2,
    };

    #[test]
    fn persona_fitter_extracts_style_traits_from_capture() {
        let records = sample_records();
        let persona = fit_persona_from_capture(&records, "aggressive_falcon").expect("persona");

        assert_eq!(persona.persona_name, "aggressive_falcon");
        assert!(persona.aggression > 0.6);
        assert!(persona.burstiness > 0.2);
        assert!(persona.groundedness > 0.4);
        assert!(persona.confidence > 0.0);
    }

    #[test]
    fn json_persona_store_round_trips_saved_personas() {
        let temp = tempfile::tempdir().expect("temp dir");
        let store = JsonPersonaStore::new(temp.path().join("personas"));
        let persona = PersonaProfile {
            persona_version: 1,
            persona_name: "aggressive_falcon".to_string(),
            updated_at: datetime!(2026-03-06 00:00 UTC),
            source_match_id: "match-001".to_string(),
            source_opponent_key: "player1_default".to_string(),
            aggression: 0.8,
            groundedness: 0.4,
            burstiness: 0.7,
            defensive_patience: 0.2,
            offstage_risk: 0.6,
            ledge_trap_focus: 0.5,
            movement_tempo: 0.7,
            confidence: 0.9,
        };

        let path = store.save(&persona).expect("save");
        let loaded = store
            .load("aggressive_falcon")
            .expect("load")
            .expect("persona exists");
        let listed = store.list().expect("list");
        store.clear("aggressive_falcon").expect("clear");

        assert!(path.ends_with("aggressive_falcon.json"));
        assert_eq!(loaded.persona_name, "aggressive_falcon");
        assert_eq!(listed, vec![path.clone()]);
        assert!(!path.exists());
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
                frame_index: 10,
                match_time_ms: 160,
                fighters: vec![fighter(
                    crate::telemetry::Situation::Grounded,
                    "dash",
                    Vec2 { x: 2.0, y: 0.0 },
                )],
                ai_decision: Some(AiDecision {
                    action_id: "dash_attack".to_string(),
                    confidence: 0.8,
                    commitment_frames: 12,
                    tags: vec!["burst".to_string(), "pressure".to_string()],
                }),
            }),
            TelemetryRecord::Frame(FrameSnapshot {
                frame_index: 11,
                match_time_ms: 176,
                fighters: vec![fighter(
                    crate::telemetry::Situation::Airborne,
                    "jump",
                    Vec2 { x: 1.0, y: 1.2 },
                )],
                ai_decision: Some(AiDecision {
                    action_id: "ledge_trap_nair".to_string(),
                    confidence: 0.7,
                    commitment_frames: 14,
                    tags: vec!["ledge".to_string(), "trap".to_string(), "attack".to_string()],
                }),
            }),
            TelemetryRecord::MatchEnd(MatchSummary {
                match_id: "match-001".to_string(),
                total_frames: 2,
                total_events: 0,
                finished_at: datetime!(2026-03-06 00:02 UTC),
            }),
        ]
    }

    fn fighter(situation: Situation, action: &str, velocity: Vec2) -> FighterSnapshot {
        FighterSnapshot {
            fighter: CombatantId::AdaptiveAi,
            character: Some("Captain Falcon".to_string()),
            position: Vec2 { x: 0.0, y: 0.0 },
            velocity,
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
