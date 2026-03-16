use super::*;

#[test]
fn render_pattern_matches_formats_absolute_addresses() {
    let matches = render_pattern_matches(0x140000000, &[0, 0x120]).expect("render matches");

    assert_eq!(
        matches,
        vec![
            RenderedPatternMatch {
                offset: 0,
                offset_hex: "0x0".to_string(),
                address: 0x140000000,
                address_hex: "0x140000000".to_string(),
            },
            RenderedPatternMatch {
                offset: 0x120,
                offset_hex: "0x120".to_string(),
                address: 0x140000120,
                address_hex: "0x140000120".to_string(),
            },
        ]
    );
}

#[test]
fn build_module_hotspots_groups_matches_across_signatures() {
    let hotspots = build_module_hotspots(&[
        RenderedSignatureScan {
            signature_name: "sig_a".to_string(),
            description: "a".to_string(),
            pattern: "AA".to_string(),
            modules_with_matches: 1,
            match_count_total: 1,
            results: vec![RenderedModulePatternScan {
                module_name: "yuzu.exe".to_string(),
                file_name: "C:\\yuzu\\yuzu.exe".to_string(),
                base_address: 0x140000000,
                base_address_hex: "0x140000000".to_string(),
                module_size: 4096,
                match_count: 1,
                truncated: false,
                matches: Vec::new(),
            }],
            errors: Vec::new(),
        },
        RenderedSignatureScan {
            signature_name: "sig_b".to_string(),
            description: "b".to_string(),
            pattern: "BB".to_string(),
            modules_with_matches: 1,
            match_count_total: 2,
            results: vec![RenderedModulePatternScan {
                module_name: "yuzu.exe".to_string(),
                file_name: "C:\\yuzu\\yuzu.exe".to_string(),
                base_address: 0x140000000,
                base_address_hex: "0x140000000".to_string(),
                module_size: 4096,
                match_count: 2,
                truncated: false,
                matches: Vec::new(),
            }],
            errors: Vec::new(),
        },
    ]);

    assert_eq!(hotspots.len(), 1);
    assert_eq!(hotspots[0].signature_count, 2);
    assert_eq!(hotspots[0].signatures, vec!["sig_a".to_string(), "sig_b".to_string()]);
    assert_eq!(hotspots[0].total_match_count, 3);
}

#[test]
fn build_region_hotspots_groups_matches_across_signatures() {
    let hotspots = build_region_hotspots(&[
        RenderedRegionSignatureScan {
            signature_name: "sig_a".to_string(),
            description: "a".to_string(),
            pattern: "AA".to_string(),
            regions_with_matches: 1,
            match_count_total: 1,
            regions_total: 1,
            regions_scanned: 1,
            skipped_uncommitted: 0,
            skipped_unreadable: 0,
            skipped_too_large: 0,
            results: vec![RenderedRegionPatternScan {
                base_address: 0x2000,
                base_address_hex: "0x2000".to_string(),
                end_address: 0x3000,
                end_address_hex: "0x3000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                match_count: 1,
                truncated: false,
                matches: Vec::new(),
            }],
            errors: Vec::new(),
        },
        RenderedRegionSignatureScan {
            signature_name: "sig_b".to_string(),
            description: "b".to_string(),
            pattern: "BB".to_string(),
            regions_with_matches: 1,
            match_count_total: 4,
            regions_total: 1,
            regions_scanned: 1,
            skipped_uncommitted: 0,
            skipped_unreadable: 0,
            skipped_too_large: 0,
            results: vec![RenderedRegionPatternScan {
                base_address: 0x2000,
                base_address_hex: "0x2000".to_string(),
                end_address: 0x3000,
                end_address_hex: "0x3000".to_string(),
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                match_count: 4,
                truncated: false,
                matches: Vec::new(),
            }],
            errors: Vec::new(),
        },
    ]);

    assert_eq!(hotspots.len(), 1);
    assert_eq!(hotspots[0].signature_count, 2);
    assert_eq!(hotspots[0].signatures, vec!["sig_a".to_string(), "sig_b".to_string()]);
    assert_eq!(hotspots[0].total_match_count, 5);
}

#[test]
fn compare_module_hotspots_intersects_signatures_by_file() {
    let overlaps = compare_module_hotspots(
        &[RenderedModuleHotspot {
            module_name: "yuzu.exe".to_string(),
            file_name: "C:\\yuzu\\yuzu.exe".to_string(),
            base_address: 0x140000000,
            base_address_hex: "0x140000000".to_string(),
            module_size: 4096,
            signature_count: 2,
            signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
            total_match_count: 4,
        }],
        &[RenderedModuleHotspot {
            module_name: "yuzu.exe".to_string(),
            file_name: "C:\\YUZU\\YUZU.EXE".to_string(),
            base_address: 0x240000000,
            base_address_hex: "0x240000000".to_string(),
            module_size: 8192,
            signature_count: 2,
            signatures: vec!["sig_b".to_string(), "sig_c".to_string()],
            total_match_count: 3,
        }],
    );

    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].common_signatures, vec!["sig_b".to_string()]);
}

