use super::*;

fn sample_hypothesis_label_pair_summary(
    baseline_label: &str,
    target_label: &str,
    confidence: f64,
    scalar_kind: &str,
) -> YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary {
    YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary {
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_count: 1,
        report_paths: vec![PathBuf::from(format!(
            "{baseline_label}-{target_label}/report.json"
        ))],
        total_series_snapshot_count: 2,
        total_series_transition_count: 1,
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
            occurrence_count: 1,
            total_confidence: confidence,
            max_confidence: confidence,
            top_offsets: vec![YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                state_classifications: vec!["live_counter".to_string()],
                scalar_kinds: vec![scalar_kind.to_string()],
                field_kinds: vec!["enum".to_string()],
                occurrence_count: 1,
                total_confidence: confidence,
                max_confidence: confidence,
                total_candidate_score: confidence - 0.1,
                max_candidate_score: confidence - 0.1,
                total_scalar_score: confidence - 0.2,
                max_scalar_score: confidence - 0.2,
            }],
        }],
    }
}

#[test]
fn compare_state_hypothesis_label_pairs_reports_strengthened_region() {
    let summary = YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
        root_directory: PathBuf::from("hypothesis-root"),
        group_count: 2,
        top_regions: 4,
        top_offsets_per_region: 8,
        top_interpretations_per_offset: 3,
        groups: vec![
            sample_hypothesis_label_pair_summary(
                "menu_idle",
                "menu_idle",
                0.7,
                "u8_small_enum",
            ),
            sample_hypothesis_label_pair_summary(
                "menu_idle",
                "training_idle",
                0.9,
                "u16_small_enum",
            ),
        ],
    };

    let comparison = compare_yuzu_focused_region_byte_probe_state_hypothesis_label_pairs(
        &summary,
        "menu_idle",
        "menu_idle",
        "menu_idle",
        "training_idle",
    )
    .expect("compare label pairs");

    assert_eq!(comparison.strengthened_regions.len(), 1);
    assert!(comparison.weakened_regions.is_empty());
    assert!(comparison.changed_regions.is_empty());
    assert_eq!(comparison.strengthened_regions[0].base_address, 0x1000);
    assert_eq!(comparison.strengthened_regions[0].confidence_delta, 0.2);
    assert_eq!(
        comparison.strengthened_regions[0].offset_deltas[0].common_field_kinds,
        vec!["enum".to_string()]
    );
    assert_eq!(
        comparison.strengthened_regions[0].offset_deltas[0].right_scalar_kinds,
        vec!["u16_small_enum".to_string()]
    );
}
