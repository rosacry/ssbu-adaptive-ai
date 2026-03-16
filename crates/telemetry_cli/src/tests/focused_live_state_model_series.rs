use std::path::PathBuf;

use super::*;

fn sample_state_model_snapshot(
    captured_at_unix_ms: u64,
    live_bytes: &[u8],
) -> YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport {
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
        captured_at_unix_ms,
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
                live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, live_bytes),
            }],
        }],
    }
}

#[test]
fn summarize_state_model_snapshots_tracks_changed_bytes() {
    let directory = PathBuf::from("state-model-series");
    let snapshots = vec![
        (
            PathBuf::from("snapshot-0000.json"),
            sample_state_model_snapshot(10, &[1, 0]),
        ),
        (
            PathBuf::from("snapshot-0001.json"),
            sample_state_model_snapshot(20, &[2, 0]),
        ),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_state_model_snapshots(
        &directory,
        &snapshots,
    )
    .expect("summarize");

    assert_eq!(summary.snapshot_count, 2);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].role, "match_bias");
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].total_differing_byte_count, 1);
    assert_eq!(summary.region_volatility[0].top_offsets.len(), 1);
    assert_eq!(summary.region_volatility[0].top_offsets[0].address, 0x1010);
    assert_eq!(
        summary.region_volatility[0].top_offsets[0].total_differing_byte_count,
        1
    );
}
