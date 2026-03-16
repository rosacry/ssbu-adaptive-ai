use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::{
    detector::OpponentEventDetector,
    profile::{
        JsonProfileStore, OnlineHabitLearner, OpponentProfile, ProfileStore, ProfileStoreError,
    },
    telemetry::{
        FrameSnapshot, InMemoryTelemetrySink, JsonlTelemetrySink, MatchMetadata, TelemetryError,
        TelemetryEvent, TelemetryRecord, TelemetryRecorder, TelemetrySink,
    },
};
use time::OffsetDateTime;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuntimeOptions {
    pub write_frame_telemetry: bool,
    pub defer_capture_writes: bool,
    pub flush_each_write: bool,
    pub checkpoint_profile_updates: bool,
}

impl RuntimeOptions {
    pub const fn new(write_frame_telemetry: bool, defer_capture_writes: bool) -> Self {
        Self {
            write_frame_telemetry,
            defer_capture_writes,
            flush_each_write: false,
            checkpoint_profile_updates: false,
        }
    }

    pub const fn with_frame_telemetry(write_frame_telemetry: bool) -> Self {
        Self::new(write_frame_telemetry, false)
    }

    pub const fn with_flush_each_write(mut self, flush_each_write: bool) -> Self {
        self.flush_each_write = flush_each_write;
        self
    }

    pub const fn with_checkpoint_profile_updates(
        mut self,
        checkpoint_profile_updates: bool,
    ) -> Self {
        self.checkpoint_profile_updates = checkpoint_profile_updates;
        self
    }
}

impl Default for RuntimeOptions {
    fn default() -> Self {
        Self::new(true, false)
    }
}

#[derive(Clone, Debug)]
pub struct RuntimePaths {
    root: PathBuf,
    captures: PathBuf,
    profiles: PathBuf,
}

impl RuntimePaths {
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();

