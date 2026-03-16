use std::{env, fs, path::PathBuf};

use super::*;

fn sample_state_model_live_snapshot() -> YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport {
    YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport {
        source_report_path: PathBuf::from("state-model.json"),
        root_directory: PathBuf::from("state-candidate-experiments"),
        baseline_label: "menu_idle".to_string(),
        training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        captured_at_unix_ms: 123,
        selected_process: None,
        top_regions: 1,
        top_offsets_per_region: 1,
        regions: vec![YuzuFocusedRegionByteProbeStateModelLiveRegionSnapshot {
            role: "match_bias".to_string(),
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "state_model".to_string(),
            classifications: vec!["live_counter".to_string()],
            training_present: false,
            match_present: true,
            training_occurrence_count: 0,
            match_occurrence_count: 2,
            training_max_combined_score: 0.0,
            match_max_combined_score: 0.91,
            model_score: 0.93,
            offsets: vec![YuzuFocusedRegionByteProbeStateModelLiveOffsetValue {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                classifications: vec!["live_counter".to_string()],
                training_occurrence_count: 0,
                match_occurrence_count: 2,
                training_max_combined_score: 0.0,
                match_max_combined_score: 0.91,
                model_score: 0.93,
                live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, &[1, 2, 3, 4]),
            }],
        }],
    }
}

#[test]
fn write_and_read_state_model_snapshot_round_trip() {
    let root = env::temp_dir().join(format!(
        "ssbu-state-model-live-test-{}",
        std::process::id()
    ));
    let output_path = root.join("snapshot.json");
    let snapshot = sample_state_model_live_snapshot();

    write_yuzu_focused_region_byte_probe_state_model_snapshot(&output_path, &snapshot)
        .expect("write snapshot");
    let loaded = read_yuzu_focused_region_byte_probe_state_model_snapshot(&output_path)
        .expect("read snapshot");

    assert_eq!(loaded, snapshot);

    let _ = fs::remove_dir_all(root);
}

#[test]
fn read_state_model_report_strips_utf8_bom() {
    let root = env::temp_dir().join(format!(
        "ssbu-state-model-report-bom-test-{}",
        std::process::id()
    ));
    let input_path = root.join("state-model.json");
    let report = YuzuFocusedRegionByteProbeStateModelReport {
        root_directory: PathBuf::from("state-candidate-experiments"),
        baseline_label: "menu_idle".to_string(),
        training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        top_regions: 1,
        top_offsets_per_region: 1,
        shared_gameplay_regions: vec![],
        training_bias_regions: vec![],
        match_bias_regions: vec![],
        integration_watchlist: vec![],
    };

    fs::create_dir_all(&root).expect("create root");
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend(serde_json::to_vec_pretty(&report).expect("serialize report"));
    fs::write(&input_path, bytes).expect("write report");

    let loaded =
        read_yuzu_focused_region_byte_probe_state_model_report(&input_path).expect("read report");
    assert_eq!(loaded, report);

    let _ = fs::remove_dir_all(root);
}
