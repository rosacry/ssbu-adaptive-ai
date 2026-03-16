use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::{format_address, intersect_sorted, union_sorted};

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn build_hypothesis_offset_delta(
    base_address: u64,
    left: Option<&YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset>,
    right: Option<&YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset>,
) -> YuzuFocusedRegionByteProbeStateHypothesisOffsetDelta {
    let offset = left
        .map(|offset| offset.offset)
        .or_else(|| right.map(|offset| offset.offset))
        .expect("offset delta requires left or right offset");
    let address = left
        .map(|offset| offset.address)
        .or_else(|| right.map(|offset| offset.address))
        .unwrap_or_else(|| base_address.saturating_add(offset as u64));

    let left_state_classifications = left
        .map(|offset| offset.state_classifications.clone())
        .unwrap_or_default();
    let right_state_classifications = right
        .map(|offset| offset.state_classifications.clone())
        .unwrap_or_default();
    let left_scalar_kinds = left
        .map(|offset| offset.scalar_kinds.clone())
        .unwrap_or_default();
    let right_scalar_kinds = right
        .map(|offset| offset.scalar_kinds.clone())
        .unwrap_or_default();
    let left_field_kinds = left
        .map(|offset| offset.field_kinds.clone())
        .unwrap_or_default();
    let right_field_kinds = right
        .map(|offset| offset.field_kinds.clone())
        .unwrap_or_default();
    let left_max_confidence = left.map(|offset| offset.max_confidence).unwrap_or(0.0);
    let right_max_confidence = right.map(|offset| offset.max_confidence).unwrap_or(0.0);

    YuzuFocusedRegionByteProbeStateHypothesisOffsetDelta {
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
        common_state_classifications: intersect_sorted(
            &left_state_classifications,
            &right_state_classifications,
        ),
        left_state_classifications,
        right_state_classifications,
        common_scalar_kinds: intersect_sorted(&left_scalar_kinds, &right_scalar_kinds),
        left_scalar_kinds,
        right_scalar_kinds,
        common_field_kinds: intersect_sorted(&left_field_kinds, &right_field_kinds),
        left_field_kinds,
        right_field_kinds,
        left_occurrence_count: left.map(|offset| offset.occurrence_count).unwrap_or(0),
        right_occurrence_count: right.map(|offset| offset.occurrence_count).unwrap_or(0),
        left_max_confidence: round3(left_max_confidence),
        right_max_confidence: round3(right_max_confidence),
        confidence_delta: round3(right_max_confidence - left_max_confidence),
    }
}

fn offset_delta_changed(delta: &YuzuFocusedRegionByteProbeStateHypothesisOffsetDelta) -> bool {
    delta.left_present != delta.right_present
        || delta.left_state_classifications != delta.right_state_classifications
        || delta.left_scalar_kinds != delta.right_scalar_kinds
        || delta.left_field_kinds != delta.right_field_kinds
        || delta.left_occurrence_count != delta.right_occurrence_count
        || delta.confidence_delta != 0.0
}

