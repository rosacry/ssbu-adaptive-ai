use std::collections::{BTreeMap, BTreeSet};

use super::types::*;
use crate::util::{intersect_sorted, union_sorted};

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

fn find_state_candidate_label_pair_summary<'a>(
    summary: &'a YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary,
    baseline_label: &str,
    target_label: &str,
) -> Result<&'a YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary, String> {
    summary
        .groups
        .iter()
        .find(|group| group.baseline_label == baseline_label && group.target_label == target_label)
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state candidate label pair found for {} -> {}",
                baseline_label, target_label
            )
        })
}

fn classify_state_model_region_role(
    training: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
    match_live: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
) -> &'static str {
    match (training, match_live) {
        (Some(training), Some(match_live)) => {
            let common_classifications =
                intersect_sorted(&training.classifications, &match_live.classifications);
            let score_delta = (training.max_combined_score - match_live.max_combined_score).abs();
            let occurrence_delta = training
                .occurrence_count
                .abs_diff(match_live.occurrence_count);

            if !common_classifications.is_empty() && score_delta <= 0.15 && occurrence_delta <= 1 {
                "shared_gameplay"
            } else if match_live.max_combined_score >= training.max_combined_score {
                "match_bias"
            } else {
                "training_bias"
            }
        }
        (Some(_), None) => "training_bias",
        (None, Some(_)) => "match_bias",
        (None, None) => "shared_gameplay",
    }
}

fn score_shared_region(
    training: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion,
    match_live: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion,
) -> f64 {
    let average_score = (training.max_combined_score + match_live.max_combined_score) / 2.0;
    let score_delta = (training.max_combined_score - match_live.max_combined_score).abs();
    let max_occurrence = training.occurrence_count.max(match_live.occurrence_count) as f64;
    let occurrence_balance = if max_occurrence == 0.0 {
        0.0
    } else {
        training.occurrence_count.min(match_live.occurrence_count) as f64 / max_occurrence
    };
    let common_classifications =
        intersect_sorted(&training.classifications, &match_live.classifications);
    let common_bonus = if common_classifications.is_empty() {
        0.0
    } else {
        0.1
    };

    round3(clamp01(
        average_score * 0.65 + occurrence_balance * 0.2 + common_bonus + (1.0 - score_delta) * 0.05,
    ))
}

fn score_bias_region(
    dominant: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion,
    secondary: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
) -> f64 {
    let secondary_score = secondary.map(|region| region.max_combined_score).unwrap_or(0.0);
    let dominant_score = dominant.max_combined_score;
    let score_delta = (dominant_score - secondary_score).max(0.0);
    let presence_bonus = if secondary.is_none() { 0.1 } else { 0.0 };

    round3(clamp01(
        dominant_score * 0.7 + score_delta * 0.2 + presence_bonus + 0.05,
    ))
}

fn score_shared_offset(
    training: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset,
    match_live: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset,
) -> f64 {
    let average_score = (training.max_combined_score + match_live.max_combined_score) / 2.0;
    let score_delta = (training.max_combined_score - match_live.max_combined_score).abs();
    let max_occurrence = training.occurrence_count.max(match_live.occurrence_count) as f64;
    let occurrence_balance = if max_occurrence == 0.0 {
        0.0
    } else {
        training.occurrence_count.min(match_live.occurrence_count) as f64 / max_occurrence
    };
    let common_classifications =
        intersect_sorted(&training.classifications, &match_live.classifications);
    let common_bonus = if common_classifications.is_empty() {
        0.0
    } else {
        0.1
    };

    round3(clamp01(
        average_score * 0.65 + occurrence_balance * 0.2 + common_bonus + (1.0 - score_delta) * 0.05,
    ))
}

fn score_bias_offset(
    dominant: &YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset,
    secondary: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
) -> f64 {
    let secondary_score = secondary.map(|offset| offset.max_combined_score).unwrap_or(0.0);
    let dominant_score = dominant.max_combined_score;
    let score_delta = (dominant_score - secondary_score).max(0.0);
    let presence_bonus = if secondary.is_none() { 0.1 } else { 0.0 };

    round3(clamp01(
        dominant_score * 0.7 + score_delta * 0.2 + presence_bonus + 0.05,
    ))
}

