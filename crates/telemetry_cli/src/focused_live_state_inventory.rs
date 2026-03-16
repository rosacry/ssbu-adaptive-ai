use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

use super::types::*;
use crate::util::union_sorted;

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

fn summarize_state_candidate_offset(
    offset: &YuzuFocusedRegionByteProbeStateCandidateOffset,
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        classifications: vec![offset.classification.clone()],
        occurrence_count: 1,
        total_combined_score: round3(offset.score.combined),
        max_combined_score: round3(offset.score.combined),
    }
}

fn summarize_state_candidate_region(
    region: &YuzuFocusedRegionByteProbeStateCandidateRegion,
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
    let mut top_offsets = region
        .top_offsets
        .iter()
        .map(summarize_state_candidate_offset)
        .collect::<Vec<_>>();
    top_offsets.sort_by(|left, right| {
        right
            .max_combined_score
            .total_cmp(&left.max_combined_score)
            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        classifications: vec![region.classification.clone()],
        occurrence_count: 1,
        total_combined_score: round3(region.score.combined),
        max_combined_score: round3(region.score.combined),
        top_offsets,
    }
}

pub(crate) fn load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
    root_directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport)>, String>
{
    let mut stack = vec![root_directory.clone()];
    let mut reports = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| {
            format!(
                "failed to read focused region byte probe state candidate root {}: {error}",
                directory.display()
            )
        })?;

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate focused region byte probe state candidate root {}: {error}",
                        directory.display()
                    )
                })?
                .path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().and_then(|name| name.to_str()) != Some("report.json") {
                continue;
            }
            let bytes = fs::read(&path).map_err(|error| {
                format!(
                    "failed to read focused region byte probe state candidate report {}: {error}",
                    path.display()
                )
            })?;
            if let Ok(report) = serde_json::from_slice::<
                YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
            >(&bytes)
            {
                reports.push((path, report));
            }
        }
    }

    reports.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(reports)
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_experiment(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryEntry {
    let mut top_regions = report
        .result
        .candidate_regions
        .iter()
        .map(summarize_state_candidate_region)
        .collect::<Vec<_>>();
    top_regions.sort_by(|left, right| {
        right
            .max_combined_score
            .total_cmp(&left.max_combined_score)
            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryEntry {
        report_path: report_path.clone(),
        experiment_directory: report.experiment_directory.clone(),
        root_directory: report.root_directory.clone(),
        baseline_label: report.baseline_label.clone(),
        target_label: report.target_label.clone(),
        series_directory: report.series_directory.clone(),
        series_snapshot_count: report.result.series_snapshot_count,
        series_transition_count: report.result.series_transition_count,
        candidate_region_count: report.result.candidate_regions.len(),
        top_regions,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport)],
) -> YuzuFocusedRegionByteProbeStateCandidateExperimentInventorySummary {
    let mut entries = reports
        .iter()
        .map(|(report_path, report)| {
            summarize_yuzu_focused_region_byte_probe_state_candidate_experiment(report_path, report)
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        let left_score = left
            .top_regions
            .first()
            .map(|region| region.max_combined_score)
            .unwrap_or(0.0);
        let right_score = right
            .top_regions
            .first()
            .map(|region| region.max_combined_score)
            .unwrap_or(0.0);
        right_score
            .total_cmp(&left_score)
            .then_with(|| right.candidate_region_count.cmp(&left.candidate_region_count))
            .then_with(|| left.report_path.cmp(&right.report_path))
    });

    let label_pair_count = entries
        .iter()
        .map(|entry| (entry.baseline_label.clone(), entry.target_label.clone()))
        .collect::<BTreeSet<_>>()
        .len();

    YuzuFocusedRegionByteProbeStateCandidateExperimentInventorySummary {
        root_directory: root_directory.clone(),
        experiment_count: entries.len(),
        label_pair_count,
        entries,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport)],
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        classifications: Vec<String>,
        occurrence_count: usize,
        total_combined_score: f64,
        max_combined_score: f64,
    }

    #[derive(Clone, Default)]
    struct RegionAggregate {
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        classifications: Vec<String>,
        occurrence_count: usize,
        total_combined_score: f64,
        max_combined_score: f64,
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

    for (report_path, report) in reports {
        let group = groups
            .entry((report.baseline_label.clone(), report.target_label.clone()))
            .or_default();
        group.report_paths.push(report_path.clone());
        group.total_series_snapshot_count += report.result.series_snapshot_count;
        group.total_series_transition_count += report.result.series_transition_count;

        for region in &report.result.candidate_regions {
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
            region_entry.classifications = union_sorted(
                &region_entry.classifications,
                std::slice::from_ref(&region.classification),
            );
            region_entry.occurrence_count += 1;
            region_entry.total_combined_score += region.score.combined;
            region_entry.max_combined_score =
                region_entry.max_combined_score.max(region.score.combined);

            for offset in &region.top_offsets {
                let offset_entry = region_entry.offsets.entry(offset.offset).or_default();
                offset_entry.offset_hex = offset.offset_hex.clone();
                offset_entry.address = offset.address;
                offset_entry.address_hex = offset.address_hex.clone();
                offset_entry.classifications = union_sorted(
                    &offset_entry.classifications,
                    std::slice::from_ref(&offset.classification),
                );
                offset_entry.occurrence_count += 1;
                offset_entry.total_combined_score += offset.score.combined;
                offset_entry.max_combined_score =
                    offset_entry.max_combined_score.max(offset.score.combined);
            }
        }
    }

    let mut groups = groups
        .into_iter()
        .map(|((baseline_label, target_label), group)| {
            let mut top_regions = group
                .regions
                .into_iter()
                .map(|((base_address, end_address), region)| {
                    let mut top_offsets = region
                        .offsets
                        .into_iter()
                        .map(|(offset, aggregate)| {
                            YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
                                offset,
                                offset_hex: aggregate.offset_hex,
                                address: aggregate.address,
                                address_hex: aggregate.address_hex,
                                classifications: aggregate.classifications,
                                occurrence_count: aggregate.occurrence_count,
                                total_combined_score: round3(aggregate.total_combined_score),
                                max_combined_score: round3(aggregate.max_combined_score),
                            }
                        })
                        .collect::<Vec<_>>();
                    top_offsets.sort_by(|left, right| {
                        right
                            .max_combined_score
                            .total_cmp(&left.max_combined_score)
                            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
                            .then_with(|| left.offset.cmp(&right.offset))
                    });

                    YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
                        base_address,
                        base_address_hex: region.base_address_hex,
                        end_address,
                        end_address_hex: region.end_address_hex,
                        signatures: region.signatures,
                        selection_reason: region.selection_reason,
                        classifications: region.classifications,
                        occurrence_count: region.occurrence_count,
                        total_combined_score: round3(region.total_combined_score),
                        max_combined_score: round3(region.max_combined_score),
                        top_offsets,
                    }
                })
                .collect::<Vec<_>>();
            top_regions.sort_by(|left, right| {
                right
                    .max_combined_score
                    .total_cmp(&left.max_combined_score)
                    .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
                    .then_with(|| left.base_address.cmp(&right.base_address))
            });

            let mut report_paths = group.report_paths;
            report_paths.sort();
            let candidate_region_count = top_regions.len();

            YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
                baseline_label,
                target_label,
                experiment_count: report_paths.len(),
                report_paths,
                total_series_snapshot_count: group.total_series_snapshot_count,
                total_series_transition_count: group.total_series_transition_count,
                candidate_region_count,
                top_regions,
            }
        })
        .collect::<Vec<_>>();

    groups.sort_by(|left, right| {
        let left_score = left
            .top_regions
            .first()
            .map(|region| region.max_combined_score)
            .unwrap_or(0.0);
        let right_score = right
            .top_regions
            .first()
            .map(|region| region.max_combined_score)
            .unwrap_or(0.0);
        right_score
            .total_cmp(&left_score)
            .then_with(|| right.experiment_count.cmp(&left.experiment_count))
            .then_with(|| left.baseline_label.cmp(&right.baseline_label))
            .then_with(|| left.target_label.cmp(&right.target_label))
    });

    YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
        root_directory: root_directory.clone(),
        group_count: groups.len(),
        groups,
    }
}
