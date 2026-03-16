use std::{fs, path::PathBuf};

use super::*;

fn write_json<T: serde::Serialize>(path: &PathBuf, value: &T) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    let bytes = serde_json::to_vec_pretty(value).expect("serialize");
    fs::write(path, bytes).expect("write");
}

fn sample_state_candidate_label_pair_summary(
    baseline_label: &str,
    target_label: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_count: 1,
        report_paths: vec![],
        total_series_snapshot_count: 2,
        total_series_transition_count: 1,
        candidate_region_count: 1,
        top_regions: vec![],
    }
}

fn sample_discriminator_experiment_label_pair_summary(
    left_right_target: &str,
    _right_right_target: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
        left_summary: sample_state_candidate_label_pair_summary("menu_idle", "training_idle"),
        right_summary: sample_state_candidate_label_pair_summary("menu_idle", left_right_target),
        experiment_count: 1,
        report_paths: vec![],
        baseline_snapshot_count: 2,
        target_snapshot_count: 2,
        differing_regions: 1,
        total_differing_offset_count: 1,
        total_differing_byte_count: 4,
        top_discriminator_regions: vec![],
    }
}

fn sample_rollup_label_pair_summary(
    left_right_target: &str,
    right_right_target: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary
{
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
        left_summary: sample_discriminator_experiment_label_pair_summary(
            left_right_target,
            right_right_target,
        ),
        right_summary: sample_discriminator_experiment_label_pair_summary("top_8", "top_16"),
        experiment_count: 1,
        report_paths: vec![],
        baseline_snapshot_count: 2,
        target_snapshot_count: 2,
        differing_regions: 1,
        total_differing_offset_count: 1,
        total_differing_byte_count: 5,
        top_discriminator_regions: vec![],
    }
}

#[test]
fn summarize_state_candidate_discriminator_experiment_rollup_series_tracks_changed_region() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-rollup-series-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let snapshot = |captured_at_unix_ms: u64, bytes: &[u8]| {
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            left_summary: sample_rollup_label_pair_summary("match_live", "grand_finals"),
            right_summary: sample_rollup_label_pair_summary("match_live", "top_8"),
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
        load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
            &temp_root,
        )
        .expect("load snapshots");
    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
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
