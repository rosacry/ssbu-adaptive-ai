use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};

use super::capture::sha256_hex;
use super::types::*;
use crate::util::{format_address, union_sorted};

pub(crate) fn decode_yuzu_focused_region_bytes(
    snapshot: &YuzuFocusedRegionByteSnapshot,
) -> Result<Vec<u8>, String> {
    let bytes = BASE64_STANDARD
        .decode(&snapshot.bytes_base64)
        .map_err(|error| format!("failed to decode focused region base64: {error}"))?;
    if bytes.len() != snapshot.byte_len {
        return Err(format!(
            "focused region byte length mismatch at {}: expected {}, decoded {}",
            snapshot.region.base_address_hex,
            snapshot.byte_len,
            bytes.len()
        ));
    }
    let digest = sha256_hex(&bytes);
    if digest != snapshot.sha256_hex {
        return Err(format!(
            "focused region digest mismatch at {}: expected {}, decoded {}",
            snapshot.region.base_address_hex,
            snapshot.sha256_hex,
            digest
        ));
    }
    Ok(bytes)
}

fn snapshot_byte_is_unreadable(snapshot: &YuzuFocusedRegionByteSnapshot, offset: usize) -> bool {
    snapshot
        .unreadable_ranges
        .iter()
        .any(|range| offset >= range.start_offset && offset < range.end_offset)
}

fn snapshot_readable_byte_count(snapshot: &YuzuFocusedRegionByteSnapshot) -> usize {
    let unreadable_count = snapshot
        .unreadable_ranges
        .iter()
        .map(|range| range.end_offset.saturating_sub(range.start_offset))
        .sum::<usize>();
    snapshot.byte_len.saturating_sub(unreadable_count)
}

fn compare_focused_region_byte_contents(
    left: Option<&YuzuFocusedRegionByteSnapshot>,
    right: Option<&YuzuFocusedRegionByteSnapshot>,
) -> Result<YuzuFocusedRegionByteDiff, String> {
    let region = left
        .map(|snapshot| &snapshot.region)
        .or_else(|| right.map(|snapshot| &snapshot.region))
        .ok_or_else(|| "cannot compare missing focused region snapshots".to_string())?;
    let left_bytes = match left {
        Some(snapshot) => Some(decode_yuzu_focused_region_bytes(snapshot)?),
        None => None,
    };
    let right_bytes = match right {
        Some(snapshot) => Some(decode_yuzu_focused_region_bytes(snapshot)?),
        None => None,
    };

    let (differing_byte_count, first_diff_offset) = match (left_bytes.as_ref(), right_bytes.as_ref())
    {
        (Some(left_bytes), Some(right_bytes)) => {
            let shared = left_bytes.len().min(right_bytes.len());
            let mut differing = 0usize;
            let mut first = None;
            for index in 0..shared {
                if left.is_some_and(|snapshot| snapshot_byte_is_unreadable(snapshot, index))
                    || right.is_some_and(|snapshot| snapshot_byte_is_unreadable(snapshot, index))
                {
                    continue;
                }
                if left_bytes[index] != right_bytes[index] {
                    differing += 1;
                    if first.is_none() {
                        first = Some(index);
                    }
                }
            }
            if left_bytes.len() > shared {
                for index in shared..left_bytes.len() {
                    if left.is_some_and(|snapshot| snapshot_byte_is_unreadable(snapshot, index)) {
                        continue;
                    }
                    differing += 1;
                    if first.is_none() {
                        first = Some(index);
                    }
                }
            }
            if right_bytes.len() > shared {
                for index in shared..right_bytes.len() {
                    if right.is_some_and(|snapshot| snapshot_byte_is_unreadable(snapshot, index)) {
                        continue;
                    }
                    differing += 1;
                    if first.is_none() {
                        first = Some(index);
                    }
                }
            }
            (differing, first)
        }
        (Some(left_bytes), None) => (
            left.map(snapshot_readable_byte_count).unwrap_or(left_bytes.len()),
            if left.map(snapshot_readable_byte_count).unwrap_or(left_bytes.len()) == 0 {
                None
            } else {
                Some(0)
            },
        ),
        (None, Some(right_bytes)) => (
            right.map(snapshot_readable_byte_count).unwrap_or(right_bytes.len()),
            if right.map(snapshot_readable_byte_count).unwrap_or(right_bytes.len()) == 0 {
                None
            } else {
                Some(0)
            },
        ),
        (None, None) => (0, None),
    };

    let first_diff_address = first_diff_offset
        .map(|offset| u64::try_from(offset).map_err(|_| format!("diff offset too large: {offset}")))
        .transpose()?
        .and_then(|offset| region.base_address.checked_add(offset));

    Ok(YuzuFocusedRegionByteDiff {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: region.region_size,
        left_present: left.is_some(),
        right_present: right.is_some(),
        left_sha256_hex: left.map(|snapshot| snapshot.sha256_hex.clone()),
        right_sha256_hex: right.map(|snapshot| snapshot.sha256_hex.clone()),
        differing_byte_count,
        first_diff_offset,
        first_diff_offset_hex: first_diff_offset
            .map(|offset| format_address(u64::try_from(offset).unwrap_or(0))),
        first_diff_address,
        first_diff_address_hex: first_diff_address.map(format_address),
    })
}

