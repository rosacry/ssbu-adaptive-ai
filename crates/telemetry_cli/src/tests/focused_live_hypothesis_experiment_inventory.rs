use super::*;

fn sample_hypothesis_live_experiment_report(
    baseline_label: &str,
    target_label: &str,
    byte_count: usize,
    report_name: &str,
) -> (
    PathBuf,
    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport,
) {
    (
        PathBuf::from(format!("hypothesis-experiments/{report_name}/report.json")),
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport {
            root_directory: PathBuf::from("hypothesis-experiments"),
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            experiment_directory: PathBuf::from(format!("hypothesis-experiments/{report_name}")),
            baseline_directory: PathBuf::from(format!(
                "hypothesis-experiments/{report_name}/baseline"
            )),
            target_directory: PathBuf::from(format!(
                "hypothesis-experiments/{report_name}/target"
            )),
            status_path: PathBuf::from(format!(
                "hypothesis-experiments/{report_name}/status.json"
            )),
            experiment_report_path: PathBuf::from(format!(
                "hypothesis-experiments/{report_name}/report.json"
            )),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
            result: YuzuFocusedRegionByteProbeStateHypothesisLiveTransitionReport {
                baseline: YuzuFocusedRegionByteProbeStateHypothesisLiveWatchlistSeriesCaptureReport {
                    root_directory: PathBuf::from("hypothesis-experiments"),
                    baseline_label: baseline_label.to_string(),
                    target_label: target_label.to_string(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    directory: PathBuf::from(format!(
                        "hypothesis-experiments/{report_name}/baseline"
                    )),
                    requested_count: 2,
                    interval_ms: 50,
                    snapshot_paths: vec![],
                    summary: YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesSummary {
                        directory: PathBuf::from(format!(
                            "hypothesis-experiments/{report_name}/baseline"
                        )),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(10),
                        latest_captured_at_unix_ms: Some(20),
                        region_volatility: vec![],
                    },
                },
                target: YuzuFocusedRegionByteProbeStateHypothesisLiveWatchlistSeriesCaptureReport {
                    root_directory: PathBuf::from("hypothesis-experiments"),
                    baseline_label: baseline_label.to_string(),
                    target_label: target_label.to_string(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    directory: PathBuf::from(format!(
                        "hypothesis-experiments/{report_name}/target"
                    )),
                    requested_count: 2,
                    interval_ms: 50,
                    snapshot_paths: vec![],
                    summary: YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesSummary {
                        directory: PathBuf::from(format!(
                            "hypothesis-experiments/{report_name}/target"
                        )),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(30),
                        latest_captured_at_unix_ms: Some(40),
                        region_volatility: vec![],
                    },
                },
                pause_ms: 100,
                comparison: YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesComparisonReport {
                    left_directory: PathBuf::from("left"),
                    right_directory: PathBuf::from("right"),
                    left_snapshot_count: 2,
                    right_snapshot_count: 2,
                    increased_volatility_regions: vec![
                        YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta {
                            base_address: 0x1000,
                            base_address_hex: "0x1000".to_string(),
                            end_address: 0x2000,
                            end_address_hex: "0x2000".to_string(),
                            signatures: vec!["sig_a".to_string()],
                            selection_reason: "stable".to_string(),
                            region_classifications: vec!["live_counter".to_string()],
                            field_kinds: vec!["enum".to_string()],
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
                                YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesOffsetDelta {
                                    offset: 0x10,
                                    offset_hex: "0x10".to_string(),
                                    address: 0x1010,
                                    address_hex: "0x1010".to_string(),
                                    state_classifications: vec!["live_counter".to_string()],
                                    scalar_kinds: vec!["u16_small_enum".to_string()],
                                    field_kinds: vec!["enum".to_string()],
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
fn summarize_state_hypothesis_live_experiment_reports_orders_by_total_bytes() {
    let reports = vec![
        sample_hypothesis_live_experiment_report("menu_idle", "training_idle", 2, "a"),
        sample_hypothesis_live_experiment_report("menu_idle", "training_idle", 5, "b"),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
            &PathBuf::from("hypothesis-experiments"),
            &reports,
        );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.label_pair_count, 1);
    assert_eq!(
        summary.entries[0].report_path,
        PathBuf::from("hypothesis-experiments/b/report.json")
    );
    assert_eq!(summary.entries[0].total_differing_byte_count, 5);
}

#[test]
fn summarize_state_hypothesis_live_experiment_label_pairs_aggregates_counts() {
    let reports = vec![
        sample_hypothesis_live_experiment_report("menu_idle", "training_idle", 2, "a"),
        sample_hypothesis_live_experiment_report("menu_idle", "training_idle", 5, "b"),
        sample_hypothesis_live_experiment_report("menu_idle", "match_live", 3, "c"),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
        &PathBuf::from("hypothesis-experiments"),
        &reports,
    );

    assert_eq!(summary.group_count, 2);
    assert_eq!(summary.groups[0].baseline_label, "menu_idle");
    assert_eq!(summary.groups[0].target_label, "training_idle");
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].differing_regions, 1);
    assert_eq!(summary.groups[0].top_hypothesis_regions[0].differing_experiment_count, 2);
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].differing_experiment_count,
        2
    );
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].categories,
        vec!["increased_volatility".to_string()]
    );
}
