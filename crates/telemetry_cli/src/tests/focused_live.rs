use super::*;

#[test]
fn build_yuzu_focused_region_byte_probe_scalar_view_interprets_little_endian_values() {
    let bytes = [1u8, 0, 0, 0, 0, 0, 128, 63];
    let view = build_yuzu_focused_region_byte_probe_scalar_view(0x1000, &bytes);

    assert_eq!(view.address, 0x1000);
    assert_eq!(view.byte_len, 8);
    assert_eq!(view.bytes, bytes);
    assert_eq!(view.u8_value, Some(1));
    assert_eq!(view.u16_le, Some(1));
    assert_eq!(view.u32_le, Some(1));
    assert_eq!(view.i32_le, Some(1));
    assert_eq!(view.u64_le, Some(0x3F80000000000001));
    assert_eq!(view.i64_le, Some(0x3F80000000000001));
    assert_eq!(view.f32_le, Some(f32::from_bits(1)));
    assert_eq!(view.f64_le, Some(f64::from_bits(0x3F80000000000001)));
}

#[test]
fn compare_yuzu_focused_region_byte_probe_live_snapshots_reports_changed_offsets() {
    let snapshot = |preview_hex: &str, bytes: Vec<u8>| YuzuFocusedRegionByteProbeLiveSnapshotReport {
        recommendation_source_kind: "experiment".to_string(),
        report_path: Some(PathBuf::from("focused/report.json")),
        source_report_path: Some(PathBuf::from("experiments/report.json")),
        experiment_label: Some("menu_idle".to_string()),
        root_directory: None,
        baseline_label: None,
        target_label: None,
        captured_at_unix_ms: 10,
        selected_process: None,
        top_regions: 1,
        top_offsets_per_region: 2,
        regions: vec![YuzuFocusedRegionByteProbeLiveRegionSnapshot {
            reason: "increased_volatility".to_string(),
            offset_source: "target".to_string(),
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            baseline_changed_transition_count: 0,
            target_changed_transition_count: 2,
            baseline_total_differing_byte_count: 0,
            target_total_differing_byte_count: 8,
            changed_offset_count: 1,
            offsets: vec![YuzuFocusedRegionByteProbeOffsetLiveValue {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                changed_transition_count: 2,
                observed_values_hex: vec!["00".to_string(), "01".to_string()],
                live: YuzuFocusedRegionByteProbeScalarView {
                    address: 0x1010,
                    address_hex: "0x1010".to_string(),
                    byte_len: 2,
                    bytes,
                    preview_hex: preview_hex.to_string(),
                    u8_value: Some(0),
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
    };
    let left = snapshot("00 01", Vec::new());
    let right = snapshot("00 02", vec![0, 2]);

    let comparison = compare_yuzu_focused_region_byte_probe_live_snapshots(
        &PathBuf::from("left.json"),
        &left,
        &PathBuf::from("right.json"),
        &right,
    );

    assert_eq!(comparison.compared_region_count, 1);
    assert_eq!(comparison.differing_region_count, 1);
    assert_eq!(comparison.region_diffs.len(), 1);
    assert_eq!(comparison.region_diffs[0].differing_offset_count, 1);
    assert_eq!(comparison.region_diffs[0].offset_diffs.len(), 1);
    assert_eq!(comparison.region_diffs[0].offset_diffs[0].differing_byte_count, 1);
    assert_eq!(
        comparison.region_diffs[0].offset_diffs[0].first_diff_byte_index,
        Some(1)
    );
    assert_eq!(
        comparison.region_diffs[0].offset_diffs[0].first_diff_address,
        Some(0x1011)
    );
}

#[test]
fn yuzu_focused_region_byte_probe_live_experiment_status_deserializes_without_transition_fields() {
    let json = r#"{
        "phase": "capturing_baseline",
        "experiment_directory": "experiments/run-1",
        "baseline_directory": "experiments/run-1/baseline",
        "target_directory": "experiments/run-1/target",
        "status_path": "experiments/run-1/status.json",
        "report_path": "experiments/run-1/report.json",
        "last_updated_unix_ms": 123,
        "baseline_region_count": 1,
        "target_region_count": 0
    }"#;

    let status: YuzuFocusedRegionByteProbeLiveExperimentStatus =
        serde_json::from_str(json).expect("deserialize legacy status");

    assert_eq!(status.phase, "capturing_baseline");
    assert_eq!(status.phase_instruction, None);
    assert_eq!(status.baseline_label, None);
    assert_eq!(status.target_label, None);
    assert_eq!(status.pause_ms, 0);
    assert_eq!(status.pause_started_at_unix_ms, None);
    assert_eq!(status.target_capture_due_at_unix_ms, None);
    assert_eq!(status.pause_remaining_ms, None);
}
