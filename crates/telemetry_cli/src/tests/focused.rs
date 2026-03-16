use super::*;

#[test]
fn select_focused_regions_prefers_private_rw_stable_then_new_candidates() {
    let analysis = YuzuMemoryExperimentAnalysis {
        report_path: PathBuf::from("experiments/report.json"),
        baseline_snapshot_count: 1,
        target_snapshot_count: 1,
        stable_regions: vec![
            RenderedExactRegionHotspotDelta {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                baseline_occurrences: 1,
                target_occurrences: 1,
                baseline_total_snapshots: 1,
                target_total_snapshots: 1,
                baseline_signatures: vec!["sig_a".to_string()],
                target_signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
                common_signatures: vec!["sig_a".to_string()],
                new_signatures: vec!["sig_b".to_string()],
                lost_signatures: Vec::new(),
                baseline_total_match_count: 5,
                target_total_match_count: 12,
            },
            RenderedExactRegionHotspotDelta {
                base_address: 0x3000,
                base_address_hex: "0x3000".to_string(),
                end_address: 0x4000,
                end_address_hex: "0x4000".to_string(),
                region_size: 4096,
                protection: Some("read_only".to_string()),
                kind: Some("mapped".to_string()),
                baseline_occurrences: 1,
                target_occurrences: 1,
                baseline_total_snapshots: 1,
                target_total_snapshots: 1,
                baseline_signatures: vec!["sig_c".to_string()],
                target_signatures: vec!["sig_c".to_string()],
                common_signatures: vec!["sig_c".to_string()],
                new_signatures: Vec::new(),
                lost_signatures: Vec::new(),
                baseline_total_match_count: 1,
                target_total_match_count: 9,
            },
        ],
        new_regions: vec![
            RenderedExactRegionHotspotDelta {
                base_address: 0x5000,
                base_address_hex: "0x5000".to_string(),
                end_address: 0x6000,
                end_address_hex: "0x6000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                baseline_occurrences: 0,
                target_occurrences: 1,
                baseline_total_snapshots: 1,
                target_total_snapshots: 1,
                baseline_signatures: Vec::new(),
                target_signatures: vec!["sig_new".to_string()],
                common_signatures: Vec::new(),
                new_signatures: vec!["sig_new".to_string()],
                lost_signatures: Vec::new(),
                baseline_total_match_count: 0,
                target_total_match_count: 7,
            },
            RenderedExactRegionHotspotDelta {
                base_address: 0x7000,
                base_address_hex: "0x7000".to_string(),
                end_address: 0x8000,
                end_address_hex: "0x8000".to_string(),
                region_size: 4096,
                protection: Some("read_only".to_string()),
                kind: Some("mapped".to_string()),
                baseline_occurrences: 0,
                target_occurrences: 1,
                baseline_total_snapshots: 1,
                target_total_snapshots: 1,
                baseline_signatures: Vec::new(),
                target_signatures: vec!["sig_other".to_string()],
                common_signatures: Vec::new(),
                new_signatures: vec!["sig_other".to_string()],
                lost_signatures: Vec::new(),
                baseline_total_match_count: 0,
                target_total_match_count: 11,
            },
        ],
        disappeared_regions: Vec::new(),
    };

    let selected = select_focused_regions_from_analysis(&analysis, 3);

    assert_eq!(selected.len(), 3);
    assert_eq!(selected[0].base_address, 0x1000);
    assert_eq!(selected[0].selection_reason, "stable".to_string());
    assert_eq!(selected[1].base_address, 0x5000);
    assert_eq!(selected[1].selection_reason, "new".to_string());
    assert_eq!(selected[2].base_address, 0x3000);
    assert_eq!(selected[2].selection_reason, "stable".to_string());
}

