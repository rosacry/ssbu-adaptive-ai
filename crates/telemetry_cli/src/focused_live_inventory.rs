use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
};

use super::types::*;
use crate::util::union_sorted;

fn region_has_live_diff(region: &YuzuFocusedRegionByteProbeLiveRegionDiff) -> bool {
    region.differing_offset_count > 0 || region.left_present != region.right_present
}

fn build_yuzu_focused_region_byte_probe_live_inventory_region(
    region: &YuzuFocusedRegionByteProbeLiveRegionDiff,
) -> YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
    let mut top_offsets = region
        .offset_diffs
        .iter()
        .filter(|offset| offset.differing_byte_count > 0 || offset.left_present != offset.right_present)
        .map(|offset| YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
            offset: offset.offset,
            offset_hex: offset.offset_hex.clone(),
            address: offset.address,
            address_hex: offset.address_hex.clone(),
            differing_experiment_count: 1,
            total_differing_byte_count: offset.differing_byte_count,
            max_differing_byte_count: offset.differing_byte_count,
        })
        .collect::<Vec<_>>();
    top_offsets.sort_by(|left, right| {
        right
            .differing_experiment_count
            .cmp(&left.differing_experiment_count)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.max_differing_byte_count.cmp(&left.max_differing_byte_count))
            .then_with(|| left.offset.cmp(&right.offset))
    });
    YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        differing_experiment_count: usize::from(region_has_live_diff(region)),
        total_differing_offset_count: region.differing_offset_count,
        total_differing_byte_count: region
            .offset_diffs
            .iter()
            .map(|offset| offset.differing_byte_count)
            .sum(),
        max_offset_differing_byte_count: region
            .offset_diffs
            .iter()
            .map(|offset| offset.differing_byte_count)
            .max()
            .unwrap_or(0),
        top_offsets,
    }
}

