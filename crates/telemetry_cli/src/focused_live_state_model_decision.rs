use std::{collections::BTreeMap, path::PathBuf};

use super::live_state_model_live::read_yuzu_focused_region_byte_probe_state_model_report;
use super::live_state_model_series::load_and_summarize_yuzu_focused_region_byte_probe_state_model_snapshot_directory;
use super::types::*;

fn classify_offset_decision(
    region_decision: &str,
    region_role: &str,
    live_changed_transition_count: Option<usize>,
    live_total_differing_byte_count: Option<usize>,
) -> &'static str {
    match region_decision {
        "integrate_now" => "integrate_now",
        "watch_live" => {
            if region_role == "match_bias"
                && live_changed_transition_count.unwrap_or(0) > 0
                && live_total_differing_byte_count.unwrap_or(0) >= 4
            {
                "watch_live"
            } else {
                "capture_gap"
            }
        }
        _ => "capture_gap",
    }
}

fn classify_region_decision(
    region: &YuzuFocusedRegionByteProbeStateModelRegion,
    volatility: Option<&YuzuFocusedRegionByteProbeStateModelSeriesRegionVolatility>,
) -> (&'static str, String) {
    match region.role.as_str() {
        "shared_gameplay" => {
            if region.model_score >= 0.65 {
                (
                    "integrate_now",
                    "present in both training and match summaries with strong overlap".to_string(),
                )
            } else if volatility
                .map(|entry| entry.changed_transition_count > 0)
                .unwrap_or(false)
            {
                (
                    "watch_live",
                    "shared between training and match, but still volatile over the short live window"
                        .to_string(),
                )
            } else {
                (
                    "capture_gap",
                    "shared overlap exists, but the score is too weak to treat as a stable gameplay anchor"
                        .to_string(),
                )
            }
        }
        "match_bias" => match volatility {
            Some(entry)
                if region.model_score >= 0.7
                    && entry.changed_transition_count > 0
                    && entry.total_differing_byte_count >= 8 =>
            {
                (
                    "integrate_now",
                    "match-biased and already moving in the live watch-series like a real gameplay counter"
                        .to_string(),
                )
            }
            Some(entry) if region.model_score >= 0.6 => {
                if entry.changed_transition_count == 0 {
                    (
                        "watch_live",
                        "match-biased, but it stayed stable over the short live watch-series and should be monitored longer"
                            .to_string(),
                    )
                } else {
                    (
                        "watch_live",
                        "match-biased and live-changing, but the evidence is not strong enough yet for immediate integration"
                            .to_string(),
                    )
                }
            }
            None if region.model_score >= 0.7 => (
                "watch_live",
                "match-biased, but it still needs live watch-series validation".to_string(),
            ),
            _ => (
                "capture_gap",
                "match-biased evidence is still too weak for runtime integration".to_string(),
            ),
        },
        "training_bias" => (
            "capture_gap",
            "training-only bias suggests a missing dynamic training label before integration"
                .to_string(),
        ),
        other => (
            "capture_gap",
            format!("unsupported state-model role '{other}' should not be integrated automatically"),
        ),
    }
}

fn build_decision_offset(
    offset: &YuzuFocusedRegionByteProbeStateModelOffset,
    region_role: &str,
    region_decision: &str,
    volatility: Option<&YuzuFocusedRegionByteProbeStateModelSeriesOffsetVolatility>,
) -> YuzuFocusedRegionByteProbeStateModelDecisionOffset {
    let live_changed_transition_count = volatility.map(|entry| entry.changed_transition_count);
    let live_total_differing_byte_count = volatility.map(|entry| entry.total_differing_byte_count);
    let live_max_differing_byte_count = volatility.map(|entry| entry.max_differing_byte_count);

    YuzuFocusedRegionByteProbeStateModelDecisionOffset {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        classifications: offset.classifications.clone(),
        model_score: offset.model_score,
        live_changed_transition_count,
        live_total_differing_byte_count,
        live_max_differing_byte_count,
        decision: classify_offset_decision(
            region_decision,
            region_role,
            live_changed_transition_count,
            live_total_differing_byte_count,
        )
        .to_string(),
    }
}

