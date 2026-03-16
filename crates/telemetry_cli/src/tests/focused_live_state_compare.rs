use super::*;

fn sample_state_candidate_label_pair_summary(
    baseline_label: &str,
    target_label: &str,
    occurrence_count: usize,
    max_combined_score: f64,
    classification: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_count: occurrence_count,
        report_paths: vec![PathBuf::from(format!(
            "{baseline_label}-{target_label}/report.json"
        ))],
        total_series_snapshot_count: 2 * occurrence_count,
        total_series_transition_count: occurrence_count,
        candidate_region_count: 1,
        top_regions: vec![YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            classifications: vec![classification.to_string()],
            occurrence_count,
            total_combined_score: max_combined_score * occurrence_count as f64,
            max_combined_score,
            top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                classifications: vec![classification.to_string()],
                occurrence_count,
                total_combined_score: max_combined_score * occurrence_count as f64,
                max_combined_score,
            }],
        }],
    }
}

#[test]
fn compare_state_candidate_label_pairs_reports_strengthened_region() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 2,
        groups: vec![
            sample_state_candidate_label_pair_summary(
                "menu_idle",
                "training_idle",
                1,
                0.7,
                "live_counter",
            ),
            sample_state_candidate_label_pair_summary(
                "menu_idle",
                "match_live",
                2,
                0.9,
                "transition_anchor",
            ),
        ],
    };

    let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
        &summary,
        "menu_idle",
        "training_idle",
        "menu_idle",
        "match_live",
    )
    .expect("compare candidate label pairs");

    assert_eq!(comparison.strengthened_regions.len(), 1);
    assert!(comparison.weakened_regions.is_empty());
    assert!(comparison.changed_regions.is_empty());
    assert_eq!(comparison.strengthened_regions[0].base_address, 0x1000);
    assert_eq!(comparison.strengthened_regions[0].occurrence_count_delta, 1);
    assert_eq!(comparison.strengthened_regions[0].max_combined_score_delta, 0.2);
    assert_eq!(
        comparison.strengthened_regions[0].offset_deltas[0].right_classifications,
        vec!["transition_anchor".to_string()]
    );
}

#[test]
fn compare_state_candidate_label_pairs_self_compare_is_empty() {
    let summary = YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: PathBuf::from("state-root"),
        group_count: 1,
        groups: vec![sample_state_candidate_label_pair_summary(
            "menu_idle",
            "training_idle",
            1,
            0.7,
            "live_counter",
        )],
    };

    let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
        &summary,
        "menu_idle",
        "training_idle",
        "menu_idle",
        "training_idle",
    )
    .expect("compare candidate label pairs");

    assert!(comparison.strengthened_regions.is_empty());
    assert!(comparison.weakened_regions.is_empty());
    assert!(comparison.changed_regions.is_empty());
    assert!(comparison.left_only_regions.is_empty());
    assert!(comparison.right_only_regions.is_empty());
}
