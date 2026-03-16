use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use super::types::*;
use crate::util::{format_address, union_sorted};

fn decode_preview_hex(preview_hex: &str) -> Result<Vec<u8>, String> {
    if preview_hex.trim().is_empty() {
        return Ok(Vec::new());
    }

    preview_hex
        .split_whitespace()
        .map(|part| {
            u8::from_str_radix(part, 16)
                .map_err(|error| format!("failed to parse preview byte {part}: {error}"))
        })
        .collect()
}

fn decode_yuzu_focused_region_byte_probe_scalar_bytes(
    view: &YuzuFocusedRegionByteProbeScalarView,
) -> Result<Vec<u8>, String> {
    let bytes = if view.bytes.is_empty() {
        decode_preview_hex(&view.preview_hex)?
    } else {
        view.bytes.clone()
    };

    if bytes.len() != view.byte_len {
        return Err(format!(
            "live probe byte length mismatch at {}: expected {}, decoded {}",
            view.address_hex,
            view.byte_len,
            bytes.len()
        ));
    }

    Ok(bytes)
}

fn compare_yuzu_focused_region_byte_probe_offset_live_values(
    left: Option<&YuzuFocusedRegionByteProbeOffsetLiveValue>,
    right: Option<&YuzuFocusedRegionByteProbeOffsetLiveValue>,
) -> Result<YuzuFocusedRegionByteProbeOffsetLiveDiff, String> {
    let address = left
        .map(|value| value.live.address)
        .or_else(|| right.map(|value| value.live.address))
        .ok_or_else(|| "cannot compare missing live probe offsets".to_string())?;
    let offset = left
        .map(|value| value.offset)
        .or_else(|| right.map(|value| value.offset))
        .ok_or_else(|| "cannot compare missing live probe offsets".to_string())?;

    let left_bytes = match left {
        Some(value) => Some(decode_yuzu_focused_region_byte_probe_scalar_bytes(&value.live)?),
        None => None,
    };
    let right_bytes = match right {
        Some(value) => Some(decode_yuzu_focused_region_byte_probe_scalar_bytes(&value.live)?),
        None => None,
    };

    let (differing_byte_count, first_diff_byte_index) = match (left_bytes.as_ref(), right_bytes.as_ref()) {
        (Some(left_bytes), Some(right_bytes)) => {
            let shared = left_bytes.len().min(right_bytes.len());
            let mut differing = 0usize;
            let mut first = None;
            for index in 0..shared {
                if left_bytes[index] != right_bytes[index] {
                    differing += 1;
                    if first.is_none() {
                        first = Some(index);
                    }
                }
            }
            let trailing = left_bytes.len().max(right_bytes.len()) - shared;
            if trailing > 0 && first.is_none() {
                first = Some(shared);
            }
            (differing.saturating_add(trailing), first)
        }
        (Some(left_bytes), None) => (
            left_bytes.len(),
            if left_bytes.is_empty() { None } else { Some(0) },
        ),
        (None, Some(right_bytes)) => (
            right_bytes.len(),
            if right_bytes.is_empty() { None } else { Some(0) },
        ),
        (None, None) => (0, None),
    };

    let first_diff_address = first_diff_byte_index
        .map(|index| u64::try_from(index).map_err(|_| format!("probe diff offset too large: {index}")))
        .transpose()?
        .and_then(|index| address.checked_add(index));

    Ok(YuzuFocusedRegionByteProbeOffsetLiveDiff {
        offset,
        offset_hex: left
            .map(|value| value.offset_hex.clone())
            .or_else(|| right.map(|value| value.offset_hex.clone()))
            .unwrap_or_else(|| format_address(u64::try_from(offset).unwrap_or(0))),
        address,
        address_hex: format_address(address),
        left_present: left.is_some(),
        right_present: right.is_some(),
        left_changed_transition_count: left.map(|value| value.changed_transition_count),
        right_changed_transition_count: right.map(|value| value.changed_transition_count),
        left_observed_values_hex: left
            .map(|value| value.observed_values_hex.clone())
            .unwrap_or_default(),
        right_observed_values_hex: right
            .map(|value| value.observed_values_hex.clone())
            .unwrap_or_default(),
        left_preview_hex: left.map(|value| value.live.preview_hex.clone()),
        right_preview_hex: right.map(|value| value.live.preview_hex.clone()),
        differing_byte_count,
        first_diff_byte_index,
        first_diff_byte_index_hex: first_diff_byte_index
            .map(|index| format_address(u64::try_from(index).unwrap_or(0))),
        first_diff_address,
        first_diff_address_hex: first_diff_address.map(format_address),
    })
}

