use super::*;

fn sample_state_candidate_region_delta(
    _comparison_category: &str,
    max_combined_score_delta: f64,
    classification: &str,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x2000,
        end_address_hex: "0x2000".to_string(),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        left_present: true,
        right_present: true,
        common_classifications: vec![classification.to_string()],
        left_classifications: vec![classification.to_string()],
        right_classifications: vec![classification.to_string()],
        left_occurrence_count: 1,
        right_occurrence_count: 2,
        occurrence_count_delta: 1,
        left_total_combined_score: 0.7,
        right_total_combined_score: 0.9,
        total_combined_score_delta: 0.2,
        left_max_combined_score: 0.7,
        right_max_combined_score: 0.7 + max_combined_score_delta,
        max_combined_score_delta,
        offset_deltas: vec![YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta {
            offset: 0x10,
            offset_hex: "0x10".to_string(),
            address: 0x1010,
            address_hex: "0x1010".to_string(),
            left_present: true,
            right_present: true,
            common_classifications: vec![classification.to_string()],
            left_classifications: vec![classification.to_string()],
            right_classifications: vec![classification.to_string()],
            left_occurrence_count: 1,
            right_occurrence_count: 2,
            occurrence_count_delta: 1,
            left_total_combined_score: 0.7,
            right_total_combined_score: 0.9,
            total_combined_score_delta: 0.2,
            left_max_combined_score: 0.7,
            right_max_combined_score: 0.7 + max_combined_score_delta,
            max_combined_score_delta,
        }],
    }
}

fn sample_state_candidate_summary(target_label: &str) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
        baseline_label: "menu_idle".to_string(),
        target_label: target_label.to_string(),
        experiment_count: 1,
        report_paths: vec![],
        total_series_snapshot_count: 2,
        total_series_transition_count: 1,
        candidate_region_count: 1,
        top_regions: vec![],
    }
}

#[test]
fn recommend_state_candidate_label_pair_discriminators_orders_by_score() {
    let comparison = YuzuFocusedRegionByteProbeStateCandidateLabelPairComparisonReport {
        root_directory: PathBuf::from("state-root"),
        left_summary: sample_state_candidate_summary("training_idle"),
        right_summary: sample_state_candidate_summary("match_live"),
        strengthened_regions: vec![sample_state_candidate_region_delta(
            "strengthened",
            0.25,
            "transition_anchor",
        )],
        weakened_regions: vec![],
        changed_regions: vec![YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
            base_address: 0x3000,
            base_address_hex: "0x3000".to_string(),
            end_address: 0x4000,
            end_address_hex: "0x4000".to_string(),
            ..sample_state_candidate_region_delta("changed", 0.15, "live_counter")
        }],
        left_only_regions: vec![],
        right_only_regions: vec![],
    };

    let report = recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
        &comparison,
        4,
        8,
    );

    assert_eq!(report.regions.len(), 2);
    assert_eq!(report.regions[0].comparison_category, "strengthened");
    assert_eq!(report.regions[0].base_address, 0x1000);
    assert_eq!(
        report.regions[0].top_offsets[0].classifications,
        vec!["transition_anchor".to_string()]
    );
    assert!(report.regions[0].score > report.regions[1].score);
}
