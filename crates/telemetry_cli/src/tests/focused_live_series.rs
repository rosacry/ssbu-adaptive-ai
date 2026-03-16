use super::*;

fn sample_live_series_snapshot(
    captured_at_unix_ms: u64,
    preview_hex: &str,
) -> (PathBuf, YuzuFocusedRegionByteProbeLiveSnapshotReport) {
    (
        PathBuf::from(format!("watch-series/{captured_at_unix_ms}.json")),
        YuzuFocusedRegionByteProbeLiveSnapshotReport {
            recommendation_source_kind: "live_probe_watchlist".to_string(),
            report_path: None,
            source_report_path: None,
            experiment_label: None,
            root_directory: Some(PathBuf::from("probe-root")),
            baseline_label: Some("menu_idle".to_string()),
            target_label: Some("training_idle".to_string()),
            captured_at_unix_ms,
            selected_process: None,
            top_regions: 1,
            top_offsets_per_region: 2,
            regions: vec![YuzuFocusedRegionByteProbeLiveRegionSnapshot {
                reason: "live_probe_watchlist".to_string(),
                offset_source: "aggregated_live_probe_experiments".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                protection: None,
                kind: None,
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                baseline_changed_transition_count: 0,
                target_changed_transition_count: 1,
                baseline_total_differing_byte_count: 0,
                target_total_differing_byte_count: 2,
                changed_offset_count: 1,
                offsets: vec![YuzuFocusedRegionByteProbeOffsetLiveValue {
                    offset: 0x10,
                    offset_hex: "0x10".to_string(),
                    changed_transition_count: 1,
                    observed_values_hex: Vec::new(),
                    live: YuzuFocusedRegionByteProbeScalarView {
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        byte_len: 2,
                        bytes: Vec::new(),
                        preview_hex: preview_hex.to_string(),
                        u8_value: None,
                        u16_le: None,
                        u32_le: None,
                        u64_le: None,
                        i32_le: None,
                        i64_le: None,
                        f32_le: None,
                        f64_le: None,
                    },
                }],
            }],
        },
    )
}

#[test]
fn summarize_yuzu_focused_region_byte_probe_live_snapshots_counts_offset_changes() {
    let snapshots = vec![
        sample_live_series_snapshot(10, "00 00"),
        sample_live_series_snapshot(20, "FF 00"),
        sample_live_series_snapshot(30, "FF 00"),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_live_snapshots(
        &PathBuf::from("watch-series"),
        &snapshots,
    );

    assert_eq!(summary.snapshot_count, 3);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].unchanged_transition_count, 1);
    assert_eq!(summary.region_volatility[0].total_differing_offset_count, 1);
    assert_eq!(summary.region_volatility[0].total_differing_byte_count, 1);
    assert_eq!(summary.region_volatility[0].top_offsets.len(), 1);
    assert_eq!(summary.region_volatility[0].top_offsets[0].offset, 0x10);
    assert_eq!(summary.region_volatility[0].top_offsets[0].changed_transition_count, 1);
}
