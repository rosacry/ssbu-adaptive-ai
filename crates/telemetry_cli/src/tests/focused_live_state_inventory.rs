use super::*;

fn sample_state_candidate_report(
    baseline_label: &str,
    target_label: &str,
    score: f64,
    report_name: &str,
) -> (PathBuf, YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport) {
    (
        PathBuf::from(format!("state-root/{report_name}/report.json")),
        YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport {
            root_directory: PathBuf::from("state-root"),
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            experiment_directory: PathBuf::from(format!("state-root/{report_name}")),
            series_directory: PathBuf::from(format!("state-root/{report_name}/series")),
            status_path: PathBuf::from(format!("state-root/{report_name}/status.json")),
            experiment_report_path: PathBuf::from(format!("state-root/{report_name}/report.json")),
            series: YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport {
                root_directory: PathBuf::from("probe-root"),
                baseline_label: baseline_label.to_string(),
                target_label: target_label.to_string(),
                top_regions: 4,
                top_offsets_per_region: 8,
                directory: PathBuf::from(format!("state-root/{report_name}/series")),
                requested_count: 2,
                interval_ms: 100,
                snapshot_paths: vec![],
                summary: YuzuFocusedRegionByteProbeLiveSeriesSummary {
                    directory: PathBuf::from(format!("state-root/{report_name}/series")),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(10),
                    latest_captured_at_unix_ms: Some(20),
                    region_volatility: vec![],
                },
            },
            result: YuzuFocusedRegionByteProbeStateCandidateReport {
                root_directory: PathBuf::from("probe-root"),
                baseline_label: baseline_label.to_string(),
                target_label: target_label.to_string(),
                series_directory: PathBuf::from(format!("state-root/{report_name}/series")),
                experiment_count: 1,
                series_snapshot_count: 2,
                series_transition_count: 1,
                top_regions: 4,
                top_offsets_per_region: 8,
                candidate_regions: vec![YuzuFocusedRegionByteProbeStateCandidateRegion {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    region_size: 4096,
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classification: "live_counter".to_string(),
                    historical_differing_experiment_count: 1,
                    historical_total_differing_offset_count: 1,
                    historical_total_differing_byte_count: 2,
                    live_snapshot_presence_count: 2,
                    live_transition_count: 1,
                    live_changed_transition_count: 1,
                    live_total_differing_offset_count: 1,
                    live_total_differing_byte_count: 2,
                    score: YuzuFocusedRegionByteProbeStateSignalScore {
                        historical_presence_ratio: 1.0,
                        live_change_ratio: 1.0,
                        historical_intensity: 0.5,
                        live_intensity: 0.5,
                        combined: score,
                    },
                    top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        classification: "live_counter".to_string(),
                        historical_differing_experiment_count: 1,
                        historical_total_differing_byte_count: 2,
                        historical_max_differing_byte_count: 2,
                        live_changed_transition_count: 1,
                        live_total_differing_byte_count: 2,
                        live_max_differing_byte_count: 2,
                        score: YuzuFocusedRegionByteProbeStateSignalScore {
                            historical_presence_ratio: 1.0,
                            live_change_ratio: 1.0,
                            historical_intensity: 0.5,
                            live_intensity: 0.5,
                            combined: score,
                        },
                    }],
                }],
            },
        },
    )
}

#[test]
fn summarize_state_candidate_experiment_reports_orders_by_top_score() {
    let reports = vec![
        sample_state_candidate_report("menu_idle", "training_idle", 0.7, "a"),
        sample_state_candidate_report("menu_idle", "training_idle", 0.9, "b"),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
        &PathBuf::from("state-root"),
        &reports,
    );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.label_pair_count, 1);
    assert_eq!(
        summary.entries[0].report_path,
        PathBuf::from("state-root/b/report.json")
    );
    assert_eq!(summary.entries[0].top_regions[0].max_combined_score, 0.9);
}

#[test]
fn summarize_state_candidate_label_pair_reports_aggregates_occurrences() {
    let reports = vec![
        sample_state_candidate_report("menu_idle", "training_idle", 0.7, "a"),
        sample_state_candidate_report("menu_idle", "training_idle", 0.9, "b"),
        sample_state_candidate_report("menu_idle", "match_live", 0.6, "c"),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
        &PathBuf::from("state-root"),
        &reports,
    );

    assert_eq!(summary.group_count, 2);
    assert_eq!(summary.groups[0].baseline_label, "menu_idle");
    assert_eq!(summary.groups[0].target_label, "training_idle");
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].candidate_region_count, 1);
    assert_eq!(summary.groups[0].top_regions[0].occurrence_count, 2);
    assert_eq!(summary.groups[0].top_regions[0].top_offsets[0].occurrence_count, 2);
}
