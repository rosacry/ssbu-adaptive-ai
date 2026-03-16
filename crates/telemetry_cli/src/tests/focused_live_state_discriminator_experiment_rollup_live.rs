use std::{fs, path::PathBuf};

use super::*;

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
fn write_state_candidate_discriminator_experiment_rollup_live_snapshot_round_trips() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-rollup-live-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let report =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            left_summary: sample_rollup_label_pair_summary("match_live", "grand_finals"),
            right_summary: sample_rollup_label_pair_summary("match_live", "top_8"),
            captured_at_unix_ms: 123,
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
                            live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, &[1, 2]),
                        },
                    ],
                },
            ],
        };

    let path = temp_root.join("state-candidate-discriminator-rollup-live.json");
    write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
        &path,
        &report,
    )
    .expect("write snapshot");

    let parsed: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport =
        serde_json::from_slice(&fs::read(&path).expect("read snapshot")).expect("parse snapshot");
    assert_eq!(parsed, report);

    let _ = fs::remove_dir_all(&temp_root);
}
