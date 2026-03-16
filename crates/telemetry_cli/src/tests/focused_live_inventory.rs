use super::*;

fn sample_live_region_diff(
    differing_byte_count: usize,
    preview_hex: &str,
) -> YuzuFocusedRegionByteProbeLiveRegionDiff {
    YuzuFocusedRegionByteProbeLiveRegionDiff {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x2000,
        end_address_hex: "0x2000".to_string(),
        region_size: 4096,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        left_present: true,
        right_present: true,
        compared_offset_count: 1,
        differing_offset_count: usize::from(differing_byte_count > 0),
        offset_diffs: vec![YuzuFocusedRegionByteProbeOffsetLiveDiff {
            offset: 0x10,
            offset_hex: "0x10".to_string(),
            address: 0x1010,
            address_hex: "0x1010".to_string(),
            left_present: true,
            right_present: true,
            left_changed_transition_count: Some(1),
            right_changed_transition_count: Some(1),
            left_observed_values_hex: vec!["00".to_string(), "FF".to_string()],
            right_observed_values_hex: vec!["00".to_string(), "FF".to_string()],
            left_preview_hex: Some(preview_hex.to_string()),
            right_preview_hex: Some("FF 00".to_string()),
            differing_byte_count,
            first_diff_byte_index: if differing_byte_count > 0 { Some(0) } else { None },
            first_diff_byte_index_hex: if differing_byte_count > 0 {
                Some("0x0".to_string())
            } else {
                None
            },
            first_diff_address: if differing_byte_count > 0 { Some(0x1010) } else { None },
            first_diff_address_hex: if differing_byte_count > 0 {
                Some("0x1010".to_string())
            } else {
                None
            },
        }],
    }
}

fn sample_live_probe_experiment_report(
    baseline_label: Option<&str>,
    target_label: Option<&str>,
    differing_byte_count: usize,
    captured_at_unix_ms: u64,
) -> YuzuFocusedRegionByteProbeLiveExperimentCaptureReport {
    YuzuFocusedRegionByteProbeLiveExperimentCaptureReport {
        recommendation_source_kind: "label_comparison".to_string(),
        report_path: None,
        source_report_path: None,
        experiment_label: None,
        root_directory: Some(PathBuf::from("probe-root")),
        baseline_label: baseline_label.map(ToString::to_string),
        target_label: target_label.map(ToString::to_string),
        experiment_directory: PathBuf::from(format!("probe-root/experiment-{captured_at_unix_ms}")),
        baseline_directory: PathBuf::from(format!(
            "probe-root/experiment-{captured_at_unix_ms}/baseline"
        )),
        target_directory: PathBuf::from(format!(
            "probe-root/experiment-{captured_at_unix_ms}/target"
        )),
        status_path: PathBuf::from(format!(
            "probe-root/experiment-{captured_at_unix_ms}/status.json"
        )),
        experiment_report_path: PathBuf::from(format!(
            "probe-root/experiment-{captured_at_unix_ms}/report.json"
        )),
        result: YuzuFocusedRegionByteProbeLiveTransitionReport {
            baseline: YuzuFocusedRegionByteProbeLiveCaptureSummary {
                recommendation_source_kind: "label_comparison".to_string(),
                report_path: None,
                source_report_path: None,
                experiment_label: None,
                root_directory: Some(PathBuf::from("probe-root")),
                baseline_label: baseline_label.map(ToString::to_string),
                target_label: target_label.map(ToString::to_string),
                output_path: PathBuf::from(format!(
                    "probe-root/experiment-{captured_at_unix_ms}/baseline/live-probes.json"
                )),
                captured_at_unix_ms,
                selected_process: None,
                top_regions: 4,
                top_offsets_per_region: 8,
                region_count: 1,
            },
            target: YuzuFocusedRegionByteProbeLiveCaptureSummary {
                recommendation_source_kind: "label_comparison".to_string(),
                report_path: None,
                source_report_path: None,
                experiment_label: None,
                root_directory: Some(PathBuf::from("probe-root")),
                baseline_label: baseline_label.map(ToString::to_string),
                target_label: target_label.map(ToString::to_string),
                output_path: PathBuf::from(format!(
                    "probe-root/experiment-{captured_at_unix_ms}/target/live-probes.json"
                )),
                captured_at_unix_ms: captured_at_unix_ms + 10,
                selected_process: None,
                top_regions: 4,
                top_offsets_per_region: 8,
                region_count: 1,
            },
            pause_ms: 250,
            comparison: YuzuFocusedRegionByteProbeLiveComparisonReport {
                left_path: PathBuf::from("left.json"),
                right_path: PathBuf::from("right.json"),
                left_recommendation_source_kind: "label_comparison".to_string(),
                right_recommendation_source_kind: "label_comparison".to_string(),
                left_experiment_label: None,
                right_experiment_label: None,
                left_baseline_label: baseline_label.map(ToString::to_string),
                left_target_label: target_label.map(ToString::to_string),
                right_baseline_label: baseline_label.map(ToString::to_string),
                right_target_label: target_label.map(ToString::to_string),
                left_captured_at_unix_ms: captured_at_unix_ms,
                right_captured_at_unix_ms: captured_at_unix_ms + 10,
                left_selected_process: None,
                right_selected_process: None,
                compared_region_count: 1,
                differing_region_count: usize::from(differing_byte_count > 0),
                region_diffs: vec![sample_live_region_diff(differing_byte_count, "00 00")],
            },
        },
    }
}