#[test]
fn recommend_yuzu_focused_regions_wraps_selection_with_report_metadata() {
    let analysis = YuzuMemoryExperimentAnalysis {
        report_path: PathBuf::from("experiments/report.json"),
        baseline_snapshot_count: 2,
        target_snapshot_count: 3,
        stable_regions: vec![RenderedExactRegionHotspotDelta {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            baseline_occurrences: 1,
            target_occurrences: 1,
            baseline_total_snapshots: 2,
            target_total_snapshots: 3,
            baseline_signatures: vec!["sig_a".to_string()],
            target_signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
            common_signatures: vec!["sig_a".to_string()],
            new_signatures: vec!["sig_b".to_string()],
            lost_signatures: Vec::new(),
            baseline_total_match_count: 4,
            target_total_match_count: 9,
        }],
        new_regions: Vec::new(),
        disappeared_regions: Vec::new(),
    };

    let report = recommend_yuzu_focused_regions(&PathBuf::from("experiments/report.json"), &analysis, 4);

    assert_eq!(report.source_report_path, PathBuf::from("experiments/report.json"));
    assert_eq!(report.region_limit, 4);
    assert_eq!(report.baseline_snapshot_count, 2);
    assert_eq!(report.target_snapshot_count, 3);
    assert_eq!(report.selected_regions.len(), 1);
    assert_eq!(report.selected_regions[0].base_address, 0x1000);
}

#[test]
fn compare_yuzu_focused_region_byte_snapshots_reports_first_diff() {
    let left_bytes = vec![0xAA, 0xBB, 0xCC, 0xDD];
    let right_bytes = vec![0xAA, 0xBC, 0xCC, 0x00];
    let region = YuzuFocusedRegionSelection {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x1004,
        end_address_hex: "0x1004".to_string(),
        region_size: 4,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        total_match_count: 2,
        selection_reason: "stable".to_string(),
    };
    let left = YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("left-source.json"),
        region_limit: 1,
        captured_at_unix_ms: 10,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region: region.clone(),
            byte_len: left_bytes.len(),
            sha256_hex: sha256_hex(&left_bytes),
            preview_hex: preview_hex(&left_bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(&left_bytes),
            unreadable_ranges: Vec::new(),
        }],
    };
    let right = YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("right-source.json"),
        region_limit: 1,
        captured_at_unix_ms: 20,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region: region.clone(),
            byte_len: right_bytes.len(),
            sha256_hex: sha256_hex(&right_bytes),
            preview_hex: preview_hex(&right_bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(&right_bytes),
            unreadable_ranges: Vec::new(),
        }],
    };

    let comparison = compare_yuzu_focused_region_byte_snapshots(
        &PathBuf::from("left.json"),
        &left,
        &PathBuf::from("right.json"),
        &right,
    );

    assert_eq!(comparison.compared_region_count, 1);
    assert_eq!(comparison.differing_region_count, 1);
    assert_eq!(comparison.region_diffs[0].differing_byte_count, 2);
    assert_eq!(comparison.region_diffs[0].first_diff_offset, Some(1));
    assert_eq!(comparison.region_diffs[0].first_diff_address, Some(0x1001));
}

#[test]
fn compare_yuzu_focused_region_byte_snapshots_ignores_unreadable_ranges() {
    let left_bytes = vec![0xAA, 0xBB, 0xCC, 0xDD];
    let right_bytes = vec![0xAA, 0x11, 0xCC, 0xDD];
    let region = YuzuFocusedRegionSelection {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x1004,
        end_address_hex: "0x1004".to_string(),
        region_size: 4,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        total_match_count: 2,
        selection_reason: "stable".to_string(),
    };
    let left = YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("left-source.json"),
        region_limit: 1,
        captured_at_unix_ms: 10,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region: region.clone(),
            byte_len: left_bytes.len(),
            sha256_hex: sha256_hex(&left_bytes),
            preview_hex: preview_hex(&left_bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(&left_bytes),
            unreadable_ranges: vec![YuzuFocusedRegionByteUnreadableRange {
                start_offset: 1,
                end_offset: 2,
            }],
        }],
    };
    let right = YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("right-source.json"),
        region_limit: 1,
        captured_at_unix_ms: 20,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region,
            byte_len: right_bytes.len(),
            sha256_hex: sha256_hex(&right_bytes),
            preview_hex: preview_hex(&right_bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(&right_bytes),
            unreadable_ranges: vec![YuzuFocusedRegionByteUnreadableRange {
                start_offset: 1,
                end_offset: 2,
            }],
        }],
    };

    let comparison = compare_yuzu_focused_region_byte_snapshots(
        &PathBuf::from("left.json"),
        &left,
        &PathBuf::from("right.json"),
        &right,
    );

    assert_eq!(comparison.differing_region_count, 0);
    assert_eq!(comparison.region_diffs[0].differing_byte_count, 0);
    assert_eq!(comparison.region_diffs[0].first_diff_offset, None);
}