pub(crate) fn compare_yuzu_focused_region_byte_snapshots(
    left_path: &PathBuf,
    left: &YuzuFocusedRegionByteSnapshotReport,
    right_path: &PathBuf,
    right: &YuzuFocusedRegionByteSnapshotReport,
) -> YuzuFocusedRegionByteComparisonReport {
    let left_regions = left
        .regions
        .iter()
        .map(|snapshot| ((snapshot.region.base_address, snapshot.region.end_address), snapshot))
        .collect::<BTreeMap<_, _>>();
    let right_regions = right
        .regions
        .iter()
        .map(|snapshot| ((snapshot.region.base_address, snapshot.region.end_address), snapshot))
        .collect::<BTreeMap<_, _>>();
    let keys = left_regions
        .keys()
        .chain(right_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut region_diffs = Vec::new();
    for key in keys {
        let diff = compare_focused_region_byte_contents(
            left_regions.get(&key).copied(),
            right_regions.get(&key).copied(),
        )
        .unwrap_or_else(|_error| {
            let fallback = left_regions
                .get(&key)
                .map(|snapshot| &snapshot.region)
                .or_else(|| right_regions.get(&key).map(|snapshot| &snapshot.region))
                .expect("region diff fallback requires region");
            YuzuFocusedRegionByteDiff {
                base_address: fallback.base_address,
                base_address_hex: fallback.base_address_hex.clone(),
                end_address: fallback.end_address,
                end_address_hex: fallback.end_address_hex.clone(),
                region_size: fallback.region_size,
                left_present: left_regions.contains_key(&key),
                right_present: right_regions.contains_key(&key),
                left_sha256_hex: left_regions.get(&key).map(|snapshot| snapshot.sha256_hex.clone()),
                right_sha256_hex: right_regions.get(&key).map(|snapshot| snapshot.sha256_hex.clone()),
                differing_byte_count: fallback.region_size,
                first_diff_offset: Some(0),
                first_diff_offset_hex: Some("0x0".to_string()),
                first_diff_address: Some(fallback.base_address),
                first_diff_address_hex: Some(fallback.base_address_hex.clone()),
            }
        });
        region_diffs.push(diff);
    }

    region_diffs.sort_by(|left, right| {
        right
            .differing_byte_count
            .cmp(&left.differing_byte_count)
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    let differing_region_count = region_diffs
        .iter()
        .filter(|diff| diff.differing_byte_count > 0 || diff.left_present != diff.right_present)
        .count();

    YuzuFocusedRegionByteComparisonReport {
        left_path: left_path.clone(),
        right_path: right_path.clone(),
        left_captured_at_unix_ms: left.captured_at_unix_ms,
        right_captured_at_unix_ms: right.captured_at_unix_ms,
        left_selected_process: left.selected_process.clone(),
        right_selected_process: right.selected_process.clone(),
        compared_region_count: region_diffs.len(),
        differing_region_count,
        region_diffs,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuFocusedRegionByteSnapshotReport)],
) -> YuzuFocusedRegionByteSeriesSummary {
    let mut earliest: Option<u64> = None;
    let mut latest: Option<u64> = None;
    let mut volatility = BTreeMap::<(u64, u64), YuzuFocusedRegionByteVolatility>::new();

    for (_path, snapshot) in snapshots {
        earliest = Some(match earliest {
            Some(value) => value.min(snapshot.captured_at_unix_ms),
            None => snapshot.captured_at_unix_ms,
        });
        latest = Some(match latest {
            Some(value) => value.max(snapshot.captured_at_unix_ms),
            None => snapshot.captured_at_unix_ms,
        });

        for region in &snapshot.regions {
            let entry = volatility
                .entry((region.region.base_address, region.region.end_address))
                .or_insert_with(|| YuzuFocusedRegionByteVolatility {
                    base_address: region.region.base_address,
                    base_address_hex: region.region.base_address_hex.clone(),
                    end_address: region.region.end_address,
                    end_address_hex: region.region.end_address_hex.clone(),
                    region_size: region.region.region_size,
                    protection: region.region.protection.clone(),
                    kind: region.region.kind.clone(),
                    signatures: region.region.signatures.clone(),
                    selection_reason: region.region.selection_reason.clone(),
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                });
            entry.snapshot_presence_count += 1;
            entry.signatures = union_sorted(&entry.signatures, &region.region.signatures);
        }
    }

    for window in snapshots.windows(2) {
        let [(left_path, left), (right_path, right)] = window else {
            continue;
        };
        let comparison =
            compare_yuzu_focused_region_byte_snapshots(left_path, left, right_path, right);
        for diff in comparison.region_diffs {
            let entry = volatility
                .entry((diff.base_address, diff.end_address))
                .or_insert_with(|| YuzuFocusedRegionByteVolatility {
                    base_address: diff.base_address,
                    base_address_hex: diff.base_address_hex.clone(),
                    end_address: diff.end_address,
                    end_address_hex: diff.end_address_hex.clone(),
                    region_size: diff.region_size,
                    protection: None,
                    kind: None,
                    signatures: Vec::new(),
                    selection_reason: "unknown".to_string(),
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                });
            entry.transition_count += 1;
            if diff.differing_byte_count > 0 || diff.left_present != diff.right_present {
                entry.changed_transition_count += 1;
                entry.total_differing_byte_count = entry
                    .total_differing_byte_count
                    .saturating_add(diff.differing_byte_count);
                entry.max_differing_byte_count =
                    entry.max_differing_byte_count.max(diff.differing_byte_count);
            } else {
                entry.unchanged_transition_count += 1;
            }
        }
    }

    let mut region_volatility = volatility.into_values().collect::<Vec<_>>();
    region_volatility.sort_by(|left, right| {
        right
            .changed_transition_count
            .cmp(&left.changed_transition_count)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.max_differing_byte_count.cmp(&left.max_differing_byte_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    YuzuFocusedRegionByteSeriesSummary {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        earliest_captured_at_unix_ms: earliest,
        latest_captured_at_unix_ms: latest,
        region_volatility,
    }
}

fn render_observed_values_hex(values: &BTreeSet<u8>) -> Vec<String> {
    values.iter().map(|value| format!("{value:02X}")).collect()
}

pub(crate) fn analyze_yuzu_focused_region_byte_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuFocusedRegionByteSnapshotReport)],
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteSeriesAnalysis, String> {
    let summary = summarize_yuzu_focused_region_byte_snapshots(directory, snapshots);
    let mut offset_volatility = BTreeMap::<(u64, u64, usize), (usize, BTreeSet<u8>)>::new();

    for window in snapshots.windows(2) {
        let [(_left_path, left), (_right_path, right)] = window else {
            continue;
        };
        let left_regions = left
            .regions
            .iter()
            .map(|snapshot| ((snapshot.region.base_address, snapshot.region.end_address), snapshot))
            .collect::<BTreeMap<_, _>>();
        let right_regions = right
            .regions
            .iter()
            .map(|snapshot| ((snapshot.region.base_address, snapshot.region.end_address), snapshot))
            .collect::<BTreeMap<_, _>>();

        for (key, left_region) in &left_regions {
            let Some(right_region) = right_regions.get(key) else {
                continue;
            };
            let left_bytes = decode_yuzu_focused_region_bytes(left_region)?;
            let right_bytes = decode_yuzu_focused_region_bytes(right_region)?;
            for (offset, (left_byte, right_byte)) in left_bytes
                .iter()
                .copied()
                .zip(right_bytes.iter().copied())
                .enumerate()
            {
                if snapshot_byte_is_unreadable(left_region, offset)
                    || snapshot_byte_is_unreadable(right_region, offset)
                {
                    continue;
                }
                if left_byte == right_byte {
                    continue;
                }
                let entry = offset_volatility
                    .entry((left_region.region.base_address, left_region.region.end_address, offset))
                    .or_insert_with(|| (0, BTreeSet::new()));
                entry.0 += 1;
                entry.1.insert(left_byte);
                entry.1.insert(right_byte);
            }
        }
    }

    let mut regions = summary
        .region_volatility
        .iter()
        .map(|region| {
            let mut top_offsets = offset_volatility
                .iter()
                .filter(|((base_address, end_address, _offset), _)| {
                    *base_address == region.base_address && *end_address == region.end_address
                })
                .map(|((_, _, offset), (changed_transition_count, observed_values))| {
                    let address = region
                        .base_address
                        .checked_add(u64::try_from(*offset).map_err(|_| {
                            format!("focused region offset does not fit in u64: {offset}")
                        })?)
                        .ok_or_else(|| {
                            format!(
                                "focused region offset address overflow at {} + {offset}",
                                region.base_address_hex
                            )
                        })?;
                    Ok(YuzuFocusedRegionByteOffsetVolatility {
                        offset: *offset,
                        offset_hex: format_address(u64::try_from(*offset).unwrap_or(0)),
                        address,
                        address_hex: format_address(address),
                        changed_transition_count: *changed_transition_count,
                        observed_values_hex: render_observed_values_hex(observed_values),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            top_offsets.sort_by(|left, right| {
                right
                    .changed_transition_count
                    .cmp(&left.changed_transition_count)
                    .then_with(|| right.observed_values_hex.len().cmp(&left.observed_values_hex.len()))
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            let changed_offset_count = top_offsets.len();
            if top_offsets.len() > top_offsets_per_region {
                top_offsets.truncate(top_offsets_per_region);
            }

            Ok(YuzuFocusedRegionByteSeriesRegionAnalysis {
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                snapshot_presence_count: region.snapshot_presence_count,
                transition_count: region.transition_count,
                changed_transition_count: region.changed_transition_count,
                unchanged_transition_count: region.unchanged_transition_count,
                total_differing_byte_count: region.total_differing_byte_count,
                max_differing_byte_count: region.max_differing_byte_count,
                changed_offset_count,
                top_offsets,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    regions.sort_by(|left, right| {
        right
            .changed_transition_count
            .cmp(&left.changed_transition_count)
            .then_with(|| right.changed_offset_count.cmp(&left.changed_offset_count))
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    Ok(YuzuFocusedRegionByteSeriesAnalysis {
        directory: directory.clone(),
        snapshot_count: summary.snapshot_count,
        top_offsets_per_region,
        regions,
    })
}

fn render_yuzu_focused_region_byte_volatility_delta(
    baseline: Option<&YuzuFocusedRegionByteVolatility>,
    target: Option<&YuzuFocusedRegionByteVolatility>,
) -> Result<YuzuFocusedRegionByteVolatilityDelta, String> {
    let region = baseline
        .or(target)
        .ok_or_else(|| "cannot render focused region byte volatility delta without a region".to_string())?;

    Ok(YuzuFocusedRegionByteVolatilityDelta {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: region.region_size,
        protection: region.protection.clone(),
        kind: region.kind.clone(),
        signatures: union_sorted(
            &baseline.map(|entry| entry.signatures.clone()).unwrap_or_default(),
            &target.map(|entry| entry.signatures.clone()).unwrap_or_default(),
        ),
        selection_reason: target
            .map(|entry| entry.selection_reason.clone())
            .or_else(|| baseline.map(|entry| entry.selection_reason.clone()))
            .unwrap_or_else(|| "unknown".to_string()),
        baseline_snapshot_presence_count: baseline.map(|entry| entry.snapshot_presence_count).unwrap_or(0),
        target_snapshot_presence_count: target.map(|entry| entry.snapshot_presence_count).unwrap_or(0),
        baseline_transition_count: baseline.map(|entry| entry.transition_count).unwrap_or(0),
        target_transition_count: target.map(|entry| entry.transition_count).unwrap_or(0),
        baseline_changed_transition_count: baseline
            .map(|entry| entry.changed_transition_count)
            .unwrap_or(0),
        target_changed_transition_count: target
            .map(|entry| entry.changed_transition_count)
            .unwrap_or(0),
        baseline_unchanged_transition_count: baseline
            .map(|entry| entry.unchanged_transition_count)
            .unwrap_or(0),
        target_unchanged_transition_count: target
            .map(|entry| entry.unchanged_transition_count)
            .unwrap_or(0),
        baseline_total_differing_byte_count: baseline
            .map(|entry| entry.total_differing_byte_count)
            .unwrap_or(0),
        target_total_differing_byte_count: target
            .map(|entry| entry.total_differing_byte_count)
            .unwrap_or(0),
        baseline_max_differing_byte_count: baseline
            .map(|entry| entry.max_differing_byte_count)
            .unwrap_or(0),
        target_max_differing_byte_count: target
            .map(|entry| entry.max_differing_byte_count)
            .unwrap_or(0),
    })
}

fn focused_region_byte_volatility_score(
    region: &YuzuFocusedRegionByteVolatility,
) -> (usize, usize, usize) {
    (
        region.changed_transition_count,
        region.total_differing_byte_count,
        region.max_differing_byte_count,
    )
}

pub(crate) fn compare_yuzu_focused_region_byte_series_summaries(
    baseline: &YuzuFocusedRegionByteSeriesSummary,
    target: &YuzuFocusedRegionByteSeriesSummary,
) -> YuzuFocusedRegionByteSeriesComparisonReport {
    let baseline_regions = baseline
        .region_volatility
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let target_regions = target
        .region_volatility
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();

    let mut increased_volatility_regions = Vec::new();
    let mut decreased_volatility_regions = Vec::new();
    let mut baseline_only_regions = Vec::new();
    let mut target_only_regions = Vec::new();

    for target_region in &target.region_volatility {
        let key = (target_region.base_address, target_region.end_address);
        let Some(baseline_region) = baseline_regions.get(&key).copied() else {
            target_only_regions.push(
                render_yuzu_focused_region_byte_volatility_delta(None, Some(target_region))
                    .expect("target-only region delta should render"),
            );
            continue;
        };

        match focused_region_byte_volatility_score(target_region)
            .cmp(&focused_region_byte_volatility_score(baseline_region))
        {
            std::cmp::Ordering::Greater => increased_volatility_regions.push(
                render_yuzu_focused_region_byte_volatility_delta(
                    Some(baseline_region),
                    Some(target_region),
                )
                .expect("increased volatility delta should render"),
            ),
            std::cmp::Ordering::Less => decreased_volatility_regions.push(
                render_yuzu_focused_region_byte_volatility_delta(
                    Some(baseline_region),
                    Some(target_region),
                )
                .expect("decreased volatility delta should render"),
            ),
            std::cmp::Ordering::Equal => {}
        }
    }

    for baseline_region in &baseline.region_volatility {
        let key = (baseline_region.base_address, baseline_region.end_address);
        if target_regions.contains_key(&key) {
            continue;
        }
        baseline_only_regions.push(
            render_yuzu_focused_region_byte_volatility_delta(Some(baseline_region), None)
                .expect("baseline-only region delta should render"),
        );
    }

    increased_volatility_regions.sort_by(|left, right| {
        right
            .target_changed_transition_count
            .cmp(&left.target_changed_transition_count)
            .then_with(|| {
                right
                    .target_total_differing_byte_count
                    .cmp(&left.target_total_differing_byte_count)
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    decreased_volatility_regions.sort_by(|left, right| {
        right
            .baseline_changed_transition_count
            .cmp(&left.baseline_changed_transition_count)
            .then_with(|| {
                right
                    .baseline_total_differing_byte_count
                    .cmp(&left.baseline_total_differing_byte_count)
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    baseline_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));
    target_only_regions.sort_by(|left, right| left.base_address.cmp(&right.base_address));

    YuzuFocusedRegionByteSeriesComparisonReport {
        baseline_directory: baseline.directory.clone(),
        target_directory: target.directory.clone(),
        baseline_snapshot_count: baseline.snapshot_count,
        target_snapshot_count: target.snapshot_count,
        increased_volatility_regions,
        decreased_volatility_regions,
        baseline_only_regions,
        target_only_regions,
    }
}

fn merge_yuzu_focused_region_byte_volatility(
    left: &[YuzuFocusedRegionByteVolatility],
    right: &[YuzuFocusedRegionByteVolatility],
) -> Vec<YuzuFocusedRegionByteVolatility> {
    let mut merged = left
        .iter()
        .cloned()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();

    for region in right {
        let entry = merged
            .entry((region.base_address, region.end_address))
            .or_insert_with(|| YuzuFocusedRegionByteVolatility {
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: Vec::new(),
                selection_reason: region.selection_reason.clone(),
                snapshot_presence_count: 0,
                transition_count: 0,
                changed_transition_count: 0,
                unchanged_transition_count: 0,
                total_differing_byte_count: 0,
                max_differing_byte_count: 0,
            });
        entry.protection = entry.protection.clone().or_else(|| region.protection.clone());
        entry.kind = entry.kind.clone().or_else(|| region.kind.clone());
        if entry.selection_reason == "unknown" && region.selection_reason != "unknown" {
            entry.selection_reason = region.selection_reason.clone();
        }
        entry.signatures = union_sorted(&entry.signatures, &region.signatures);
        entry.snapshot_presence_count += region.snapshot_presence_count;
        entry.transition_count += region.transition_count;
        entry.changed_transition_count += region.changed_transition_count;
        entry.unchanged_transition_count += region.unchanged_transition_count;
        entry.total_differing_byte_count = entry
            .total_differing_byte_count
            .saturating_add(region.total_differing_byte_count);
        entry.max_differing_byte_count = entry
            .max_differing_byte_count
            .max(region.max_differing_byte_count);
    }

    let mut merged = merged.into_values().collect::<Vec<_>>();
    merged.sort_by(|left, right| {
        right
            .changed_transition_count
            .cmp(&left.changed_transition_count)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.max_differing_byte_count.cmp(&left.max_differing_byte_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    merged
}

pub(crate) fn summarize_yuzu_focused_region_byte_experiment(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteExperimentCaptureReport,
) -> YuzuFocusedRegionByteExperimentSummary {
    let baseline = &report.result.baseline.summary;
    let target = &report.result.target.summary;
    let earliest_captured_at_unix_ms = match (
        baseline.earliest_captured_at_unix_ms,
        target.earliest_captured_at_unix_ms,
    ) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (Some(value), None) | (None, Some(value)) => Some(value),
        (None, None) => None,
    };
    let latest_captured_at_unix_ms = match (
        baseline.latest_captured_at_unix_ms,
        target.latest_captured_at_unix_ms,
    ) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(value), None) | (None, Some(value)) => Some(value),
        (None, None) => None,
    };

    YuzuFocusedRegionByteExperimentSummary {
        report_path: report_path.clone(),
        experiment_directory: report.experiment_directory.clone(),
        source_report_path: report.source_report_path.clone(),
        experiment_label: report.experiment_label.clone(),
        baseline_snapshot_count: report.result.baseline.summary.snapshot_count,
        target_snapshot_count: report.result.target.summary.snapshot_count,
        snapshot_count: report.result.baseline.summary.snapshot_count
            + report.result.target.summary.snapshot_count,
        earliest_captured_at_unix_ms,
        latest_captured_at_unix_ms,
        region_volatility: merge_yuzu_focused_region_byte_volatility(
            &baseline.region_volatility,
            &target.region_volatility,
        ),
    }
}

pub(crate) fn compare_yuzu_focused_region_byte_experiments(
    baseline_report_path: &PathBuf,
    baseline: &YuzuFocusedRegionByteExperimentCaptureReport,
    target_report_path: &PathBuf,
    target: &YuzuFocusedRegionByteExperimentCaptureReport,
) -> YuzuFocusedRegionByteExperimentComparisonReport {
    let baseline_summary =
        summarize_yuzu_focused_region_byte_experiment(baseline_report_path, baseline);
    let target_summary = summarize_yuzu_focused_region_byte_experiment(target_report_path, target);
    let comparison = compare_yuzu_focused_region_byte_series_summaries(
        &YuzuFocusedRegionByteSeriesSummary {
            directory: baseline_summary.experiment_directory.clone(),
            snapshot_count: baseline_summary.snapshot_count,
            earliest_captured_at_unix_ms: baseline_summary.earliest_captured_at_unix_ms,
            latest_captured_at_unix_ms: baseline_summary.latest_captured_at_unix_ms,
            region_volatility: baseline_summary.region_volatility.clone(),
        },
        &YuzuFocusedRegionByteSeriesSummary {
            directory: target_summary.experiment_directory.clone(),
            snapshot_count: target_summary.snapshot_count,
            earliest_captured_at_unix_ms: target_summary.earliest_captured_at_unix_ms,
            latest_captured_at_unix_ms: target_summary.latest_captured_at_unix_ms,
            region_volatility: target_summary.region_volatility.clone(),
        },
    );

    YuzuFocusedRegionByteExperimentComparisonReport {
        baseline_report_path: baseline_report_path.clone(),
        target_report_path: target_report_path.clone(),
        baseline_summary,
        target_summary,
        comparison,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_experiment_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteExperimentCaptureReport)],
) -> YuzuFocusedRegionByteExperimentInventorySummary {
    let mut entries = reports
        .iter()
        .map(|(report_path, report)| {
            let summary = summarize_yuzu_focused_region_byte_experiment(report_path, report);
            let changed_regions = summary
                .region_volatility
                .iter()
                .filter(|region| region.changed_transition_count > 0)
                .count();
            let total_differing_byte_count = summary
                .region_volatility
                .iter()
                .map(|region| region.total_differing_byte_count)
                .sum::<usize>();
            let max_region_differing_byte_count = summary
                .region_volatility
                .iter()
                .map(|region| region.max_differing_byte_count)
                .max()
                .unwrap_or(0);
            let top_regions = summary
                .region_volatility
                .iter()
                .take(3)
                .map(|region| YuzuFocusedRegionByteExperimentInventoryRegion {
                    base_address: region.base_address,
                    base_address_hex: region.base_address_hex.clone(),
                    end_address: region.end_address,
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    changed_transition_count: region.changed_transition_count,
                    total_differing_byte_count: region.total_differing_byte_count,
                    max_differing_byte_count: region.max_differing_byte_count,
                })
                .collect::<Vec<_>>();

            YuzuFocusedRegionByteExperimentInventoryEntry {
                report_path: summary.report_path.clone(),
                experiment_directory: summary.experiment_directory.clone(),
                source_report_path: summary.source_report_path.clone(),
                experiment_label: summary.experiment_label.clone(),
                baseline_snapshot_count: summary.baseline_snapshot_count,
                target_snapshot_count: summary.target_snapshot_count,
                snapshot_count: summary.snapshot_count,
                earliest_captured_at_unix_ms: summary.earliest_captured_at_unix_ms,
                latest_captured_at_unix_ms: summary.latest_captured_at_unix_ms,
                total_regions: summary.region_volatility.len(),
                changed_regions,
                total_differing_byte_count,
                max_region_differing_byte_count,
                top_regions,
            }
        })
        .collect::<Vec<_>>();

    entries.sort_by(|left, right| {
        right
            .latest_captured_at_unix_ms
            .cmp(&left.latest_captured_at_unix_ms)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| left.report_path.cmp(&right.report_path))
    });
    let labeled_count = entries
        .iter()
        .filter(|entry| entry.experiment_label.is_some())
        .count();

    YuzuFocusedRegionByteExperimentInventorySummary {
        root_directory: root_directory.clone(),
        experiment_count: entries.len(),
        labeled_count,
        entries,
    }
}

fn aggregate_yuzu_focused_region_byte_experiment_label(
    label: &str,
    summaries: &[YuzuFocusedRegionByteExperimentSummary],
) -> YuzuFocusedRegionByteExperimentLabelSummary {
    let earliest_captured_at_unix_ms = summaries
        .iter()
        .filter_map(|summary| summary.earliest_captured_at_unix_ms)
        .min();
    let latest_captured_at_unix_ms = summaries
        .iter()
        .filter_map(|summary| summary.latest_captured_at_unix_ms)
        .max();
    let report_paths = summaries
        .iter()
        .map(|summary| summary.report_path.clone())
        .collect::<Vec<_>>();
    let snapshot_count = summaries
        .iter()
        .map(|summary| summary.snapshot_count)
        .sum::<usize>();
    let region_volatility = summaries.iter().fold(Vec::new(), |acc, summary| {
        merge_yuzu_focused_region_byte_volatility(&acc, &summary.region_volatility)
    });
    let changed_regions = region_volatility
        .iter()
        .filter(|region| region.changed_transition_count > 0)
        .count();
    let total_differing_byte_count = region_volatility
        .iter()
        .map(|region| region.total_differing_byte_count)
        .sum::<usize>();
    let max_region_differing_byte_count = region_volatility
        .iter()
        .map(|region| region.max_differing_byte_count)
        .max()
        .unwrap_or(0);
    let top_regions = region_volatility
        .iter()
        .take(3)
        .map(|region| YuzuFocusedRegionByteExperimentInventoryRegion {
            base_address: region.base_address,
            base_address_hex: region.base_address_hex.clone(),
            end_address: region.end_address,
            end_address_hex: region.end_address_hex.clone(),
            signatures: region.signatures.clone(),
            selection_reason: region.selection_reason.clone(),
            changed_transition_count: region.changed_transition_count,
            total_differing_byte_count: region.total_differing_byte_count,
            max_differing_byte_count: region.max_differing_byte_count,
        })
        .collect::<Vec<_>>();

    YuzuFocusedRegionByteExperimentLabelSummary {
        label: label.to_string(),
        experiment_count: summaries.len(),
        report_paths,
        snapshot_count,
        earliest_captured_at_unix_ms,
        latest_captured_at_unix_ms,
        changed_regions,
        total_differing_byte_count,
        max_region_differing_byte_count,
        top_regions,
        region_volatility,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_experiment_label_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteExperimentCaptureReport)],
) -> YuzuFocusedRegionByteExperimentLabelInventorySummary {
    let mut by_label = BTreeMap::<String, Vec<YuzuFocusedRegionByteExperimentSummary>>::new();
    let mut unlabeled_experiment_count = 0usize;

    for (report_path, report) in reports {
        let summary = summarize_yuzu_focused_region_byte_experiment(report_path, report);
        if let Some(label) = summary.experiment_label.clone() {
            by_label.entry(label).or_default().push(summary);
        } else {
            unlabeled_experiment_count += 1;
        }
    }

    let mut groups = by_label
        .into_iter()
        .map(|(label, summaries)| {
            aggregate_yuzu_focused_region_byte_experiment_label(&label, &summaries)
        })
        .collect::<Vec<_>>();
    groups.sort_by(|left, right| {
        right
            .latest_captured_at_unix_ms
            .cmp(&left.latest_captured_at_unix_ms)
            .then_with(|| right.experiment_count.cmp(&left.experiment_count))
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| left.label.cmp(&right.label))
    });

    YuzuFocusedRegionByteExperimentLabelInventorySummary {
        root_directory: root_directory.clone(),
        group_count: groups.len(),
        unlabeled_experiment_count,
        groups,
    }
}

pub(crate) fn compare_yuzu_focused_region_byte_experiment_labels(
    summary: &YuzuFocusedRegionByteExperimentLabelInventorySummary,
    baseline_label: &str,
    target_label: &str,
) -> Result<YuzuFocusedRegionByteExperimentLabelComparisonReport, String> {
    let baseline = summary
        .groups
        .iter()
        .find(|group| group.label == baseline_label)
        .cloned()
        .ok_or_else(|| format!("no focused region byte experiment label group found: {baseline_label}"))?;
    let target = summary
        .groups
        .iter()
        .find(|group| group.label == target_label)
        .cloned()
        .ok_or_else(|| format!("no focused region byte experiment label group found: {target_label}"))?;

    let comparison = compare_yuzu_focused_region_byte_series_summaries(
        &YuzuFocusedRegionByteSeriesSummary {
            directory: summary.root_directory.join(format!("label-{baseline_label}")),
            snapshot_count: baseline.snapshot_count,
            earliest_captured_at_unix_ms: baseline.earliest_captured_at_unix_ms,
            latest_captured_at_unix_ms: baseline.latest_captured_at_unix_ms,
            region_volatility: baseline.region_volatility.clone(),
        },
        &YuzuFocusedRegionByteSeriesSummary {
            directory: summary.root_directory.join(format!("label-{target_label}")),
            snapshot_count: target.snapshot_count,
            earliest_captured_at_unix_ms: target.earliest_captured_at_unix_ms,
            latest_captured_at_unix_ms: target.latest_captured_at_unix_ms,
            region_volatility: target.region_volatility.clone(),
        },
    );

    Ok(YuzuFocusedRegionByteExperimentLabelComparisonReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        baseline_summary: baseline,
        target_summary: target,
        comparison,
    })
}
