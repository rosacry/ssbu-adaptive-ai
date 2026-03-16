use super::*;

fn sample_discriminator_series_summary(
    directory: &str,
    changed_transition_count: usize,
    total_differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
        directory: PathBuf::from(directory),
        snapshot_count: 2,
        earliest_captured_at_unix_ms: Some(10),
        latest_captured_at_unix_ms: Some(20),
        region_volatility: vec![
            YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility {
                comparison_category: "strengthened".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                region_classifications: vec!["live_counter".to_string()],
                field_kinds: vec!["enum".to_string()],
                categories: vec!["increased_volatility".to_string()],
                score: 42,
                snapshot_presence_count: 2,
                transition_count: 1,
                changed_transition_count,
                unchanged_transition_count: 1usize.saturating_sub(changed_transition_count.min(1)),
                total_differing_offset_count: changed_transition_count,
                total_differing_byte_count,
                max_offset_differing_byte_count: total_differing_byte_count,
                top_offsets: vec![
                    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x1010,
                        address_hex: "0x1010".to_string(),
                        state_classifications: vec!["live_counter".to_string()],
                        scalar_kinds: vec!["u16_small_enum".to_string()],
                        field_kinds: vec!["enum".to_string()],
                        score: 42,
                        changed_transition_count,
                        total_differing_byte_count,
                        max_differing_byte_count: total_differing_byte_count,
                        observed_preview_hex: vec!["00 00".to_string(), "01 00".to_string()],
                    },
                ],
            },
        ],
    }
}

#[test]
fn compare_hypothesis_experiment_discriminator_series_reports_increased_region() {
    let left = sample_discriminator_series_summary("left-series", 0, 0);
    let right = sample_discriminator_series_summary("right-series", 1, 2);

    let comparison =
        compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
            &left,
            &right,
        );

    assert_eq!(comparison.increased_volatility_regions.len(), 1);
    assert!(comparison.decreased_volatility_regions.is_empty());
    assert!(comparison.changed_regions.is_empty());
    assert_eq!(comparison.increased_volatility_regions[0].base_address, 0x1000);
    assert_eq!(
        comparison.increased_volatility_regions[0].right_total_differing_byte_count,
        2
    );
    assert_eq!(
        comparison.increased_volatility_regions[0].offset_deltas[0].field_kinds,
        vec!["enum".to_string()]
    );
}