        Self {
            captures: root.join("captures"),
            profiles: root.join("profiles"),
            root,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn captures(&self) -> &Path {
        &self.captures
    }

    pub fn profiles(&self) -> &Path {
        &self.profiles
    }

    pub fn capture_path(&self, metadata: &MatchMetadata) -> PathBuf {
        self.captures
            .join(sanitize_component(&metadata.session_id))
            .join(format!("{}.jsonl", sanitize_component(&metadata.match_id)))
    }
}

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("telemetry error: {0}")]
    Telemetry(#[from] TelemetryError),
    #[error("profile error: {0}")]
    Profile(#[from] ProfileStoreError),
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchRuntimeSummary {
    pub match_id: String,
    pub opponent_key: String,
    pub capture_path: PathBuf,
    pub profile_path: PathBuf,
    pub habit_updates: usize,
}

pub struct MatchRuntime {
    profile_store: JsonProfileStore,
    learner: OnlineHabitLearner,
    profile: OpponentProfile,
    recorder: TelemetryRecorder<RuntimeTelemetrySink>,
    options: RuntimeOptions,
    habit_updates: usize,
}

#[derive(Debug)]
enum RuntimeTelemetrySink {
    Jsonl(JsonlTelemetrySink),
    Deferred {
        path: PathBuf,
        sink: InMemoryTelemetrySink,
    },
}

impl RuntimeTelemetrySink {
    fn create(path: PathBuf, options: RuntimeOptions) -> Result<Self, TelemetryError> {
        if options.defer_capture_writes {
            Ok(Self::Deferred {
                path,
                sink: InMemoryTelemetrySink::default(),
            })
        } else {
            Ok(Self::Jsonl(JsonlTelemetrySink::create_with_flush(
                path,
                options.flush_each_write,
            )?))
        }
    }

    fn persist(self) -> Result<PathBuf, TelemetryError> {
        match self {
            Self::Jsonl(sink) => Ok(sink.path().to_path_buf()),
            Self::Deferred { path, sink } => {
                let mut jsonl = JsonlTelemetrySink::create(&path)?;
                for record in sink.into_records() {
                    jsonl.write_record(&record)?;
                }
                jsonl.flush()?;
                Ok(path)
            }
        }
    }
}

impl TelemetrySink for RuntimeTelemetrySink {
    fn write_record(&mut self, record: &TelemetryRecord) -> Result<(), TelemetryError> {
        match self {
            Self::Jsonl(sink) => sink.write_record(record),
            Self::Deferred { sink, .. } => sink.write_record(record),
        }
    }

    fn flush(&mut self) -> Result<(), TelemetryError> {
        match self {
            Self::Jsonl(sink) => sink.flush(),
            Self::Deferred { .. } => Ok(()),
        }
    }
}

impl MatchRuntime {
    pub fn start(
        paths: RuntimePaths,
        metadata: MatchMetadata,
        learner: OnlineHabitLearner,
        options: RuntimeOptions,
    ) -> Result<Self, RuntimeError> {
        Self::start_with_profile(paths, metadata, learner, options, None)
    }

    pub fn start_with_profile(
        paths: RuntimePaths,
        metadata: MatchMetadata,
        learner: OnlineHabitLearner,
        options: RuntimeOptions,
        profile: Option<OpponentProfile>,
    ) -> Result<Self, RuntimeError> {
        let profile_store = JsonProfileStore::new(paths.profiles().to_path_buf());
        let profile = match profile {
            Some(profile) => profile,
            None => profile_store
                .load(&metadata.opponent_key)?
                .unwrap_or_else(|| OpponentProfile::new(metadata.opponent_key.clone(), metadata.started_at)),
        };
        let sink = RuntimeTelemetrySink::create(paths.capture_path(&metadata), options)?;
        let recorder = TelemetryRecorder::begin(sink, metadata)?;

        Ok(Self {
            profile_store,
            learner,
            profile,
            recorder,
            options,
            habit_updates: 0,
        })
    }

    pub fn metadata(&self) -> &MatchMetadata {
        self.recorder.metadata()
    }

    pub fn profile(&self) -> &OpponentProfile {
        &self.profile
    }

    pub fn record_frame(&mut self, frame: FrameSnapshot) -> Result<(), RuntimeError> {
        if self.options.write_frame_telemetry {
            self.recorder.record_frame(frame)?;
        }
        Ok(())
    }

    pub fn record_frame_with_detector(
        &mut self,
        detector: &mut OpponentEventDetector,
        frame: FrameSnapshot,
        observed_at: OffsetDateTime,
    ) -> Result<usize, RuntimeError> {
        self.record_frame(frame.clone())?;

        let mut updates = 0;
        for event in detector.ingest_frame(&frame, observed_at) {
            if self.record_event(event)? {
                updates += 1;
            }
        }

        Ok(updates)
    }

    pub fn record_event(&mut self, event: TelemetryEvent) -> Result<bool, RuntimeError> {
        self.recorder.record_event(event.clone())?;
        let updated = self
            .learner
            .ingest_event(&mut self.profile, self.recorder.metadata(), &event);

        if updated {
            if self.options.checkpoint_profile_updates {
                self.profile_store.save(&self.profile)?;
            }
            self.habit_updates += 1;
        }

        Ok(updated)
    }

    pub fn finalize(self) -> Result<MatchRuntimeSummary, RuntimeError> {
        let match_id = self.recorder.metadata().match_id.clone();
        let opponent_key = self.profile.opponent_key.clone();
        let habit_updates = self.habit_updates;
        let profile_store = self.profile_store;
        let profile = self.profile;
        let sink = self.recorder.finalize()?;
        let capture_path = sink.persist()?;
        let profile_path = profile_store.save(&profile)?;

        Ok(MatchRuntimeSummary {
            match_id,
            opponent_key,
            capture_path,
            profile_path,
            habit_updates,
        })
    }
}

fn sanitize_component(value: &str) -> String {
    let cleaned = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();

    let trimmed = cleaned.trim_matches('_');

    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use time::macros::datetime;

    use super::*;
    use crate::{
        habits::HabitKind,
        profile::OnlineHabitLearner,
        runtime::RuntimeOptions,
        telemetry::{
            CombatantId, FacingDirection, FighterSnapshot, FrameSnapshot, HabitSample,
            MatchMetadata, Situation, StageRegion, TelemetryEvent, TelemetryEventKind, Vec2,
        },
    };

    #[test]
    fn match_runtime_persists_capture_and_profile() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "Session One".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        let mut runtime =
            MatchRuntime::start(
                paths.clone(),
                metadata,
                OnlineHabitLearner::default(),
                RuntimeOptions::default(),
            )
            .expect("runtime");

        runtime
            .record_frame(FrameSnapshot {
                frame_index: 1,
                match_time_ms: 16,
                fighters: Vec::new(),
                ai_decision: None,
            })
            .expect("frame");

        let updated = runtime
            .record_event(TelemetryEvent {
                frame_index: 2,
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        assert!(updated);

        let summary = runtime.finalize().expect("finalize");
        let capture = fs::read_to_string(&summary.capture_path).expect("capture");
        let profile = fs::read_to_string(&summary.profile_path).expect("profile");

        assert_eq!(summary.match_id, "match-001");
        assert_eq!(summary.opponent_key, "player1_default");
        assert_eq!(summary.habit_updates, 1);
        assert!(summary.capture_path.starts_with(paths.captures()));
        assert!(summary.profile_path.starts_with(paths.profiles()));
        assert_eq!(capture.lines().count(), 4);
        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn runtime_reuses_existing_profile_data() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        let first_summary = {
            let mut runtime =
                MatchRuntime::start(
                    paths.clone(),
                    metadata.clone(),
                    OnlineHabitLearner::default(),
                    RuntimeOptions::default(),
                )
                .expect("first runtime");
            runtime
                .record_event(TelemetryEvent {
                    frame_index: 1,
                    observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                    subject: CombatantId::Opponent,
                    kind: TelemetryEventKind::HabitSample(HabitSample {
                        habit: HabitKind::LandingShieldRate,
                        occurred: true,
                    }),
                })
                .expect("first event");
            runtime.finalize().expect("first finalize")
        };

        assert!(first_summary.profile_path.exists());

        let runtime = MatchRuntime::start(
            paths,
            metadata,
            OnlineHabitLearner::default(),
            RuntimeOptions::default(),
        )
        .expect("reload");

        assert!(runtime
            .profile()
            .global_trait(HabitKind::LandingShieldRate)
            .is_some());
    }

    #[test]
    fn runtime_can_learn_from_segmented_frames() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-2".to_string(),
            match_id: "match-002".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut runtime =
            MatchRuntime::start(
                paths,
                metadata,
                OnlineHabitLearner::default(),
                RuntimeOptions::default(),
            )
            .expect("runtime");
        let mut detector = OpponentEventDetector::default();

        let first_updates = runtime
            .record_frame_with_detector(
                &mut detector,
                frame(
                    10,
                    fighter_state(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter_state(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                ),
                datetime!(2026-03-06 00:00:00.016 UTC),
            )
            .expect("initial frame");
        let second_updates = runtime
            .record_frame_with_detector(
                &mut detector,
                frame(
                    11,
                    fighter_state(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter_state(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                ),
                datetime!(2026-03-06 00:00:00.032 UTC),
            )
            .expect("jump frame");

        let summary = runtime.finalize().expect("finalize");
        let profile = fs::read_to_string(summary.profile_path).expect("profile");

        assert_eq!(first_updates, 0);
        assert_eq!(second_updates, 1);
        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn runtime_can_skip_frame_telemetry_when_disabled() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-3".to_string(),
            match_id: "match-003".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut runtime = MatchRuntime::start(
            paths,
            metadata,
            OnlineHabitLearner::default(),
            RuntimeOptions::with_frame_telemetry(false),
        )
        .expect("runtime");

        runtime
            .record_frame(FrameSnapshot {
                frame_index: 1,
                match_time_ms: 16,
                fighters: Vec::new(),
                ai_decision: None,
            })
            .expect("frame");
        runtime
            .record_event(TelemetryEvent {
                frame_index: 2,
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        let summary = runtime.finalize().expect("finalize");
        let capture = fs::read_to_string(summary.capture_path).expect("capture");

        assert_eq!(capture.lines().count(), 3);
    }

    #[test]
    fn runtime_can_flush_capture_before_finalize() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-4".to_string(),
            match_id: "match-004".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let capture_path = paths.capture_path(&metadata);
        let mut runtime = MatchRuntime::start(
            paths,
            metadata,
            OnlineHabitLearner::default(),
            RuntimeOptions::with_frame_telemetry(false).with_flush_each_write(true),
        )
        .expect("runtime");

        runtime
            .record_event(TelemetryEvent {
                frame_index: 2,
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        let capture = fs::read_to_string(&capture_path).expect("capture before finalize");

        assert!(capture.contains("\"record_type\":\"match_start\""));
        assert!(capture.contains("\"event_kind\":\"habit_sample\""));

        let summary = runtime.finalize().expect("finalize");
        assert_eq!(summary.capture_path, capture_path);
    }

    #[test]
    fn runtime_can_defer_capture_writes_until_finalize() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-4b".to_string(),
            match_id: "match-004b".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let capture_path = paths.capture_path(&metadata);
        let mut runtime = MatchRuntime::start(
            paths,
            metadata,
            OnlineHabitLearner::default(),
            RuntimeOptions::new(false, true),
        )
        .expect("runtime");

        runtime
            .record_event(TelemetryEvent {
                frame_index: 2,
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        assert!(!capture_path.exists());

        let summary = runtime.finalize().expect("finalize");
        let capture = fs::read_to_string(&summary.capture_path).expect("capture after finalize");

        assert_eq!(summary.capture_path, capture_path);
        assert!(capture.contains("\"record_type\":\"match_start\""));
        assert!(capture.contains("\"event_kind\":\"habit_sample\""));
    }

    #[test]
    fn runtime_can_checkpoint_profile_updates_before_finalize() {
        let temp = tempfile::tempdir().expect("temp dir");
        let paths = RuntimePaths::from_root(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-5".to_string(),
            match_id: "match-005".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let profile_path = paths.profiles().join("player1_default.json");
        let mut runtime = MatchRuntime::start(
            paths,
            metadata,
            OnlineHabitLearner::default(),
            RuntimeOptions::with_frame_telemetry(false).with_checkpoint_profile_updates(true),
        )
        .expect("runtime");

        runtime
            .record_event(TelemetryEvent {
                frame_index: 2,
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            })
            .expect("event");

        let profile = fs::read_to_string(&profile_path).expect("profile before finalize");
        assert!(profile.contains("neutral_jump_rate"));

        let summary = runtime.finalize().expect("finalize");
        assert_eq!(summary.profile_path, profile_path);
    }

    fn frame(frame_index: u64, ai: FighterSnapshot, opponent: FighterSnapshot) -> FrameSnapshot {
        FrameSnapshot {
            frame_index,
            match_time_ms: frame_index * 16,
            fighters: vec![ai, opponent],
            ai_decision: None,
        }
    }

    fn fighter_state(
        fighter: CombatantId,
        x: f32,
        situation: Situation,
        action: &str,
    ) -> FighterSnapshot {
        FighterSnapshot {
            fighter,
            character: None,
            position: Vec2 { x, y: 0.0 },
            velocity: Vec2 { x: 0.0, y: 0.0 },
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