fn build_decision_region(
    region: &YuzuFocusedRegionByteProbeStateModelRegion,
    volatility: Option<&YuzuFocusedRegionByteProbeStateModelSeriesRegionVolatility>,
) -> YuzuFocusedRegionByteProbeStateModelDecisionRegion {
    let (decision, reason) = classify_region_decision(region, volatility);
    let volatility_offsets = volatility
        .map(|entry| {
            entry
                .top_offsets
                .iter()
                .map(|offset| (offset.offset, offset))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();

    let top_offsets = region
        .top_offsets
        .iter()
        .map(|offset| {
            build_decision_offset(
                offset,
                &region.role,
                decision,
                volatility_offsets.get(&offset.offset).copied(),
            )
        })
        .collect();

    YuzuFocusedRegionByteProbeStateModelDecisionRegion {
        role: region.role.clone(),
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        classifications: region.classifications.clone(),
        training_present: region.training_present,
        match_present: region.match_present,
        training_occurrence_count: region.training_occurrence_count,
        match_occurrence_count: region.match_occurrence_count,
        training_max_combined_score: region.training_max_combined_score,
        match_max_combined_score: region.match_max_combined_score,
        model_score: region.model_score,
        live_snapshot_presence_count: volatility.map(|entry| entry.snapshot_presence_count),
        live_transition_count: volatility.map(|entry| entry.transition_count),
        live_changed_transition_count: volatility.map(|entry| entry.changed_transition_count),
        live_total_differing_offset_count: volatility.map(|entry| entry.total_differing_offset_count),
        live_total_differing_byte_count: volatility.map(|entry| entry.total_differing_byte_count),
        live_max_offset_differing_byte_count: volatility
            .map(|entry| entry.max_offset_differing_byte_count),
        decision: decision.to_string(),
        reason,
        top_offsets,
    }
}

fn sort_decision_regions(regions: &mut [YuzuFocusedRegionByteProbeStateModelDecisionRegion]) {
    regions.sort_by(|left, right| {
        right
            .model_score
            .total_cmp(&left.model_score)
            .then_with(|| {
                right
                    .live_changed_transition_count
                    .unwrap_or(0)
                    .cmp(&left.live_changed_transition_count.unwrap_or(0))
            })
            .then_with(|| {
                right
                    .live_total_differing_byte_count
                    .unwrap_or(0)
                    .cmp(&left.live_total_differing_byte_count.unwrap_or(0))
            })
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
}

fn recommend_next_action(
    report: &YuzuFocusedRegionByteProbeStateModelReport,
    integration_ready_regions: &[YuzuFocusedRegionByteProbeStateModelDecisionRegion],
    live_watch_regions: &[YuzuFocusedRegionByteProbeStateModelDecisionRegion],
    capture_gap_regions: &[YuzuFocusedRegionByteProbeStateModelDecisionRegion],
) -> YuzuFocusedRegionByteProbeStateModelNextAction {
    if !integration_ready_regions.is_empty() {
        let rationale = if report.shared_gameplay_regions.is_empty() {
            format!(
                "{} synthesized region(s) are already strong enough to wire into the live runtime path now; a dynamic training label can remain a later refinement",
                integration_ready_regions.len()
            )
        } else {
            format!(
                "{} synthesized region(s) are strong enough to wire into the live runtime path now",
                integration_ready_regions.len()
            )
        };
        return YuzuFocusedRegionByteProbeStateModelNextAction {
            action: "begin_runtime_integration".to_string(),
            rationale,
            suggested_target_label: None,
            required_game_state: None,
        };
    }

    if report.shared_gameplay_regions.is_empty() {
        return YuzuFocusedRegionByteProbeStateModelNextAction {
            action: "capture_new_label".to_string(),
            rationale: "the current model isolates match-biased live counters, but it still has zero shared gameplay regions between training_idle and match_live".to_string(),
            suggested_target_label: Some("training_active".to_string()),
            required_game_state: Some(
                "Ultimate open in training mode while a repeatable movement, attack, or defensive loop is occurring".to_string(),
            ),
        };
    }

    if !live_watch_regions.is_empty() {
        return YuzuFocusedRegionByteProbeStateModelNextAction {
            action: "expand_live_watch_series".to_string(),
            rationale: format!(
                "{} region(s) are promising, but they need a longer live watch-series before integration",
                live_watch_regions.len()
            ),
            suggested_target_label: None,
            required_game_state: Some(
                "Hold Ultimate in the target gameplay state while a longer live watch-series is captured".to_string(),
            ),
        };
    }

    YuzuFocusedRegionByteProbeStateModelNextAction {
        action: "capture_new_label".to_string(),
        rationale: format!(
            "{} region(s) still point at missing coverage rather than integration-ready state",
            capture_gap_regions.len()
        ),
        suggested_target_label: Some("training_active".to_string()),
        required_game_state: Some(
            "Ultimate open in training mode while a repeatable movement, attack, or defensive loop is occurring".to_string(),
        ),
    }
}

pub(crate) fn analyze_yuzu_focused_region_byte_probe_state_model(
    source_report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateModelReport,
    source_series_directory: Option<&PathBuf>,
    series_summary: Option<&YuzuFocusedRegionByteProbeStateModelSeriesSummary>,
) -> Result<YuzuFocusedRegionByteProbeStateModelDecisionReport, String> {
    let volatility_by_region = series_summary
        .map(|summary| {
            summary
                .region_volatility
                .iter()
                .map(|region| ((region.base_address, region.end_address), region))
                .collect::<BTreeMap<_, _>>()
        })
        .unwrap_or_default();

    let all_regions = report
        .shared_gameplay_regions
        .iter()
        .chain(report.training_bias_regions.iter())
        .chain(report.match_bias_regions.iter())
        .collect::<Vec<_>>();

    let mut integration_ready_regions = Vec::new();
    let mut live_watch_regions = Vec::new();
    let mut capture_gap_regions = Vec::new();

    for region in all_regions {
        let decision_region = build_decision_region(
            region,
            volatility_by_region
                .get(&(region.base_address, region.end_address))
                .copied(),
        );
        match decision_region.decision.as_str() {
            "integrate_now" => integration_ready_regions.push(decision_region),
            "watch_live" => live_watch_regions.push(decision_region),
            _ => capture_gap_regions.push(decision_region),
        }
    }

    sort_decision_regions(&mut integration_ready_regions);
    sort_decision_regions(&mut live_watch_regions);
    sort_decision_regions(&mut capture_gap_regions);

    let next_action = recommend_next_action(
        report,
        &integration_ready_regions,
        &live_watch_regions,
        &capture_gap_regions,
    );

    Ok(YuzuFocusedRegionByteProbeStateModelDecisionReport {
        source_report_path: source_report_path.clone(),
        source_series_directory: source_series_directory.cloned(),
        root_directory: report.root_directory.clone(),
        baseline_label: report.baseline_label.clone(),
        training_label: report.training_summary.target_label.clone(),
        match_label: report.match_summary.target_label.clone(),
        shared_gameplay_region_count: report.shared_gameplay_regions.len(),
        training_bias_region_count: report.training_bias_regions.len(),
        match_bias_region_count: report.match_bias_regions.len(),
        integration_ready_regions,
        live_watch_regions,
        capture_gap_regions,
        next_action,
    })
}

pub(crate) fn analyze_yuzu_focused_region_byte_probe_state_model_from_paths(
    source_report_path: &PathBuf,
    source_series_directory: Option<&PathBuf>,
) -> Result<YuzuFocusedRegionByteProbeStateModelDecisionReport, String> {
    let report = read_yuzu_focused_region_byte_probe_state_model_report(source_report_path)?;
    let series_summary = source_series_directory
        .map(load_and_summarize_yuzu_focused_region_byte_probe_state_model_snapshot_directory)
        .transpose()?;
    analyze_yuzu_focused_region_byte_probe_state_model(
        source_report_path,
        &report,
        source_series_directory,
        series_summary.as_ref(),
    )
}
