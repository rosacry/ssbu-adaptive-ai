use super::*;

fn sample_scalar_snapshot(
    captured_at_unix_ms: u64,
    first_offset_bytes: Vec<u8>,
    second_offset_bytes: Vec<u8>,
) -> (PathBuf, YuzuFocusedRegionByteProbeLiveSnapshotReport) {
    let first_view = build_yuzu_focused_region_byte_probe_scalar_view(0x1010, &first_offset_bytes);
    let second_view =
        build_yuzu_focused_region_byte_probe_scalar_view(0x1020, &second_offset_bytes);
    (
        PathBuf::from(format!("scalar-series/{captured_at_unix_ms}.json")),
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
                target_total_differing_byte_count: 3,
                changed_offset_count: 2,
                offsets: vec![
                    YuzuFocusedRegionByteProbeOffsetLiveValue {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        changed_transition_count: 1,
                        observed_values_hex: Vec::new(),
                        live: first_view,
                    },
                    YuzuFocusedRegionByteProbeOffsetLiveValue {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        changed_transition_count: 1,
                        observed_values_hex: Vec::new(),
                        live: second_view,
                    },
                ],
            }],
        },
    )
}

#[test]
fn analyze_yuzu_focused_region_byte_probe_live_series_scalars_detects_boolean_and_counter() {
    let snapshots = vec![
        sample_scalar_snapshot(10, vec![0], vec![0, 0]),
        sample_scalar_snapshot(20, vec![1], vec![1, 0]),
        sample_scalar_snapshot(30, vec![1], vec![2, 0]),
    ];

    let report = analyze_yuzu_focused_region_byte_probe_live_series_scalars(
        &PathBuf::from("scalar-series"),
        &snapshots,
        1,
        2,
        3,
    )
    .expect("scalar analysis");

    assert_eq!(report.snapshot_count, 3);
    assert_eq!(report.regions.len(), 1);
    assert_eq!(report.regions[0].top_offsets.len(), 2);
    assert_eq!(report.regions[0].top_offsets[0].offset, 0x10);
    assert_eq!(
        report.regions[0].top_offsets[0].top_interpretations[0].kind,
        "u8_boolean"
    );
    assert_eq!(report.regions[0].top_offsets[1].offset, 0x20);
    assert_eq!(
        report.regions[0].top_offsets[1].top_interpretations[0].kind,
        "u16_counter"
    );
}
