use super::*;

fn sample_hypothesis_watch_summary() -> YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
    YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
        root_directory: PathBuf::from("hypothesis-root"),
        group_count: 1,
        top_regions: 4,
        top_offsets_per_region: 8,
        top_interpretations_per_offset: 3,
        groups: vec![YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 2,
            report_paths: vec![PathBuf::from("a/report.json"), PathBuf::from("b/report.json")],
            total_series_snapshot_count: 6,
            total_series_transition_count: 4,
            hypothesis_region_count: 1,
            top_hypothesis_regions: vec![YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                region_classifications: vec!["live_counter".to_string()],
                field_kinds: vec!["enum".to_string()],
                occurrence_count: 2,
                total_confidence: 1.7,
                max_confidence: 0.9,
                top_offsets: vec![
                    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        state_classifications: vec!["live_counter".to_string()],
                        scalar_kinds: vec!["u16_small_enum".to_string()],
                        field_kinds: vec!["enum".to_string()],
                        occurrence_count: 2,
                        total_confidence: 1.7,
                        max_confidence: 0.9,
                        total_candidate_score: 1.8,
                        max_candidate_score: 0.95,
                        total_scalar_score: 1.4,
                        max_scalar_score: 0.73,
                    },
                    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
                        offset: 0x11,
                        offset_hex: "0x11".to_string(),
                        address: 0x1011,
                        address_hex: "0x1011".to_string(),
                        state_classifications: vec!["live_counter".to_string()],
                        scalar_kinds: vec!["u8_small_enum".to_string()],
                        field_kinds: vec!["enum".to_string()],
                        occurrence_count: 1,
                        total_confidence: 0.8,
                        max_confidence: 0.8,
                        total_candidate_score: 0.85,
                        max_candidate_score: 0.85,
                        total_scalar_score: 0.7,
                        max_scalar_score: 0.7,
                    },
                ],
            }],
        }],
    }
}

#[test]
fn recommend_state_hypothesis_watchlist_truncates_and_preserves_metadata() {
    let summary = sample_hypothesis_watch_summary();

    let watchlist = recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
        &summary,
        "menu_idle",
        "training_idle",
        1,
        1,
    )
    .expect("watchlist");

    assert_eq!(watchlist.experiment_count, 2);
    assert_eq!(watchlist.regions.len(), 1);
    assert_eq!(watchlist.regions[0].top_offsets.len(), 1);
    assert_eq!(watchlist.regions[0].field_kinds, vec!["enum".to_string()]);
    assert_eq!(
        watchlist.regions[0].top_offsets[0].scalar_kinds,
        vec!["u16_small_enum".to_string()]
    );
    assert_eq!(watchlist.regions[0].top_offsets[0].max_confidence, 0.9);
}
