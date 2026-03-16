use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::types::*;

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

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

fn decode_scalar_bytes(view: &YuzuFocusedRegionByteProbeScalarView) -> Result<Vec<u8>, String> {
    if !view.bytes.is_empty() {
        return Ok(view.bytes.clone());
    }
    decode_preview_hex(&view.preview_hex)
}

fn distinct_count_u64(values: &[u64]) -> usize {
    values.iter().copied().collect::<BTreeSet<_>>().len()
}

fn changed_transition_count_u64(values: &[u64]) -> usize {
    values.windows(2).filter(|window| window[0] != window[1]).count()
}

fn monotonic_non_decreasing_u64(values: &[u64]) -> bool {
    values.windows(2).all(|window| window[0] <= window[1])
}

fn max_step_u64(values: &[u64]) -> u64 {
    values
        .windows(2)
        .map(|window| window[1].abs_diff(window[0]))
        .max()
        .unwrap_or(0)
}

fn build_integer_interpretations(
    kind_prefix: &str,
    values: &[u64],
    small_enum_max: u64,
) -> Vec<YuzuFocusedRegionByteProbeLiveScalarInterpretation> {
    if values.is_empty() {
        return Vec::new();
    }

    let sample_count = values.len();
    let distinct_value_count = distinct_count_u64(values);
    let changed_transition_count = changed_transition_count_u64(values);
    let monotonic_non_decreasing = monotonic_non_decreasing_u64(values);
    let min_value = values.iter().copied().min().unwrap_or(0);
    let max_value = values.iter().copied().max().unwrap_or(0);
    let range = max_value.saturating_sub(min_value);
    let max_step = max_step_u64(values);
    let mut interpretations = Vec::new();

    if distinct_value_count == 1 {
        interpretations.push(YuzuFocusedRegionByteProbeLiveScalarInterpretation {
            kind: format!("{kind_prefix}_constant"),
            sample_count,
            distinct_value_count,
            changed_transition_count,
            monotonic_non_decreasing,
            min_value_text: min_value.to_string(),
            max_value_text: max_value.to_string(),
            score: 0.2,
        });
    }

    if changed_transition_count > 0 && max_value <= 1 && distinct_value_count <= 2 {
        interpretations.push(YuzuFocusedRegionByteProbeLiveScalarInterpretation {
            kind: format!("{kind_prefix}_boolean"),
            sample_count,
            distinct_value_count,
            changed_transition_count,
            monotonic_non_decreasing,
            min_value_text: min_value.to_string(),
            max_value_text: max_value.to_string(),
            score: 0.95,
        });
    }

    if changed_transition_count > 0 && distinct_value_count <= 8 && range <= small_enum_max {
        interpretations.push(YuzuFocusedRegionByteProbeLiveScalarInterpretation {
            kind: format!("{kind_prefix}_small_enum"),
            sample_count,
            distinct_value_count,
            changed_transition_count,
            monotonic_non_decreasing,
            min_value_text: min_value.to_string(),
            max_value_text: max_value.to_string(),
            score: round3(
                (0.72 + (changed_transition_count as f64 * 0.03) - (distinct_value_count as f64 * 0.01))
                    .clamp(0.0, 0.9),
            ),
        });
    }

    if changed_transition_count > 0 && monotonic_non_decreasing && max_step <= 16 {
        interpretations.push(YuzuFocusedRegionByteProbeLiveScalarInterpretation {
            kind: format!("{kind_prefix}_counter"),
            sample_count,
            distinct_value_count,
            changed_transition_count,
            monotonic_non_decreasing,
            min_value_text: min_value.to_string(),
            max_value_text: max_value.to_string(),
            score: if max_value <= 10_000 { 0.93 } else { 0.86 },
        });
    }

    if changed_transition_count > 0 {
        interpretations.push(YuzuFocusedRegionByteProbeLiveScalarInterpretation {
            kind: format!("{kind_prefix}_dynamic"),
            sample_count,
            distinct_value_count,
            changed_transition_count,
            monotonic_non_decreasing,
            min_value_text: min_value.to_string(),
            max_value_text: max_value.to_string(),
            score: round3(
                (0.35
                    + (changed_transition_count as f64 * 0.05)
                    + if monotonic_non_decreasing { 0.1 } else { 0.0 })
                .clamp(0.0, 0.75),
            ),
        });
    }

    interpretations.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| right.changed_transition_count.cmp(&left.changed_transition_count))
            .then_with(|| left.kind.cmp(&right.kind))
    });
    interpretations.dedup_by(|left, right| left.kind == right.kind);
    interpretations
}