#[test]
fn summarize_yuzu_focused_region_byte_snapshots_tracks_volatility() {
    let region = YuzuFocusedRegionSelection {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x1004,
        end_address_hex: "0x1004".to_string(),
        region_size: 4,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        total_match_count: 2,
        selection_reason: "stable".to_string(),
    };
    let snapshot = |captured_at_unix_ms, bytes: &[u8]| YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("source.json"),
        region_limit: 1,
        captured_at_unix_ms,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region: region.clone(),
            byte_len: bytes.len(),
            sha256_hex: sha256_hex(bytes),
            preview_hex: preview_hex(bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(bytes),
            unreadable_ranges: Vec::new(),
        }],
    };

    let summary = summarize_yuzu_focused_region_byte_snapshots(
        &PathBuf::from("byte-series"),
        &[
            (PathBuf::from("a.json"), snapshot(10, &[1, 2, 3, 4])),
            (PathBuf::from("b.json"), snapshot(20, &[1, 2, 9, 4])),
            (PathBuf::from("c.json"), snapshot(30, &[1, 2, 9, 4])),
        ],
    );

    assert_eq!(summary.snapshot_count, 3);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].snapshot_presence_count, 3);
    assert_eq!(summary.region_volatility[0].transition_count, 2);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].unchanged_transition_count, 1);
    assert_eq!(summary.region_volatility[0].total_differing_byte_count, 1);
    assert_eq!(summary.region_volatility[0].max_differing_byte_count, 1);
}

#[test]
fn compare_yuzu_focused_region_byte_series_summaries_reports_directional_volatility() {
    let baseline = YuzuFocusedRegionByteSeriesSummary {
        directory: PathBuf::from("baseline-series"),
        snapshot_count: 3,
        earliest_captured_at_unix_ms: Some(10),
        latest_captured_at_unix_ms: Some(30),
        region_volatility: vec![
            YuzuFocusedRegionByteVolatility {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 0,
                unchanged_transition_count: 2,
                total_differing_byte_count: 0,
                max_differing_byte_count: 0,
            },
            YuzuFocusedRegionByteVolatility {
                base_address: 0x3000,
                base_address_hex: "0x3000".to_string(),
                end_address: 0x4000,
                end_address_hex: "0x4000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_b".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 2,
                unchanged_transition_count: 0,
                total_differing_byte_count: 16,
                max_differing_byte_count: 10,
            },
        ],
    };
    let target = YuzuFocusedRegionByteSeriesSummary {
        directory: PathBuf::from("target-series"),
        snapshot_count: 3,
        earliest_captured_at_unix_ms: Some(40),
        latest_captured_at_unix_ms: Some(60),
        region_volatility: vec![
            YuzuFocusedRegionByteVolatility {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 1,
                unchanged_transition_count: 1,
                total_differing_byte_count: 4,
                max_differing_byte_count: 4,
            },
            YuzuFocusedRegionByteVolatility {
                base_address: 0x3000,
                base_address_hex: "0x3000".to_string(),
                end_address: 0x4000,
                end_address_hex: "0x4000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_b".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 1,
                unchanged_transition_count: 1,
                total_differing_byte_count: 3,
                max_differing_byte_count: 3,
            },
            YuzuFocusedRegionByteVolatility {
                base_address: 0x5000,
                base_address_hex: "0x5000".to_string(),
                end_address: 0x6000,
                end_address_hex: "0x6000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_c".to_string()],
                selection_reason: "new".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 2,
                unchanged_transition_count: 0,
                total_differing_byte_count: 20,
                max_differing_byte_count: 12,
            },
        ],
    };

    let comparison = compare_yuzu_focused_region_byte_series_summaries(&baseline, &target);

    assert_eq!(comparison.increased_volatility_regions.len(), 1);
    assert_eq!(comparison.increased_volatility_regions[0].base_address, 0x1000);
    assert_eq!(comparison.decreased_volatility_regions.len(), 1);
    assert_eq!(comparison.decreased_volatility_regions[0].base_address, 0x3000);
    assert_eq!(comparison.target_only_regions.len(), 1);
    assert_eq!(comparison.target_only_regions[0].base_address, 0x5000);
    assert!(comparison.baseline_only_regions.is_empty());
}