fn compare_yuzu_focused_region_byte_probe_live_regions(
    left: Option<&YuzuFocusedRegionByteProbeLiveRegionSnapshot>,
    right: Option<&YuzuFocusedRegionByteProbeLiveRegionSnapshot>,
) -> Result<YuzuFocusedRegionByteProbeLiveRegionDiff, String> {
    let region = left
        .or(right)
        .ok_or_else(|| "cannot compare missing live probe regions".to_string())?;
    let left_offsets = left
        .map(|region| {
            region
                .offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    let right_offsets = right
        .map(|region| {
            region
                .offsets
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

    let mut offset_diffs = offset_keys
        .into_iter()
        .map(|offset| {
            compare_yuzu_focused_region_byte_probe_offset_live_values(
                left_offsets.get(&offset).copied(),
                right_offsets.get(&offset).copied(),
            )
        })
        .collect::<Result<Vec<_>, String>>()?;
    offset_diffs.sort_by(|left, right| {
        right
            .differing_byte_count
            .cmp(&left.differing_byte_count)
            .then_with(|| left.offset.cmp(&right.offset))
    });

    let differing_offset_count = offset_diffs
        .iter()
        .filter(|diff| diff.differing_byte_count > 0 || diff.left_present != diff.right_present)
        .count();

    Ok(YuzuFocusedRegionByteProbeLiveRegionDiff {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: region.region_size,
        protection: left
            .and_then(|region| region.protection.clone())
            .or_else(|| right.and_then(|region| region.protection.clone())),
        kind: left
            .and_then(|region| region.kind.clone())
            .or_else(|| right.and_then(|region| region.kind.clone())),
        signatures: union_sorted(
            &left.map(|region| region.signatures.clone()).unwrap_or_default(),
            &right.map(|region| region.signatures.clone()).unwrap_or_default(),
        ),
        selection_reason: left
            .map(|region| region.selection_reason.clone())
            .or_else(|| right.map(|region| region.selection_reason.clone()))
            .unwrap_or_else(|| "unknown".to_string()),
        left_present: left.is_some(),
        right_present: right.is_some(),
        compared_offset_count: offset_diffs.len(),
        differing_offset_count,
        offset_diffs,
    })
}

pub(crate) fn compare_yuzu_focused_region_byte_probe_live_snapshots(
    left_path: &PathBuf,
    left: &YuzuFocusedRegionByteProbeLiveSnapshotReport,
    right_path: &PathBuf,
    right: &YuzuFocusedRegionByteProbeLiveSnapshotReport,
) -> YuzuFocusedRegionByteProbeLiveComparisonReport {
    let left_regions = left
        .regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right
        .regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let keys = left_regions
        .keys()
        .chain(right_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut region_diffs = Vec::new();
    for key in keys {
        let diff = compare_yuzu_focused_region_byte_probe_live_regions(
            left_regions.get(&key).copied(),
            right_regions.get(&key).copied(),
        )
        .unwrap_or_else(|_error| {
            let region = left_regions
                .get(&key)
                .copied()
                .or_else(|| right_regions.get(&key).copied())
                .expect("live probe diff fallback requires region");
            let offset_diffs = region
                .offsets
                .iter()
                .map(|offset| YuzuFocusedRegionByteProbeOffsetLiveDiff {
                    offset: offset.offset,
                    offset_hex: offset.offset_hex.clone(),
                    address: offset.live.address,
                    address_hex: offset.live.address_hex.clone(),
                    left_present: left_regions.contains_key(&key),
                    right_present: right_regions.contains_key(&key),
                    left_changed_transition_count: if left_regions.contains_key(&key) {
                        Some(offset.changed_transition_count)
                    } else {
                        None
                    },
                    right_changed_transition_count: if right_regions.contains_key(&key) {
                        Some(offset.changed_transition_count)
                    } else {
                        None
                    },
                    left_observed_values_hex: if left_regions.contains_key(&key) {
                        offset.observed_values_hex.clone()
                    } else {
                        Vec::new()
                    },
                    right_observed_values_hex: if right_regions.contains_key(&key) {
                        offset.observed_values_hex.clone()
                    } else {
                        Vec::new()
                    },
                    left_preview_hex: if left_regions.contains_key(&key) {
                        Some(offset.live.preview_hex.clone())
                    } else {
                        None
                    },
                    right_preview_hex: if right_regions.contains_key(&key) {
                        Some(offset.live.preview_hex.clone())
                    } else {
                        None
                    },
                    differing_byte_count: offset.live.byte_len,
                    first_diff_byte_index: Some(0),
                    first_diff_byte_index_hex: Some("0x0".to_string()),
                    first_diff_address: Some(offset.live.address),
                    first_diff_address_hex: Some(offset.live.address_hex.clone()),
                })
                .collect::<Vec<_>>();

            YuzuFocusedRegionByteProbeLiveRegionDiff {
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                left_present: left_regions.contains_key(&key),
                right_present: right_regions.contains_key(&key),
                compared_offset_count: offset_diffs.len(),
                differing_offset_count: offset_diffs.len(),
                offset_diffs,
            }
        });
        region_diffs.push(diff);
    }
    region_diffs.sort_by(|left, right| {
        right
            .differing_offset_count
            .cmp(&left.differing_offset_count)
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let differing_region_count = region_diffs
        .iter()
        .filter(|diff| diff.differing_offset_count > 0 || diff.left_present != diff.right_present)
        .count();

    YuzuFocusedRegionByteProbeLiveComparisonReport {
        left_path: left_path.clone(),
        right_path: right_path.clone(),
        left_recommendation_source_kind: left.recommendation_source_kind.clone(),
        right_recommendation_source_kind: right.recommendation_source_kind.clone(),
        left_experiment_label: left.experiment_label.clone(),
        right_experiment_label: right.experiment_label.clone(),
        left_baseline_label: left.baseline_label.clone(),
        left_target_label: left.target_label.clone(),
        right_baseline_label: right.baseline_label.clone(),
        right_target_label: right.target_label.clone(),
        left_captured_at_unix_ms: left.captured_at_unix_ms,
        right_captured_at_unix_ms: right.captured_at_unix_ms,
        left_selected_process: left.selected_process.clone(),
        right_selected_process: right.selected_process.clone(),
        compared_region_count: region_diffs.len(),
        differing_region_count,
        region_diffs,
    }
}