fn build_state_model_offset(
    role: &str,
    region_base_address: u64,
    training: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
    match_live: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
) -> YuzuFocusedRegionByteProbeStateModelOffset {
    let offset = training
        .map(|offset| offset.offset)
        .or_else(|| match_live.map(|offset| offset.offset))
        .expect("state model offset requires training or match candidate");
    let address = training
        .map(|offset| offset.address)
        .or_else(|| match_live.map(|offset| offset.address))
        .unwrap_or_else(|| region_base_address.saturating_add(offset as u64));
    let classifications = union_sorted(
        training.map(|offset| offset.classifications.as_slice()).unwrap_or(&[]),
        match_live.map(|offset| offset.classifications.as_slice()).unwrap_or(&[]),
    );
    let training_occurrence_count = training.map(|offset| offset.occurrence_count).unwrap_or(0);
    let match_occurrence_count = match_live.map(|offset| offset.occurrence_count).unwrap_or(0);
    let training_max_combined_score =
        training.map(|offset| offset.max_combined_score).unwrap_or(0.0);
    let match_max_combined_score = match_live
        .map(|offset| offset.max_combined_score)
        .unwrap_or(0.0);

    let model_score = match role {
        "shared_gameplay" => score_shared_offset(
            training.expect("shared gameplay offset requires training candidate"),
            match_live.expect("shared gameplay offset requires match candidate"),
        ),
        "match_bias" => score_bias_offset(
            match_live.expect("match-bias offset requires match candidate"),
            training,
        ),
        "training_bias" => score_bias_offset(
            training.expect("training-bias offset requires training candidate"),
            match_live,
        ),
        other => panic!("unsupported state model role: {other}"),
    };

    YuzuFocusedRegionByteProbeStateModelOffset {
        offset,
        offset_hex: training
            .map(|offset| offset.offset_hex.clone())
            .or_else(|| match_live.map(|offset| offset.offset_hex.clone()))
            .unwrap_or_else(|| format!("0x{offset:X}")),
        address,
        address_hex: training
            .map(|offset| offset.address_hex.clone())
            .or_else(|| match_live.map(|offset| offset.address_hex.clone()))
            .unwrap_or_else(|| format!("0x{address:X}")),
        classifications,
        training_occurrence_count,
        match_occurrence_count,
        training_max_combined_score,
        match_max_combined_score,
        model_score,
    }
}

