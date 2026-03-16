use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::union_sorted;

fn bounded_signal(count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        let count = count as f64;
        1.0 - (1.0 / (1.0 + count))
    }
}

fn round_score(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn classify_state_signal(historical_present: bool, live_present: bool) -> &'static str {
    match (historical_present, live_present) {
        (true, true) => "live_counter",
        (true, false) => "transition_anchor",
        (false, true) => "live_only",
        (false, false) => "weak_signal",
    }
}

fn build_state_signal_score(
    historical_presence_ratio: f64,
    live_change_ratio: f64,
    historical_intensity: f64,
    live_intensity: f64,
    classification: &str,
) -> YuzuFocusedRegionByteProbeStateSignalScore {
    let mut combined = (historical_presence_ratio * 0.45)
        + (live_change_ratio * 0.25)
        + (historical_intensity * 0.20)
        + (live_intensity * 0.10);
    combined += match classification {
        "live_counter" => 0.05,
        "transition_anchor" => 0.02,
        "live_only" => 0.01,
        _ => 0.0,
    };
    YuzuFocusedRegionByteProbeStateSignalScore {
        historical_presence_ratio: round_score(historical_presence_ratio),
        live_change_ratio: round_score(live_change_ratio),
        historical_intensity: round_score(historical_intensity),
        live_intensity: round_score(live_intensity),
        combined: round_score(combined.min(1.0)),
    }
}

#[derive(Default)]
struct OffsetAccumulator {
    offset_hex: String,
    address: u64,
    address_hex: String,
    historical_differing_experiment_count: usize,
    historical_total_differing_byte_count: usize,
    historical_max_differing_byte_count: usize,
    live_changed_transition_count: usize,
    live_total_differing_byte_count: usize,
    live_max_differing_byte_count: usize,
}

