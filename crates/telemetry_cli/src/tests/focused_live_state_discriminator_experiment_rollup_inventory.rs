use super::*;

fn sample_discriminator_pair_summary(
    right_target: &str,
    byte_count: usize,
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
        total_differing_byte_count: byte_count,
        top_discriminator_regions: vec![],
    }
}

fn sample_discriminator_rollup_experiment_report(
    left_right_target: &str,
    right_right_target: &str,
    byte_count: usize,
    report_name: &str,
) -> (
    PathBuf,
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
) {
    (
        PathBuf::from(format!(
            "state-candidate-discriminator-rollup-experiments/{report_name}/report.json"
        )),
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            left_summary: sample_discriminator_pair_summary(left_right_target, byte_count),
            right_summary: sample_discriminator_pair_summary(right_right_target, byte_count),
            experiment_directory: PathBuf::from(format!(
                "state-candidate-discriminator-rollup-experiments/{report_name}"
            )),
            baseline_directory: PathBuf::from(format!(
                "state-candidate-discriminator-rollup-experiments/{report_name}/baseline"
            )),
            target_directory: PathBuf::from(format!(
                "state-candidate-discriminator-rollup-experiments/{report_name}/target"
            )),
            status_path: PathBuf::from(format!(
                "state-candidate-discriminator-rollup-experiments/{report_name}/status.json"
            )),
            experiment_report_path: PathBuf::from(format!(
                "state-candidate-discriminator-rollup-experiments/{report_name}/report.json"
            )),
            top_regions: 4,
            top_offsets_per_region: 8,
            result: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorTransitionReport {
                baseline: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport {
                    root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
                    left_summary: sample_discriminator_pair_summary(left_right_target, byte_count),
                    right_summary: sample_discriminator_pair_summary(right_right_target, byte_count),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    directory: PathBuf::from("baseline"),
                    requested_count: 2,
                    interval_ms: 50,
                    snapshot_paths: vec![],
                    summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary {
                        directory: PathBuf::from("baseline"),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(10),
                        latest_captured_at_unix_ms: Some(20),
                        region_volatility: vec![],
                    },
                },
                target: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport {
                    root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
                    left_summary: sample_discriminator_pair_summary(left_right_target, byte_count),
                    right_summary: sample_discriminator_pair_summary(right_right_target, byte_count),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    directory: PathBuf::from("target"),
                    requested_count: 2,
                    interval_ms: 50,
                    snapshot_paths: vec![],
                    summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary {
                        directory: PathBuf::from("target"),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(30),
                        latest_captured_at_unix_ms: Some(40),
                        region_volatility: vec![],
                    },
                },
                pause_ms: 100,
                comparison: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesComparisonReport {
                    left_directory: PathBuf::from("left"),
                    right_directory: PathBuf::from("right"),
                    left_snapshot_count: 2,
                    right_snapshot_count: 2,
                    increased_volatility_regions: vec![
                        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta {
                            comparison_category: "strengthened".to_string(),
                            base_address: 0x1000,
                            base_address_hex: "0x1000".to_string(),
                            end_address: 0x2000,
                            end_address_hex: "0x2000".to_string(),
                            signatures: vec!["sig_a".to_string()],
                            selection_reason: "stable".to_string(),
                            classifications: vec!["transition_anchor".to_string()],
                            comparison_categories: vec!["increased_volatility".to_string()],
                            score: 42,
                            left_snapshot_presence_count: 2,
                            right_snapshot_presence_count: 2,
                            left_transition_count: 1,
                            right_transition_count: 1,
                            left_changed_transition_count: 0,
                            right_changed_transition_count: 1,
                            left_total_differing_offset_count: 0,
                            right_total_differing_offset_count: 1,
                            left_total_differing_byte_count: 0,
                            right_total_differing_byte_count: byte_count,
                            left_max_offset_differing_byte_count: 0,
                            right_max_offset_differing_byte_count: byte_count,
                            offset_deltas: vec![
                                YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetDelta {
                                    offset: 0x10,
                                    offset_hex: "0x10".to_string(),
                                    address: 0x1010,
                                    address_hex: "0x1010".to_string(),
                                    classifications: vec!["transition_anchor".to_string()],
                                    left_changed_transition_count: 0,
                                    right_changed_transition_count: 1,
                                    left_total_differing_byte_count: 0,
                                    right_total_differing_byte_count: byte_count,
                                    left_max_differing_byte_count: 0,
                                    right_max_differing_byte_count: byte_count,
                                    observed_preview_hex: vec!["00".to_string(), "01".to_string()],
                                },
                            ],
                        },
                    ],
                    decreased_volatility_regions: vec![],
                    changed_regions: vec![],
                    left_only_regions: vec![],
                    right_only_regions: vec![],
                },
            },
        },
    )
}

#[test]
fn summarize_state_candidate_discriminator_rollup_experiment_reports_orders_by_total_bytes() {
    let reports = vec![
        sample_discriminator_rollup_experiment_report("match_live", "grand_finals", 2, "a"),
        sample_discriminator_rollup_experiment_report("match_live", "grand_finals", 5, "b"),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
            &PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            &reports,
        );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.label_pair_count, 1);
    assert_eq!(
        summary.entries[0].report_path,
        PathBuf::from("state-candidate-discriminator-rollup-experiments/b/report.json")
    );
    assert_eq!(summary.entries[0].total_differing_byte_count, 5);
}

#[test]
fn summarize_state_candidate_discriminator_rollup_experiment_label_pairs_aggregates_counts() {
    let reports = vec![
        sample_discriminator_rollup_experiment_report("match_live", "grand_finals", 2, "a"),
        sample_discriminator_rollup_experiment_report("match_live", "grand_finals", 5, "b"),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
            &PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            &reports,
        );

    assert_eq!(summary.group_count, 1);
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].differing_regions, 1);
    assert_eq!(summary.groups[0].total_differing_byte_count, 7);
    assert_eq!(
        summary.groups[0].top_discriminator_regions[0].top_offsets[0]
            .total_differing_byte_count,
        7
    );
}
