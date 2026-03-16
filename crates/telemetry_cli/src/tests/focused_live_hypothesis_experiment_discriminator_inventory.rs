use super::*;

fn sample_discriminator_experiment_report(
    left_baseline_label: &str,
    left_target_label: &str,
    right_baseline_label: &str,
    right_target_label: &str,
    byte_count: usize,
    report_name: &str,
) -> (
    PathBuf,
    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentCaptureReport,
) {
    (
        PathBuf::from(format!(
            "hypothesis-discriminator-experiments/{report_name}/report.json"
        )),
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentCaptureReport {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_baseline_label: left_baseline_label.to_string(),
            left_target_label: left_target_label.to_string(),
            right_baseline_label: right_baseline_label.to_string(),
            right_target_label: right_target_label.to_string(),
            experiment_directory: PathBuf::from(format!(
                "hypothesis-discriminator-experiments/{report_name}"
            )),
            baseline_directory: PathBuf::from(format!(
                "hypothesis-discriminator-experiments/{report_name}/baseline"
            )),
            target_directory: PathBuf::from(format!(
                "hypothesis-discriminator-experiments/{report_name}/target"
            )),
            status_path: PathBuf::from(format!(
                "hypothesis-discriminator-experiments/{report_name}/status.json"
            )),
            experiment_report_path: PathBuf::from(format!(
                "hypothesis-discriminator-experiments/{report_name}/report.json"
            )),
            top_regions: 4,
            top_offsets_per_region: 8,
            result:
                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorTransitionReport {
                    baseline:
                        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport {
                            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
                            left_baseline_label: left_baseline_label.to_string(),
                            left_target_label: left_target_label.to_string(),
                            right_baseline_label: right_baseline_label.to_string(),
                            right_target_label: right_target_label.to_string(),
                            top_regions: 4,
                            top_offsets_per_region: 8,
                            directory: PathBuf::from(format!(
                                "hypothesis-discriminator-experiments/{report_name}/baseline"
                            )),
                            requested_count: 2,
                            interval_ms: 50,
                            snapshot_paths: vec![],
                            summary:
                                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
                                    directory: PathBuf::from(format!(
                                        "hypothesis-discriminator-experiments/{report_name}/baseline"
                                    )),
                                    snapshot_count: 2,
                                    earliest_captured_at_unix_ms: Some(10),
                                    latest_captured_at_unix_ms: Some(20),
                                    region_volatility: vec![],
                                },
                        },
                    target:
                        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport {
                            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
                            left_baseline_label: left_baseline_label.to_string(),
                            left_target_label: left_target_label.to_string(),
                            right_baseline_label: right_baseline_label.to_string(),
                            right_target_label: right_target_label.to_string(),
                            top_regions: 4,
                            top_offsets_per_region: 8,
                            directory: PathBuf::from(format!(
                                "hypothesis-discriminator-experiments/{report_name}/target"
                            )),
                            requested_count: 2,
                            interval_ms: 50,
                            snapshot_paths: vec![],
                            summary:
                                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
                                    directory: PathBuf::from(format!(
                                        "hypothesis-discriminator-experiments/{report_name}/target"
                                    )),
                                    snapshot_count: 2,
                                    earliest_captured_at_unix_ms: Some(30),
                                    latest_captured_at_unix_ms: Some(40),
                                    region_volatility: vec![],
                                },
                        },
                    pause_ms: 100,
                    comparison:
                        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport {
                            left_directory: PathBuf::from("left"),
                            right_directory: PathBuf::from("right"),
                            left_snapshot_count: 2,
                            right_snapshot_count: 2,
                            increased_volatility_regions: vec![
                                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta {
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
                                        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetDelta {
                                            offset: 0x10,
                                            offset_hex: "0x10".to_string(),
                                            address: 0x1010,
                                            address_hex: "0x1010".to_string(),
                                            state_classifications: vec!["live_counter".to_string()],
                                            scalar_kinds: vec!["u16_small_enum".to_string()],
                                            field_kinds: vec!["enum".to_string()],
                                            score: 42,
                                            left_changed_transition_count: 0,
                                            right_changed_transition_count: 1,
                                            left_total_differing_byte_count: 0,
                                            right_total_differing_byte_count: byte_count,
                                            left_max_differing_byte_count: 0,
                                            right_max_differing_byte_count: byte_count,
                                            observed_preview_hex: vec!["00 00".to_string(), "01 00".to_string()],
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
fn summarize_state_hypothesis_discriminator_experiment_reports_orders_by_total_bytes() {
    let reports = vec![
        sample_discriminator_experiment_report(
            "menu_idle",
            "menu_idle",
            "menu_idle",
            "training_idle",
            2,
            "a",
        ),
        sample_discriminator_experiment_report(
            "menu_idle",
            "menu_idle",
            "menu_idle",
            "training_idle",
            5,
            "b",
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
            &PathBuf::from("hypothesis-discriminator-experiments"),
            &reports,
        );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.label_pair_count, 1);
    assert_eq!(
        summary.entries[0].report_path,
        PathBuf::from("hypothesis-discriminator-experiments/b/report.json")
    );
    assert_eq!(summary.entries[0].total_differing_byte_count, 5);
}

#[test]
fn summarize_state_hypothesis_discriminator_experiment_label_pairs_aggregates_counts() {
    let reports = vec![
        sample_discriminator_experiment_report(
            "menu_idle",
            "menu_idle",
            "menu_idle",
            "training_idle",
            2,
            "a",
        ),
        sample_discriminator_experiment_report(
            "menu_idle",
            "menu_idle",
            "menu_idle",
            "training_idle",
            5,
            "b",
        ),
        sample_discriminator_experiment_report(
            "menu_idle",
            "menu_idle",
            "menu_idle",
            "match_live",
            3,
            "c",
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
            &PathBuf::from("hypothesis-discriminator-experiments"),
            &reports,
        );

    assert_eq!(summary.group_count, 2);
    assert_eq!(summary.groups[0].left_baseline_label, "menu_idle");
    assert_eq!(summary.groups[0].right_target_label, "training_idle");
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].differing_regions, 1);
    assert_eq!(
        summary.groups[0].top_discriminator_regions[0].differing_experiment_count,
        2
    );
    assert_eq!(
        summary.groups[0].top_discriminator_regions[0].top_offsets[0].differing_experiment_count,
        2
    );
    assert_eq!(
        summary.groups[0].top_discriminator_regions[0].comparison_category,
        "increased_volatility".to_string()
    );
}
