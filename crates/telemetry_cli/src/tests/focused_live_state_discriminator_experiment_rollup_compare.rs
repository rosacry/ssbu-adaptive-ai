use super::*;

fn sample_pair_summary(
    right_target_label: &str,
    differing_experiment_count: usize,
    total_differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
        left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: differing_experiment_count,
            report_paths: vec![],
            total_series_snapshot_count: 2 * differing_experiment_count,
            total_series_transition_count: differing_experiment_count,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: right_target_label.to_string(),
            experiment_count: differing_experiment_count,
            report_paths: vec![],
            total_series_snapshot_count: 2 * differing_experiment_count,
            total_series_transition_count: differing_experiment_count,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        experiment_count: differing_experiment_count,
        report_paths: vec![],
        baseline_snapshot_count: 2 * differing_experiment_count,
        target_snapshot_count: 2 * differing_experiment_count,
        differing_regions: 1,
        total_differing_offset_count: differing_experiment_count,
        total_differing_byte_count,
        top_discriminator_regions: vec![],
    }
}

fn sample_rollup_experiment_label_pair_summary(
    left_left_target_label: &str,
    left_right_target_label: &str,
    right_left_target_label: &str,
    right_right_target_label: &str,
    differing_experiment_count: usize,
    total_differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary
{
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
        left_summary: sample_pair_summary(left_right_target_label, differing_experiment_count, total_differing_byte_count),
        right_summary: sample_pair_summary(right_right_target_label, differing_experiment_count, total_differing_byte_count),
        experiment_count: differing_experiment_count,
        report_paths: vec![PathBuf::from(format!(
            "rollup-{left_left_target_label}-{left_right_target_label}-{right_left_target_label}-{right_right_target_label}/report.json"
        ))],
        baseline_snapshot_count: 2 * differing_experiment_count,
        target_snapshot_count: 2 * differing_experiment_count,
        differing_regions: 1,
        total_differing_offset_count: differing_experiment_count,
        total_differing_byte_count,
        top_discriminator_regions: vec![
            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion {
                comparison_category: "increased_volatility".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                classifications: vec!["transition_anchor".to_string()],
                comparison_categories: vec!["increased_volatility".to_string()],
                differing_experiment_count,
                total_differing_offset_count: differing_experiment_count,
                total_differing_byte_count,
                max_offset_differing_byte_count: total_differing_byte_count,
                top_offsets: vec![
                    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        classifications: vec!["transition_anchor".to_string()],
                        differing_experiment_count,
                        total_differing_byte_count,
                        max_differing_byte_count: total_differing_byte_count,
                    },
                ],
            },
        ],
    }
}

#[test]
fn compare_state_candidate_discriminator_rollup_experiment_label_pairs_reports_strengthened_region()
{
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary {
        root_directory: PathBuf::from("rollup-experiments"),
        group_count: 2,
        groups: vec![
            sample_rollup_experiment_label_pair_summary(
                "training_idle",
                "match_live",
                "training_idle",
                "grand_finals",
                1,
                2,
            ),
            sample_rollup_experiment_label_pair_summary(
                "training_idle",
                "match_live",
                "training_idle",
                "top_8",
                2,
                5,
            ),
        ],
    };

    let comparison =
        compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
            &summary,
            "menu_idle",
            "training_idle",
            "menu_idle",
            "match_live",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "grand_finals",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "match_live",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "top_8",
        )
        .expect("compare rollup label pairs");

    assert_eq!(comparison.strengthened_regions.len(), 1);
    assert_eq!(
        comparison.strengthened_regions[0].total_differing_byte_count_delta,
        3
    );
    assert_eq!(
        comparison.strengthened_regions[0].offset_deltas[0].differing_experiment_count_delta,
        1
    );
}

#[test]
fn compare_state_candidate_discriminator_rollup_experiment_label_pairs_self_compare_is_empty() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary {
        root_directory: PathBuf::from("rollup-experiments"),
        group_count: 1,
        groups: vec![sample_rollup_experiment_label_pair_summary(
            "training_idle",
            "match_live",
            "training_idle",
            "grand_finals",
            1,
            2,
        )],
    };

    let comparison =
        compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
            &summary,
            "menu_idle",
            "training_idle",
            "menu_idle",
            "match_live",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "grand_finals",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "match_live",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "grand_finals",
        )
        .expect("compare rollup label pairs");

    assert!(comparison.strengthened_regions.is_empty());
    assert!(comparison.weakened_regions.is_empty());
    assert!(comparison.changed_regions.is_empty());
    assert!(comparison.left_only_regions.is_empty());
    assert!(comparison.right_only_regions.is_empty());
}