#[test]
fn summarize_yuzu_focused_region_byte_experiment_merges_baseline_and_target() {
    let report = YuzuFocusedRegionByteExperimentCaptureReport {
        source_report_path: PathBuf::from("source-report.json"),
        region_limit: 1,
        experiment_label: None,
        selected_regions: vec![YuzuFocusedRegionSelection {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signatures: vec!["sig_a".to_string()],
            total_match_count: 5,
            selection_reason: "stable".to_string(),
        }],
        experiment_directory: PathBuf::from("experiment"),
        baseline_directory: PathBuf::from("experiment/baseline"),
        target_directory: PathBuf::from("experiment/target"),
        status_path: PathBuf::from("experiment/status.json"),
        report_path: PathBuf::from("experiment/report.json"),
        result: YuzuFocusedRegionByteTransitionReport {
            baseline: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("source-report.json"),
                region_limit: 1,
                directory: PathBuf::from("experiment/baseline"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![PathBuf::from("a.json"), PathBuf::from("b.json")],
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("experiment/baseline"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(10),
                    latest_captured_at_unix_ms: Some(20),
                    region_volatility: vec![YuzuFocusedRegionByteVolatility {
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signatures: vec!["sig_a".to_string()],
                        selection_reason: "stable".to_string(),
                        snapshot_presence_count: 2,
                        transition_count: 1,
                        changed_transition_count: 1,
                        unchanged_transition_count: 0,
                        total_differing_byte_count: 4,
                        max_differing_byte_count: 4,
                    }],
                },
            },
            target: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("source-report.json"),
                region_limit: 1,
                directory: PathBuf::from("experiment/target"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![PathBuf::from("c.json"), PathBuf::from("d.json")],
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("experiment/target"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(30),
                    latest_captured_at_unix_ms: Some(40),
                    region_volatility: vec![YuzuFocusedRegionByteVolatility {
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signatures: vec!["sig_b".to_string()],
                        selection_reason: "stable".to_string(),
                        snapshot_presence_count: 2,
                        transition_count: 1,
                        changed_transition_count: 0,
                        unchanged_transition_count: 1,
                        total_differing_byte_count: 0,
                        max_differing_byte_count: 0,
                    }],
                },
            },
            pause_ms: 1000,
            comparison: YuzuFocusedRegionByteSeriesComparisonReport {
                baseline_directory: PathBuf::from("experiment/baseline"),
                target_directory: PathBuf::from("experiment/target"),
                baseline_snapshot_count: 2,
                target_snapshot_count: 2,
                increased_volatility_regions: Vec::new(),
                decreased_volatility_regions: Vec::new(),
                baseline_only_regions: Vec::new(),
                target_only_regions: Vec::new(),
            },
        },
    };

    let summary = summarize_yuzu_focused_region_byte_experiment(
        &PathBuf::from("experiment/report.json"),
        &report,
    );

    assert_eq!(summary.snapshot_count, 4);
    assert_eq!(summary.earliest_captured_at_unix_ms, Some(10));
    assert_eq!(summary.latest_captured_at_unix_ms, Some(40));
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].snapshot_presence_count, 4);
    assert_eq!(summary.region_volatility[0].transition_count, 2);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(
        summary.region_volatility[0].signatures,
        vec!["sig_a".to_string(), "sig_b".to_string()]
    );
}