fn build_state_model_region(
    role: &str,
    training: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
    match_live: Option<&YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
    top_offsets_per_region: usize,
) -> YuzuFocusedRegionByteProbeStateModelRegion {
    let base_address = training
        .map(|region| region.base_address)
        .or_else(|| match_live.map(|region| region.base_address))
        .expect("state model region requires training or match candidate");
    let end_address = training
        .map(|region| region.end_address)
        .or_else(|| match_live.map(|region| region.end_address))
        .expect("state model region requires training or match candidate");
    let classifications = union_sorted(
        training.map(|region| region.classifications.as_slice()).unwrap_or(&[]),
        match_live.map(|region| region.classifications.as_slice()).unwrap_or(&[]),
    );
    let signatures = union_sorted(
        training.map(|region| region.signatures.as_slice()).unwrap_or(&[]),
        match_live.map(|region| region.signatures.as_slice()).unwrap_or(&[]),
    );
    let training_occurrence_count = training.map(|region| region.occurrence_count).unwrap_or(0);
    let match_occurrence_count = match_live.map(|region| region.occurrence_count).unwrap_or(0);
    let training_max_combined_score =
        training.map(|region| region.max_combined_score).unwrap_or(0.0);
    let match_max_combined_score = match_live
        .map(|region| region.max_combined_score)
        .unwrap_or(0.0);

    let model_score = match role {
        "shared_gameplay" => score_shared_region(
            training.expect("shared gameplay region requires training candidate"),
            match_live.expect("shared gameplay region requires match candidate"),
        ),
        "match_bias" => score_bias_region(
            match_live.expect("match-bias region requires match candidate"),
            training,
        ),
        "training_bias" => score_bias_region(
            training.expect("training-bias region requires training candidate"),
            match_live,
        ),
        other => panic!("unsupported state model role: {other}"),
    };

    let training_offsets = training
        .map(|region| {
            region
                .top_offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();
    let match_offsets = match_live
        .map(|region| {
            region
                .top_offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();

    let offset_keys = match role {
        "shared_gameplay" => training_offsets
            .keys()
            .filter(|offset| match_offsets.contains_key(offset))
            .copied()
            .collect::<BTreeSet<_>>(),
        "match_bias" => match_offsets
            .keys()
            .copied()
            .collect::<BTreeSet<_>>(),
        "training_bias" => training_offsets
            .keys()
            .copied()
            .collect::<BTreeSet<_>>(),
        other => panic!("unsupported state model role: {other}"),
    };

    let mut top_offsets = offset_keys
        .into_iter()
        .map(|offset| {
            build_state_model_offset(
                role,
                base_address,
                training_offsets.get(&offset).copied(),
                match_offsets.get(&offset).copied(),
            )
        })
        .collect::<Vec<_>>();
    top_offsets.sort_by(|left, right| {
        right
            .model_score
            .total_cmp(&left.model_score)
            .then_with(|| {
                right
                    .match_max_combined_score
                    .total_cmp(&left.match_max_combined_score)
            })
            .then_with(|| {
                right
                    .training_max_combined_score
                    .total_cmp(&left.training_max_combined_score)
            })
            .then_with(|| left.offset.cmp(&right.offset))
    });
    top_offsets.truncate(top_offsets_per_region);

    YuzuFocusedRegionByteProbeStateModelRegion {
        role: role.to_string(),
        base_address,
        base_address_hex: training
            .map(|region| region.base_address_hex.clone())
            .or_else(|| match_live.map(|region| region.base_address_hex.clone()))
            .unwrap_or_else(|| format!("0x{base_address:X}")),
        end_address,
        end_address_hex: training
            .map(|region| region.end_address_hex.clone())
            .or_else(|| match_live.map(|region| region.end_address_hex.clone()))
            .unwrap_or_else(|| format!("0x{end_address:X}")),
        signatures,
        selection_reason: training
            .map(|region| region.selection_reason.clone())
            .filter(|reason| reason != "unknown")
            .or_else(|| {
                match_live
                    .map(|region| region.selection_reason.clone())
                    .filter(|reason| reason != "unknown")
            })
            .unwrap_or_else(|| "unknown".to_string()),
        classifications,
        training_present: training.is_some(),
        match_present: match_live.is_some(),
        training_occurrence_count,
        match_occurrence_count,
        training_max_combined_score,
        match_max_combined_score,
        model_score,
        top_offsets,
    }
}

fn sort_state_model_regions(regions: &mut [YuzuFocusedRegionByteProbeStateModelRegion]) {
    regions.sort_by(|left, right| {
        right
            .model_score
            .total_cmp(&left.model_score)
            .then_with(|| {
                right
                    .match_max_combined_score
                    .total_cmp(&left.match_max_combined_score)
            })
            .then_with(|| {
                right
                    .training_max_combined_score
                    .total_cmp(&left.training_max_combined_score)
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
}

pub(crate) fn synthesize_yuzu_focused_region_byte_probe_state_model(
    summary: &YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary,
    baseline_label: &str,
    training_label: &str,
    match_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeStateModelReport, String> {
    let training_summary =
        find_state_candidate_label_pair_summary(summary, baseline_label, training_label)?.clone();
    let match_summary =
        find_state_candidate_label_pair_summary(summary, baseline_label, match_label)?.clone();

    let training_regions = training_summary
        .top_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let match_regions = match_summary
        .top_regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let region_keys = training_regions
        .keys()
        .chain(match_regions.keys())
        .copied()
        .collect::<BTreeSet<_>>();

    let mut shared_gameplay_regions = Vec::new();
    let mut training_bias_regions = Vec::new();
    let mut match_bias_regions = Vec::new();

    for region_key in region_keys {
        let training_region = training_regions.get(&region_key).copied();
        let match_region = match_regions.get(&region_key).copied();
        let role = classify_state_model_region_role(training_region, match_region);
        let region =
            build_state_model_region(role, training_region, match_region, top_offsets_per_region);
        match role {
            "shared_gameplay" => shared_gameplay_regions.push(region),
            "training_bias" => training_bias_regions.push(region),
            "match_bias" => match_bias_regions.push(region),
            other => return Err(format!("unsupported synthesized state-model role: {other}")),
        }
    }

    sort_state_model_regions(&mut shared_gameplay_regions);
    sort_state_model_regions(&mut training_bias_regions);
    sort_state_model_regions(&mut match_bias_regions);
    shared_gameplay_regions.truncate(top_regions);
    training_bias_regions.truncate(top_regions);
    match_bias_regions.truncate(top_regions);

    let mut integration_watchlist = shared_gameplay_regions
        .iter()
        .cloned()
        .chain(match_bias_regions.iter().cloned())
        .collect::<Vec<_>>();
    sort_state_model_regions(&mut integration_watchlist);
    integration_watchlist.truncate(top_regions);

    Ok(YuzuFocusedRegionByteProbeStateModelReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        training_summary,
        match_summary,
        top_regions,
        top_offsets_per_region,
        shared_gameplay_regions,
        training_bias_regions,
        match_bias_regions,
        integration_watchlist,
    })
}
