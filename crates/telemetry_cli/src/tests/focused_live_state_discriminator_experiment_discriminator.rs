use std::path::PathBuf;

use super::*;

fn sample_discriminator_label_pair_summary(
    left_baseline_label: &str,
    left_target_label: &str,
    right_baseline_label: &str,
    right_target_label: &str,
    differing_experiment_count: usize,
    total_differing_byte_count: usize,
    classification: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
        left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: left_baseline_label.to_string(),
            target_label: left_target_label.to_string(),
            experiment_count: differing_experiment_count,
            report_paths: vec![],
            total_series_snapshot_count: 2 * differing_experiment_count,
            total_series_transition_count: differing_experiment_count,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: right_baseline_label.to_string(),
            target_label: right_target_label.to_string(),
            experiment_count: differing_experiment_count,
            report_paths: vec![],
            total_series_snapshot_count: 2 * differing_experiment_count,
            total_series_transition_count: differing_experiment_count,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        experiment_count: differing_experiment_count,
        report_paths: vec![PathBuf::from(format!(
            "{left_baseline_label}-{left_target_label}-{right_baseline_label}-{right_target_label}/report.json"
        ))],
        baseline_snapshot_count: 2 * differing_experiment_count,
        target_snapshot_count: 2 * differing_experiment_count,
        differing_regions: 1,
        total_differing_offset_count: differing_experiment_count,
        total_differing_byte_count,
        top_discriminator_regions: vec![
            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryRegion {
                comparison_categories: vec!["increased_volatility".to_string()],
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                classifications: vec![classification.to_string()],
                differing_experiment_count,
                total_differing_offset_count: differing_experiment_count,
                total_differing_byte_count,
                max_offset_differing_byte_count: total_differing_byte_count,
                top_offsets: vec![
                    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        classifications: vec![classification.to_string()],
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
fn recommend_state_candidate_discriminator_experiment_label_pair_discriminators_reports_ranked_region() {
    let summary =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairInventorySummary {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            group_count: 2,
            groups: vec![
                sample_discriminator_label_pair_summary(
                    "menu_idle",
                    "training_idle",
                    "menu_idle",
                    "match_live",
                    1,
                    2,
                    "transition_anchor",
                ),
                sample_discriminator_label_pair_summary(
                    "menu_idle",
                    "training_idle",
                    "menu_idle",
                    "grand_finals",
                    2,
                    5,
                    "live_counter",
                ),
            ],
        };
    let comparison =
        compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
            &summary,
            "menu_idle",
            "training_idle",
            "menu_idle",
            "match_live",
            "menu_idle",
            "training_idle",
            "menu_idle",
            "grand_finals",
        )
        .expect("compare");

    let report =
        recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
            &comparison,
            4,
            8,
        );

    assert_eq!(report.regions.len(), 1);
    assert_eq!(report.regions[0].comparison_category, "strengthened");
    assert_eq!(report.regions[0].score, 40);
    assert_eq!(report.regions[0].top_offsets[0].score, 38);
    assert_eq!(
        report.regions[0].top_offsets[0].classifications,
        vec!["live_counter".to_string(), "transition_anchor".to_string()]
    );
}