#[test]
fn summarize_yuzu_focused_region_byte_experiment_reports_counts_labels() {
    let report = YuzuFocusedRegionByteExperimentCaptureReport {
        source_report_path: PathBuf::from("source-report.json"),
        region_limit: 1,
        experiment_label: Some("menu_idle".to_string()),
        selected_regions: vec![YuzuFocusedRegionSelection {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signatures: vec!["sig_a".to_string()],
            total_match_count: 5,
            selection_reason: "stable".to_string(),
        }],
        experiment_directory: PathBuf::from("experiment"),
        baseline_directory: PathBuf::from("experiment/baseline"),
        target_directory: PathBuf::from("experiment/target"),
        status_path: PathBuf::from("experiment/status.json"),
        report_path: PathBuf::from("experiment/report.json"),
        result: YuzuFocusedRegionByteTransitionReport {
            baseline: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("source-report.json"),
                region_limit: 1,
                directory: PathBuf::from("experiment/baseline"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![PathBuf::from("a.json"), PathBuf::from("b.json")],
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("experiment/baseline"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(10),
                    latest_captured_at_unix_ms: Some(20),
                    region_volatility: vec![YuzuFocusedRegionByteVolatility {
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signatures: vec!["sig_a".to_string()],
                        selection_reason: "stable".to_string(),
                        snapshot_presence_count: 2,
                        transition_count: 1,
                        changed_transition_count: 1,
                        unchanged_transition_count: 0,
                        total_differing_byte_count: 4,
                        max_differing_byte_count: 4,
                    }],
                },
            },
            target: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("source-report.json"),
                region_limit: 1,
                directory: PathBuf::from("experiment/target"),
                requested_count: 2,
                interval_ms: 250,
                snapshot_paths: vec![PathBuf::from("c.json"), PathBuf::from("d.json")],
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("experiment/target"),
                    snapshot_count: 2,
                    earliest_captured_at_unix_ms: Some(30),
                    latest_captured_at_unix_ms: Some(40),
                    region_volatility: vec![YuzuFocusedRegionByteVolatility {
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signatures: vec!["sig_b".to_string()],
                        selection_reason: "stable".to_string(),
                        snapshot_presence_count: 2,
                        transition_count: 1,
                        changed_transition_count: 0,
                        unchanged_transition_count: 1,
                        total_differing_byte_count: 0,
                        max_differing_byte_count: 0,
                    }],
                },
            },
            pause_ms: 1000,
            comparison: YuzuFocusedRegionByteSeriesComparisonReport {
                baseline_directory: PathBuf::from("experiment/baseline"),
                target_directory: PathBuf::from("experiment/target"),
                baseline_snapshot_count: 2,
                target_snapshot_count: 2,
                increased_volatility_regions: Vec::new(),
                decreased_volatility_regions: Vec::new(),
                baseline_only_regions: Vec::new(),
                target_only_regions: Vec::new(),
            },
        },
    };

    let summary = summarize_yuzu_focused_region_byte_experiment_reports(
        &PathBuf::from("byte-experiments"),
        &[(PathBuf::from("experiment/report.json"), report)],
    );

    assert_eq!(summary.experiment_count, 1);
    assert_eq!(summary.labeled_count, 1);
    assert_eq!(summary.entries.len(), 1);
    assert_eq!(
        summary.entries[0].experiment_label,
        Some("menu_idle".to_string())
    );
    assert_eq!(summary.entries[0].changed_regions, 1);
    assert_eq!(summary.entries[0].total_differing_byte_count, 4);
    assert_eq!(summary.entries[0].top_regions.len(), 1);
    assert_eq!(summary.entries[0].top_regions[0].base_address, 0x1000);
}

