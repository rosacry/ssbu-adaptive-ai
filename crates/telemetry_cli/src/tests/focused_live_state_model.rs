use super::*;

fn sample_model_region(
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

fn sample_model_summary(
    target_label: &str,
    regions: Vec<YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
        baseline_label: "menu_idle".to_string(),
        target_label: target_label.to_string(),
        experiment_count: 1,
        report_paths: vec![PathBuf::from(format!("state-root/{target_label}/report.json"))],
        total_series_snapshot_count: 5,
        total_series_transition_count: 4,
        candidate_region_count: regions.len(),
        top_regions: regions,
    }
}

fn sample_model_region_with_offset(
    base_address: u64,
    occurrence_count: usize,
    max_combined_score: f64,
    classification: &str,
    offset: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
        top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
            offset,
            offset_hex: format!("0x{offset:X}"),
            address: base_address + offset as u64,
            address_hex: format!("0x{:X}", base_address + offset as u64),
            classifications: vec![classification.to_string()],
            occurrence_count,
            total_combined_score: max_combined_score * occurrence_count as f64,
            max_combined_score,
        }],
        ..sample_model_region(base_address, occurrence_count, max_combined_score, classification)
    }
}

#[test]
fn synthesize_state_model_splits_shared_and_match_bias_regions() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 2,
        groups: vec![
            sample_model_summary(
                "training_idle",
                vec![
                    sample_model_region(0x1000, 1, 0.72, "live_counter"),
                    sample_model_region(0x3000, 1, 0.61, "live_counter"),
                ],
            ),
            sample_model_summary(
                "match_live",
                vec![
                    sample_model_region(0x1000, 1, 0.79, "live_counter"),
                    sample_model_region(0x5000, 1, 0.95, "live_counter"),
                ],
            ),
        ],
    };

    let report = synthesize_yuzu_focused_region_byte_probe_state_model(
        &summary,
        "menu_idle",
        "training_idle",
        "match_live",
        4,
        8,
    )
    .expect("synthesize state model");

    assert_eq!(report.shared_gameplay_regions.len(), 1);
    assert_eq!(report.shared_gameplay_regions[0].base_address, 0x1000);
    assert_eq!(report.training_bias_regions.len(), 1);
    assert_eq!(report.training_bias_regions[0].base_address, 0x3000);
    assert_eq!(report.match_bias_regions.len(), 1);
    assert_eq!(report.match_bias_regions[0].base_address, 0x5000);
    assert_eq!(report.integration_watchlist.len(), 2);
    assert_eq!(report.integration_watchlist[0].role, "match_bias");
    assert_eq!(report.integration_watchlist[1].role, "shared_gameplay");
}

#[test]
fn synthesize_state_model_uses_score_gap_for_match_bias_when_shared_region_diverges() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 2,
        groups: vec![
            sample_model_summary(
                "training_idle",
                vec![sample_model_region(0x1000, 1, 0.40, "live_counter")],
            ),
            sample_model_summary(
                "match_live",
                vec![sample_model_region(0x1000, 3, 0.92, "transition_anchor")],
            ),
        ],
    };

    let report = synthesize_yuzu_focused_region_byte_probe_state_model(
        &summary,
        "menu_idle",
        "training_idle",
        "match_live",
        4,
        8,
    )
    .expect("synthesize state model");

    assert!(report.shared_gameplay_regions.is_empty());
    assert!(report.training_bias_regions.is_empty());
    assert_eq!(report.match_bias_regions.len(), 1);
    assert_eq!(report.match_bias_regions[0].base_address, 0x1000);
    assert_eq!(
        report.match_bias_regions[0].classifications,
        vec!["live_counter".to_string(), "transition_anchor".to_string()]
    );
}

#[test]
fn synthesize_state_model_match_bias_ignores_training_only_offsets() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 2,
        groups: vec![
            sample_model_summary(
                "training_idle",
                vec![sample_model_region_with_offset(
                    0x1000,
                    1,
                    0.40,
                    "live_counter",
                    0x10,
                )],
            ),
            sample_model_summary(
                "match_live",
                vec![sample_model_region_with_offset(
                    0x1000,
                    3,
                    0.92,
                    "transition_anchor",
                    0x20,
                )],
            ),
        ],
    };

    let report = synthesize_yuzu_focused_region_byte_probe_state_model(
        &summary,
        "menu_idle",
        "training_idle",
        "match_live",
        4,
        8,
    )
    .expect("synthesize state model");

    assert_eq!(report.match_bias_regions.len(), 1);
    assert_eq!(report.match_bias_regions[0].top_offsets.len(), 1);
    assert_eq!(report.match_bias_regions[0].top_offsets[0].offset, 0x20);
}