fn build_offset_scalar_analysis(
    offset: usize,
    address: u64,
    samples: &[YuzuFocusedRegionByteProbeScalarView],
    top_interpretations_per_offset: usize,
) -> Result<YuzuFocusedRegionByteProbeLiveScalarOffsetAnalysis, String> {
    let sample_count = samples.len();
    let mut observed_preview_hex = samples
        .iter()
        .map(|sample| sample.preview_hex.clone())
        .collect::<Vec<_>>();
    observed_preview_hex.sort();
    observed_preview_hex.dedup();

    let u8_values = samples
        .iter()
        .filter_map(|sample| sample.u8_value.map(u64::from))
        .collect::<Vec<_>>();
    let u16_values = samples
        .iter()
        .filter_map(|sample| sample.u16_le.map(u64::from))
        .collect::<Vec<_>>();
    let u32_values = samples
        .iter()
        .filter_map(|sample| sample.u32_le.map(u64::from))
        .collect::<Vec<_>>();

    let mut top_interpretations = Vec::new();
    top_interpretations.extend(build_integer_interpretations("u8", &u8_values, 0xFF));
    top_interpretations.extend(build_integer_interpretations("u16", &u16_values, 0xFFFF));
    top_interpretations.extend(build_integer_interpretations("u32", &u32_values, 0xFFFF));
    top_interpretations.sort_by(|left, right| {
        right
            .score
            .total_cmp(&left.score)
            .then_with(|| right.changed_transition_count.cmp(&left.changed_transition_count))
            .then_with(|| left.kind.cmp(&right.kind))
    });
    top_interpretations.truncate(top_interpretations_per_offset);

    Ok(YuzuFocusedRegionByteProbeLiveScalarOffsetAnalysis {
        offset,
        offset_hex: format!("0x{offset:X}"),
        address,
        address_hex: format!("0x{address:X}"),
        sample_count,
        observed_preview_hex,
        top_interpretations,
    })
}

pub(crate) fn analyze_yuzu_focused_region_byte_probe_live_series_scalars(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuFocusedRegionByteProbeLiveSnapshotReport)],
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
) -> Result<YuzuFocusedRegionByteProbeLiveScalarSeriesAnalysis, String> {
    let mut regions =
        BTreeMap::<(u64, u64), (String, String, Vec<String>, BTreeMap<usize, Vec<YuzuFocusedRegionByteProbeScalarView>>)>::new();

    for (_path, snapshot) in snapshots {
        for region in &snapshot.regions {
            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| {
                    (
                        region.base_address_hex.clone(),
                        region.end_address_hex.clone(),
                        region.signatures.clone(),
                        BTreeMap::new(),
                    )
                });
            if entry.2 != region.signatures {
                let mut signatures = entry.2.clone();
                signatures.extend(region.signatures.iter().cloned());
                signatures.sort();
                signatures.dedup();
                entry.2 = signatures;
            }
            for offset in &region.offsets {
                let bytes = decode_scalar_bytes(&offset.live)?;
                let view = YuzuFocusedRegionByteProbeScalarView {
                    address: offset.live.address,
                    address_hex: offset.live.address_hex.clone(),
                    byte_len: bytes.len(),
                    bytes: bytes.clone(),
                    preview_hex: offset.live.preview_hex.clone(),
                    u8_value: bytes.first().copied(),
                    u16_le: bytes.get(..2).map(|slice| u16::from_le_bytes([slice[0], slice[1]])),
                    u32_le: bytes
                        .get(..4)
                        .map(|slice| u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]])),
                    u64_le: bytes.get(..8).map(|slice| {
                        u64::from_le_bytes([
                            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6],
                            slice[7],
                        ])
                    }),
                    i32_le: offset.live.i32_le,
                    i64_le: offset.live.i64_le,
                    f32_le: offset.live.f32_le,
                    f64_le: offset.live.f64_le,
                };
                entry.3.entry(offset.offset).or_default().push(view);
            }
        }
    }

    let mut regions = regions
        .into_iter()
        .map(|((base_address, end_address), (base_address_hex, end_address_hex, signatures, offsets))| {
            let offset_count = offsets.len();
            let mut top_offsets = offsets
                .into_iter()
                .map(|(offset, samples)| {
                    build_offset_scalar_analysis(
                        offset,
                        base_address.saturating_add(offset as u64),
                        &samples,
                        top_interpretations_per_offset,
                    )
                })
                .collect::<Result<Vec<_>, String>>()?;
            top_offsets.sort_by(|left, right| {
                let left_score = left
                    .top_interpretations
                    .first()
                    .map(|interpretation| interpretation.score)
                    .unwrap_or(0.0);
                let right_score = right
                    .top_interpretations
                    .first()
                    .map(|interpretation| interpretation.score)
                    .unwrap_or(0.0);
                right_score
                    .total_cmp(&left_score)
                    .then_with(|| right.sample_count.cmp(&left.sample_count))
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            top_offsets.truncate(top_offsets_per_region);

            Ok(YuzuFocusedRegionByteProbeLiveScalarRegionAnalysis {
                base_address,
                base_address_hex,
                end_address,
                end_address_hex,
                signatures,
                selection_reason: "scalar_series".to_string(),
                offset_count,
                top_offsets,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    regions.sort_by(|left, right| {
        let left_score = left
            .top_offsets
            .first()
            .and_then(|offset| offset.top_interpretations.first())
            .map(|interpretation| interpretation.score)
            .unwrap_or(0.0);
        let right_score = right
            .top_offsets
            .first()
            .and_then(|offset| offset.top_interpretations.first())
            .map(|interpretation| interpretation.score)
            .unwrap_or(0.0);
        right_score
            .total_cmp(&left_score)
            .then_with(|| right.offset_count.cmp(&left.offset_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    regions.truncate(top_regions);

    Ok(YuzuFocusedRegionByteProbeLiveScalarSeriesAnalysis {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
        regions,
    })
}
