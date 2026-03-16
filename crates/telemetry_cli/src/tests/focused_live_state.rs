use super::*;

fn sample_label_pair_summary() -> YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
    YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
        root_directory: PathBuf::from("probe-root"),
        group_count: 1,
        unlabeled_experiment_count: 0,
        groups: vec![YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 2,
            report_paths: vec![PathBuf::from("a.json"), PathBuf::from("b.json")],
            earliest_captured_at_unix_ms: 10,
            latest_captured_at_unix_ms: 20,
            differing_regions: 2,
            total_differing_offset_count: 3,
            total_differing_byte_count: 8,
            top_regions: vec![
                YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    differing_experiment_count: 2,
                    total_differing_offset_count: 2,
                    total_differing_byte_count: 6,
                    max_offset_differing_byte_count: 3,
                    top_offsets: vec![
                        YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                            offset: 0x10,
                            offset_hex: "0x10".to_string(),
                            address: 0x1010,
                            address_hex: "0x1010".to_string(),
                            differing_experiment_count: 2,
                            total_differing_byte_count: 5,
                            max_differing_byte_count: 3,
                        },
                        YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                            offset: 0x20,
                            offset_hex: "0x20".to_string(),
                            address: 0x1020,
                            address_hex: "0x1020".to_string(),
                            differing_experiment_count: 1,
                            total_differing_byte_count: 1,
                            max_differing_byte_count: 1,
                        },
                    ],
                },
                YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                    base_address: 0x3000,
                    base_address_hex: "0x3000".to_string(),
                    end_address: 0x4000,
                    end_address_hex: "0x4000".to_string(),
                    signatures: vec!["sig_b".to_string()],
                    selection_reason: "stable".to_string(),
                    differing_experiment_count: 1,
                    total_differing_offset_count: 1,
                    total_differing_byte_count: 2,
                    max_offset_differing_byte_count: 2,
                    top_offsets: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                        offset: 0x30,
                        offset_hex: "0x30".to_string(),
                        address: 0x3030,
                        address_hex: "0x3030".to_string(),
                        differing_experiment_count: 1,
                        total_differing_byte_count: 2,
                        max_differing_byte_count: 2,
                    }],
                },
            ],
        }],
    }
}

fn sample_live_series_summary() -> YuzuFocusedRegionByteProbeLiveSeriesSummary {
    YuzuFocusedRegionByteProbeLiveSeriesSummary {
        directory: PathBuf::from("watch-series"),
        snapshot_count: 3,
        earliest_captured_at_unix_ms: Some(100),
        latest_captured_at_unix_ms: Some(300),
        region_volatility: vec![
            YuzuFocusedRegionByteProbeLiveSeriesRegionVolatility {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 1,
                unchanged_transition_count: 1,
                total_differing_offset_count: 2,
                total_differing_byte_count: 3,
                max_offset_differing_byte_count: 2,
                top_offsets: vec![
                    YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        changed_transition_count: 1,
                        total_differing_byte_count: 2,
                        max_differing_byte_count: 2,
                    },
                    YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        changed_transition_count: 0,
                        total_differing_byte_count: 0,
                        max_differing_byte_count: 0,
                    },
                ],
            },
            YuzuFocusedRegionByteProbeLiveSeriesRegionVolatility {
                base_address: 0x3000,
                base_address_hex: "0x3000".to_string(),
                end_address: 0x4000,
                end_address_hex: "0x4000".to_string(),
                signatures: vec!["sig_b".to_string()],
                selection_reason: "stable".to_string(),
                snapshot_presence_count: 3,
                transition_count: 2,
                changed_transition_count: 0,
                unchanged_transition_count: 2,
                total_differing_offset_count: 0,
                total_differing_byte_count: 0,
                max_offset_differing_byte_count: 0,
                top_offsets: vec![YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility {
                    offset: 0x30,
                    offset_hex: "0x30".to_string(),
                    address: 0x3030,
                    address_hex: "0x3030".to_string(),
                    changed_transition_count: 0,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                }],
            },
        ],
    }
}

#[test]
fn recommend_yuzu_focused_region_byte_probe_state_candidates_prioritizes_blended_signal() {
    let report = recommend_yuzu_focused_region_byte_probe_state_candidates(
        &sample_label_pair_summary(),
        &sample_live_series_summary(),
        "menu_idle",
        "training_idle",
        2,
        2,
    )
    .expect("state candidates");

    assert_eq!(report.series_transition_count, 2);
    assert_eq!(report.candidate_regions.len(), 2);
    assert_eq!(report.candidate_regions[0].base_address, 0x1000);
    assert_eq!(report.candidate_regions[0].classification, "live_counter");
    assert_eq!(report.candidate_regions[0].top_offsets[0].offset, 0x10);
    assert_eq!(
        report.candidate_regions[0].top_offsets[0].classification,
        "live_counter"
    );
    assert_eq!(report.candidate_regions[1].classification, "transition_anchor");
}
