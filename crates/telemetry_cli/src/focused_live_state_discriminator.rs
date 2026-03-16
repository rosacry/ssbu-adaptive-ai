use super::types::*;
use crate::util::union_sorted;

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn score_offset(delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta) -> f64 {
    round3(
        delta.max_combined_score_delta.abs() * 0.6
            + delta.total_combined_score_delta.abs() * 0.3
            + delta.occurrence_count_delta.abs() as f64 * 0.1
            + if delta.left_present != delta.right_present { 0.05 } else { 0.0 },
    )
}

fn score_region(delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta) -> f64 {
    round3(
        delta.max_combined_score_delta.abs() * 0.6
            + delta.total_combined_score_delta.abs() * 0.25
            + delta.occurrence_count_delta.abs() as f64 * 0.1
            + delta.offset_deltas.len() as f64 * 0.05
            + if delta.left_present != delta.right_present { 0.05 } else { 0.0 },
    )
}

fn category_regions<'a>(
    category: &'static str,
    regions: &'a [YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta],
) -> impl Iterator<Item = (&'static str, &'a YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta)> + 'a
{
    regions.iter().map(move |region| (category, region))
}

pub(crate) fn recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
    comparison: &YuzuFocusedRegionByteProbeStateCandidateLabelPairComparisonReport,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorReport {
    let mut regions = category_regions("strengthened", &comparison.strengthened_regions)
        .chain(category_regions("weakened", &comparison.weakened_regions))
        .chain(category_regions("changed", &comparison.changed_regions))
        .chain(category_regions("left_only", &comparison.left_only_regions))
        .chain(category_regions("right_only", &comparison.right_only_regions))
        .map(|(comparison_category, region)| {
            let mut top_offsets = region
                .offset_deltas
                .iter()
                .map(|offset| YuzuFocusedRegionByteProbeStateCandidateDiscriminatorOffset {
                    offset: offset.offset,
                    offset_hex: offset.offset_hex.clone(),
                    address: offset.address,
                    address_hex: offset.address_hex.clone(),
                    classifications: union_sorted(
                        &offset.left_classifications,
                        &offset.right_classifications,
                    ),
                    score: score_offset(offset),
                    occurrence_count_delta: offset.occurrence_count_delta,
                    total_combined_score_delta: offset.total_combined_score_delta,
                    max_combined_score_delta: offset.max_combined_score_delta,
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .score
                    .total_cmp(&left.score)
                    .then_with(|| {
                        right
                            .max_combined_score_delta
                            .abs()
                            .total_cmp(&left.max_combined_score_delta.abs())
                    })
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            top_offsets.truncate(top_offsets_per_region);

            YuzuFocusedRegionByteProbeStateCandidateDiscriminatorRegion {
                comparison_category: comparison_category.to_string(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                classifications: union_sorted(
                    &region.left_classifications,
                    &region.right_classifications,
                ),
                score: score_region(region),
                occurrence_count_delta: region.occurrence_count_delta,
                total_combined_score_delta: region.total_combined_score_delta,
                max_combined_score_delta: region.max_combined_score_delta,
                top_offsets,
            }
        })
        .collect::<Vec<_>>();

    regions.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| {
                right
                    .max_combined_score_delta
                    .abs()
                    .total_cmp(&left.max_combined_score_delta.abs())
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    regions.truncate(top_regions);

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorReport {
        root_directory: comparison.root_directory.clone(),
        left_summary: comparison.left_summary.clone(),
        right_summary: comparison.right_summary.clone(),
        top_regions,
        top_offsets_per_region,
        regions,
    }
}
