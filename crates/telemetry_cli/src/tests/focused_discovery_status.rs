use std::{collections::BTreeMap, path::PathBuf};

use crate::focused::{
    YuzuDiscoveryLabelCount, YuzuDiscoveryLabelPairCount,
    YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset,
    YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion,
    YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary,
    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset,
    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion,
    YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary,
    YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    recommend_next_yuzu_discovery_capture,
    recommend_state_model_follow_up_capture,
};

fn empty_live_probe_summary() -> YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
    YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
        root_directory: PathBuf::from("live-root"),
        group_count: 0,
        unlabeled_experiment_count: 0,
        groups: Vec::new(),
    }
}

fn focused_label_recency(entries: &[(&str, u64)]) -> BTreeMap<String, u64> {
    entries
        .iter()
        .map(|(label, recency)| (label.to_string(), *recency))
        .collect()
}

fn default_source_reports() -> BTreeMap<String, PathBuf> {
    BTreeMap::from([(
        "menu_idle_smoke".to_string(),
        PathBuf::from("source-report.json"),
    )])
}

fn refreshed_training_source_reports() -> BTreeMap<String, PathBuf> {
    BTreeMap::from([
        (
            "menu_idle_smoke".to_string(),
            PathBuf::from("source-report.json"),
        ),
        (
            "training_idle".to_string(),
            PathBuf::from("source-report.json"),
        ),
    ])
}

fn freshest_training_source_reports() -> BTreeMap<String, PathBuf> {
    BTreeMap::from([
        (
            "menu_idle_smoke".to_string(),
            PathBuf::from("source-report.json"),
        ),
        (
            "training_idle".to_string(),
            PathBuf::from("training-source-report.json"),
        ),
    ])
}

fn pair_reports(entries: &[((&str, &str), &str)]) -> BTreeMap<(String, String), PathBuf> {
    entries
        .iter()
        .map(|((baseline, target), path)| {
            (
                (baseline.to_string(), target.to_string()),
                PathBuf::from(path),
            )
        })
        .collect()
}

fn recommend(
    focused_byte_labels: &[YuzuDiscoveryLabelCount],
    label_pairs: &[YuzuDiscoveryLabelPairCount],
    live_probe_summary: &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    focused_byte_label_recency: &BTreeMap<String, u64>,
    focused_byte_source_reports: &BTreeMap<String, PathBuf>,
    memory_experiment_baseline_sources: &BTreeMap<PathBuf, PathBuf>,
    memory_experiment_pair_reports: &BTreeMap<(String, String), PathBuf>,
    latest_unlabeled_focused_byte_report: Option<&PathBuf>,
) -> Option<crate::focused::YuzuDiscoveryNextCaptureRecommendation> {
    recommend_next_yuzu_discovery_capture(
        focused_byte_labels,
        label_pairs,
        live_probe_summary,
        focused_byte_label_recency,
        focused_byte_source_reports,
        memory_experiment_baseline_sources,
        memory_experiment_pair_reports,
        latest_unlabeled_focused_byte_report,
        &PathBuf::from("memory-root"),
        &PathBuf::from("focused-root"),
        &PathBuf::from("live-root"),
        &PathBuf::from("state-root"),
    )
}

fn sample_state_candidate_region(
    base_address: u64,
    occurrence_count: usize,
    max_combined_score: f64,
    classification: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
        base_address,
        base_address_hex: format!("0x{base_address:X}"),
        end_address: base_address + 0x1000,
        end_address_hex: format!("0x{:X}", base_address + 0x1000),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        classifications: vec![classification.to_string()],
        occurrence_count,
        total_combined_score: max_combined_score * occurrence_count as f64,
        max_combined_score,
        top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
            offset: 0x10,
            offset_hex: "0x10".to_string(),
            address: base_address + 0x10,
            address_hex: format!("0x{:X}", base_address + 0x10),
            classifications: vec![classification.to_string()],
            occurrence_count,
            total_combined_score: max_combined_score * occurrence_count as f64,
            max_combined_score,
        }],
    }
}

