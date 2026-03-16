use super::*;

fn sample_pair_summary(
    right_target: &str,
    total_differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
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
            target_label: right_target.to_string(),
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
        total_differing_byte_count,
        top_discriminator_regions: vec![],
    }
}

fn sample_rollup_comparison(
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport
{
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport {
        root_directory: PathBuf::from("rollup-experiments"),
        left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
            left_summary: sample_pair_summary("match_live", 2),
            right_summary: sample_pair_summary("grand_finals", 5),
            experiment_count: 1,
            report_paths: vec![],
            baseline_snapshot_count: 2,
            target_snapshot_count: 2,
            differing_regions: 1,
            total_differing_offset_count: 1,
            total_differing_byte_count: 2,
            top_discriminator_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
            left_summary: sample_pair_summary("match_live", 5),
            right_summary: sample_pair_summary("top_8", 5),
            experiment_count: 1,
            report_paths: vec![],
            baseline_snapshot_count: 2,
            target_snapshot_count: 2,
            differing_regions: 1,
            total_differing_offset_count: 1,
            total_differing_byte_count: 5,
            top_discriminator_regions: vec![],
        },
        strengthened_regions: vec![
            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                left_present: true,
                right_present: true,
                left_comparison_category: Some("increased_volatility".to_string()),
                right_comparison_category: Some("increased_volatility".to_string()),
                common_classifications: vec!["transition_anchor".to_string()],
                left_classifications: vec!["transition_anchor".to_string()],
                right_classifications: vec!["transition_anchor".to_string()],
                common_comparison_categories: vec!["increased_volatility".to_string()],
                left_comparison_categories: vec!["increased_volatility".to_string()],
                right_comparison_categories: vec!["increased_volatility".to_string()],
                left_differing_experiment_count: 1,
                right_differing_experiment_count: 2,
                differing_experiment_count_delta: 1,
                left_total_differing_offset_count: 1,
                right_total_differing_offset_count: 2,
                total_differing_offset_count_delta: 1,
                left_total_differing_byte_count: 2,
                right_total_differing_byte_count: 5,
                total_differing_byte_count_delta: 3,
                left_max_offset_differing_byte_count: 2,
                right_max_offset_differing_byte_count: 5,
                max_offset_differing_byte_count_delta: 3,
                offset_deltas: vec![
                    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        left_present: true,
                        right_present: true,
                        common_classifications: vec!["transition_anchor".to_string()],
                        left_classifications: vec!["transition_anchor".to_string()],
                        right_classifications: vec!["transition_anchor".to_string()],
                        left_differing_experiment_count: 1,
                        right_differing_experiment_count: 2,
                        differing_experiment_count_delta: 1,
                        left_total_differing_byte_count: 2,
                        right_total_differing_byte_count: 5,
                        total_differing_byte_count_delta: 3,
                        left_max_differing_byte_count: 2,
                        right_max_differing_byte_count: 5,
                        max_differing_byte_count_delta: 3,
                    },
                ],
            },
        ],
        weakened_regions: vec![],
        changed_regions: vec![],
        left_only_regions: vec![],
        right_only_regions: vec![],
    }
}

#[test]
fn recommend_state_candidate_discriminator_rollup_experiment_label_pair_discriminators_ranks_region() {
    let report =
        recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
            &sample_rollup_comparison(),
            4,
            8,
        );

    assert_eq!(report.regions.len(), 1);
    assert_eq!(report.regions[0].base_address, 0x1000);
    assert_eq!(report.regions[0].top_offsets.len(), 1);
    assert!(report.regions[0].score > 0);
    assert_eq!(report.regions[0].top_offsets[0].offset, 0x10);
}