pub(crate) fn load_yuzu_focused_region_byte_probe_live_experiment_reports(
    root_directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteProbeLiveExperimentCaptureReport)>, String> {
    let mut stack = vec![root_directory.clone()];
    let mut reports = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| {
            format!(
                "failed to read focused region byte probe live experiment root {}: {error}",
                directory.display()
            )
        })?;

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate focused region byte probe live experiment root {}: {error}",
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
                    "failed to read focused region byte probe live experiment report {}: {error}",
                    path.display()
                )
            })?;
            if let Ok(report) =
                serde_json::from_slice::<YuzuFocusedRegionByteProbeLiveExperimentCaptureReport>(&bytes)
            {
                reports.push((path, report));
            }
        }
    }

    reports.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(reports)
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_live_experiment(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeLiveExperimentCaptureReport,
) -> YuzuFocusedRegionByteProbeLiveExperimentInventoryEntry {
    let comparison = &report.result.comparison;
    let differing_regions = comparison
        .region_diffs
        .iter()
        .filter(|region| region_has_live_diff(region))
        .count();
    let total_differing_offset_count = comparison
        .region_diffs
        .iter()
        .map(|region| region.differing_offset_count)
        .sum();
    let total_differing_byte_count = comparison
        .region_diffs
        .iter()
        .flat_map(|region| region.offset_diffs.iter())
        .map(|offset| offset.differing_byte_count)
        .sum();
    let mut top_regions = comparison
        .region_diffs
        .iter()
        .filter(|region| region_has_live_diff(region))
        .map(build_yuzu_focused_region_byte_probe_live_inventory_region)
        .collect::<Vec<_>>();
    top_regions.sort_by(|left, right| {
        right
            .differing_experiment_count
            .cmp(&left.differing_experiment_count)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.total_differing_offset_count.cmp(&left.total_differing_offset_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    YuzuFocusedRegionByteProbeLiveExperimentInventoryEntry {
        report_path: report_path.clone(),
        experiment_directory: report.experiment_directory.clone(),
        recommendation_source_kind: report.recommendation_source_kind.clone(),
        source_report_path: report.source_report_path.clone(),
        experiment_label: report.experiment_label.clone(),
        root_directory: report.root_directory.clone(),
        baseline_label: report.baseline_label.clone(),
        target_label: report.target_label.clone(),
        baseline_output_path: report.result.baseline.output_path.clone(),
        target_output_path: report.result.target.output_path.clone(),
        earliest_captured_at_unix_ms: report
            .result
            .baseline
            .captured_at_unix_ms
            .min(report.result.target.captured_at_unix_ms),
        latest_captured_at_unix_ms: report
            .result
            .baseline
            .captured_at_unix_ms
            .max(report.result.target.captured_at_unix_ms),
        total_regions: comparison.compared_region_count,
        differing_regions,
        total_differing_offset_count,
        total_differing_byte_count,
        top_regions,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_live_experiment_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteProbeLiveExperimentCaptureReport)],
) -> YuzuFocusedRegionByteProbeLiveExperimentInventorySummary {
    let mut entries = reports
        .iter()
        .map(|(report_path, report)| {
            summarize_yuzu_focused_region_byte_probe_live_experiment(report_path, report)
        })
        .collect::<Vec<_>>();

    entries.sort_by(|left, right| {
        right
            .latest_captured_at_unix_ms
            .cmp(&left.latest_captured_at_unix_ms)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| left.report_path.cmp(&right.report_path))
    });
    let labeled_pair_count = entries
        .iter()
        .filter(|entry| entry.baseline_label.is_some() && entry.target_label.is_some())
        .count();

    YuzuFocusedRegionByteProbeLiveExperimentInventorySummary {
        root_directory: root_directory.clone(),
        experiment_count: entries.len(),
        labeled_pair_count,
        entries,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuFocusedRegionByteProbeLiveExperimentCaptureReport)],
) -> YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
    #[derive(Clone)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        differing_experiment_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
    }

    #[derive(Clone)]
    struct RegionAggregate {
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        differing_experiment_count: usize,
        total_differing_offset_count: usize,
        total_differing_byte_count: usize,
        max_offset_differing_byte_count: usize,
        offsets: BTreeMap<usize, OffsetAggregate>,
    }

    #[derive(Clone)]
    struct GroupAggregate {
        report_paths: Vec<PathBuf>,
        earliest_captured_at_unix_ms: u64,
        latest_captured_at_unix_ms: u64,
        regions: BTreeMap<(u64, u64), RegionAggregate>,
    }

    let mut groups = BTreeMap::<(String, String), GroupAggregate>::new();
    let mut unlabeled_experiment_count = 0usize;

    for (report_path, report) in reports {
        let (Some(baseline_label), Some(target_label)) =
            (report.baseline_label.clone(), report.target_label.clone())
        else {
            unlabeled_experiment_count += 1;
            continue;
        };
        let entry = groups
            .entry((baseline_label, target_label))
            .or_insert_with(|| GroupAggregate {
                report_paths: Vec::new(),
                earliest_captured_at_unix_ms: report
                    .result
                    .baseline
                    .captured_at_unix_ms
                    .min(report.result.target.captured_at_unix_ms),
                latest_captured_at_unix_ms: report
                    .result
                    .baseline
                    .captured_at_unix_ms
                    .max(report.result.target.captured_at_unix_ms),
                regions: BTreeMap::new(),
            });
        entry.report_paths.push(report_path.clone());
        entry.earliest_captured_at_unix_ms = entry.earliest_captured_at_unix_ms.min(
            report
                .result
                .baseline
                .captured_at_unix_ms
                .min(report.result.target.captured_at_unix_ms),
        );
        entry.latest_captured_at_unix_ms = entry.latest_captured_at_unix_ms.max(
            report
                .result
                .baseline
                .captured_at_unix_ms
                .max(report.result.target.captured_at_unix_ms),
        );

        for region in &report.result.comparison.region_diffs {
            if !region_has_live_diff(region) {
                continue;
            }
            let region_entry = entry
                .regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| RegionAggregate {
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    differing_experiment_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            region_entry.signatures = union_sorted(&region_entry.signatures, &region.signatures);
            if region_entry.selection_reason == "unknown" && region.selection_reason != "unknown" {
                region_entry.selection_reason = region.selection_reason.clone();
            }
            region_entry.differing_experiment_count += 1;
            region_entry.total_differing_offset_count += region.differing_offset_count;
            let region_differing_byte_count = region
                .offset_diffs
                .iter()
                .map(|offset| offset.differing_byte_count)
                .sum::<usize>();
            region_entry.total_differing_byte_count += region_differing_byte_count;
            region_entry.max_offset_differing_byte_count = region_entry
                .max_offset_differing_byte_count
                .max(
                    region
                        .offset_diffs
                        .iter()
                        .map(|offset| offset.differing_byte_count)
                        .max()
                        .unwrap_or(0),
                );

            for offset in &region.offset_diffs {
                if offset.differing_byte_count == 0 && offset.left_present == offset.right_present {
                    continue;
                }
                let offset_entry = region_entry
                    .offsets
                    .entry(offset.offset)
                    .or_insert_with(|| OffsetAggregate {
                        offset_hex: offset.offset_hex.clone(),
                        address: offset.address,
                        address_hex: offset.address_hex.clone(),
                        differing_experiment_count: 0,
                        total_differing_byte_count: 0,
                        max_differing_byte_count: 0,
                    });
                offset_entry.differing_experiment_count += 1;
                offset_entry.total_differing_byte_count += offset.differing_byte_count;
                offset_entry.max_differing_byte_count = offset_entry
                    .max_differing_byte_count
                    .max(offset.differing_byte_count);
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
                            YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
                                offset,
                                offset_hex: aggregate.offset_hex,
                                address: aggregate.address,
                                address_hex: aggregate.address_hex,
                                differing_experiment_count: aggregate.differing_experiment_count,
                                total_differing_byte_count: aggregate.total_differing_byte_count,
                                max_differing_byte_count: aggregate.max_differing_byte_count,
                            }
                        })
                        .collect::<Vec<_>>();
                    top_offsets.sort_by(|left, right| {
                        right
                            .differing_experiment_count
                            .cmp(&left.differing_experiment_count)
                            .then_with(|| {
                                right
                                    .total_differing_byte_count
                                    .cmp(&left.total_differing_byte_count)
                            })
                            .then_with(|| {
                                right
                                    .max_differing_byte_count
                                    .cmp(&left.max_differing_byte_count)
                            })
                            .then_with(|| left.offset.cmp(&right.offset))
                    });
                    YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
                        base_address,
                        base_address_hex: region.base_address_hex,
                        end_address,
                        end_address_hex: region.end_address_hex,
                        signatures: region.signatures,
                        selection_reason: region.selection_reason,
                        differing_experiment_count: region.differing_experiment_count,
                        total_differing_offset_count: region.total_differing_offset_count,
                        total_differing_byte_count: region.total_differing_byte_count,
                        max_offset_differing_byte_count: region.max_offset_differing_byte_count,
                        top_offsets,
                    }
                })
                .collect::<Vec<_>>();
            top_regions.sort_by(|left, right| {
                right
                    .differing_experiment_count
                    .cmp(&left.differing_experiment_count)
                    .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
                    .then_with(|| right.total_differing_offset_count.cmp(&left.total_differing_offset_count))
                    .then_with(|| left.base_address.cmp(&right.base_address))
            });

            let differing_regions = top_regions.len();
            let total_differing_offset_count = top_regions
                .iter()
                .map(|region| region.total_differing_offset_count)
                .sum();
            let total_differing_byte_count = top_regions
                .iter()
                .map(|region| region.total_differing_byte_count)
                .sum();
            let mut report_paths = group.report_paths;
            report_paths.sort();

            YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
                baseline_label,
                target_label,
                experiment_count: report_paths.len(),
                report_paths,
                earliest_captured_at_unix_ms: group.earliest_captured_at_unix_ms,
                latest_captured_at_unix_ms: group.latest_captured_at_unix_ms,
                differing_regions,
                total_differing_offset_count,
                total_differing_byte_count,
                top_regions,
            }
        })
        .collect::<Vec<_>>();

    groups.sort_by(|left, right| {
        right
            .latest_captured_at_unix_ms
            .cmp(&left.latest_captured_at_unix_ms)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| left.baseline_label.cmp(&right.baseline_label))
            .then_with(|| left.target_label.cmp(&right.target_label))
    });

    YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
        root_directory: root_directory.clone(),
        group_count: groups.len(),
        unlabeled_experiment_count,
        groups,
    }
}