fn sample_state_candidate_summary() -> YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 2,
        groups: vec![
            YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("training/report.json")],
                total_series_snapshot_count: 5,
                total_series_transition_count: 4,
                candidate_region_count: 1,
                top_regions: vec![sample_state_candidate_region(
                    0x1E3A4C3F000,
                    1,
                    0.735,
                    "live_counter",
                )],
            },
            YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "match_live".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("match/report.json")],
                total_series_snapshot_count: 5,
                total_series_transition_count: 4,
                candidate_region_count: 2,
                top_regions: vec![
                    sample_state_candidate_region(0x1615ED8F000, 1, 0.996, "live_counter"),
                    sample_state_candidate_region(0x1E3A4C3F000, 1, 0.999, "live_counter"),
                ],
            },
        ],
    }
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_missing_focused_byte_target_first() {
    let recommendation = recommend(
        &[YuzuDiscoveryLabelCount {
            label: "menu_idle_smoke".to_string(),
            focused_byte_experiment_count: 1,
        }],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 60)]),
        &default_source_reports(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_capture");
    assert_eq!(recommendation.baseline_label, "menu_idle_smoke");
    assert_eq!(recommendation.target_label, "training_idle");
    assert_eq!(
        recommendation.source_report_path,
        Some(PathBuf::from("source-report.json"))
    );
    assert!(recommendation.required_game_state.contains("training mode"));
    assert_eq!(recommendation.operator_steps.len(), 3);
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_live_probe_after_labels_exist() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 60), ("training_idle", 120)]),
        &refreshed_training_source_reports(),
        &BTreeMap::new(),
        &pair_reports(&[(("menu_idle_smoke", "training_idle"), "source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "live_probe_capture");
    assert_eq!(recommendation.target_label, "training_idle");
    assert!(recommendation.required_game_state.contains("capture pause"));
    assert_eq!(recommendation.operator_steps.len(), 3);
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_state_candidate_after_live_probe() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[YuzuDiscoveryLabelPairCount {
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            live_probe_experiment_count: 1,
            state_candidate_experiment_count: 0,
        }],
        &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
            root_directory: PathBuf::from("live-root"),
            group_count: 1,
            unlabeled_experiment_count: 0,
            groups: vec![YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("live/report.json")],
                earliest_captured_at_unix_ms: 10,
                latest_captured_at_unix_ms: 20,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 2,
                top_regions: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    differing_experiment_count: 1,
                    total_differing_offset_count: 1,
                    total_differing_byte_count: 2,
                    max_offset_differing_byte_count: 2,
                    top_offsets: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                        offset: 4,
                        offset_hex: "0x4".to_string(),
                        address: 0x1004,
                        address_hex: "0x1004".to_string(),
                        differing_experiment_count: 1,
                        total_differing_byte_count: 2,
                        max_differing_byte_count: 2,
                    }],
                }],
            }],
        },
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &refreshed_training_source_reports(),
        &BTreeMap::new(),
        &pair_reports(&[(("menu_idle_smoke", "training_idle"), "source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "state_candidate_capture");
    assert_eq!(recommendation.target_label, "training_idle");
    assert!(recommendation.required_game_state.contains("hold Ultimate"));
}

#[test]
fn recommend_next_yuzu_discovery_capture_retries_live_probe_when_pair_has_no_signal() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[YuzuDiscoveryLabelPairCount {
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            live_probe_experiment_count: 1,
            state_candidate_experiment_count: 0,
        }],
        &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
            root_directory: PathBuf::from("live-root"),
            group_count: 1,
            unlabeled_experiment_count: 0,
            groups: vec![YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("live/report.json")],
                earliest_captured_at_unix_ms: 10,
                latest_captured_at_unix_ms: 20,
                differing_regions: 0,
                total_differing_offset_count: 0,
                total_differing_byte_count: 0,
                top_regions: Vec::new(),
            }],
        },
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &refreshed_training_source_reports(),
        &BTreeMap::new(),
        &pair_reports(&[(("menu_idle_smoke", "training_idle"), "source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "live_probe_capture");
    assert!(recommendation.rationale.contains("usable live probe"));
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_match_after_training_pipeline_exists() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[YuzuDiscoveryLabelPairCount {
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            live_probe_experiment_count: 1,
            state_candidate_experiment_count: 1,
        }],
        &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
            root_directory: PathBuf::from("live-root"),
            group_count: 1,
            unlabeled_experiment_count: 0,
            groups: vec![YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("live/report.json")],
                earliest_captured_at_unix_ms: 10,
                latest_captured_at_unix_ms: 20,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 2,
                top_regions: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    differing_experiment_count: 1,
                    total_differing_offset_count: 1,
                    total_differing_byte_count: 2,
                    max_offset_differing_byte_count: 2,
                    top_offsets: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                        offset: 4,
                        offset_hex: "0x4".to_string(),
                        address: 0x1004,
                        address_hex: "0x1004".to_string(),
                        differing_experiment_count: 1,
                        total_differing_byte_count: 2,
                        max_differing_byte_count: 2,
                    }],
                }],
            }],
        },
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &freshest_training_source_reports(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_capture");
    assert_eq!(recommendation.target_label, "match_live");
    assert_eq!(
        recommendation.source_report_path,
        Some(PathBuf::from("training-source-report.json"))
    );
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_labeling_unlabeled_reports_before_new_capture() {
    let recommendation = recommend(
        &[],
        &[],
        &empty_live_probe_summary(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        Some(&PathBuf::from("focused-root/experiment/report.json")),
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_assignment");
    assert_eq!(recommendation.baseline_label, "menu_idle_smoke");
    assert_eq!(recommendation.target_label, "menu_idle_smoke");
}

#[test]
fn recommend_next_yuzu_discovery_capture_returns_none_without_discovery_context() {
    assert!(
        recommend(
            &[],
            &[],
            &empty_live_probe_summary(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
            None,
        )
        .is_none()
    );
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_memory_transition_when_live_probe_has_no_source_refresh() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &BTreeMap::from([
            (
                "menu_idle_smoke".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
            (
                "training_idle".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
        ]),
        &BTreeMap::new(),
        &BTreeMap::new(),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "memory_transition_capture");
    assert_eq!(
        recommendation.source_report_path,
        Some(PathBuf::from("old-source-report.json"))
    );
    assert!(recommendation.rationale.contains("target-side memory snapshot"));
    assert!(recommendation.required_game_state.contains("hold Ultimate"));
    assert_eq!(recommendation.operator_steps.len(), 2);
}

#[test]
fn recommend_next_yuzu_discovery_capture_uses_live_transition_when_no_baseline_source_exists() {
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &BTreeMap::new(),
        &BTreeMap::new(),
        &BTreeMap::new(),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "memory_transition_capture");
    assert_eq!(recommendation.source_report_path, None);
    assert!(recommendation.required_game_state.contains("capture pause"));
    assert_eq!(recommendation.operator_steps.len(), 3);
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_refreshing_baseline_label_from_full_new_source() {
    let latest_source = PathBuf::from("new-source-report.json");
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &BTreeMap::from([
            (
                "menu_idle_smoke".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
            (
                "training_idle".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
        ]),
        &BTreeMap::new(),
        &pair_reports(&[(("menu_idle_smoke", "training_idle"), "new-source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_capture");
    assert_eq!(recommendation.target_label, "menu_idle_smoke");
    assert_eq!(recommendation.source_report_path, Some(latest_source));
}

#[test]
fn recommend_next_yuzu_discovery_capture_skips_baseline_refresh_when_latest_memory_source_reused_it() {
    let latest_source = PathBuf::from("new-source-report.json");
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[],
        &empty_live_probe_summary(),
        &focused_label_recency(&[("menu_idle_smoke", 10), ("training_idle", 20)]),
        &BTreeMap::from([
            (
                "menu_idle_smoke".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
            (
                "training_idle".to_string(),
                PathBuf::from("old-source-report.json"),
            ),
        ]),
        &BTreeMap::from([(latest_source.clone(), PathBuf::from("old-source-report.json"))]),
        &pair_reports(&[(("menu_idle_smoke", "training_idle"), "new-source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_capture");
    assert_eq!(recommendation.target_label, "training_idle");
    assert_eq!(recommendation.source_report_path, Some(latest_source));
}

#[test]
fn recommend_next_yuzu_discovery_capture_prefers_match_target_refresh_from_pair_specific_source() {
    let latest_match_source = PathBuf::from("match-source-report.json");
    let recommendation = recommend(
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "match_live".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &[YuzuDiscoveryLabelPairCount {
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            live_probe_experiment_count: 1,
            state_candidate_experiment_count: 1,
        }],
        &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
            root_directory: PathBuf::from("live-root"),
            group_count: 1,
            unlabeled_experiment_count: 0,
            groups: vec![YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
                baseline_label: "menu_idle_smoke".to_string(),
                target_label: "training_idle".to_string(),
                experiment_count: 1,
                report_paths: vec![PathBuf::from("live/report.json")],
                earliest_captured_at_unix_ms: 10,
                latest_captured_at_unix_ms: 20,
                differing_regions: 1,
                total_differing_offset_count: 1,
                total_differing_byte_count: 2,
                top_regions: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    differing_experiment_count: 1,
                    total_differing_offset_count: 1,
                    total_differing_byte_count: 2,
                    max_offset_differing_byte_count: 2,
                    top_offsets: vec![YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                        offset: 4,
                        offset_hex: "0x4".to_string(),
                        address: 0x1004,
                        address_hex: "0x1004".to_string(),
                        differing_experiment_count: 1,
                        total_differing_byte_count: 2,
                        max_differing_byte_count: 2,
                    }],
                }],
            }],
        },
        &focused_label_recency(&[
            ("menu_idle_smoke", 10),
            ("training_idle", 20),
            ("match_live", 15),
        ]),
        &BTreeMap::from([
            (
                "menu_idle_smoke".to_string(),
                PathBuf::from("old-menu-source-report.json"),
            ),
            (
                "training_idle".to_string(),
                PathBuf::from("training-source-report.json"),
            ),
            (
                "match_live".to_string(),
                PathBuf::from("old-match-source-report.json"),
            ),
        ]),
        &BTreeMap::from([(
            latest_match_source.clone(),
            PathBuf::from("old-menu-source-report.json"),
        )]),
        &pair_reports(&[(("menu_idle_smoke", "match_live"), "match-source-report.json")]),
        None,
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "focused_byte_label_capture");
    assert_eq!(recommendation.target_label, "match_live");
    assert_eq!(recommendation.source_report_path, Some(latest_match_source));
}

#[test]
fn recommend_state_model_follow_up_capture_requests_training_active_after_default_pairs_complete() {
    let recommendation = recommend_state_model_follow_up_capture(
        "menu_idle_smoke",
        &[
            YuzuDiscoveryLabelCount {
                label: "menu_idle_smoke".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "training_idle".to_string(),
                focused_byte_experiment_count: 1,
            },
            YuzuDiscoveryLabelCount {
                label: "match_live".to_string(),
                focused_byte_experiment_count: 1,
            },
        ],
        &sample_state_candidate_summary(),
        Some(&PathBuf::from("latest-memory-report.json")),
        &PathBuf::from("memory-root"),
        &PathBuf::from("focused-root"),
        &PathBuf::from("live-root"),
        &PathBuf::from("state-root"),
    )
    .expect("recommendation");

    assert_eq!(recommendation.stage, "memory_transition_capture");
    assert_eq!(recommendation.baseline_label, "menu_idle_smoke");
    assert_eq!(recommendation.target_label, "training_active");
    assert_eq!(
        recommendation.source_report_path,
        Some(PathBuf::from("latest-memory-report.json"))
    );
    assert!(recommendation.rationale.contains("shared gameplay regions"));
    assert!(recommendation.required_game_state.contains("repeatable movement"));
    assert_eq!(recommendation.operator_steps.len(), 3);
    assert!(recommendation.operator_steps[0].contains("training mode"));
    assert!(recommendation.operator_steps[1].contains("repeatable active loop"));
}
