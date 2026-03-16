use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::{intersect_sorted, union_sorted};

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn usize_delta(left: usize, right: usize) -> i64 {
    right as i64 - left as i64
}

fn score_delta(left: f64, right: f64) -> f64 {
    round3(right - left)
}

fn build_offset_delta(
    base_address: u64,
    left: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
    right: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta {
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
    let left_occurrence_count = left.map(|offset| offset.occurrence_count).unwrap_or(0);
    let right_occurrence_count = right.map(|offset| offset.occurrence_count).unwrap_or(0);
    let left_total_combined_score = left
        .map(|offset| offset.total_combined_score)
        .unwrap_or(0.0);
    let right_total_combined_score = right
        .map(|offset| offset.total_combined_score)
        .unwrap_or(0.0);
    let left_max_combined_score = left.map(|offset| offset.max_combined_score).unwrap_or(0.0);
    let right_max_combined_score = right
        .map(|offset| offset.max_combined_score)
        .unwrap_or(0.0);

    YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta {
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
        left_present: left.is_some(),
        right_present: right.is_some(),
        common_classifications: intersect_sorted(&left_classifications, &right_classifications),
        left_classifications,
        right_classifications,
        left_occurrence_count,
        right_occurrence_count,
        occurrence_count_delta: usize_delta(left_occurrence_count, right_occurrence_count),
        left_total_combined_score,
        right_total_combined_score,
        total_combined_score_delta: score_delta(left_total_combined_score, right_total_combined_score),
        left_max_combined_score,
        right_max_combined_score,
        max_combined_score_delta: score_delta(left_max_combined_score, right_max_combined_score),
    }
}

fn offset_delta_changed(delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta) -> bool {
    delta.left_present != delta.right_present
        || delta.left_classifications != delta.right_classifications
        || delta.occurrence_count_delta != 0
        || delta.total_combined_score_delta != 0.0
        || delta.max_combined_score_delta != 0.0
}

fn build_region_delta(
    left: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
    right: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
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
    let left_occurrence_count = left.map(|region| region.occurrence_count).unwrap_or(0);
    let right_occurrence_count = right.map(|region| region.occurrence_count).unwrap_or(0);
    let left_total_combined_score = left
        .map(|region| region.total_combined_score)
        .unwrap_or(0.0);
    let right_total_combined_score = right
        .map(|region| region.total_combined_score)
        .unwrap_or(0.0);
    let left_max_combined_score = left.map(|region| region.max_combined_score).unwrap_or(0.0);
    let right_max_combined_score = right
        .map(|region| region.max_combined_score)
        .unwrap_or(0.0);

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
            .max_combined_score_delta
            .abs()
            .total_cmp(&left.max_combined_score_delta.abs())
            .then_with(|| {
                right
                    .total_combined_score_delta
                    .abs()
                    .total_cmp(&left.total_combined_score_delta.abs())
            })
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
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
        left_present: left.is_some(),
        right_present: right.is_some(),
        common_classifications: intersect_sorted(&left_classifications, &right_classifications),
        left_classifications,
        right_classifications,
        left_occurrence_count,
        right_occurrence_count,
        occurrence_count_delta: usize_delta(left_occurrence_count, right_occurrence_count),
        left_total_combined_score,
        right_total_combined_score,
        total_combined_score_delta: score_delta(left_total_combined_score, right_total_combined_score),
        left_max_combined_score,
        right_max_combined_score,
        max_combined_score_delta: score_delta(left_max_combined_score, right_max_combined_score),
        offset_deltas,
    }
}

fn region_delta_changed(delta: &YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta) -> bool {
    delta.left_present != delta.right_present
        || delta.left_classifications != delta.right_classifications
        || delta.occurrence_count_delta != 0
        || delta.total_combined_score_delta != 0.0
        || delta.max_combined_score_delta != 0.0
        || !delta.offset_deltas.is_empty()
}

pub(crate) fn compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
    summary: &YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary,
    left_baseline_label: &str,
    left_target_label: &str,
    right_baseline_label: &str,
    right_target_label: &str,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateLabelPairComparisonReport, String> {
    let left_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == left_baseline_label && group.target_label == left_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state candidate label pair found for {} -> {}",
                left_baseline_label, left_target_label
            )
        })?;
    let right_summary = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == right_baseline_label && group.target_label == right_target_label
        })
        .cloned()
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state candidate label pair found for {} -> {}",
                right_baseline_label, right_target_label
            )
        })?;

    let left_regions = left_summary
        .top_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right_summary
        .top_regions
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
            (true, true) if delta.max_combined_score_delta > 0.0 => strengthened_regions.push(delta),
            (true, true) if delta.max_combined_score_delta < 0.0 => weakened_regions.push(delta),
            (true, true) => changed_regions.push(delta),
            (false, false) => {}
        }
    }

    let sort_shared = |regions: &mut Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>| {
        regions.sort_by(|left, right| {
            right
                .max_combined_score_delta
                .abs()
                .total_cmp(&left.max_combined_score_delta.abs())
                .then_with(|| {
                    right
                        .total_combined_score_delta
                        .abs()
                        .total_cmp(&left.total_combined_score_delta.abs())
                })
                .then_with(|| right.occurrence_count_delta.abs().cmp(&left.occurrence_count_delta.abs()))
                .then_with(|| left.base_address.cmp(&right.base_address))
        });
    };
    sort_shared(&mut strengthened_regions);
    sort_shared(&mut weakened_regions);
    sort_shared(&mut changed_regions);
    left_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));
    right_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));

    Ok(YuzuFocusedRegionByteProbeStateCandidateLabelPairComparisonReport {
        root_directory: summary.root_directory.clone(),
        left_summary,
        right_summary,
        strengthened_regions,
        weakened_regions,
        changed_regions,
        left_only_regions,
        right_only_regions,
    })
}