pub(crate) fn recommend_yuzu_focused_region_byte_probe_state_candidates(
    summary: &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    series: &YuzuFocusedRegionByteProbeLiveSeriesSummary,
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateReport, String> {
    let group = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == baseline_label && group.target_label == target_label
        })
        .ok_or_else(|| {
            format!(
                "no focused region byte probe live experiment label pair found for {} -> {}",
                baseline_label, target_label
            )
        })?;

    let historical_regions = group
        .top_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let live_regions = series
        .region_volatility
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let region_keys = historical_regions
        .keys()
        .chain(live_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let series_transition_count = series.snapshot_count.saturating_sub(1);

    let mut candidate_regions = Vec::new();
    for key in region_keys {
        let historical = historical_regions.get(&key).copied();
        let live = live_regions.get(&key).copied();

        let base_address = historical
            .map(|region| region.base_address)
            .or_else(|| live.map(|region| region.base_address))
            .expect("candidate region requires base address");
        let end_address = historical
            .map(|region| region.end_address)
            .or_else(|| live.map(|region| region.end_address))
            .expect("candidate region requires end address");
        let signatures = union_sorted(
            historical
                .map(|region| region.signatures.as_slice())
                .unwrap_or(&[]),
            live.map(|region| region.signatures.as_slice()).unwrap_or(&[]),
        );
        let selection_reason = historical
            .map(|region| region.selection_reason.clone())
            .filter(|reason| reason != "unknown")
            .or_else(|| {
                live.map(|region| region.selection_reason.clone())
                    .filter(|reason| reason != "unknown")
            })
            .unwrap_or_else(|| "unknown".to_string());

        let historical_present = historical
            .map(|region| region.differing_experiment_count > 0)
            .unwrap_or(false);
        let live_present = live
            .map(|region| region.changed_transition_count > 0)
            .unwrap_or(false);

        let mut offsets = BTreeMap::<usize, OffsetAccumulator>::new();
        if let Some(region) = historical {
            for offset in &region.top_offsets {
                let entry = offsets.entry(offset.offset).or_default();
                entry.offset_hex = offset.offset_hex.clone();
                entry.address = offset.address;
                entry.address_hex = offset.address_hex.clone();
                entry.historical_differing_experiment_count = offset.differing_experiment_count;
                entry.historical_total_differing_byte_count = offset.total_differing_byte_count;
                entry.historical_max_differing_byte_count = offset.max_differing_byte_count;
            }
        }
        if let Some(region) = live {
            for offset in &region.top_offsets {
                let entry = offsets.entry(offset.offset).or_default();
                if entry.offset_hex.is_empty() {
                    entry.offset_hex = offset.offset_hex.clone();
                }
                if entry.address == 0 {
                    entry.address = offset.address;
                }
                if entry.address_hex.is_empty() {
                    entry.address_hex = offset.address_hex.clone();
                }
                entry.live_changed_transition_count = offset.changed_transition_count;
                entry.live_total_differing_byte_count = offset.total_differing_byte_count;
                entry.live_max_differing_byte_count = offset.max_differing_byte_count;
            }
        }

        let mut top_offsets = offsets
            .into_iter()
            .map(|(offset, aggregate)| {
                let historical_presence_ratio = if group.experiment_count == 0 {
                    0.0
                } else {
                    aggregate.historical_differing_experiment_count as f64
                        / group.experiment_count as f64
                };
                let live_change_ratio = if series_transition_count == 0 {
                    0.0
                } else {
                    aggregate.live_changed_transition_count as f64 / series_transition_count as f64
                };
                let historical_intensity =
                    bounded_signal(aggregate.historical_total_differing_byte_count);
                let live_intensity = bounded_signal(aggregate.live_total_differing_byte_count);
                let classification = classify_state_signal(
                    aggregate.historical_differing_experiment_count > 0,
                    aggregate.live_changed_transition_count > 0,
                )
                .to_string();
                let score = build_state_signal_score(
                    historical_presence_ratio,
                    live_change_ratio,
                    historical_intensity,
                    live_intensity,
                    &classification,
                );

                YuzuFocusedRegionByteProbeStateCandidateOffset {
                    offset,
                    offset_hex: if aggregate.offset_hex.is_empty() {
                        format!("0x{offset:X}")
                    } else {
                        aggregate.offset_hex
                    },
                    address: aggregate.address,
                    address_hex: if aggregate.address_hex.is_empty() {
                        format!("0x{:X}", base_address.saturating_add(offset as u64))
                    } else {
                        aggregate.address_hex
                    },
                    classification,
                    historical_differing_experiment_count: aggregate
                        .historical_differing_experiment_count,
                    historical_total_differing_byte_count: aggregate
                        .historical_total_differing_byte_count,
                    historical_max_differing_byte_count: aggregate
                        .historical_max_differing_byte_count,
                    live_changed_transition_count: aggregate.live_changed_transition_count,
                    live_total_differing_byte_count: aggregate.live_total_differing_byte_count,
                    live_max_differing_byte_count: aggregate.live_max_differing_byte_count,
                    score,
                }
            })
            .collect::<Vec<_>>();
        top_offsets.sort_by(|left, right| {
            right
                .score
                .combined
                .total_cmp(&left.score.combined)
                .then_with(|| {
                    right
                        .historical_differing_experiment_count
                        .cmp(&left.historical_differing_experiment_count)
                })
                .then_with(|| {
                    right
                        .live_changed_transition_count
                        .cmp(&left.live_changed_transition_count)
                })
                .then_with(|| left.offset.cmp(&right.offset))
        });
        top_offsets.truncate(top_offsets_per_region);

        let classification = if top_offsets
            .iter()
            .any(|offset| offset.classification == "live_counter")
        {
            "live_counter".to_string()
        } else if top_offsets
            .iter()
            .any(|offset| offset.classification == "transition_anchor")
        {
            "transition_anchor".to_string()
        } else if top_offsets
            .iter()
            .any(|offset| offset.classification == "live_only")
        {
            "live_only".to_string()
        } else {
            classify_state_signal(historical_present, live_present).to_string()
        };
        let historical_presence_ratio = if group.experiment_count == 0 {
            0.0
        } else {
            historical
                .map(|region| region.differing_experiment_count as f64 / group.experiment_count as f64)
                .unwrap_or(0.0)
        };
        let live_change_ratio = if series_transition_count == 0 {
            0.0
        } else {
            live.map(|region| region.changed_transition_count as f64 / series_transition_count as f64)
                .unwrap_or(0.0)
        };
        let historical_intensity = bounded_signal(
            historical
                .map(|region| region.total_differing_byte_count)
                .unwrap_or(0),
        );
        let live_intensity =
            bounded_signal(live.map(|region| region.total_differing_byte_count).unwrap_or(0));
        let mut score = build_state_signal_score(
            historical_presence_ratio,
            live_change_ratio,
            historical_intensity,
            live_intensity,
            &classification,
        );
        if let Some(top_offset_score) = top_offsets.first().map(|offset| offset.score.combined) {
            score.combined = round_score((score.combined * 0.45 + top_offset_score * 0.55).min(1.0));
        }

        candidate_regions.push(YuzuFocusedRegionByteProbeStateCandidateRegion {
            base_address,
            base_address_hex: format!("0x{base_address:X}"),
            end_address,
            end_address_hex: format!("0x{end_address:X}"),
            region_size: usize::try_from(end_address.saturating_sub(base_address)).unwrap_or(0),
            signatures,
            selection_reason,
            classification,
            historical_differing_experiment_count: historical
                .map(|region| region.differing_experiment_count)
                .unwrap_or(0),
            historical_total_differing_offset_count: historical
                .map(|region| region.total_differing_offset_count)
                .unwrap_or(0),
            historical_total_differing_byte_count: historical
                .map(|region| region.total_differing_byte_count)
                .unwrap_or(0),
            live_snapshot_presence_count: live
                .map(|region| region.snapshot_presence_count)
                .unwrap_or(0),
            live_transition_count: live.map(|region| region.transition_count).unwrap_or(0),
            live_changed_transition_count: live
                .map(|region| region.changed_transition_count)
                .unwrap_or(0),
            live_total_differing_offset_count: live
                .map(|region| region.total_differing_offset_count)
                .unwrap_or(0),
            live_total_differing_byte_count: live
                .map(|region| region.total_differing_byte_count)
                .unwrap_or(0),
            score,
            top_offsets,
        });
    }

    candidate_regions.retain(|region| {
        region.historical_differing_experiment_count > 0
            || region.live_changed_transition_count > 0
            || region.top_offsets.iter().any(|offset| offset.score.combined > 0.0)
    });
    candidate_regions.sort_by(|left, right| {
        right
            .score
            .combined
            .total_cmp(&left.score.combined)
            .then_with(|| {
                right
                    .historical_differing_experiment_count
                    .cmp(&left.historical_differing_experiment_count)
            })
            .then_with(|| {
                right
                    .live_changed_transition_count
                    .cmp(&left.live_changed_transition_count)
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    candidate_regions.truncate(top_regions);

    Ok(YuzuFocusedRegionByteProbeStateCandidateReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        series_directory: series.directory.clone(),
        experiment_count: group.experiment_count,
        series_snapshot_count: series.snapshot_count,
        series_transition_count,
        top_regions,
        top_offsets_per_region,
        candidate_regions,
    })
}
