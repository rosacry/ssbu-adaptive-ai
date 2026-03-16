use std::{fs, path::PathBuf};

use super::*;

#[test]
fn write_state_hypothesis_discriminator_experiment_label_pair_snapshot_persists_json() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-hypothesis-discriminator-rollup-live-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let output_path = temp_root.join("snapshot.json");
    let report =
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_summary: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary {
                left_baseline_label: "menu_idle".to_string(),
                left_target_label: "menu_idle".to_string(),
                right_baseline_label: "menu_idle".to_string(),
                right_target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![],
                baseline_snapshot_count: 2,
                target_snapshot_count: 2,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 3,
                top_discriminator_regions: vec![],
            },
            right_summary: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary {
                left_baseline_label: "menu_idle".to_string(),
                left_target_label: "menu_idle".to_string(),
                right_baseline_label: "menu_idle".to_string(),
                right_target_label: "match_live".to_string(),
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
                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveRegionSnapshot {
                    comparison_category: "strengthened".to_string(),
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    region_classifications: vec!["live_counter".to_string()],
                    field_kinds: vec!["enum".to_string()],
                    categories: vec!["increased_volatility".to_string()],
                    score: 42,
                    differing_experiment_count_delta: 1,
                    total_differing_offset_count_delta: 1,
                    total_differing_byte_count_delta: 3,
                    max_offset_differing_byte_count_delta: 2,
                    offsets: vec![
                        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveOffsetValue {
                            offset: 0x10,
                            offset_hex: "0x10".to_string(),
                            address: 0x1010,
                            address_hex: "0x1010".to_string(),
                            state_classifications: vec!["live_counter".to_string()],
                            scalar_kinds: vec!["u16_small_enum".to_string()],
                            field_kinds: vec!["enum".to_string()],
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

    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot(
        &output_path,
        &report,
    )
    .expect("write snapshot");

    let bytes = fs::read(&output_path).expect("read snapshot");
    let parsed: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport =
        serde_json::from_slice(&bytes).expect("parse snapshot");

    assert_eq!(parsed, report);

    let _ = fs::remove_dir_all(&temp_root);
}
