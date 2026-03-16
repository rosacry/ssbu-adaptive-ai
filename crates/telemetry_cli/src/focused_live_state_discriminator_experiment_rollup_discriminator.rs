use super::types::*;
use crate::util::union_sorted;

fn score_offset(
    delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta,
) -> i64 {
    delta.total_differing_byte_count_delta.abs() * 8
        + delta.max_differing_byte_count_delta.abs() * 4
        + delta.differing_experiment_count_delta.abs() * 2
        + i64::from(delta.left_present != delta.right_present)
}

fn score_region(
    delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta,
) -> i64 {
    delta.total_differing_byte_count_delta.abs() * 8
        + delta.max_offset_differing_byte_count_delta.abs() * 4
        + delta.total_differing_offset_count_delta.abs() * 2
        + delta.differing_experiment_count_delta.abs() * 2
        + i64::from(delta.left_present != delta.right_present)
        + i64::from(delta.left_comparison_category != delta.right_comparison_category)
}

fn category_regions<'a>(
    category: &'static str,
    regions: &'a [YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta],
) -> impl Iterator<
    Item = (
        &'static str,
        &'a YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta,
    ),
> + 'a {
    regions.iter().map(move |region| (category, region))
}

pub(crate) fn recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
    comparison: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport
{
    let mut regions = category_regions("strengthened", &comparison.strengthened_regions)
        .chain(category_regions("weakened", &comparison.weakened_regions))
        .chain(category_regions("changed", &comparison.changed_regions))
        .chain(category_regions("left_only", &comparison.left_only_regions))
        .chain(category_regions("right_only", &comparison.right_only_regions))
        .map(|(comparison_category, region)| {
            let mut top_offsets = region
                .offset_deltas
                .iter()
                .map(|offset| {
                    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorOffset {
                        offset: offset.offset,
                        offset_hex: offset.offset_hex.clone(),
                        address: offset.address,
                        address_hex: offset.address_hex.clone(),
                        classifications: union_sorted(
                            &offset.left_classifications,
                            &offset.right_classifications,
                        ),
                        score: score_offset(offset),
                        differing_experiment_count_delta: offset.differing_experiment_count_delta,
                        total_differing_byte_count_delta: offset.total_differing_byte_count_delta,
                        max_differing_byte_count_delta: offset.max_differing_byte_count_delta,
                    }
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .score
                    .cmp(&left.score)
                    .then_with(|| {
                        right
                            .total_differing_byte_count_delta
                            .abs()
                            .cmp(&left.total_differing_byte_count_delta.abs())
                    })
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            top_offsets.truncate(top_offsets_per_region);

            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorRegion {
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
                comparison_categories: union_sorted(
                    &region.left_comparison_categories,
                    &region.right_comparison_categories,
                ),
                score: score_region(region),
                differing_experiment_count_delta: region.differing_experiment_count_delta,
                total_differing_offset_count_delta: region.total_differing_offset_count_delta,
                total_differing_byte_count_delta: region.total_differing_byte_count_delta,
                max_offset_differing_byte_count_delta: region
                    .max_offset_differing_byte_count_delta,
                top_offsets,
            }
        })
        .collect::<Vec<_>>();

    regions.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| {
                right
                    .total_differing_byte_count_delta
                    .abs()
                    .cmp(&left.total_differing_byte_count_delta.abs())
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    regions.truncate(top_regions);

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport {
        root_directory: comparison.root_directory.clone(),
        left_summary: comparison.left_summary.clone(),
        right_summary: comparison.right_summary.clone(),
        top_regions,
        top_offsets_per_region,
        regions,
    }
}
