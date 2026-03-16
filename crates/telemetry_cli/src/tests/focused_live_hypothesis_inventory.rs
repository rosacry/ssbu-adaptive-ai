use super::*;

fn sample_state_candidate_hypothesis_report(
    baseline_label: &str,
    target_label: &str,
    confidence: f64,
    report_name: &str,
    scalar_kind: &str,
) -> (
    PathBuf,
    YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
    YuzuFocusedRegionByteProbeStateHypothesisReport,
) {
    let report_path = PathBuf::from(format!("hypothesis-root/{report_name}/report.json"));
    let experiment_directory = PathBuf::from(format!("hypothesis-root/{report_name}"));
    let series_directory = experiment_directory.join("series");
    let candidate_report = YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport {
        root_directory: PathBuf::from("probe-root"),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_directory: experiment_directory.clone(),
        series_directory: series_directory.clone(),
        status_path: experiment_directory.join("status.json"),
        experiment_report_path: report_path.clone(),
        series: YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport {
            root_directory: PathBuf::from("probe-root"),
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
            directory: series_directory.clone(),
            requested_count: 3,
            interval_ms: 100,
            snapshot_paths: vec![],
            summary: YuzuFocusedRegionByteProbeLiveSeriesSummary {
                directory: series_directory.clone(),
                snapshot_count: 3,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(20),
                region_volatility: vec![],
            },
        },
        result: YuzuFocusedRegionByteProbeStateCandidateReport {
            root_directory: PathBuf::from("probe-root"),
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            series_directory: series_directory.clone(),
            experiment_count: 1,
            series_snapshot_count: 3,
            series_transition_count: 2,
            top_regions: 4,
            top_offsets_per_region: 8,
            candidate_regions: vec![],
        },
    };
    let hypothesis_report = YuzuFocusedRegionByteProbeStateHypothesisReport {
        experiment_report_path: report_path.clone(),
        series_directory,
        top_regions: 4,
        top_offsets_per_region: 8,
        top_interpretations_per_offset: 3,
        regions: vec![YuzuFocusedRegionByteProbeStateHypothesisRegion {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            region_classification: "live_counter".to_string(),
            confidence,
            top_offsets: vec![YuzuFocusedRegionByteProbeStateHypothesisOffset {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                state_classification: "live_counter".to_string(),
                scalar_kind: Some(scalar_kind.to_string()),
                field_kind: "enum".to_string(),
                confidence,
                candidate_score: confidence - 0.1,
                scalar_score: Some(confidence - 0.2),
                sample_count: 3,
                observed_preview_hex: vec!["0100".to_string(), "0200".to_string()],
            }],
        }],
    };

    (report_path, candidate_report, hypothesis_report)
}

#[test]
fn summarize_state_hypothesis_experiment_reports_orders_by_top_confidence() {
    let reports = vec![
        sample_state_candidate_hypothesis_report(
            "menu_idle",
            "training_idle",
            0.71,
            "a",
            "u16_small_enum",
        ),
        sample_state_candidate_hypothesis_report(
            "menu_idle",
            "training_idle",
            0.93,
            "b",
            "u16_small_enum",
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_experiment_reports(
            &PathBuf::from("hypothesis-root"),
            4,
            8,
            3,
            &reports,
        );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.label_pair_count, 1);
    assert_eq!(
        summary.entries[0].report_path,
        PathBuf::from("hypothesis-root/b/report.json")
    );
    assert_eq!(summary.entries[0].top_hypothesis_regions[0].max_confidence, 0.93);
}

#[test]
fn summarize_state_hypothesis_label_pair_reports_aggregates_kinds_and_occurrences() {
    let reports = vec![
        sample_state_candidate_hypothesis_report(
            "menu_idle",
            "training_idle",
            0.71,
            "a",
            "u16_small_enum",
        ),
        sample_state_candidate_hypothesis_report(
            "menu_idle",
            "training_idle",
            0.93,
            "b",
            "u8_small_enum",
        ),
        sample_state_candidate_hypothesis_report(
            "menu_idle",
            "match_live",
            0.66,
            "c",
            "u16_counter",
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
            &PathBuf::from("hypothesis-root"),
            4,
            8,
            3,
            &reports,
        );

    assert_eq!(summary.group_count, 2);
    assert_eq!(summary.groups[0].baseline_label, "menu_idle");
    assert_eq!(summary.groups[0].target_label, "training_idle");
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].hypothesis_region_count, 1);
    assert_eq!(summary.groups[0].top_hypothesis_regions[0].occurrence_count, 2);
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].occurrence_count,
        2
    );
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].field_kinds,
        vec!["enum".to_string()]
    );
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].scalar_kinds,
        vec!["u16_small_enum".to_string(), "u8_small_enum".to_string()]
    );
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].max_confidence,
        0.93
    );
    assert_eq!(
        summary.groups[0].top_hypothesis_regions[0].top_offsets[0].total_confidence,
        1.64
    );
}
