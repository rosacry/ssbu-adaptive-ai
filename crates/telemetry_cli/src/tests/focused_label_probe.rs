use super::*;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;

#[test]
fn recommend_yuzu_focused_region_byte_label_probes_uses_target_label_offsets() {
    let summary = YuzuFocusedRegionByteExperimentLabelInventorySummary {
        root_directory: PathBuf::from("focused-root"),
        group_count: 2,
        unlabeled_experiment_count: 0,
        groups: vec![
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "menu_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("menu/report.json")],
                snapshot_count: 6,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(60),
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
                    snapshot_presence_count: 6,
                    transition_count: 4,
                    changed_transition_count: 0,
                    unchanged_transition_count: 4,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                }],
            },
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("training/report.json")],
                snapshot_count: 6,
                earliest_captured_at_unix_ms: Some(70),
                latest_captured_at_unix_ms: Some(120),
                changed_regions: 1,
                total_differing_byte_count: 10,
                max_region_differing_byte_count: 10,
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
                    snapshot_presence_count: 6,
                    transition_count: 4,
                    changed_transition_count: 2,
                    unchanged_transition_count: 2,
                    total_differing_byte_count: 10,
                    max_differing_byte_count: 6,
                }],
            },
        ],
    };
    let target_analysis = YuzuFocusedRegionByteSeriesAnalysis {
        directory: PathBuf::from("training/series"),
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
            total_differing_byte_count: 10,
            max_differing_byte_count: 6,
            changed_offset_count: 1,
            top_offsets: vec![YuzuFocusedRegionByteOffsetVolatility {
                offset: 4,
                offset_hex: "0x4".to_string(),
                address: 0x1004,
                address_hex: "0x1004".to_string(),
                changed_transition_count: 2,
                observed_values_hex: vec!["00".to_string(), "01".to_string()],
            }],
        }],
    };

    let report = recommend_yuzu_focused_region_byte_label_probes(
        &PathBuf::from("focused-root"),
        &summary,
        "menu_idle",
        "training_idle",
        &[],
        &[target_analysis],
        8,
        16,
    )
    .expect("recommend");

    assert_eq!(report.recommendations.len(), 1);
    assert_eq!(
        report.recommendations[0].reason,
        "increased_volatility".to_string()
    );
    assert_eq!(
        report.recommendations[0].offset_source,
        "target_label".to_string()
    );
    assert_eq!(report.recommendations[0].changed_offset_count, 1);
    assert_eq!(report.recommendations[0].top_offsets[0].address, 0x1004);
}

#[test]
fn recommend_yuzu_focused_region_byte_label_probes_skips_regions_without_offsets() {
    let summary = YuzuFocusedRegionByteExperimentLabelInventorySummary {
        root_directory: PathBuf::from("focused-root"),
        group_count: 2,
        unlabeled_experiment_count: 0,
        groups: vec![
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "menu_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("menu/report.json")],
                snapshot_count: 6,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(60),
                changed_regions: 0,
                total_differing_byte_count: 0,
                max_region_differing_byte_count: 0,
                top_regions: Vec::new(),
                region_volatility: Vec::new(),
            },
            YuzuFocusedRegionByteExperimentLabelSummary {
                label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("training/report.json")],
                snapshot_count: 6,
                earliest_captured_at_unix_ms: Some(70),
                latest_captured_at_unix_ms: Some(120),
                changed_regions: 1,
                total_differing_byte_count: 10,
                max_region_differing_byte_count: 10,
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
                    snapshot_presence_count: 6,
                    transition_count: 4,
                    changed_transition_count: 2,
                    unchanged_transition_count: 2,
                    total_differing_byte_count: 10,
                    max_differing_byte_count: 6,
                }],
            },
        ],
    };
    let target_analysis = YuzuFocusedRegionByteSeriesAnalysis {
        directory: PathBuf::from("training/series"),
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
            total_differing_byte_count: 10,
            max_differing_byte_count: 6,
            changed_offset_count: 0,
            top_offsets: Vec::new(),
        }],
    };

    let report = recommend_yuzu_focused_region_byte_label_probes(
        &PathBuf::from("focused-root"),
        &summary,
        "menu_idle",
        "training_idle",
        &[],
        &[target_analysis],
        8,
        16,
    )
    .expect("recommend");

    assert!(report.recommendations.is_empty());
}

#[test]
fn build_cross_label_probe_offset_analyses_finds_cross_label_differences() {
    let region = YuzuFocusedRegionSelection {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x1004,
        end_address_hex: "0x1004".to_string(),
        region_size: 4,
        protection: Some("read_write".to_string()),
        kind: Some("private".to_string()),
        signatures: vec!["sig_a".to_string()],
        total_match_count: 1,
        selection_reason: "stable".to_string(),
    };
    let snapshot = |captured_at_unix_ms: u64, bytes: &[u8]| YuzuFocusedRegionByteSnapshotReport {
        source_report_path: PathBuf::from("source.json"),
        region_limit: 1,
        captured_at_unix_ms,
        selected_process: None,
        regions: vec![YuzuFocusedRegionByteSnapshot {
            region: region.clone(),
            byte_len: bytes.len(),
            sha256_hex: sha256_hex(bytes),
            preview_hex: bytes
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" "),
            bytes_base64: BASE64_STANDARD.encode(bytes),
            unreadable_ranges: Vec::new(),
        }],
    };

    let analyses = build_cross_label_probe_offset_analyses(
        &[snapshot(10, &[0x00, 0x10, 0x20, 0x30])],
        &[snapshot(20, &[0x00, 0x99, 0x20, 0x30])],
        8,
    )
    .expect("cross label analyses");

    let region = analyses
        .get(&(0x1000, 0x1004))
        .expect("region analysis present");
    assert_eq!(region.changed_offset_count, 1);
    assert_eq!(region.top_offsets.len(), 1);
    assert_eq!(region.top_offsets[0].offset, 1);
    assert_eq!(
        region.top_offsets[0].observed_values_hex,
        vec!["10".to_string(), "99".to_string()]
    );
}
