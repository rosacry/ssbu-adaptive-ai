use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::{format_address, intersect_sorted, union_sorted};

fn usize_delta(left: usize, right: usize) -> i64 {
    right as i64 - left as i64
}

fn build_offset_delta(
    base_address: u64,
    left: Option<&YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset>,
    right: Option<&YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset>,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta
{
    let offset = left
        .map(|offset| offset.offset)
        .or_else(|| right.map(|offset| offset.offset))
        .expect("offset delta requires left or right offset");
    let address = left
        .map(|offset| offset.address)
        .or_else(|| right.map(|offset| offset.address))
        .unwrap_or_else(|| base_address.saturating_add(offset as u64));

    let left_classifications = left
        .map(|offset| offset.classifications.clone())
        .unwrap_or_default();
    let right_classifications = right
        .map(|offset| offset.classifications.clone())
        .unwrap_or_default();
    let left_differing_experiment_count = left
        .map(|offset| offset.differing_experiment_count)
        .unwrap_or(0);
    let right_differing_experiment_count = right
        .map(|offset| offset.differing_experiment_count)
        .unwrap_or(0);
    let left_total_differing_byte_count = left
        .map(|offset| offset.total_differing_byte_count)
        .unwrap_or(0);
    let right_total_differing_byte_count = right
        .map(|offset| offset.total_differing_byte_count)
        .unwrap_or(0);
    let left_max_differing_byte_count = left
        .map(|offset| offset.max_differing_byte_count)
        .unwrap_or(0);
    let right_max_differing_byte_count = right
        .map(|offset| offset.max_differing_byte_count)
        .unwrap_or(0);

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta {
        offset,
        offset_hex: left
            .map(|offset| offset.offset_hex.clone())
            .or_else(|| right.map(|offset| offset.offset_hex.clone()))
            .unwrap_or_else(|| format!("0x{offset:X}")),
        address,
        address_hex: left
            .map(|offset| offset.address_hex.clone())
            .or_else(|| right.map(|offset| offset.address_hex.clone()))
            .unwrap_or_else(|| format_address(address)),
        left_present: left.is_some(),
        right_present: right.is_some(),
        common_classifications: intersect_sorted(&left_classifications, &right_classifications),
        left_classifications,
        right_classifications,
        left_differing_experiment_count,
        right_differing_experiment_count,
        differing_experiment_count_delta: usize_delta(
            left_differing_experiment_count,
            right_differing_experiment_count,
        ),
        left_total_differing_byte_count,
        right_total_differing_byte_count,
        total_differing_byte_count_delta: usize_delta(
            left_total_differing_byte_count,
            right_total_differing_byte_count,
        ),
        left_max_differing_byte_count,
        right_max_differing_byte_count,
        max_differing_byte_count_delta: usize_delta(
            left_max_differing_byte_count,
            right_max_differing_byte_count,
        ),
    }
}

fn offset_delta_changed(
    delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta,
) -> bool {
    delta.left_present != delta.right_present
        || delta.left_classifications != delta.right_classifications
        || delta.differing_experiment_count_delta != 0
        || delta.total_differing_byte_count_delta != 0
        || delta.max_differing_byte_count_delta != 0
}

fn build_region_delta(
    left: Option<&YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion>,
    right: Option<&YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion>,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta
{
    let base_address = left
        .map(|region| region.base_address)
        .or_else(|| right.map(|region| region.base_address))
        .expect("region delta requires left or right region");
    let end_address = left
        .map(|region| region.end_address)
        .or_else(|| right.map(|region| region.end_address))
        .expect("region delta requires left or right region");

    let left_classifications = left
        .map(|region| region.classifications.clone())
        .unwrap_or_default();
    let right_classifications = right
        .map(|region| region.classifications.clone())
        .unwrap_or_default();
    let left_comparison_categories = left
        .map(|region| region.comparison_categories.clone())
        .unwrap_or_default();
    let right_comparison_categories = right
        .map(|region| region.comparison_categories.clone())
        .unwrap_or_default();
    let left_differing_experiment_count = left
        .map(|region| region.differing_experiment_count)
        .unwrap_or(0);
    let right_differing_experiment_count = right
        .map(|region| region.differing_experiment_count)
        .unwrap_or(0);
    let left_total_differing_offset_count = left
        .map(|region| region.total_differing_offset_count)
        .unwrap_or(0);
    let right_total_differing_offset_count = right
        .map(|region| region.total_differing_offset_count)
        .unwrap_or(0);
    let left_total_differing_byte_count = left
        .map(|region| region.total_differing_byte_count)
        .unwrap_or(0);
    let right_total_differing_byte_count = right
        .map(|region| region.total_differing_byte_count)
        .unwrap_or(0);
    let left_max_offset_differing_byte_count = left
        .map(|region| region.max_offset_differing_byte_count)
        .unwrap_or(0);
    let right_max_offset_differing_byte_count = right
        .map(|region| region.max_offset_differing_byte_count)
        .unwrap_or(0);

    let left_offsets = left
        .map(|region| {
            region
                .top_offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    let right_offsets = right
        .map(|region| {
            region
                .top_offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    let offset_keys = left_offsets
        .keys()
        .chain(right_offsets.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut offset_deltas = offset_keys
        .into_iter()
        .map(|offset| {
            build_offset_delta(
                base_address,
                left_offsets.get(&offset).copied(),
                right_offsets.get(&offset).copied(),
            )
        })
        .filter(offset_delta_changed)
        .collect::<Vec<_>>();
    offset_deltas.sort_by(|left, right| {
        right
            .total_differing_byte_count_delta
            .abs()
            .cmp(&left.total_differing_byte_count_delta.abs())
            .then_with(|| {
                right
                    .max_differing_byte_count_delta
                    .abs()
                    .cmp(&left.max_differing_byte_count_delta.abs())
            })
            .then_with(|| {
                right
                    .differing_experiment_count_delta
                    .abs()
                    .cmp(&left.differing_experiment_count_delta.abs())
            })
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta {
        base_address,
        base_address_hex: left
            .map(|region| region.base_address_hex.clone())
            .or_else(|| right.map(|region| region.base_address_hex.clone()))
            .unwrap_or_else(|| format_address(base_address)),
        end_address,
        end_address_hex: left
            .map(|region| region.end_address_hex.clone())
            .or_else(|| right.map(|region| region.end_address_hex.clone()))
            .unwrap_or_else(|| format_address(end_address)),
        signatures: union_sorted(
            left.map(|region| region.signatures.as_slice()).unwrap_or(&[]),
            right.map(|region| region.signatures.as_slice()).unwrap_or(&[]),
        ),
        selection_reason: left
            .map(|region| region.selection_reason.clone())
            .filter(|reason| reason != "unknown")
            .or_else(|| {
                right
                    .map(|region| region.selection_reason.clone())
                    .filter(|reason| reason != "unknown")
            })
            .unwrap_or_else(|| "unknown".to_string()),
        left_present: left.is_some(),
        right_present: right.is_some(),
        left_comparison_category: left.map(|region| region.comparison_category.clone()),
        right_comparison_category: right.map(|region| region.comparison_category.clone()),
        common_classifications: intersect_sorted(&left_classifications, &right_classifications),
        left_classifications,
        right_classifications,
        common_comparison_categories: intersect_sorted(
            &left_comparison_categories,
            &right_comparison_categories,
        ),
        left_comparison_categories,
        right_comparison_categories,
        left_differing_experiment_count,
        right_differing_experiment_count,
        differing_experiment_count_delta: usize_delta(
            left_differing_experiment_count,
            right_differing_experiment_count,
        ),
        left_total_differing_offset_count,
        right_total_differing_offset_count,
        total_differing_offset_count_delta: usize_delta(
            left_total_differing_offset_count,
            right_total_differing_offset_count,
        ),
        left_total_differing_byte_count,
        right_total_differing_byte_count,
        total_differing_byte_count_delta: usize_delta(
            left_total_differing_byte_count,
            right_total_differing_byte_count,
        ),
        left_max_offset_differing_byte_count,
        right_max_offset_differing_byte_count,
        max_offset_differing_byte_count_delta: usize_delta(
            left_max_offset_differing_byte_count,
            right_max_offset_differing_byte_count,
        ),
        offset_deltas,
    }
}

fn region_delta_changed(
    delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta,
) -> bool {
    delta.left_present != delta.right_present
        || delta.left_comparison_category != delta.right_comparison_category
        || delta.left_classifications != delta.right_classifications
        || delta.left_comparison_categories != delta.right_comparison_categories
        || delta.differing_experiment_count_delta != 0
        || delta.total_differing_offset_count_delta != 0
        || delta.total_differing_byte_count_delta != 0
        || delta.max_offset_differing_byte_count_delta != 0
        || !delta.offset_deltas.is_empty()
}

pub(crate) fn compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
    summary: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary,
    left_left_left_baseline_label: &str,
    left_left_left_target_label: &str,
    left_left_right_baseline_label: &str,
    left_left_right_target_label: &str,
    left_right_left_baseline_label: &str,
    left_right_left_target_label: &str,
    left_right_right_baseline_label: &str,
    left_right_right_target_label: &str,
    right_left_left_baseline_label: &str,
    right_left_left_target_label: &str,
    right_left_right_baseline_label: &str,
    right_left_right_target_label: &str,
    right_right_left_baseline_label: &str,
    right_right_left_target_label: &str,
    right_right_right_baseline_label: &str,
    right_right_right_target_label: &str,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport, String>
{
    let left_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.left_summary.left_summary.baseline_label == left_left_left_baseline_label
                && group.left_summary.left_summary.target_label == left_left_left_target_label
                && group.left_summary.right_summary.baseline_label
                    == left_left_right_baseline_label
                && group.left_summary.right_summary.target_label == left_left_right_target_label
                && group.right_summary.left_summary.baseline_label
                    == left_right_left_baseline_label
                && group.right_summary.left_summary.target_label == left_right_left_target_label
                && group.right_summary.right_summary.baseline_label
                    == left_right_right_baseline_label
                && group.right_summary.right_summary.target_label == left_right_right_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state candidate discriminator experiment label-pair experiment group found for (({left_left_left_baseline_label} -> {left_left_left_target_label}) vs ({left_left_right_baseline_label} -> {left_left_right_target_label})) vs (({left_right_left_baseline_label} -> {left_right_left_target_label}) vs ({left_right_right_baseline_label} -> {left_right_right_target_label}))"
            )
        })?;
    let right_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.left_summary.left_summary.baseline_label == right_left_left_baseline_label
                && group.left_summary.left_summary.target_label == right_left_left_target_label
                && group.left_summary.right_summary.baseline_label
                    == right_left_right_baseline_label
                && group.left_summary.right_summary.target_label == right_left_right_target_label
                && group.right_summary.left_summary.baseline_label
                    == right_right_left_baseline_label
                && group.right_summary.left_summary.target_label == right_right_left_target_label
                && group.right_summary.right_summary.baseline_label
                    == right_right_right_baseline_label
                && group.right_summary.right_summary.target_label == right_right_right_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state candidate discriminator experiment label-pair experiment group found for (({right_left_left_baseline_label} -> {right_left_left_target_label}) vs ({right_left_right_baseline_label} -> {right_left_right_target_label})) vs (({right_right_left_baseline_label} -> {right_right_left_target_label}) vs ({right_right_right_baseline_label} -> {right_right_right_target_label}))"
            )
        })?;

    let left_regions = left_summary
        .top_discriminator_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right_summary
        .top_discriminator_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let region_keys = left_regions
        .keys()
        .chain(right_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut strengthened_regions = Vec::new();
    let mut weakened_regions = Vec::new();
    let mut changed_regions = Vec::new();
    let mut left_only_regions = Vec::new();
    let mut right_only_regions = Vec::new();

    for key in region_keys {
        let delta = build_region_delta(
            left_regions.get(&key).copied(),
            right_regions.get(&key).copied(),
        );
        if !region_delta_changed(&delta) {
            continue;
        }

        match (delta.left_present, delta.right_present) {
            (true, false) => left_only_regions.push(delta),
            (false, true) => right_only_regions.push(delta),
            (true, true) if delta.total_differing_byte_count_delta > 0 => {
                strengthened_regions.push(delta)
            }
            (true, true) if delta.total_differing_byte_count_delta < 0 => {
                weakened_regions.push(delta)
            }
            (true, true) => changed_regions.push(delta),
            (false, false) => {}
        }
    }

    let sort_shared = |regions: &mut Vec<
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta,
    >| {
        regions.sort_by(|left, right| {
            right
                .total_differing_byte_count_delta
                .abs()
                .cmp(&left.total_differing_byte_count_delta.abs())
                .then_with(|| {
                    right
                        .max_offset_differing_byte_count_delta
                        .abs()
                        .cmp(&left.max_offset_differing_byte_count_delta.abs())
                })
                .then_with(|| {
                    right
                        .right_total_differing_byte_count
                        .cmp(&left.right_total_differing_byte_count)
                })
                .then_with(|| left.base_address.cmp(&right.base_address))
        });
    };
    sort_shared(&mut strengthened_regions);
    sort_shared(&mut weakened_regions);
    sort_shared(&mut changed_regions);
    left_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));
    right_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));

    Ok(
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport {
            root_directory: summary.root_directory.clone(),
            left_summary,
            right_summary,
            strengthened_regions,
            weakened_regions,
            changed_regions,
            left_only_regions,
            right_only_regions,
        },
    )
}
