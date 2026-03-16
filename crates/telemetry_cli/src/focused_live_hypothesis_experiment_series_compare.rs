use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::union_sorted;

fn build_offset_delta(
    left: Option<&YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility>,
    right: Option<&YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility>,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetDelta {
    let offset = left
        .map(|offset| offset.offset)
        .or_else(|| right.map(|offset| offset.offset))
        .expect("offset delta requires left or right offset");
    let address = left
        .map(|offset| offset.address)
        .or_else(|| right.map(|offset| offset.address))
        .expect("offset delta requires left or right address");

    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetDelta {
        offset,
        offset_hex: left
            .map(|offset| offset.offset_hex.clone())
            .or_else(|| right.map(|offset| offset.offset_hex.clone()))
            .unwrap_or_else(|| format!("0x{offset:X}")),
        address,
        address_hex: left
            .map(|offset| offset.address_hex.clone())
            .or_else(|| right.map(|offset| offset.address_hex.clone()))
            .unwrap_or_else(|| format!("0x{address:X}")),
        state_classifications: union_sorted(
            left.map(|offset| offset.state_classifications.as_slice())
                .unwrap_or(&[]),
            right
                .map(|offset| offset.state_classifications.as_slice())
                .unwrap_or(&[]),
        ),
        scalar_kinds: union_sorted(
            left.map(|offset| offset.scalar_kinds.as_slice()).unwrap_or(&[]),
            right.map(|offset| offset.scalar_kinds.as_slice()).unwrap_or(&[]),
        ),
        field_kinds: union_sorted(
            left.map(|offset| offset.field_kinds.as_slice()).unwrap_or(&[]),
            right.map(|offset| offset.field_kinds.as_slice()).unwrap_or(&[]),
        ),
        score: left
            .map(|offset| offset.score)
            .unwrap_or(0)
            .max(right.map(|offset| offset.score).unwrap_or(0)),
        left_changed_transition_count: left
            .map(|offset| offset.changed_transition_count)
            .unwrap_or(0),
        right_changed_transition_count: right
            .map(|offset| offset.changed_transition_count)
            .unwrap_or(0),
        left_total_differing_byte_count: left
            .map(|offset| offset.total_differing_byte_count)
            .unwrap_or(0),
        right_total_differing_byte_count: right
            .map(|offset| offset.total_differing_byte_count)
            .unwrap_or(0),
        left_max_differing_byte_count: left
            .map(|offset| offset.max_differing_byte_count)
            .unwrap_or(0),
        right_max_differing_byte_count: right
            .map(|offset| offset.max_differing_byte_count)
            .unwrap_or(0),
        observed_preview_hex: union_sorted(
            left.map(|offset| offset.observed_preview_hex.as_slice())
                .unwrap_or(&[]),
            right
                .map(|offset| offset.observed_preview_hex.as_slice())
                .unwrap_or(&[]),
        ),
    }
}

fn build_region_delta(
    left: Option<&YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility>,
    right: Option<&YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility>,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta {
    let base_address = left
        .map(|region| region.base_address)
        .or_else(|| right.map(|region| region.base_address))
        .expect("region delta requires left or right region");
    let end_address = left
        .map(|region| region.end_address)
        .or_else(|| right.map(|region| region.end_address))
        .expect("region delta requires left or right region");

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
    let keys = left_offsets
        .keys()
        .chain(right_offsets.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let mut offset_deltas = keys
        .into_iter()
        .map(|key| build_offset_delta(left_offsets.get(&key).copied(), right_offsets.get(&key).copied()))
        .collect::<Vec<_>>();
    offset_deltas.sort_by(|left, right| {
        let left_intensity = left
            .left_total_differing_byte_count
            .max(left.right_total_differing_byte_count);
        let right_intensity = right
            .left_total_differing_byte_count
            .max(right.right_total_differing_byte_count);
        right_intensity
            .cmp(&left_intensity)
            .then_with(|| right.score.cmp(&left.score))
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta {
        comparison_category: left
            .map(|region| region.comparison_category.clone())
            .or_else(|| right.map(|region| region.comparison_category.clone()))
            .unwrap_or_else(|| "unknown".to_string()),
        base_address,
        base_address_hex: left
            .map(|region| region.base_address_hex.clone())
            .or_else(|| right.map(|region| region.base_address_hex.clone()))
            .unwrap_or_else(|| format!("0x{base_address:X}")),
        end_address,
        end_address_hex: left
            .map(|region| region.end_address_hex.clone())
            .or_else(|| right.map(|region| region.end_address_hex.clone()))
            .unwrap_or_else(|| format!("0x{end_address:X}")),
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
        region_classifications: union_sorted(
            left.map(|region| region.region_classifications.as_slice())
                .unwrap_or(&[]),
            right
                .map(|region| region.region_classifications.as_slice())
                .unwrap_or(&[]),
        ),
        field_kinds: union_sorted(
            left.map(|region| region.field_kinds.as_slice()).unwrap_or(&[]),
            right.map(|region| region.field_kinds.as_slice()).unwrap_or(&[]),
        ),
        categories: union_sorted(
            left.map(|region| region.categories.as_slice()).unwrap_or(&[]),
            right.map(|region| region.categories.as_slice()).unwrap_or(&[]),
        ),
        score: left
            .map(|region| region.score)
            .unwrap_or(0)
            .max(right.map(|region| region.score).unwrap_or(0)),
        left_snapshot_presence_count: left
            .map(|region| region.snapshot_presence_count)
            .unwrap_or(0),
        right_snapshot_presence_count: right
            .map(|region| region.snapshot_presence_count)
            .unwrap_or(0),
        left_transition_count: left.map(|region| region.transition_count).unwrap_or(0),
        right_transition_count: right.map(|region| region.transition_count).unwrap_or(0),
        left_changed_transition_count: left
            .map(|region| region.changed_transition_count)
            .unwrap_or(0),
        right_changed_transition_count: right
            .map(|region| region.changed_transition_count)
            .unwrap_or(0),
        left_total_differing_offset_count: left
            .map(|region| region.total_differing_offset_count)
            .unwrap_or(0),
        right_total_differing_offset_count: right
            .map(|region| region.total_differing_offset_count)
            .unwrap_or(0),
        left_total_differing_byte_count: left
            .map(|region| region.total_differing_byte_count)
            .unwrap_or(0),
        right_total_differing_byte_count: right
            .map(|region| region.total_differing_byte_count)
            .unwrap_or(0),
        left_max_offset_differing_byte_count: left
            .map(|region| region.max_offset_differing_byte_count)
            .unwrap_or(0),
        right_max_offset_differing_byte_count: right
            .map(|region| region.max_offset_differing_byte_count)
            .unwrap_or(0),
        offset_deltas,
    }
}

pub(crate) fn compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
    left: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary,
    right: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary,
) -> YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport {
    let left_regions = left
        .region_volatility
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right
        .region_volatility
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let keys = left_regions
        .keys()
        .chain(right_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut increased_volatility_regions = Vec::new();
    let mut decreased_volatility_regions = Vec::new();
    let mut changed_regions = Vec::new();
    let mut left_only_regions = Vec::new();
    let mut right_only_regions = Vec::new();

    for key in keys {
        let left_region = left_regions.get(&key).copied();
        let right_region = right_regions.get(&key).copied();
        let delta = build_region_delta(left_region, right_region);

        match (left_region, right_region) {
            (Some(_), None) => left_only_regions.push(delta),
            (None, Some(_)) => right_only_regions.push(delta),
            (Some(left_region), Some(right_region)) => {
                match right_region
                    .changed_transition_count
                    .cmp(&left_region.changed_transition_count)
                {
                    std::cmp::Ordering::Greater => increased_volatility_regions.push(delta),
                    std::cmp::Ordering::Less => decreased_volatility_regions.push(delta),
                    std::cmp::Ordering::Equal => {
                        if right_region.total_differing_byte_count
                            != left_region.total_differing_byte_count
                            || right_region.total_differing_offset_count
                                != left_region.total_differing_offset_count
                            || right_region.score != left_region.score
                        {
                            changed_regions.push(delta);
                        }
                    }
                }
            }
            (None, None) => {}
        }
    }

    let sort_regions =
        |regions: &mut Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>| {
            regions.sort_by(|left, right| {
                right
                    .right_changed_transition_count
                    .cmp(&left.right_changed_transition_count)
                    .then_with(|| {
                        right
                            .right_total_differing_byte_count
                            .cmp(&left.right_total_differing_byte_count)
                    })
                    .then_with(|| right.score.cmp(&left.score))
                    .then_with(|| left.base_address.cmp(&right.base_address))
            });
        };
    sort_regions(&mut increased_volatility_regions);
    sort_regions(&mut decreased_volatility_regions);
    sort_regions(&mut changed_regions);
    left_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));
    right_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));

    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport {
        left_directory: left.directory.clone(),
        right_directory: right.directory.clone(),
        left_snapshot_count: left.snapshot_count,
        right_snapshot_count: right.snapshot_count,
        increased_volatility_regions,
        decreased_volatility_regions,
        changed_regions,
        left_only_regions,
        right_only_regions,
    }
}
