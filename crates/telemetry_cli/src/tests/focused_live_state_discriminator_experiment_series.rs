use std::{fs, path::PathBuf};

use super::*;

fn write_json<T: serde::Serialize>(path: &PathBuf, value: &T) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    let bytes = serde_json::to_vec_pretty(value).expect("serialize");
    fs::write(path, bytes).expect("write");
}

#[test]
fn summarize_state_candidate_discriminator_experiment_series_tracks_changed_region() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-experiment-series-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let snapshot = |captured_at_unix_ms: u64, bytes: &[u8]| {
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
            captured_at_unix_ms,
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
                            live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, bytes),
                        },
                    ],
                },
            ],
        }
    };

    write_json(
        &temp_root.join("state-candidate-discriminator-rollup-live-0000-10.json"),
        &snapshot(10, &[0, 0]),
    );
    write_json(
        &temp_root.join("state-candidate-discriminator-rollup-live-0001-20.json"),
        &snapshot(20, &[1, 0]),
    );

    let snapshots =
        load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
            &temp_root,
        )
        .expect("load snapshots");
    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
            &temp_root,
            &snapshots,
        )
        .expect("summarize");

    assert_eq!(summary.snapshot_count, 2);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].top_offsets[0].total_differing_byte_count, 1);

    let _ = fs::remove_dir_all(&temp_root);
}