#[test]
fn analyze_yuzu_focused_region_byte_snapshots_reports_top_offsets() {
    let region = YuzuFocusedRegionSelection {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x1004,
        end_address_hex: "0x1004".to_string(),
        region_size: 4,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        total_match_count: 3,
        selection_reason: "stable".to_string(),
    };
    let snapshot = |captured_at_unix_ms, bytes: &[u8]| {
        (
            PathBuf::from(format!("snapshot-{captured_at_unix_ms}.json")),
            YuzuFocusedRegionByteSnapshotReport {
                source_report_path: PathBuf::from("source.json"),
                region_limit: 1,
                captured_at_unix_ms,
                selected_process: None,
                regions: vec![YuzuFocusedRegionByteSnapshot {
                    region: region.clone(),
                    byte_len: bytes.len(),
                    sha256_hex: sha256_hex(bytes),
                    preview_hex: preview_hex(bytes, 32),
                    bytes_base64: BASE64_STANDARD.encode(bytes),
                    unreadable_ranges: Vec::new(),
                }],
            },
        )
    };

    let analysis = analyze_yuzu_focused_region_byte_snapshots(
        &PathBuf::from("byte-series"),
        &[
            snapshot(10, &[1, 2, 3, 4]),
            snapshot(20, &[1, 9, 3, 4]),
            snapshot(30, &[1, 9, 8, 4]),
        ],
        2,
    )
    .expect("analyze series");

    assert_eq!(analysis.snapshot_count, 3);
    assert_eq!(analysis.regions.len(), 1);
    assert_eq!(analysis.regions[0].changed_offset_count, 2);
    assert_eq!(analysis.regions[0].top_offsets.len(), 2);
    assert_eq!(analysis.regions[0].top_offsets[0].offset, 1);
    assert_eq!(analysis.regions[0].top_offsets[0].observed_values_hex, vec!["02".to_string(), "09".to_string()]);
    assert_eq!(analysis.regions[0].top_offsets[1].offset, 2);
    assert_eq!(analysis.regions[0].top_offsets[1].observed_values_hex, vec!["03".to_string(), "08".to_string()]);
}

#[test]
fn summarize_yuzu_focused_region_byte_experiment_label_reports_groups_by_label() {
    let make_report = |label: Option<&str>, changed_transition_count: usize| {
        YuzuFocusedRegionByteExperimentCaptureReport {
            source_report_path: PathBuf::from("source-report.json"),
            region_limit: 1,
            experiment_label: label.map(ToString::to_string),
            selected_regions: vec![YuzuFocusedRegionSelection {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                signatures: vec!["sig_a".to_string()],
                total_match_count: 5,
                selection_reason: "stable".to_string(),
            }],
            experiment_directory: PathBuf::from("experiment"),
            baseline_directory: PathBuf::from("experiment/baseline"),
            target_directory: PathBuf::from("experiment/target"),
            status_path: PathBuf::from("experiment/status.json"),
            report_path: PathBuf::from("experiment/report.json"),
            result: YuzuFocusedRegionByteTransitionReport {
                baseline: YuzuFocusedRegionByteSeriesCaptureReport {
                    source_report_path: PathBuf::from("source-report.json"),
                    region_limit: 1,
                    directory: PathBuf::from("experiment/baseline"),
                    requested_count: 2,
                    interval_ms: 250,
                    snapshot_paths: vec![PathBuf::from("a.json"), PathBuf::from("b.json")],
                    summary: YuzuFocusedRegionByteSeriesSummary {
                        directory: PathBuf::from("experiment/baseline"),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(10),
                        latest_captured_at_unix_ms: Some(20),
                        region_volatility: vec![YuzuFocusedRegionByteVolatility {
                            base_address: 0x1000,
                            base_address_hex: "0x1000".to_string(),
                            end_address: 0x2000,
                            end_address_hex: "0x2000".to_string(),
                            region_size: 4096,
                            protection: Some("read_write".to_string()),
                            kind: Some("private".to_string()),
                            signatures: vec!["sig_a".to_string()],
                            selection_reason: "stable".to_string(),
                            snapshot_presence_count: 2,
                            transition_count: 1,
                            changed_transition_count,
                            unchanged_transition_count: 1usize.saturating_sub(changed_transition_count.min(1)),
                            total_differing_byte_count: changed_transition_count * 4,
                            max_differing_byte_count: changed_transition_count * 4,
                        }],
                    },
                },
                target: YuzuFocusedRegionByteSeriesCaptureReport {
                    source_report_path: PathBuf::from("source-report.json"),
                    region_limit: 1,
                    directory: PathBuf::from("experiment/target"),
                    requested_count: 2,
                    interval_ms: 250,
                    snapshot_paths: vec![PathBuf::from("c.json"), PathBuf::from("d.json")],
                    summary: YuzuFocusedRegionByteSeriesSummary {
                        directory: PathBuf::from("experiment/target"),
                        snapshot_count: 2,
                        earliest_captured_at_unix_ms: Some(30),
                        latest_captured_at_unix_ms: Some(40),
                        region_volatility: vec![YuzuFocusedRegionByteVolatility {
                            base_address: 0x1000,
                            base_address_hex: "0x1000".to_string(),
                            end_address: 0x2000,
                            end_address_hex: "0x2000".to_string(),
                            region_size: 4096,
                            protection: Some("read_write".to_string()),
                            kind: Some("private".to_string()),
                            signatures: vec!["sig_b".to_string()],
                            selection_reason: "stable".to_string(),
                            snapshot_presence_count: 2,
                            transition_count: 1,
                            changed_transition_count: 0,
                            unchanged_transition_count: 1,
                            total_differing_byte_count: 0,
                            max_differing_byte_count: 0,
                        }],
                    },
                },
                pause_ms: 1000,
                comparison: YuzuFocusedRegionByteSeriesComparisonReport {
                    baseline_directory: PathBuf::from("experiment/baseline"),
                    target_directory: PathBuf::from("experiment/target"),
                    baseline_snapshot_count: 2,
                    target_snapshot_count: 2,
                    increased_volatility_regions: Vec::new(),
                    decreased_volatility_regions: Vec::new(),
                    baseline_only_regions: Vec::new(),
                    target_only_regions: Vec::new(),
                },
            },
        }
    };

    let reports = vec![
        (PathBuf::from("menu/report-a.json"), make_report(Some("menu_idle"), 1)),
        (PathBuf::from("menu/report-b.json"), make_report(Some("menu_idle"), 0)),
        (PathBuf::from("unlabeled/report.json"), make_report(None, 0)),
    ];

    let summary = summarize_yuzu_focused_region_byte_experiment_label_reports(
        &PathBuf::from("byte-experiments"),
        &reports,
    );

    assert_eq!(summary.group_count, 1);
    assert_eq!(summary.unlabeled_experiment_count, 1);
    assert_eq!(summary.groups[0].label, "menu_idle".to_string());
    assert_eq!(summary.groups[0].experiment_count, 2);
    assert_eq!(summary.groups[0].snapshot_count, 8);
    assert_eq!(summary.groups[0].changed_regions, 1);
}

