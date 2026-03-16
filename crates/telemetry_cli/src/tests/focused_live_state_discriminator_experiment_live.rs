use std::{fs, path::PathBuf};

use super::*;

#[test]
fn write_state_candidate_discriminator_experiment_label_pair_snapshot_persists_json() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-experiment-live-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let output_path = temp_root.join("snapshot.json");
    let report =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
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
                experiment_count: 1,
                report_paths: vec![],
                baseline_snapshot_count: 2,
                target_snapshot_count: 2,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 3,
                top_discriminator_regions: vec![],
            },
            right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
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
                    target_label: "grand_finals".to_string(),
                    experiment_count: 1,
                    report_paths: vec![],
                    total_series_snapshot_count: 2,
                    total_series_transition_count: 1,
                    candidate_region_count: 1,
                    top_regions: vec![],
                },
                experiment_count: 1,
                report_paths: vec![],
                baseline_snapshot_count: 2,
                target_snapshot_count: 2,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 5,
                top_discriminator_regions: vec![],
            },
            captured_at_unix_ms: 10,
            selected_process: None,
            top_regions: 1,
            top_offsets_per_region: 1,
            regions: vec![
                YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveRegionSnapshot {
                    comparison_category: "strengthened".to_string(),
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    comparison_categories: vec!["increased_volatility".to_string()],
                    score: 42,
                    differing_experiment_count_delta: 1,
                    total_differing_offset_count_delta: 1,
                    total_differing_byte_count_delta: 3,
                    max_offset_differing_byte_count_delta: 2,
                    offsets: vec![
                        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveOffsetValue {
                            offset: 0x10,
                            offset_hex: "0x10".to_string(),
                            address: 0x1010,
                            address_hex: "0x1010".to_string(),
                            classifications: vec!["live_counter".to_string()],
                            score: 42,
                            differing_experiment_count_delta: 1,
                            total_differing_byte_count_delta: 3,
                            max_differing_byte_count_delta: 2,
                            live: build_yuzu_focused_region_byte_probe_scalar_view(
                                0x1010,
                                &[1, 0],
                            ),
                        },
                    ],
                },
            ],
        };

    write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
        &output_path,
        &report,
    )
    .expect("write snapshot");

    let bytes = fs::read(&output_path).expect("read snapshot");
    let parsed: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport =
        serde_json::from_slice(&bytes).expect("parse snapshot");

    assert_eq!(parsed, report);

    let _ = fs::remove_dir_all(&temp_root);
}
