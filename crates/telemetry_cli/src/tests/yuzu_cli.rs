use super::*;

#[test]
fn parse_yuzu_transition_source_report_accepts_focused_wrapper() {
    let transition = YuzuMemoryTransitionCaptureReport {
        baseline: YuzuMemorySeriesCaptureReport {
            directory: PathBuf::from("baseline"),
            requested_count: 1,
            interval_ms: 250,
            snapshot_paths: vec![PathBuf::from("baseline/scan-0000.json")],
            summary: YuzuMemorySnapshotSummary {
                directory: PathBuf::from("baseline"),
                snapshot_count: 1,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(10),
                selected_process_count: 1,
                module_stability: Vec::new(),
                region_stability: Vec::new(),
            },
        },
        target: YuzuMemorySeriesCaptureReport {
            directory: PathBuf::from("target"),
            requested_count: 1,
            interval_ms: 250,
            snapshot_paths: vec![PathBuf::from("target/scan-0000.json")],
            summary: YuzuMemorySnapshotSummary {
                directory: PathBuf::from("target"),
                snapshot_count: 1,
                earliest_captured_at_unix_ms: Some(20),
                latest_captured_at_unix_ms: Some(20),
                selected_process_count: 1,
                module_stability: Vec::new(),
                region_stability: Vec::new(),
            },
        },
        pause_ms: 1000,
        comparison: YuzuMemorySnapshotSetComparison {
            baseline_directory: PathBuf::from("baseline"),
            target_directory: PathBuf::from("target"),
            baseline_snapshot_count: 1,
            target_snapshot_count: 1,
            new_module_hotspots: Vec::new(),
            strengthened_module_hotspots: Vec::new(),
            new_region_hotspots: Vec::new(),
            strengthened_region_hotspots: Vec::new(),
        },
    };
    let focused = YuzuFocusedMemoryExperimentCaptureReport {
        source_report_path: PathBuf::from("source/report.json"),
        region_limit: 4,
        selected_regions: vec![YuzuFocusedRegionSelection {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            region_size: 4096,
            protection: Some("read_write".to_string()),
            kind: Some("private".to_string()),
            signatures: vec!["sig_a".to_string()],
            total_match_count: 4,
            selection_reason: "stable".to_string(),
        }],
        focused_report_path: PathBuf::from("focused/focused-report.json"),
        experiment: YuzuMemoryExperimentCaptureReport {
            experiment_directory: PathBuf::from("focused"),
            baseline_directory: PathBuf::from("focused/baseline"),
            target_directory: PathBuf::from("focused/target"),
            status_path: PathBuf::from("focused/status.json"),
            report_path: PathBuf::from("focused/report.json"),
            result: transition.clone(),
        },
    };

    let bytes = serde_json::to_vec(&focused).expect("serialize focused report");
    let parsed = parse_yuzu_transition_source_report(&bytes, &PathBuf::from("focused-report.json"))
        .expect("parse focused wrapper");

    assert_eq!(parsed, transition);
}

#[test]
fn parse_yuzu_transition_source_report_accepts_legacy_focused_wrapper() {
    let legacy = serde_json::json!({
        "source_report_path": "source/report.json",
        "region_limit": 4,
        "selected_regions": [
            {
                "base_address": 4096u64,
                "base_address_hex": "0x1000",
                "end_address": 8192u64,
                "end_address_hex": "0x2000",
                "region_size": 4096usize,
                "protection": "read_write",
                "kind": "private",
                "signatures": ["sig_a"],
                "total_match_count": 4usize,
                "selection_reason": "stable"
            }
        ],
        "experiment": {
            "experiment_directory": "focused",
            "baseline_directory": "focused/baseline",
            "target_directory": "focused/target",
            "status_path": "focused/status.json",
            "report_path": "focused/report.json",
            "result": {
                "baseline": {
                    "directory": "baseline",
                    "requested_count": 1usize,
                    "interval_ms": 250u64,
                    "snapshot_paths": ["baseline/scan-0000.json"],
                    "summary": {
                        "directory": "baseline",
                        "snapshot_count": 1usize,
                        "earliest_captured_at_unix_ms": 10u64,
                        "latest_captured_at_unix_ms": 10u64,
                        "selected_process_count": 1usize,
                        "module_stability": [],
                        "region_stability": []
                    }
                },
                "target": {
                    "directory": "target",
                    "requested_count": 1usize,
                    "interval_ms": 250u64,
                    "snapshot_paths": ["target/scan-0000.json"],
                    "summary": {
                        "directory": "target",
                        "snapshot_count": 1usize,
                        "earliest_captured_at_unix_ms": 20u64,
                        "latest_captured_at_unix_ms": 20u64,
                        "selected_process_count": 1usize,
                        "module_stability": [],
                        "region_stability": []
                    }
                },
                "pause_ms": 1000u64,
                "comparison": {
                    "baseline_directory": "baseline",
                    "target_directory": "target",
                    "baseline_snapshot_count": 1usize,
                    "target_snapshot_count": 1usize,
                    "new_module_hotspots": [],
                    "strengthened_module_hotspots": [],
                    "new_region_hotspots": [],
                    "strengthened_region_hotspots": []
                }
            }
        }
    });

    let bytes = serde_json::to_vec(&legacy).expect("serialize legacy focused report");
    let parsed = parse_yuzu_transition_source_report(&bytes, &PathBuf::from("focused-report.json"))
        .expect("parse legacy focused wrapper");

    assert_eq!(parsed.pause_ms, 1000);
    assert_eq!(parsed.baseline.summary.snapshot_count, 1);
    assert_eq!(parsed.target.summary.snapshot_count, 1);
}

#[test]
fn snapshot_file_name_includes_index_and_timestamp() {
    let file_name = snapshot_file_name(
        7,
        &YuzuMemoryScanReport {
            captured_at_unix_ms: 123456,
            selected_process: None,
            ultimate_window_detected: false,
            module_count: 0,
            plugin_deployed: false,
            observation_tracing_enabled: false,
            target_plugin_path: None,
            target_config_path: None,
            target_observations_root: None,
            max_region_scan_bytes: MAX_REGION_SCAN_BYTES,
            module_hotspots: Vec::new(),
            region_hotspots: Vec::new(),
            module_signature_results: Vec::new(),
            region_signature_results: Vec::new(),
        },
    );

    assert_eq!(file_name, "scan-0007-123456.json");
}
