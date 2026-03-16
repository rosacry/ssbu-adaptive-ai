use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

use super::live_hypothesis::analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_report_hypotheses;
use super::live_state_inventory::load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports;
use super::types::*;
use crate::util::union_sorted;

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn optional_union(values: &[String], value: Option<&String>) -> Vec<String> {
    match value {
        Some(value) => union_sorted(values, std::slice::from_ref(value)),
        None => values.to_vec(),
    }
}

fn summarize_hypothesis_offset(
    offset: &YuzuFocusedRegionByteProbeStateHypothesisOffset,
) -> YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        state_classifications: vec![offset.state_classification.clone()],
        scalar_kinds: offset
            .scalar_kind
            .clone()
            .into_iter()
            .collect::<Vec<_>>(),
        field_kinds: vec![offset.field_kind.clone()],
        occurrence_count: 1,
        total_confidence: round3(offset.confidence),
        max_confidence: round3(offset.confidence),
        total_candidate_score: round3(offset.candidate_score),
        max_candidate_score: round3(offset.candidate_score),
        total_scalar_score: round3(offset.scalar_score.unwrap_or(0.0)),
        max_scalar_score: round3(offset.scalar_score.unwrap_or(0.0)),
    }
}

fn summarize_hypothesis_region(
    region: &YuzuFocusedRegionByteProbeStateHypothesisRegion,
) -> YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion {
    let mut top_offsets = region
        .top_offsets
        .iter()
        .map(summarize_hypothesis_offset)
        .collect::<Vec<_>>();
    top_offsets.sort_by(|left, right| {
        right
            .max_confidence
            .total_cmp(&left.max_confidence)
            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
            .then_with(|| left.offset.cmp(&right.offset))
    });

    let field_kinds = top_offsets
        .iter()
        .flat_map(|offset| offset.field_kinds.iter().cloned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        region_classifications: vec![region.region_classification.clone()],
        field_kinds,
        occurrence_count: 1,
        total_confidence: round3(region.confidence),
        max_confidence: round3(region.confidence),
        top_offsets,
    }
}

pub(crate) fn load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
    root_directory: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
) -> Result<
    Vec<(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
        YuzuFocusedRegionByteProbeStateHypothesisReport,
    )>,
    String,
