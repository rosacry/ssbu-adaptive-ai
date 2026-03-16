use std::{
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

use crate::habits::{HabitKind, LedgeOption, RollDirection};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CombatantId {
    AdaptiveAi,
    Opponent,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Situation {
    Grounded,
    Airborne,
    HangingLedge,
    Offstage,
    Hitstun,
    Shieldstun,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StageRegion {
    Center,
    Platform,
    Corner,
    Ledge,
    Offstage,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FacingDirection {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct StickPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DigitalButton {
    Attack,
    Special,
    Jump,
    Shield,
    Grab,
    Smash,
    TauntUp,
    TauntSide,
    TauntDown,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct InputSample {
    pub left_stick: StickPosition,
    pub c_stick: Option<StickPosition>,
    pub held_buttons: Vec<DigitalButton>,
    pub pressed_buttons: Vec<DigitalButton>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FighterSnapshot {
    pub fighter: CombatantId,
    pub character: Option<String>,
    pub position: Vec2,
    pub velocity: Vec2,
    pub percent: f32,
    pub stock_count: u8,
    pub action: String,
    pub situation: Situation,
    pub hitstun_frames: Option<u16>,
    pub shieldstun_frames: Option<u16>,
    pub invulnerable: bool,
    pub stage_region: StageRegion,
    pub facing: FacingDirection,
    pub input: Option<InputSample>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiDecision {
    pub action_id: String,
    pub confidence: f32,
    pub commitment_frames: u16,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FrameSnapshot {
    pub frame_index: u64,
    pub match_time_ms: u64,
    pub fighters: Vec<FighterSnapshot>,
    pub ai_decision: Option<AiDecision>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MatchMetadata {
    pub session_id: String,
    pub match_id: String,
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_character: Option<String>,
    pub opponent_key: String,
}

impl MatchMetadata {
    pub fn new(match_id: impl Into<String>, opponent_key: impl Into<String>) -> Self {
        let now = OffsetDateTime::now_utc();

        Self {
            session_id: format!("session-{}", now.unix_timestamp_nanos()),
            match_id: match_id.into(),
            started_at: now,
            stage: None,
            ai_character: None,
            opponent_character: None,
            opponent_key: opponent_key.into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HabitSample {
    pub habit: HabitKind,
    pub occurred: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RollDirectionSample {
    pub direction: RollDirection,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct LedgeOptionSample {
    pub option: LedgeOption,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "event_kind", rename_all = "snake_case")]
pub enum TelemetryEventKind {
    HabitSample(HabitSample),
    RollDirection(RollDirectionSample),
    LedgeOption(LedgeOptionSample),
    Decision(AiDecision),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct TelemetryEvent {
    pub frame_index: u64,
    #[serde(with = "time::serde::rfc3339")]
    pub observed_at: OffsetDateTime,
    pub subject: CombatantId,
    pub kind: TelemetryEventKind,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MatchSummary {
    pub match_id: String,
    pub total_frames: u64,
    pub total_events: u64,
    #[serde(with = "time::serde::rfc3339")]
    pub finished_at: OffsetDateTime,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "record_type", rename_all = "snake_case")]
pub enum TelemetryRecord {
    MatchStart(MatchMetadata),
    Frame(FrameSnapshot),
    Event(TelemetryEvent),
    MatchEnd(MatchSummary),
}

#[derive(Debug, Error)]
pub enum TelemetryError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
pub enum TelemetryReadError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error on line {line}: {source}")]
    Serde {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
}

pub trait TelemetrySink {
    fn write_record(&mut self, record: &TelemetryRecord) -> Result<(), TelemetryError>;

    fn flush(&mut self) -> Result<(), TelemetryError> {
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct InMemoryTelemetrySink {
    records: Vec<TelemetryRecord>,
}

impl InMemoryTelemetrySink {
    pub fn records(&self) -> &[TelemetryRecord] {
        &self.records
    }

    pub fn into_records(self) -> Vec<TelemetryRecord> {
        self.records
    }
}

impl TelemetrySink for InMemoryTelemetrySink {
    fn write_record(&mut self, record: &TelemetryRecord) -> Result<(), TelemetryError> {
        self.records.push(record.clone());
        Ok(())
    }
}

#[derive(Debug)]
pub struct JsonlTelemetrySink {
    path: PathBuf,
    writer: BufWriter<File>,
    flush_each_write: bool,
}

impl JsonlTelemetrySink {
    pub fn create(path: impl AsRef<Path>) -> Result<Self, TelemetryError> {
        Self::create_with_flush(path, false)
    }

    pub fn create_with_flush(
        path: impl AsRef<Path>,
        flush_each_write: bool,
    ) -> Result<Self, TelemetryError> {
        let path = path.as_ref().to_path_buf();

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let file = File::create(&path)?;

        Ok(Self {
            path,
            writer: BufWriter::new(file),
            flush_each_write,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl TelemetrySink for JsonlTelemetrySink {
    fn write_record(&mut self, record: &TelemetryRecord) -> Result<(), TelemetryError> {
        serde_json::to_writer(&mut self.writer, record)?;
        self.writer.write_all(b"\n")?;
        if self.flush_each_write {
            self.writer.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), TelemetryError> {
        self.writer.flush()?;
        Ok(())
    }
}

pub fn read_jsonl_records(path: impl AsRef<Path>) -> Result<Vec<TelemetryRecord>, TelemetryReadError> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut records = Vec::new();

    for (line_index, line) in reader.lines().enumerate() {
        let line = line?;

        if line.trim().is_empty() {
            continue;
        }

        let record =
            serde_json::from_str(&line).map_err(|source| TelemetryReadError::Serde {
                line: line_index + 1,
                source,
            })?;
        records.push(record);
    }

    Ok(records)
}

#[derive(Debug)]
pub struct TelemetryRecorder<S> {
    sink: S,
    metadata: MatchMetadata,
    frame_count: u64,
    event_count: u64,
}

impl<S> TelemetryRecorder<S>
where
    S: TelemetrySink,
{
    pub fn begin(mut sink: S, metadata: MatchMetadata) -> Result<Self, TelemetryError> {
        sink.write_record(&TelemetryRecord::MatchStart(metadata.clone()))?;

        Ok(Self {
            sink,
            metadata,
            frame_count: 0,
            event_count: 0,
        })
    }

    pub fn metadata(&self) -> &MatchMetadata {
        &self.metadata
    }

    pub fn record_frame(&mut self, frame: FrameSnapshot) -> Result<(), TelemetryError> {
        self.sink.write_record(&TelemetryRecord::Frame(frame))?;
        self.frame_count += 1;
        Ok(())
    }

    pub fn record_event(&mut self, event: TelemetryEvent) -> Result<(), TelemetryError> {
        self.sink.write_record(&TelemetryRecord::Event(event))?;
        self.event_count += 1;
        Ok(())
    }

    pub fn finalize(mut self) -> Result<S, TelemetryError> {
        let summary = MatchSummary {
            match_id: self.metadata.match_id.clone(),
            total_frames: self.frame_count,
            total_events: self.event_count,
            finished_at: OffsetDateTime::now_utc(),
        };

        self.sink.write_record(&TelemetryRecord::MatchEnd(summary))?;
        self.sink.flush()?;
        Ok(self.sink)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::tempdir;
    use time::macros::datetime;

    use super::*;

    #[test]
    fn recorder_streams_jsonl_records() {
        let temp = tempdir().expect("temp dir");
        let path = temp.path().join("captures").join("match-001.jsonl");
        let sink = JsonlTelemetrySink::create(&path).expect("sink");
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        let mut recorder = TelemetryRecorder::begin(sink, metadata).expect("recorder");

        recorder
            .record_frame(FrameSnapshot {
                frame_index: 42,
                match_time_ms: 700,
                fighters: vec![FighterSnapshot {
                    fighter: CombatantId::AdaptiveAi,
                    character: Some("Captain Falcon".to_string()),
                    position: Vec2 { x: 0.0, y: 0.0 },
                    velocity: Vec2 { x: 1.2, y: 0.0 },
                    percent: 12.3,
                    stock_count: 3,
                    action: "dash".to_string(),
                    situation: Situation::Grounded,
                    hitstun_frames: None,
                    shieldstun_frames: None,
                    invulnerable: false,
                    stage_region: StageRegion::Center,
                    facing: FacingDirection::Right,
                    input: Some(InputSample {
                        left_stick: StickPosition { x: 0.7, y: 0.0 },
                        c_stick: None,
                        held_buttons: vec![DigitalButton::Attack],
                        pressed_buttons: vec![DigitalButton::Attack],
                    }),
                }],
                ai_decision: None,
            })
            .expect("frame");

        recorder
            .record_event(TelemetryEvent {
                frame_index: 42,
                observed_at: datetime!(2026-03-06 00:00:00.700 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        let sink = recorder.finalize().expect("finalize");
        assert_eq!(sink.path(), path.as_path());

        let lines = fs::read_to_string(&path)
            .expect("capture file")
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        assert_eq!(lines.len(), 4);

        assert!(matches!(
            serde_json::from_str::<TelemetryRecord>(&lines[0]).expect("start record"),
            TelemetryRecord::MatchStart(_)
        ));
        assert!(matches!(
            serde_json::from_str::<TelemetryRecord>(&lines[1]).expect("frame record"),
            TelemetryRecord::Frame(_)
        ));
        assert!(matches!(
            serde_json::from_str::<TelemetryRecord>(&lines[2]).expect("event record"),
            TelemetryRecord::Event(_)
        ));
        assert!(matches!(
            serde_json::from_str::<TelemetryRecord>(&lines[3]).expect("end record"),
            TelemetryRecord::MatchEnd(_)
        ));
    }

    #[test]
    fn jsonl_sink_can_flush_each_write() {
        let temp = tempdir().expect("temp dir");
        let path = temp.path().join("captures").join("match-001.jsonl");
        let mut sink = JsonlTelemetrySink::create_with_flush(&path, true).expect("sink");

        sink.write_record(&TelemetryRecord::MatchStart(MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        }))
        .expect("write start");

        let lines = fs::read_to_string(&path)
            .expect("capture file")
            .lines()
            .map(str::to_owned)
            .collect::<Vec<_>>();

        assert_eq!(lines.len(), 1);
        assert!(matches!(
            serde_json::from_str::<TelemetryRecord>(&lines[0]).expect("start record"),
            TelemetryRecord::MatchStart(_)
        ));
    }
}
