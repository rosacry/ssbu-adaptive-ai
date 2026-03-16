use super::*;

fn sample_hypothesis_series_snapshot(
    captured_at_unix_ms: u64,
    preview_hex: &str,
) -> (PathBuf, YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport) {
    (
        PathBuf::from(format!("hypothesis-series/{captured_at_unix_ms}.json")),
        YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport {
            root_directory: PathBuf::from("hypothesis-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            captured_at_unix_ms,
            selected_process: None,
            top_regions: 1,
            top_offsets_per_region: 2,
            top_interpretations_per_offset: 3,
            regions: vec![YuzuFocusedRegionByteProbeStateHypothesisLiveRegionSnapshot {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                region_classifications: vec!["live_counter".to_string()],
                field_kinds: vec!["enum".to_string()],
                occurrence_count: 1,
                max_confidence: 0.9,
                offsets: vec![YuzuFocusedRegionByteProbeStateHypothesisLiveOffsetValue {
                    offset: 0x10,
                    offset_hex: "0x10".to_string(),
                    address: 0x1010,
                    address_hex: "0x1010".to_string(),
                    state_classifications: vec!["live_counter".to_string()],
                    scalar_kinds: vec!["u16_small_enum".to_string()],
                    field_kinds: vec!["enum".to_string()],
                    occurrence_count: 1,
                    max_confidence: 0.9,
                    max_candidate_score: 0.95,
                    max_scalar_score: 0.73,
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
fn summarize_state_hypothesis_live_snapshots_counts_field_changes() {
    let snapshots = vec![
        sample_hypothesis_series_snapshot(10, "00 00"),
        sample_hypothesis_series_snapshot(20, "01 00"),
        sample_hypothesis_series_snapshot(30, "01 00"),
    ];

    let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshots(
        &PathBuf::from("hypothesis-series"),
        &snapshots,
    )
    .expect("summary");

    assert_eq!(summary.snapshot_count, 3);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].unchanged_transition_count, 1);
    assert_eq!(summary.region_volatility[0].top_offsets.len(), 1);
    assert_eq!(summary.region_volatility[0].top_offsets[0].field_kinds, vec!["enum".to_string()]);
    assert_eq!(
        summary.region_volatility[0].top_offsets[0].changed_transition_count,
        1
    );
    assert_eq!(
        summary.region_volatility[0].top_offsets[0].observed_preview_hex,
        vec!["00 00".to_string(), "01 00".to_string()]
    );
}
