use std::{fs, path::PathBuf};

use super::*;

fn write_json<T: serde::Serialize>(path: &PathBuf, value: &T) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    let bytes = serde_json::to_vec_pretty(value).expect("serialize");
    fs::write(path, bytes).expect("write");
}

#[test]
fn analyze_state_candidate_experiment_hypotheses_maps_counter_field_kind() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-hypothesis-test-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let series_directory = temp_root.join("series");
    let report_path = temp_root.join("report.json");

    for (index, value) in [0u16, 1u16, 2u16].into_iter().enumerate() {
        let snapshot_path = series_directory.join(format!("live-probes-{index:04}.json"));
        let bytes = value.to_le_bytes().to_vec();
        let view = build_yuzu_focused_region_byte_probe_scalar_view(0x1010, &bytes);
        let snapshot = YuzuFocusedRegionByteProbeLiveSnapshotReport {
            recommendation_source_kind: "live_probe_watchlist".to_string(),
            report_path: None,
            source_report_path: None,
            experiment_label: None,
            root_directory: Some(PathBuf::from("probe-root")),
            baseline_label: Some("menu_idle".to_string()),
            target_label: Some("training_idle".to_string()),
            captured_at_unix_ms: 10 + index as u64,
            selected_process: None,
            top_regions: 1,
            top_offsets_per_region: 1,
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
                target_changed_transition_count: 2,
                baseline_total_differing_byte_count: 0,
                target_total_differing_byte_count: 2,
                changed_offset_count: 1,
                offsets: vec![YuzuFocusedRegionByteProbeOffsetLiveValue {
                    offset: 0x10,
                    offset_hex: "0x10".to_string(),
                    changed_transition_count: 2,
                    observed_values_hex: Vec::new(),
                    live: view,
                }],
            }],
        };
        write_json(&snapshot_path, &snapshot);
    }

    let report = YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport {
        root_directory: PathBuf::from("probe-root"),
        baseline_label: "menu_idle".to_string(),
        target_label: "training_idle".to_string(),
        experiment_directory: temp_root.clone(),
        series_directory: series_directory.clone(),
        status_path: temp_root.join("status.json"),
        experiment_report_path: report_path.clone(),
        series: YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport {
            root_directory: PathBuf::from("probe-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            top_regions: 1,
            top_offsets_per_region: 1,
            directory: series_directory.clone(),
            requested_count: 3,
            interval_ms: 100,
            snapshot_paths: vec![],
            summary: YuzuFocusedRegionByteProbeLiveSeriesSummary {
                directory: series_directory.clone(),
                snapshot_count: 3,
                earliest_captured_at_unix_ms: Some(10),
                latest_captured_at_unix_ms: Some(12),
                region_volatility: vec![],
            },
        },
        result: YuzuFocusedRegionByteProbeStateCandidateReport {
            root_directory: PathBuf::from("probe-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            series_directory: series_directory.clone(),
            experiment_count: 1,
            series_snapshot_count: 3,
            series_transition_count: 2,
            top_regions: 1,
            top_offsets_per_region: 1,
            candidate_regions: vec![YuzuFocusedRegionByteProbeStateCandidateRegion {
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                region_size: 4096,
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                classification: "live_counter".to_string(),
                historical_differing_experiment_count: 1,
                historical_total_differing_offset_count: 1,
                historical_total_differing_byte_count: 2,
                live_snapshot_presence_count: 3,
                live_transition_count: 2,
                live_changed_transition_count: 2,
                live_total_differing_offset_count: 1,
                live_total_differing_byte_count: 2,
                score: YuzuFocusedRegionByteProbeStateSignalScore {
                    historical_presence_ratio: 1.0,
                    live_change_ratio: 1.0,
                    historical_intensity: 0.5,
                    live_intensity: 0.5,
                    combined: 0.9,
                },
                top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateOffset {
                    offset: 0x10,
                    offset_hex: "0x10".to_string(),
                    address: 0x1010,
                    address_hex: "0x1010".to_string(),
                    classification: "live_counter".to_string(),
                    historical_differing_experiment_count: 1,
                    historical_total_differing_byte_count: 2,
                    historical_max_differing_byte_count: 1,
                    live_changed_transition_count: 2,
                    live_total_differing_byte_count: 2,
                    live_max_differing_byte_count: 1,
                    score: YuzuFocusedRegionByteProbeStateSignalScore {
                        historical_presence_ratio: 1.0,
                        live_change_ratio: 1.0,
                        historical_intensity: 0.5,
                        live_intensity: 0.5,
                        combined: 0.9,
                    },
                }],
            }],
        },
    };
    write_json(&report_path, &report);

    let hypothesis = analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_hypotheses(
        &report_path,
        1,
        1,
        2,
    )
    .expect("hypothesis analysis");

    assert_eq!(hypothesis.regions.len(), 1);
    assert_eq!(hypothesis.regions[0].top_offsets.len(), 1);
    assert_eq!(hypothesis.regions[0].top_offsets[0].field_kind, "counter");
    assert_eq!(
        hypothesis.regions[0].top_offsets[0].scalar_kind.as_deref(),
        Some("u16_counter")
    );

    let _ = fs::remove_dir_all(&temp_root);
}
