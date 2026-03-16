use std::{fs, path::PathBuf};

use super::*;

#[test]
fn write_state_candidate_label_pair_discriminator_snapshot_persists_json() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-live-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let output_path = temp_root.join("snapshot.json");
    let report = YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport {
        root_directory: PathBuf::from("state-candidate-experiments"),
        left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        captured_at_unix_ms: 10,
        selected_process: None,
        top_regions: 1,
        top_offsets_per_region: 1,
        regions: vec![YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveRegionSnapshot {
            comparison_category: "strengthened".to_string(),
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            classifications: vec!["transition_anchor".to_string()],
            score: 1.2,
            occurrence_count_delta: 1,
            total_combined_score_delta: 0.2,
            max_combined_score_delta: 0.25,
            offsets: vec![YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveOffsetValue {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                classifications: vec!["transition_anchor".to_string()],
                score: 1.2,
                occurrence_count_delta: 1,
                total_combined_score_delta: 0.2,
                max_combined_score_delta: 0.25,
                live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, &[1, 0]),
            }],
        }],
    };

    write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot(
        &output_path,
        &report,
    )
    .expect("write snapshot");

    let bytes = fs::read(&output_path).expect("read snapshot");
    let parsed: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport =
        serde_json::from_slice(&bytes).expect("parse snapshot");

    assert_eq!(parsed, report);

    let _ = fs::remove_dir_all(&temp_root);
}
