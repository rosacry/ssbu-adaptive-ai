use super::*;

fn sample_rollup_region_delta(
    comparison_category: &str,
    total_differing_byte_count_delta: i64,
    scalar_kind: &str,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta {
    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x2000,
        end_address_hex: "0x2000".to_string(),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        left_present: true,
        right_present: true,
        left_comparison_category: Some(comparison_category.to_string()),
        right_comparison_category: Some(comparison_category.to_string()),
        common_region_classifications: vec!["live_counter".to_string()],
        left_region_classifications: vec!["live_counter".to_string()],
        right_region_classifications: vec!["live_counter".to_string()],
        common_field_kinds: vec!["enum".to_string()],
        left_field_kinds: vec!["enum".to_string()],
        right_field_kinds: vec!["enum".to_string()],
        common_categories: vec![comparison_category.to_string()],
        left_categories: vec![comparison_category.to_string()],
        right_categories: vec![comparison_category.to_string()],
        left_differing_experiment_count: 1,
        right_differing_experiment_count: 2,
        differing_experiment_count_delta: 1,
        left_total_differing_offset_count: 1,
        right_total_differing_offset_count: 2,
        total_differing_offset_count_delta: 1,
        left_total_differing_byte_count: 1,
        right_total_differing_byte_count: (1_i64 + total_differing_byte_count_delta) as usize,
        total_differing_byte_count_delta,
        left_max_offset_differing_byte_count: 1,
        right_max_offset_differing_byte_count: 2,
        max_offset_differing_byte_count_delta: 1,
        left_max_score: 4,
        right_max_score: 8,
        max_score_delta: 4,
        offset_deltas: vec![
            YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentOffsetDelta {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                left_present: true,
                right_present: true,
                common_state_classifications: vec!["live_counter".to_string()],
                left_state_classifications: vec!["live_counter".to_string()],
                right_state_classifications: vec!["live_counter".to_string()],
                common_scalar_kinds: vec![scalar_kind.to_string()],
                left_scalar_kinds: vec![scalar_kind.to_string()],
                right_scalar_kinds: vec![scalar_kind.to_string()],
                common_field_kinds: vec!["enum".to_string()],
                left_field_kinds: vec!["enum".to_string()],
                right_field_kinds: vec!["enum".to_string()],
                left_differing_experiment_count: 1,
                right_differing_experiment_count: 2,
                differing_experiment_count_delta: 1,
                left_total_differing_byte_count: 1,
                right_total_differing_byte_count: (1_i64 + total_differing_byte_count_delta)
                    as usize,
                total_differing_byte_count_delta,
                left_max_differing_byte_count: 1,
                right_max_differing_byte_count: 2,
                max_differing_byte_count_delta: 1,
                left_max_score: 4,
                right_max_score: 8,
                max_score_delta: 4,
            },
        ],
    }
}

fn sample_rollup_summary(
    right_right_target_label: &str,
    total_differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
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
            total_differing_byte_count,
            top_discriminator_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary {
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: right_right_target_label.to_string(),
            experiment_count: 1,
            report_paths: vec![],
            baseline_snapshot_count: 2,
            target_snapshot_count: 2,
            differing_regions: 1,
            total_differing_offset_count: 1,
            total_differing_byte_count,
            top_discriminator_regions: vec![],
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

#[test]
fn recommend_state_hypothesis_discriminator_rollup_experiment_label_pair_discriminators_orders_by_score()
{
    let comparison = YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport {
        root_directory: PathBuf::from("rollup-experiments"),
        left_summary: sample_rollup_summary("match_live", 1),
        right_summary: sample_rollup_summary("grand_finals", 4),
        strengthened_regions: vec![sample_rollup_region_delta(
            "strengthened",
            4,
            "u16_small_enum",
        )],
        weakened_regions: vec![],
        changed_regions: vec![
            YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta {
                base_address: 0x3000,
                base_address_hex: "0x3000".to_string(),
                end_address: 0x4000,
                end_address_hex: "0x4000".to_string(),
                ..sample_rollup_region_delta("changed", 2, "u8_small_enum")
            },
        ],
        left_only_regions: vec![],
        right_only_regions: vec![],
    };

    let report =
        recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
            &comparison,
            4,
            8,
        );

    assert_eq!(report.regions.len(), 2);
    assert_eq!(report.regions[0].comparison_category, "strengthened");
    assert_eq!(report.regions[0].base_address, 0x1000);
    assert_eq!(
        report.regions[0].top_offsets[0].scalar_kinds,
        vec!["u16_small_enum".to_string()]
    );
    assert!(report.regions[0].score > report.regions[1].score);
}
