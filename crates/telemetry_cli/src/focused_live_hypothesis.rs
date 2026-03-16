use std::collections::BTreeMap;
use std::path::PathBuf;

use super::live_scalar::analyze_yuzu_focused_region_byte_probe_live_series_scalars;
use super::live_series::load_yuzu_focused_region_byte_probe_live_snapshot_directory;
use super::live_state_capture::read_yuzu_focused_region_byte_probe_state_candidate_experiment_report;
use super::types::*;

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn map_scalar_kind_to_field_kind(kind: Option<&str>, state_classification: &str) -> String {
    if let Some(kind) = kind {
        if kind.ends_with("_boolean") {
            return "flag".to_string();
        }
        if kind.ends_with("_small_enum") {
            return "enum".to_string();
        }
        if kind.ends_with("_counter") {
            return "counter".to_string();
        }
        if kind.ends_with("_constant") {
            return "constant".to_string();
        }
        if kind.ends_with("_dynamic") {
            return "dynamic_integer".to_string();
        }
    }

    match state_classification {
        "transition_anchor" => "transition_marker".to_string(),
        "live_counter" => "counter".to_string(),
        "live_only" => "dynamic_integer".to_string(),
        _ => "unknown".to_string(),
    }
}

pub(crate) fn analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_hypotheses(
    report_path: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisReport, String> {
    let report = read_yuzu_focused_region_byte_probe_state_candidate_experiment_report(report_path)?;
    analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_report_hypotheses(
        report_path,
        &report,
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
    )
}

pub(crate) fn analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_report_hypotheses(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisReport, String> {
    let snapshots =
        load_yuzu_focused_region_byte_probe_live_snapshot_directory(&report.series_directory)?;
    let scalar = analyze_yuzu_focused_region_byte_probe_live_series_scalars(
        &report.series_directory,
        &snapshots,
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
    )?;

    let scalar_regions = scalar
        .regions
        .iter()
        .map(|region| {
            (
                (region.base_address, region.end_address),
                region,
            )
        })
        .collect::<BTreeMap<_, _>>();

    let mut regions = report
        .result
        .candidate_regions
        .iter()
        .take(top_regions)
        .map(|candidate_region| {
            let scalar_region = scalar_regions
                .get(&(candidate_region.base_address, candidate_region.end_address))
                .copied();
            let scalar_offsets = scalar_region
                .map(|region| {
                    region
                        .top_offsets
                        .iter()
                        .map(|offset| (offset.offset, offset))
                        .collect::<BTreeMap<_, _>>()
                })
                .unwrap_or_default();

            let mut top_offsets = candidate_region
                .top_offsets
                .iter()
                .take(top_offsets_per_region)
                .map(|candidate_offset| {
                    let scalar_offset = scalar_offsets.get(&candidate_offset.offset).copied();
                    let top_scalar = scalar_offset
                        .and_then(|offset| offset.top_interpretations.first());
                    let scalar_kind = top_scalar.map(|interpretation| interpretation.kind.clone());
                    let scalar_score = top_scalar.map(|interpretation| interpretation.score);
                    let field_kind = map_scalar_kind_to_field_kind(
                        scalar_kind.as_deref(),
                        &candidate_offset.classification,
                    );
                    let confidence = round3(
                        (candidate_offset.score.combined * 0.65)
                            + scalar_score.unwrap_or(0.0) * 0.35,
                    );

                    YuzuFocusedRegionByteProbeStateHypothesisOffset {
                        offset: candidate_offset.offset,
                        offset_hex: candidate_offset.offset_hex.clone(),
                        address: candidate_offset.address,
                        address_hex: candidate_offset.address_hex.clone(),
                        state_classification: candidate_offset.classification.clone(),
                        scalar_kind,
                        field_kind,
                        confidence,
                        candidate_score: round3(candidate_offset.score.combined),
                        scalar_score: scalar_score.map(round3),
                        sample_count: scalar_offset.map(|offset| offset.sample_count).unwrap_or(0),
                        observed_preview_hex: scalar_offset
                            .map(|offset| offset.observed_preview_hex.clone())
                            .unwrap_or_default(),
                    }
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .confidence
                    .total_cmp(&left.confidence)
                    .then_with(|| left.offset.cmp(&right.offset))
            });

            let region_confidence = top_offsets
                .first()
                .map(|offset| offset.confidence)
                .unwrap_or_else(|| round3(candidate_region.score.combined));

            YuzuFocusedRegionByteProbeStateHypothesisRegion {
                base_address: candidate_region.base_address,
                base_address_hex: candidate_region.base_address_hex.clone(),
                end_address: candidate_region.end_address,
                end_address_hex: candidate_region.end_address_hex.clone(),
                signatures: candidate_region.signatures.clone(),
                selection_reason: candidate_region.selection_reason.clone(),
                region_classification: candidate_region.classification.clone(),
                confidence: region_confidence,
                top_offsets,
            }
        })
        .collect::<Vec<_>>();
    regions.sort_by(|left, right| {
        right
            .confidence
            .total_cmp(&left.confidence)
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    Ok(YuzuFocusedRegionByteProbeStateHypothesisReport {
        experiment_report_path: report_path.clone(),
        series_directory: report.series_directory.clone(),
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
        regions,
    })
}