#[test]
fn summarize_yuzu_focused_region_byte_probe_live_experiment_reports_ranks_changed_entries() {
    let reports = vec![
        (
            PathBuf::from("probe-root/experiment-a/report.json"),
            sample_live_probe_experiment_report(Some("menu_idle"), Some("training_idle"), 2, 100),
        ),
        (
            PathBuf::from("probe-root/experiment-b/report.json"),
            sample_live_probe_experiment_report(None, None, 0, 50),
        ),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_reports(
        &PathBuf::from("probe-root"),
        &reports,
    );

    assert_eq!(summary.experiment_count, 2);
    assert_eq!(summary.labeled_pair_count, 1);
    assert_eq!(summary.entries[0].differing_regions, 1);
    assert_eq!(summary.entries[0].total_differing_offset_count, 1);
    assert_eq!(summary.entries[0].total_differing_byte_count, 2);
    assert_eq!(summary.entries[0].top_regions.len(), 1);
    assert_eq!(summary.entries[0].top_regions[0].top_offsets.len(), 1);
}

#[test]
fn summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports_groups_pairs() {
    let reports = vec![
        (
            PathBuf::from("probe-root/experiment-a/report.json"),
            sample_live_probe_experiment_report(Some("menu_idle"), Some("training_idle"), 2, 100),
        ),
        (
            PathBuf::from("probe-root/experiment-b/report.json"),
            sample_live_probe_experiment_report(Some("menu_idle"), Some("training_idle"), 1, 200),
        ),
        (
            PathBuf::from("probe-root/experiment-c/report.json"),
            sample_live_probe_experiment_report(None, None, 0, 300),
        ),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
        &PathBuf::from("probe-root"),
        &reports,
    );

    assert_eq!(summary.group_count, 1);
    assert_eq!(summary.unlabeled_experiment_count, 1);
    assert_eq!(summary.groups[0].baseline_label, "menu_idle".to_string());
    assert_eq!(summary.groups[0].target_label, "training_idle".to_string());
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].differing_regions, 1);
    assert_eq!(summary.groups[0].total_differing_offset_count, 2);
    assert_eq!(summary.groups[0].total_differing_byte_count, 3);
    assert_eq!(summary.groups[0].top_regions[0].differing_experiment_count, 2);
    assert_eq!(
        summary.groups[0].top_regions[0].top_offsets[0].differing_experiment_count,
        2
    );
}
