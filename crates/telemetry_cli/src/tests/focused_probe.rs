use super::*;

#[test]
fn recommend_yuzu_focused_region_byte_probes_prefers_increased_volatility_regions() {
    let region_volatility = |changed_transition_count, total_differing_byte_count| {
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
            changed_transition_count,
            unchanged_transition_count: 2usize.saturating_sub(changed_transition_count),
            total_differing_byte_count,
            max_differing_byte_count: total_differing_byte_count,
        }
    };
    let offset = YuzuFocusedRegionByteOffsetVolatility {
        offset: 4,
        offset_hex: "0x4".to_string(),
        address: 0x1004,
        address_hex: "0x1004".to_string(),
        changed_transition_count: 2,
        observed_values_hex: vec!["00".to_string(), "01".to_string()],
    };
    let report = YuzuFocusedRegionByteExperimentCaptureReport {
        source_report_path: PathBuf::from("experiments/report.json"),
        region_limit: 4,
        experiment_label: Some("training_idle".to_string()),
        selected_regions: Vec::new(),
        experiment_directory: PathBuf::from("focused"),
        baseline_directory: PathBuf::from("focused/baseline"),
        target_directory: PathBuf::from("focused/target"),
        status_path: PathBuf::from("focused/status.json"),
        report_path: PathBuf::from("focused/report.json"),
        result: YuzuFocusedRegionByteTransitionReport {
            baseline: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("experiments/report.json"),
                region_limit: 4,
                directory: PathBuf::from("focused/baseline"),
                requested_count: 3,
                interval_ms: 250,
                snapshot_paths: Vec::new(),
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("focused/baseline"),
                    snapshot_count: 3,
                    earliest_captured_at_unix_ms: Some(10),
                    latest_captured_at_unix_ms: Some(30),
                    region_volatility: vec![region_volatility(0, 0)],
                },
            },
            target: YuzuFocusedRegionByteSeriesCaptureReport {
                source_report_path: PathBuf::from("experiments/report.json"),
                region_limit: 4,
                directory: PathBuf::from("focused/target"),
                requested_count: 3,
                interval_ms: 250,
                snapshot_paths: Vec::new(),
                summary: YuzuFocusedRegionByteSeriesSummary {
                    directory: PathBuf::from("focused/target"),
                    snapshot_count: 3,
                    earliest_captured_at_unix_ms: Some(40),
                    latest_captured_at_unix_ms: Some(60),
                    region_volatility: vec![region_volatility(2, 12)],
                },
            },
            pause_ms: 1000,
            comparison: YuzuFocusedRegionByteSeriesComparisonReport {
                baseline_directory: PathBuf::from("focused/baseline"),
                target_directory: PathBuf::from("focused/target"),
                baseline_snapshot_count: 3,
                target_snapshot_count: 3,
                increased_volatility_regions: Vec::new(),
                decreased_volatility_regions: Vec::new(),
                baseline_only_regions: Vec::new(),
                target_only_regions: Vec::new(),
            },
        },
    };
    let baseline_analysis = YuzuFocusedRegionByteSeriesAnalysis {
        directory: PathBuf::from("focused/baseline"),
        snapshot_count: 3,
        top_offsets_per_region: 8,
        regions: vec![YuzuFocusedRegionByteSeriesRegionAnalysis {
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
            changed_offset_count: 0,
            top_offsets: Vec::new(),
        }],
    };
    let target_analysis = YuzuFocusedRegionByteSeriesAnalysis {
        directory: PathBuf::from("focused/target"),
        snapshot_count: 3,
        top_offsets_per_region: 8,
        regions: vec![YuzuFocusedRegionByteSeriesRegionAnalysis {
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
            changed_transition_count: 2,
            unchanged_transition_count: 0,
            total_differing_byte_count: 12,
            max_differing_byte_count: 6,
            changed_offset_count: 1,
            top_offsets: vec![offset.clone()],
        }],
    };

    let recommendation = recommend_yuzu_focused_region_byte_probes(
        &PathBuf::from("focused/report.json"),
        &report,
        &baseline_analysis,
        &target_analysis,
        8,
    );

    assert_eq!(recommendation.recommendations.len(), 1);
    assert_eq!(
        recommendation.recommendations[0].reason,
        "increased_volatility".to_string()
    );
    assert_eq!(
        recommendation.recommendations[0].offset_source,
        "target".to_string()
    );
    assert_eq!(recommendation.recommendations[0].changed_offset_count, 1);
    assert_eq!(recommendation.recommendations[0].top_offsets, vec![offset]);
}
