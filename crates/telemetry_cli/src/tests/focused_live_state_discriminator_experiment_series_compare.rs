use std::path::PathBuf;

use super::*;

fn sample_region(
    changed_transition_count: usize,
    differing_byte_count: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionVolatility {
    YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionVolatility {
        comparison_category: "strengthened".to_string(),
        base_address: 0x1000,
        base_address_hex: "0x1000".to_string(),
        end_address: 0x2000,
        end_address_hex: "0x2000".to_string(),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        classifications: vec!["live_counter".to_string()],
        comparison_categories: vec!["increased_volatility".to_string()],
        score: 42,
        snapshot_presence_count: 2,
        transition_count: 1,
        changed_transition_count,
        unchanged_transition_count: 1usize.saturating_sub(changed_transition_count.min(1)),
        total_differing_offset_count: usize::from(differing_byte_count > 0),
        total_differing_byte_count: differing_byte_count,
        max_offset_differing_byte_count: differing_byte_count,
        top_offsets: vec![YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetVolatility {
            offset: 0x10,
            offset_hex: "0x10".to_string(),
            address: 0x1010,
            address_hex: "0x1010".to_string(),
            classifications: vec!["live_counter".to_string()],
            score: 42,
            changed_transition_count,
            total_differing_byte_count: differing_byte_count,
            max_differing_byte_count: differing_byte_count,
            observed_preview_hex: vec!["01 00".to_string(), "02 00".to_string()],
        }],
    }
}

#[test]
fn compare_state_candidate_discriminator_experiment_series_reports_increased_volatility() {
    let left =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary {
            directory: PathBuf::from("left-series"),
            snapshot_count: 2,
            earliest_captured_at_unix_ms: Some(10),
            latest_captured_at_unix_ms: Some(20),
            region_volatility: vec![sample_region(0, 0)],
        };
    let right =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary {
            directory: PathBuf::from("right-series"),
            snapshot_count: 2,
            earliest_captured_at_unix_ms: Some(30),
            latest_captured_at_unix_ms: Some(40),
            region_volatility: vec![sample_region(1, 1)],
        };

    let comparison =
        compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
            &left, &right,
        );

    assert_eq!(comparison.increased_volatility_regions.len(), 1);
    assert!(comparison.decreased_volatility_regions.is_empty());
    assert_eq!(
        comparison.increased_volatility_regions[0]
            .offset_deltas[0]
            .right_total_differing_byte_count,
        1
    );
    assert_eq!(
        comparison.increased_volatility_regions[0].comparison_categories,
        vec!["increased_volatility".to_string()]
    );
}