#[test]
fn compare_region_hotspots_intersects_signatures_by_shape() {
    let overlaps = compare_region_hotspots(
        &[RenderedRegionHotspot {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signature_count: 2,
            signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
            total_match_count: 5,
        }],
        &[RenderedRegionHotspot {
            base_address: 0x3000,
            base_address_hex: "0x3000".to_string(),
            end_address: 0x4000,
            end_address_hex: "0x4000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signature_count: 2,
            signatures: vec!["sig_b".to_string(), "sig_c".to_string()],
            total_match_count: 2,
        }],
    );

    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].common_signatures, vec!["sig_b".to_string()]);
}

#[test]
fn summarize_yuzu_memory_snapshots_aggregates_recurring_hotspots() {
    let summary = summarize_yuzu_memory_snapshots(
        &PathBuf::from("snapshots"),
        &[
            (
                PathBuf::from("a.json"),
                YuzuMemoryScanReport {
                    captured_at_unix_ms: 10,
                    selected_process: None,
                    ultimate_window_detected: false,
                    module_count: 0,
                    plugin_deployed: false,
                    observation_tracing_enabled: false,
                    target_plugin_path: None,
                    target_config_path: None,
                    target_observations_root: None,
                    max_region_scan_bytes: MAX_REGION_SCAN_BYTES,
                    module_hotspots: vec![RenderedModuleHotspot {
                        module_name: "yuzu.exe".to_string(),
                        file_name: "C:\\yuzu\\yuzu.exe".to_string(),
                        base_address: 0x140000000,
                        base_address_hex: "0x140000000".to_string(),
                        module_size: 4096,
                        signature_count: 1,
                        signatures: vec!["sig_a".to_string()],
                        total_match_count: 2,
                    }],
                    region_hotspots: vec![RenderedRegionHotspot {
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signature_count: 1,
                        signatures: vec!["sig_a".to_string()],
                        total_match_count: 1,
                    }],
                    module_signature_results: Vec::new(),
                    region_signature_results: Vec::new(),
                },
            ),
            (
                PathBuf::from("b.json"),
                YuzuMemoryScanReport {
                    captured_at_unix_ms: 20,
                    selected_process: Some(host::EmulatorProcessInfo {
                        family: host::EmulatorFamily::Yuzu,
                        process_name: "yuzu".to_string(),
                        pid: 1234,
                        path: None,
                        main_window_title: None,
                    }),
                    ultimate_window_detected: false,
                    module_count: 0,
                    plugin_deployed: false,
                    observation_tracing_enabled: false,
                    target_plugin_path: None,
                    target_config_path: None,
                    target_observations_root: None,
                    max_region_scan_bytes: MAX_REGION_SCAN_BYTES,
                    module_hotspots: vec![RenderedModuleHotspot {
                        module_name: "yuzu.exe".to_string(),
                        file_name: "C:\\YUZU\\YUZU.EXE".to_string(),
                        base_address: 0x240000000,
                        base_address_hex: "0x240000000".to_string(),
                        module_size: 4096,
                        signature_count: 1,
                        signatures: vec!["sig_b".to_string()],
                        total_match_count: 3,
                    }],
                    region_hotspots: vec![RenderedRegionHotspot {
                        base_address: 0x3000,
                        base_address_hex: "0x3000".to_string(),
                        end_address: 0x4000,
                        end_address_hex: "0x4000".to_string(),
                        region_size: 4096,
                        protection: Some("read_write".to_string()),
                        kind: Some("private".to_string()),
                        signature_count: 1,
                        signatures: vec!["sig_a".to_string()],
                        total_match_count: 4,
                    }],
                    module_signature_results: Vec::new(),
                    region_signature_results: Vec::new(),
                },
            ),
        ],
    );

    assert_eq!(summary.snapshot_count, 2);
    assert_eq!(summary.selected_process_count, 1);
    assert_eq!(summary.module_stability.len(), 1);
    assert_eq!(
        summary.module_stability[0].signatures,
        vec!["sig_a".to_string(), "sig_b".to_string()]
    );
    assert_eq!(summary.module_stability[0].occurrences, 2);
    assert_eq!(summary.region_stability.len(), 1);
    assert_eq!(summary.region_stability[0].occurrences, 2);
}