#[test]
fn compare_yuzu_focused_region_byte_experiment_labels_uses_group_summaries() {
    let summary = YuzuFocusedRegionByteExperimentLabelInventorySummary {
        root_directory: PathBuf::from("byte-experiments"),
        group_count: 2,
        unlabeled_experiment_count: 0,
        groups: vec![
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "menu_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("menu/report.json")],
                snapshot_count: 4,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(40),
                changed_regions: 0,
                total_differing_byte_count: 0,
                max_region_differing_byte_count: 0,
                top_regions: Vec::new(),
                region_volatility: vec![YuzuFocusedRegionByteVolatility {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    region_size: 4096,
                    protection: Some("read_write".to_string()),
                    kind: Some("private".to_string()),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    snapshot_presence_count: 4,
                    transition_count: 2,
                    changed_transition_count: 0,
                    unchanged_transition_count: 2,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                }],
            },
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("training/report.json")],
                snapshot_count: 4,
                earliest_captured_at_unix_ms: Some(50),
                latest_captured_at_unix_ms: Some(80),
                changed_regions: 1,
                total_differing_byte_count: 6,
                max_region_differing_byte_count: 6,
                top_regions: Vec::new(),
                region_volatility: vec![YuzuFocusedRegionByteVolatility {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    region_size: 4096,
                    protection: Some("read_write".to_string()),
                    kind: Some("private".to_string()),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    snapshot_presence_count: 4,
                    transition_count: 2,
                    changed_transition_count: 1,
                    unchanged_transition_count: 1,
                    total_differing_byte_count: 6,
                    max_differing_byte_count: 6,
                }],
            },
        ],
    };

    let comparison = compare_yuzu_focused_region_byte_experiment_labels(
        &summary,
        "menu_idle",
        "training_idle",
    )
    .expect("compare labels");

    assert_eq!(comparison.baseline_label, "menu_idle".to_string());
    assert_eq!(comparison.target_label, "training_idle".to_string());
    assert_eq!(comparison.comparison.increased_volatility_regions.len(), 1);
    assert_eq!(
        comparison.comparison.increased_volatility_regions[0].base_address,
        0x1000
    );
}