fn build_hypothesis_region_delta(
    left: Option<&YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion>,
    right: Option<&YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion>,
) -> YuzuFocusedRegionByteProbeStateHypothesisRegionDelta {
    let base_address = left
        .map(|region| region.base_address)
        .or_else(|| right.map(|region| region.base_address))
        .expect("region delta requires left or right region");
    let end_address = left
        .map(|region| region.end_address)
        .or_else(|| right.map(|region| region.end_address))
        .expect("region delta requires left or right region");

    let left_region_classifications = left
        .map(|region| region.region_classifications.clone())
        .unwrap_or_default();
    let right_region_classifications = right
        .map(|region| region.region_classifications.clone())
        .unwrap_or_default();
    let left_field_kinds = left
        .map(|region| region.field_kinds.clone())
        .unwrap_or_default();
    let right_field_kinds = right
        .map(|region| region.field_kinds.clone())
        .unwrap_or_default();
    let left_max_confidence = left.map(|region| region.max_confidence).unwrap_or(0.0);
    let right_max_confidence = right.map(|region| region.max_confidence).unwrap_or(0.0);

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
            build_hypothesis_offset_delta(
                base_address,
                left_offsets.get(&offset).copied(),
                right_offsets.get(&offset).copied(),
            )
        })
        .filter(offset_delta_changed)
        .collect::<Vec<_>>();
    offset_deltas.sort_by(|left, right| {
        right
            .confidence_delta
            .abs()
            .total_cmp(&left.confidence_delta.abs())
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateHypothesisRegionDelta {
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
        common_region_classifications: intersect_sorted(
            &left_region_classifications,
            &right_region_classifications,
        ),
        left_region_classifications,
        right_region_classifications,
        common_field_kinds: intersect_sorted(&left_field_kinds, &right_field_kinds),
        left_field_kinds,
        right_field_kinds,
        left_occurrence_count: left.map(|region| region.occurrence_count).unwrap_or(0),
        right_occurrence_count: right.map(|region| region.occurrence_count).unwrap_or(0),
        left_max_confidence: round3(left_max_confidence),
        right_max_confidence: round3(right_max_confidence),
        confidence_delta: round3(right_max_confidence - left_max_confidence),
        offset_deltas,
    }
}

fn region_delta_changed(delta: &YuzuFocusedRegionByteProbeStateHypothesisRegionDelta) -> bool {
    delta.left_present != delta.right_present
        || delta.left_region_classifications != delta.right_region_classifications
        || delta.left_field_kinds != delta.right_field_kinds
        || delta.left_occurrence_count != delta.right_occurrence_count
        || delta.confidence_delta != 0.0
        || !delta.offset_deltas.is_empty()
}

pub(crate) fn compare_yuzu_focused_region_byte_probe_state_hypothesis_label_pairs(
    summary: &YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary,
    left_baseline_label: &str,
    left_target_label: &str,
    right_baseline_label: &str,
    right_target_label: &str,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLabelPairComparisonReport, String> {
    let left_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == left_baseline_label && group.target_label == left_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state hypothesis label pair found for {} -> {}",
                left_baseline_label, left_target_label
            )
        })?;
    let right_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == right_baseline_label
                && group.target_label == right_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state hypothesis label pair found for {} -> {}",
                right_baseline_label, right_target_label
            )
        })?;

    let left_regions = left_summary
        .top_hypothesis_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right_summary
        .top_hypothesis_regions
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
        let delta = build_hypothesis_region_delta(
            left_regions.get(&key).copied(),
            right_regions.get(&key).copied(),
        );
        if !region_delta_changed(&delta) {
            continue;
        }

        match (delta.left_present, delta.right_present) {
            (true, false) => left_only_regions.push(delta),
            (false, true) => right_only_regions.push(delta),
            (true, true) if delta.confidence_delta > 0.0 => strengthened_regions.push(delta),
            (true, true) if delta.confidence_delta < 0.0 => weakened_regions.push(delta),
            (true, true) => changed_regions.push(delta),
            (false, false) => {}
        }
    }

    let sort_shared = |regions: &mut Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>| {
        regions.sort_by(|left, right| {
            right
                .confidence_delta
                .abs()
                .total_cmp(&left.confidence_delta.abs())
                .then_with(|| right.right_max_confidence.total_cmp(&left.right_max_confidence))
                .then_with(|| left.base_address.cmp(&right.base_address))
        });
    };
    sort_shared(&mut strengthened_regions);
    sort_shared(&mut weakened_regions);
    sort_shared(&mut changed_regions);
    left_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));
    right_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));

    Ok(YuzuFocusedRegionByteProbeStateHypothesisLabelPairComparisonReport {
        root_directory: summary.root_directory.clone(),
        left_baseline_label: left_baseline_label.to_string(),
        left_target_label: left_target_label.to_string(),
        right_baseline_label: right_baseline_label.to_string(),
        right_target_label: right_target_label.to_string(),
        left_summary,
        right_summary,
        strengthened_regions,
        weakened_regions,
        changed_regions,
        left_only_regions,
        right_only_regions,
    })
}