#[test]
fn compare_yuzu_memory_snapshot_summaries_reports_new_and_strengthened_hotspots() {
    let baseline = YuzuMemorySnapshotSummary {
        directory: PathBuf::from("baseline"),
        snapshot_count: 2,
        earliest_captured_at_unix_ms: Some(10),
        latest_captured_at_unix_ms: Some(20),
        selected_process_count: 1,
        module_stability: vec![RenderedModuleHotspotStability {
            file_name: "C:\\yuzu\\yuzu.exe".to_string(),
            module_name: "yuzu.exe".to_string(),
            occurrences: 1,
            total_snapshots: 2,
            signatures: vec!["sig_a".to_string()],
            total_match_count: 2,
        }],
        region_stability: vec![RenderedRegionHotspotStability {
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            occurrences: 1,
            total_snapshots: 2,
            signatures: vec!["sig_a".to_string()],
            total_match_count: 1,
        }],
    };
    let target = YuzuMemorySnapshotSummary {
        directory: PathBuf::from("target"),
        snapshot_count: 3,
        earliest_captured_at_unix_ms: Some(30),
        latest_captured_at_unix_ms: Some(50),
        selected_process_count: 2,
        module_stability: vec![
            RenderedModuleHotspotStability {
                file_name: "C:\\YUZU\\YUZU.EXE".to_string(),
                module_name: "yuzu.exe".to_string(),
                occurrences: 3,
                total_snapshots: 3,
                signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
                total_match_count: 5,
            },
            RenderedModuleHotspotStability {
                file_name: "C:\\yuzu\\qt6core.dll".to_string(),
                module_name: "qt6core.dll".to_string(),
                occurrences: 1,
                total_snapshots: 3,
                signatures: vec!["sig_c".to_string()],
                total_match_count: 2,
            },
        ],
        region_stability: vec![
            RenderedRegionHotspotStability {
                region_size: 4096,
                protection: Some("read_write".to_string()),
                kind: Some("private".to_string()),
                occurrences: 2,
                total_snapshots: 3,
                signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
                total_match_count: 4,
            },
            RenderedRegionHotspotStability {
                region_size: 8192,
                protection: Some("read_only".to_string()),
                kind: Some("mapped".to_string()),
                occurrences: 1,
                total_snapshots: 3,
                signatures: vec!["sig_z".to_string()],
                total_match_count: 1,
            },
        ],
    };

    let comparison = compare_yuzu_memory_snapshot_summaries(&baseline, &target);

    assert_eq!(comparison.baseline_snapshot_count, 2);
    assert_eq!(comparison.target_snapshot_count, 3);
    assert_eq!(comparison.new_module_hotspots.len(), 1);
    assert_eq!(
        comparison.new_module_hotspots[0].file_name,
        "C:\\yuzu\\qt6core.dll".to_string()
    );
    assert_eq!(comparison.strengthened_module_hotspots.len(), 1);
    assert_eq!(
        comparison.strengthened_module_hotspots[0].common_signatures,
        vec!["sig_a".to_string()]
    );
    assert_eq!(
        comparison.strengthened_module_hotspots[0].new_signatures,
        vec!["sig_b".to_string()]
    );
    assert_eq!(comparison.new_region_hotspots.len(), 1);
    assert_eq!(comparison.new_region_hotspots[0].region_size, 8192);
    assert_eq!(comparison.strengthened_region_hotspots.len(), 1);
    assert_eq!(
        comparison.strengthened_region_hotspots[0].common_signatures,
        vec!["sig_a".to_string()]
    );
    assert_eq!(
        comparison.strengthened_region_hotspots[0].new_signatures,
        vec!["sig_b".to_string()]
    );
}

#[test]
fn analyze_exact_region_deltas_tracks_stable_new_and_disappeared_addresses() {
    let baseline = vec![
        RenderedExactRegionHotspotStability {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            occurrences: 1,
            total_snapshots: 1,
            signatures: vec!["sig_a".to_string()],
            total_match_count: 3,
        },
        RenderedExactRegionHotspotStability {
            base_address: 0x3000,
            base_address_hex: "0x3000".to_string(),
            end_address: 0x4000,
            end_address_hex: "0x4000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            occurrences: 1,
            total_snapshots: 1,
            signatures: vec!["sig_old".to_string()],
            total_match_count: 2,
        },
    ];
    let target = vec![
        RenderedExactRegionHotspotStability {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            occurrences: 1,
            total_snapshots: 1,
            signatures: vec!["sig_a".to_string(), "sig_b".to_string()],
            total_match_count: 7,
        },
        RenderedExactRegionHotspotStability {
            base_address: 0x5000,
            base_address_hex: "0x5000".to_string(),
            end_address: 0x6000,
            end_address_hex: "0x6000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            occurrences: 1,
            total_snapshots: 1,
            signatures: vec!["sig_new".to_string()],
            total_match_count: 5,
        },
    ];

    let (stable, new_regions, disappeared) = analyze_exact_region_deltas(&baseline, &target);

    assert_eq!(stable.len(), 1);
    assert_eq!(stable[0].base_address, 0x1000);
    assert_eq!(stable[0].common_signatures, vec!["sig_a".to_string()]);
    assert_eq!(stable[0].new_signatures, vec!["sig_b".to_string()]);
    assert_eq!(stable[0].target_total_match_count, 7);
    assert_eq!(new_regions.len(), 1);
    assert_eq!(new_regions[0].base_address, 0x5000);
    assert_eq!(disappeared.len(), 1);
    assert_eq!(disappeared[0].base_address, 0x3000);
    assert_eq!(disappeared[0].lost_signatures, vec!["sig_old".to_string()]);
}
