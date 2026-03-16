use std::path::PathBuf;

use super::*;

fn sample_state_candidate_discriminator_experiment_report(
    differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentCaptureReport {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentCaptureReport {
        root_directory: PathBuf::from("state-candidate-root"),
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
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        experiment_directory: PathBuf::from("state-candidate-root/experiment-1"),
        baseline_directory: PathBuf::from("state-candidate-root/experiment-1/baseline"),
        target_directory: PathBuf::from("state-candidate-root/experiment-1/target"),
        status_path: PathBuf::from("state-candidate-root/experiment-1/status.json"),
        experiment_report_path: PathBuf::from("state-candidate-root/experiment-1/report.json"),
        top_regions: 4,
        top_offsets_per_region: 8,
        result: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorTransitionReport {
            baseline: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesCaptureReport {
                root_directory: PathBuf::from("state-candidate-root"),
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
                    target_label: "match_live".to_string(),
                    experiment_count: 1,
                    report_paths: vec![],
                    total_series_snapshot_count: 2,
                    total_series_transition_count: 1,
                    candidate_region_count: 1,
                    top_regions: vec![],
                },
                top_regions: 4,
                top_offsets_per_region: 8,
                directory: PathBuf::from("baseline"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![],
                summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesSummary {
                    directory: PathBuf::from("baseline"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(10),
                    latest_captured_at_unix_ms: Some(20),
                    region_volatility: vec![],
                },
            },
            target: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesCaptureReport {
                root_directory: PathBuf::from("state-candidate-root"),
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
                    target_label: "match_live".to_string(),
                    experiment_count: 1,
                    report_paths: vec![],
                    total_series_snapshot_count: 2,
                    total_series_transition_count: 1,
                    candidate_region_count: 1,
                    top_regions: vec![],
                },
                top_regions: 4,
                top_offsets_per_region: 8,
                directory: PathBuf::from("target"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![],
                summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesSummary {
                    directory: PathBuf::from("target"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(30),
                    latest_captured_at_unix_ms: Some(40),
                    region_volatility: vec![],
                },
            },
            pause_ms: 1000,
            comparison: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesComparisonReport {
                left_directory: PathBuf::from("baseline"),
                right_directory: PathBuf::from("target"),
                left_snapshot_count: 2,
                right_snapshot_count: 2,
                increased_volatility_regions: vec![
                    YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta {
                        comparison_category: "strengthened".to_string(),
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        signatures: vec!["sig_a".to_string()],
                        selection_reason: "stable".to_string(),
                        classifications: vec!["transition_anchor".to_string()],
                        left_snapshot_presence_count: 1,
                        right_snapshot_presence_count: 1,
                        left_transition_count: 1,
                        right_transition_count: 1,
                        left_changed_transition_count: 0,
                        right_changed_transition_count: 1,
                        left_total_differing_offset_count: 0,
                        right_total_differing_offset_count: 1,
                        left_total_differing_byte_count: 0,
                        right_total_differing_byte_count: differing_byte_count,
                        left_max_offset_differing_byte_count: 0,
                        right_max_offset_differing_byte_count: differing_byte_count,
                        offset_deltas: vec![
                            YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesOffsetDelta {
                                offset: 0x10,
                                offset_hex: "0x10".to_string(),
                                address: 0x1010,
                                address_hex: "0x1010".to_string(),
                                classifications: vec!["transition_anchor".to_string()],
                                left_changed_transition_count: 0,
                                right_changed_transition_count: 1,
                                left_total_differing_byte_count: 0,
                                right_total_differing_byte_count: differing_byte_count,
                                left_max_differing_byte_count: 0,
                                right_max_differing_byte_count: differing_byte_count,
                                observed_preview_hex: vec!["00".to_string(), "01".to_string()],
                            }
                        ],
                    }
                ],
                decreased_volatility_regions: vec![],
                changed_regions: vec![],
                left_only_regions: vec![],
                right_only_regions: vec![],
            },
        },
    }
}

#[test]
fn summarize_state_candidate_discriminator_experiment_label_pair_reports_groups_reports() {
    let reports = vec![
        (
            PathBuf::from("report-a.json"),
            sample_state_candidate_discriminator_experiment_report(2),
        ),
        (
            PathBuf::from("report-b.json"),
            sample_state_candidate_discriminator_experiment_report(3),
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
            &PathBuf::from("state-candidate-root"),
            &reports,
        );

    assert_eq!(summary.group_count, 1);
    assert_eq!(summary.groups.len(), 1);
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].differing_regions, 1);
    assert_eq!(summary.groups[0].total_differing_byte_count, 5);
}
