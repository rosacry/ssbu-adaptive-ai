use std::{fs, path::{Path, PathBuf}, thread, time::Duration};

use adaptive_core::{
    adaptation::ActionBiasKind,
    habits::HabitKind,
    profile::{DecayConfig, JsonProfileStore, OpponentProfile, ProfileStore},
    telemetry::{
        CombatantId, HabitSample, MatchMetadata, MatchSummary, TelemetryEvent, TelemetryEventKind,
        TelemetryRecord,
    },
};
use time::macros::datetime;

use crate::adaptive_learning::{ActiveLearningProfileSource, build_latest_adaptive_match_report};

fn temp_root(test_name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ssbu_adaptive_ai_{test_name}_{}_{}",
        std::process::id(),
        time::OffsetDateTime::now_utc().unix_timestamp_nanos(),
    ));
    fs::create_dir_all(&path).expect("create temp root");
    path
}

fn write_capture(
    path: &Path,
    metadata: MatchMetadata,
    events: Vec<TelemetryEvent>,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create capture directory");
    }

    let mut records = vec![TelemetryRecord::MatchStart(metadata.clone())];
    records.extend(events.into_iter().map(TelemetryRecord::Event));
    records.push(TelemetryRecord::MatchEnd(MatchSummary {
        match_id: metadata.match_id,
        total_frames: 0,
        total_events: (records.len() - 1) as u64,
        finished_at: metadata.started_at,
    }));

    let jsonl = records
        .into_iter()
        .map(|record| serde_json::to_string(&record).expect("serialize record"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(path, jsonl).expect("write capture");
}

fn habit_events(
    habit: HabitKind,
    true_count: usize,
    false_count: usize,
) -> Vec<TelemetryEvent> {
    let mut events = Vec::new();
    let started_at = datetime!(2026-03-12 18:00 UTC);

    for index in 0..true_count {
        events.push(TelemetryEvent {
            frame_index: index as u64,
            observed_at: started_at + time::Duration::seconds(index as i64),
            subject: CombatantId::Opponent,
            kind: TelemetryEventKind::HabitSample(HabitSample {
                habit,
                occurred: true,
            }),
        });
    }

    for index in 0..false_count {
        let frame_index = (true_count + index) as u64;
        events.push(TelemetryEvent {
            frame_index,
            observed_at: started_at + time::Duration::seconds(frame_index as i64),
            subject: CombatantId::Opponent,
            kind: TelemetryEventKind::HabitSample(HabitSample {
                habit,
                occurred: false,
            }),
        });
    }

    events
}

#[test]
fn latest_adaptive_match_report_prefers_newest_capture_and_uses_stored_profile() {
    let data_root = temp_root("latest_match_with_stored_profile");
    let old_capture_path = data_root.join("captures/session-old/match-001.jsonl");
    let latest_capture_path = data_root.join("captures/session-new/match-002.jsonl");

    write_capture(
        &old_capture_path,
        MatchMetadata {
            session_id: "session-old".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-12 17:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Link".to_string()),
            opponent_key: "old_opponent".to_string(),
        },
        habit_events(HabitKind::RollOutRate, 2, 2),
    );

    thread::sleep(Duration::from_millis(25));

    write_capture(
        &latest_capture_path,
        MatchMetadata {
            session_id: "session-new".to_string(),
            match_id: "match-002".to_string(),
            started_at: datetime!(2026-03-12 18:00 UTC),
            stage: Some("small_battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "training_partner_mario".to_string(),
        },
        habit_events(HabitKind::NeutralJumpRate, 8, 2),
    );

    let mut stored_profile = OpponentProfile::new(
        "training_partner_mario",
        datetime!(2026-03-12 18:05 UTC),
    );
    let decay = DecayConfig::default();
    for _ in 0..8 {
        stored_profile.observe_global(
            HabitKind::LandingShieldRate,
            true,
            datetime!(2026-03-12 18:05 UTC),
            decay,
        );
    }
    for _ in 0..2 {
        stored_profile.observe_global(
            HabitKind::LandingShieldRate,
            false,
            datetime!(2026-03-12 18:05 UTC),
            decay,
        );
    }

    JsonProfileStore::new(data_root.join("profiles"))
        .save(&stored_profile)
        .expect("save stored profile");

    let report = build_latest_adaptive_match_report(&data_root).expect("build report");

    assert_eq!(report.latest_capture_path, latest_capture_path);
    assert_eq!(report.capture_summary.metadata.match_id, "match-002");
    assert_eq!(
        report.latest_matchup_key.as_deref(),
        Some("captain_falcon_vs_mario")
    );
    assert_eq!(
        report.latest_capture_profile.top_global_traits[0].habit,
        HabitKind::NeutralJumpRate
    );
    assert!(report.stored_profile.is_some());
    assert_eq!(
        report.active_learning_profile_source,
        ActiveLearningProfileSource::StoredProfile
    );
    assert!(report
        .adaptation_plan
        .biases
        .iter()
        .any(|bias| bias.kind == ActionBiasKind::TomahawkGrab));
    fs::remove_dir_all(&data_root).expect("remove temp root");
}

#[test]
fn latest_adaptive_match_report_falls_back_to_latest_capture_profile() {
    let data_root = temp_root("latest_match_capture_fallback");
    let latest_capture_path = data_root.join("captures/session-001/match-001.jsonl");

    write_capture(
        &latest_capture_path,
        MatchMetadata {
            session_id: "session-001".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-12 19:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "no_profile_yet".to_string(),
        },
        habit_events(HabitKind::NeutralJumpRate, 12, 0),
    );

    let report = build_latest_adaptive_match_report(&data_root).expect("build report");

    assert_eq!(report.latest_capture_path, latest_capture_path);
    assert!(report.stored_profile.is_none());
    assert_eq!(
        report.active_learning_profile_source,
        ActiveLearningProfileSource::LatestCaptureProfile
    );
    assert!(report
        .adaptation_plan
        .biases
        .iter()
        .any(|bias| bias.kind == ActionBiasKind::AntiAirCoverage));
    fs::remove_dir_all(&data_root).expect("remove temp root");
}

#[test]
fn latest_adaptive_match_report_skips_newer_invalid_capture_files() {
    let data_root = temp_root("latest_match_skips_invalid");
    let valid_capture_path = data_root.join("captures/session-valid/match-001.jsonl");
    let invalid_capture_path = data_root.join("captures/session-invalid/match-002.jsonl");

    write_capture(
        &valid_capture_path,
        MatchMetadata {
            session_id: "session-valid".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-12 20:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "valid_opponent".to_string(),
        },
        habit_events(HabitKind::RollInRate, 6, 2),
    );

    thread::sleep(Duration::from_millis(25));

    if let Some(parent) = invalid_capture_path.parent() {
        fs::create_dir_all(parent).expect("create invalid capture directory");
    }
    fs::write(&invalid_capture_path, "{\"record_type\":\"event\"}\n").expect("write invalid capture");

    let report = build_latest_adaptive_match_report(&data_root).expect("build report");

    assert_eq!(report.latest_capture_path, valid_capture_path);
    assert_eq!(report.skipped_invalid_capture_paths, vec![invalid_capture_path]);
    fs::remove_dir_all(&data_root).expect("remove temp root");
}
