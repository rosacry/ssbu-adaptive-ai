use super::*;

#[test]
fn recommend_yuzu_focused_region_byte_probe_live_watchlist_trims_regions_and_offsets() {
    let summary = YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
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
            total_differing_byte_count: 6,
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
                    total_differing_byte_count: 5,
                    max_offset_differing_byte_count: 3,
                    top_offsets: vec![
                        YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                            offset: 0x10,
                            offset_hex: "0x10".to_string(),
                            address: 0x1010,
                            address_hex: "0x1010".to_string(),
                            differing_experiment_count: 2,
                            total_differing_byte_count: 4,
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
                    total_differing_byte_count: 1,
                    max_offset_differing_byte_count: 1,
                    top_offsets: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                        offset: 0x30,
                        offset_hex: "0x30".to_string(),
                        address: 0x3030,
                        address_hex: "0x3030".to_string(),
                        differing_experiment_count: 1,
                        total_differing_byte_count: 1,
                        max_differing_byte_count: 1,
                    }],
                },
            ],
        }],
    };

    let watchlist = recommend_yuzu_focused_region_byte_probe_live_watchlist(
        &summary,
        "menu_idle",
        "training_idle",
        1,
        1,
    )
    .expect("watchlist");

    assert_eq!(watchlist.experiment_count, 2);
    assert_eq!(watchlist.regions.len(), 1);
    assert_eq!(watchlist.regions[0].base_address, 0x1000);
    assert_eq!(watchlist.regions[0].top_offsets.len(), 1);
    assert_eq!(watchlist.regions[0].top_offsets[0].offset, 0x10);
}