> {
    let reports = load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
        root_directory,
    )?;
    reports
        .into_iter()
        .map(|(report_path, report)| {
            let hypothesis =
                analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_report_hypotheses(
                    &report_path,
                    &report,
                    top_regions,
                    top_offsets_per_region,
                    top_interpretations_per_offset,
                )?;
            Ok((report_path, report, hypothesis))
        })
        .collect()
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_hypothesis_experiment(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
    hypothesis: &YuzuFocusedRegionByteProbeStateHypothesisReport,
) -> YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryEntry {
    let mut top_hypothesis_regions = hypothesis
        .regions
        .iter()
        .map(summarize_hypothesis_region)
        .collect::<Vec<_>>();
    top_hypothesis_regions.sort_by(|left, right| {
        right
            .max_confidence
            .total_cmp(&left.max_confidence)
            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryEntry {
        report_path: report_path.clone(),
        experiment_directory: report.experiment_directory.clone(),
        root_directory: report.root_directory.clone(),
        baseline_label: report.baseline_label.clone(),
        target_label: report.target_label.clone(),
        series_directory: report.series_directory.clone(),
        series_snapshot_count: report.result.series_snapshot_count,
        series_transition_count: report.result.series_transition_count,
        top_regions: hypothesis.top_regions,
        top_offsets_per_region: hypothesis.top_offsets_per_region,
        top_interpretations_per_offset: hypothesis.top_interpretations_per_offset,
        hypothesis_region_count: hypothesis.regions.len(),
        top_hypothesis_regions,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_hypothesis_experiment_reports(
    root_directory: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
    reports: &[(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
        YuzuFocusedRegionByteProbeStateHypothesisReport,
    )],
) -> YuzuFocusedRegionByteProbeStateHypothesisExperimentInventorySummary {
    let mut entries = reports
        .iter()
        .map(|(report_path, report, hypothesis)| {
            summarize_yuzu_focused_region_byte_probe_state_hypothesis_experiment(
                report_path,
                report,
                hypothesis,
            )
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        let left_score = left
            .top_hypothesis_regions
            .first()
            .map(|region| region.max_confidence)
            .unwrap_or(0.0);
        let right_score = right
            .top_hypothesis_regions
            .first()
            .map(|region| region.max_confidence)
            .unwrap_or(0.0);
        right_score
            .total_cmp(&left_score)
            .then_with(|| right.hypothesis_region_count.cmp(&left.hypothesis_region_count))
            .then_with(|| left.report_path.cmp(&right.report_path))
    });

    let label_pair_count = entries
        .iter()
        .map(|entry| (entry.baseline_label.clone(), entry.target_label.clone()))
        .collect::<BTreeSet<_>>()
        .len();

    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventorySummary {
        root_directory: root_directory.clone(),
        experiment_count: entries.len(),
        label_pair_count,
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
        entries,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
    root_directory: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
    top_interpretations_per_offset: usize,
    reports: &[(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
        YuzuFocusedRegionByteProbeStateHypothesisReport,
    )],
) -> YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        state_classifications: Vec<String>,
        scalar_kinds: Vec<String>,
        field_kinds: Vec<String>,
        occurrence_count: usize,
        total_confidence: f64,
        max_confidence: f64,
        total_candidate_score: f64,
        max_candidate_score: f64,
        total_scalar_score: f64,
        max_scalar_score: f64,
    }

    #[derive(Clone, Default)]
    struct RegionAggregate {
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        region_classifications: Vec<String>,
        field_kinds: Vec<String>,
        occurrence_count: usize,
        total_confidence: f64,
        max_confidence: f64,
        offsets: BTreeMap<usize, OffsetAggregate>,
    }

    #[derive(Clone, Default)]
    struct GroupAggregate {
        report_paths: Vec<PathBuf>,
        total_series_snapshot_count: usize,
        total_series_transition_count: usize,
        regions: BTreeMap<(u64, u64), RegionAggregate>,
    }

    let mut groups = BTreeMap::<(String, String), GroupAggregate>::new();

    for (report_path, report, hypothesis) in reports {
        let group = groups
            .entry((report.baseline_label.clone(), report.target_label.clone()))
            .or_default();
        group.report_paths.push(report_path.clone());
        group.total_series_snapshot_count += report.result.series_snapshot_count;
        group.total_series_transition_count += report.result.series_transition_count;

        for region in &hypothesis.regions {
            let region_entry = group
                .regions
                .entry((region.base_address, region.end_address))
                .or_default();
            region_entry.base_address_hex = region.base_address_hex.clone();
            region_entry.end_address_hex = region.end_address_hex.clone();
            region_entry.signatures = union_sorted(&region_entry.signatures, &region.signatures);
            if region_entry.selection_reason.is_empty()
                || region_entry.selection_reason == "unknown"
            {
                region_entry.selection_reason = region.selection_reason.clone();
            }
            region_entry.region_classifications = union_sorted(
                &region_entry.region_classifications,
                std::slice::from_ref(&region.region_classification),
            );
            let region_field_kinds = region
                .top_offsets
                .iter()
                .map(|offset| offset.field_kind.clone())
                .collect::<Vec<_>>();
            region_entry.field_kinds =
                union_sorted(&region_entry.field_kinds, &region_field_kinds);
            region_entry.occurrence_count += 1;
            region_entry.total_confidence += region.confidence;
            region_entry.max_confidence = region_entry.max_confidence.max(region.confidence);

            for offset in &region.top_offsets {
                let offset_entry = region_entry.offsets.entry(offset.offset).or_default();
                offset_entry.offset_hex = offset.offset_hex.clone();
                offset_entry.address = offset.address;
                offset_entry.address_hex = offset.address_hex.clone();
                offset_entry.state_classifications = union_sorted(
                    &offset_entry.state_classifications,
                    std::slice::from_ref(&offset.state_classification),
                );
                offset_entry.scalar_kinds =
                    optional_union(&offset_entry.scalar_kinds, offset.scalar_kind.as_ref());
                offset_entry.field_kinds = union_sorted(
                    &offset_entry.field_kinds,
                    std::slice::from_ref(&offset.field_kind),
                );
                offset_entry.occurrence_count += 1;
                offset_entry.total_confidence += offset.confidence;
                offset_entry.max_confidence = offset_entry.max_confidence.max(offset.confidence);
                offset_entry.total_candidate_score += offset.candidate_score;
                offset_entry.max_candidate_score =
                    offset_entry.max_candidate_score.max(offset.candidate_score);
                let scalar_score = offset.scalar_score.unwrap_or(0.0);
                offset_entry.total_scalar_score += scalar_score;
                offset_entry.max_scalar_score =
                    offset_entry.max_scalar_score.max(scalar_score);
            }
        }
    }

    let mut groups = groups
        .into_iter()
        .map(|((baseline_label, target_label), group)| {
            let mut top_hypothesis_regions = group
                .regions
                .into_iter()
                .map(|((base_address, end_address), region)| {
                    let mut top_offsets = region
                        .offsets
                        .into_iter()
                        .map(|(offset, aggregate)| {
                            YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
                                offset,
                                offset_hex: aggregate.offset_hex,
                                address: aggregate.address,
                                address_hex: aggregate.address_hex,
                                state_classifications: aggregate.state_classifications,
                                scalar_kinds: aggregate.scalar_kinds,
                                field_kinds: aggregate.field_kinds,
                                occurrence_count: aggregate.occurrence_count,
                                total_confidence: round3(aggregate.total_confidence),
                                max_confidence: round3(aggregate.max_confidence),
                                total_candidate_score: round3(aggregate.total_candidate_score),
                                max_candidate_score: round3(aggregate.max_candidate_score),
                                total_scalar_score: round3(aggregate.total_scalar_score),
                                max_scalar_score: round3(aggregate.max_scalar_score),
                            }
                        })
                        .collect::<Vec<_>>();
                    top_offsets.sort_by(|left, right| {
                        right
                            .max_confidence
                            .total_cmp(&left.max_confidence)
                            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
                            .then_with(|| left.offset.cmp(&right.offset))
                    });

                    YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion {
                        base_address,
                        base_address_hex: region.base_address_hex,
                        end_address,
                        end_address_hex: region.end_address_hex,
                        signatures: region.signatures,
                        selection_reason: region.selection_reason,
                        region_classifications: region.region_classifications,
                        field_kinds: region.field_kinds,
                        occurrence_count: region.occurrence_count,
                        total_confidence: round3(region.total_confidence),
                        max_confidence: round3(region.max_confidence),
                        top_offsets,
                    }
                })
                .collect::<Vec<_>>();
            top_hypothesis_regions.sort_by(|left, right| {
                right
                    .max_confidence
                    .total_cmp(&left.max_confidence)
                    .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
                    .then_with(|| left.base_address.cmp(&right.base_address))
            });

            let mut report_paths = group.report_paths;
            report_paths.sort();
            let hypothesis_region_count = top_hypothesis_regions.len();

            YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary {
                baseline_label,
                target_label,
                experiment_count: report_paths.len(),
                report_paths,
                total_series_snapshot_count: group.total_series_snapshot_count,
                total_series_transition_count: group.total_series_transition_count,
                hypothesis_region_count,
                top_hypothesis_regions,
            }
        })
        .collect::<Vec<_>>();

    groups.sort_by(|left, right| {
        let left_score = left
            .top_hypothesis_regions
            .first()
            .map(|region| region.max_confidence)
            .unwrap_or(0.0);
        let right_score = right
            .top_hypothesis_regions
            .first()
            .map(|region| region.max_confidence)
            .unwrap_or(0.0);
        right_score
            .total_cmp(&left_score)
            .then_with(|| right.experiment_count.cmp(&left.experiment_count))
            .then_with(|| left.baseline_label.cmp(&right.baseline_label))
            .then_with(|| left.target_label.cmp(&right.target_label))
    });

    YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
        root_directory: root_directory.clone(),
        group_count: groups.len(),
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset,
        groups,
    }
}
