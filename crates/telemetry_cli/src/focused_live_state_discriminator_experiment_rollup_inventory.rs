use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

use super::types::*;
use crate::util::union_sorted;

fn collect_region_deltas<'a>(
    comparison: &'a YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesComparisonReport,
) -> Vec<(
    &'static str,
    &'a YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
)> {
    let mut regions = Vec::new();
    for region in &comparison.increased_volatility_regions {
        regions.push(("increased_volatility", region));
    }
    for region in &comparison.decreased_volatility_regions {
        regions.push(("decreased_volatility", region));
    }
    for region in &comparison.changed_regions {
        regions.push(("changed", region));
    }
    for region in &comparison.left_only_regions {
        regions.push(("left_only", region));
    }
    for region in &comparison.right_only_regions {
        regions.push(("right_only", region));
    }
    regions
}

fn build_inventory_offset(
    offset: &YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetDelta,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset
{
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        classifications: offset.classifications.clone(),
        differing_experiment_count: 1,
        total_differing_byte_count: offset
            .left_total_differing_byte_count
            .max(offset.right_total_differing_byte_count),
        max_differing_byte_count: offset
            .left_max_differing_byte_count
            .max(offset.right_max_differing_byte_count),
    }
}

fn build_inventory_region(
    category: &str,
    region: &YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion
{
    let mut top_offsets = region
        .offset_deltas
        .iter()
        .map(build_inventory_offset)
        .collect::<Vec<_>>();
    top_offsets.sort_by(|left, right| {
        right
            .total_differing_byte_count
            .cmp(&left.total_differing_byte_count)
            .then_with(|| right.max_differing_byte_count.cmp(&left.max_differing_byte_count))
            .then_with(|| left.offset.cmp(&right.offset))
    });

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion {
        comparison_category: category.to_string(),
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        classifications: region.classifications.clone(),
        comparison_categories: vec![category.to_string()],
        differing_experiment_count: 1,
        total_differing_offset_count: region
            .left_total_differing_offset_count
            .max(region.right_total_differing_offset_count),
        total_differing_byte_count: region
            .left_total_differing_byte_count
            .max(region.right_total_differing_byte_count),
        max_offset_differing_byte_count: region
            .left_max_offset_differing_byte_count
            .max(region.right_max_offset_differing_byte_count),
        top_offsets,
    }
}

pub(crate) fn load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
    root_directory: &PathBuf,
) -> Result<
    Vec<(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
    )>,
    String,
> {
    let mut stack = vec![root_directory.clone()];
    let mut reports = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| {
            format!(
                "failed to read focused region byte probe state candidate discriminator experiment label-pair experiment root {}: {error}",
                directory.display()
            )
        })?;

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate focused region byte probe state candidate discriminator experiment label-pair experiment root {}: {error}",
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
                    "failed to read focused region byte probe state candidate discriminator experiment label-pair report {}: {error}",
                    path.display()
                )
            })?;
            if let Ok(report) = serde_json::from_slice::<
                YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
            >(&bytes)
            {
                reports.push((path, report));
            }
        }
    }

    reports.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(reports)
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry
{
    let mut top_discriminator_regions = collect_region_deltas(&report.result.comparison)
        .into_iter()
        .map(|(category, region)| build_inventory_region(category, region))
        .collect::<Vec<_>>();
    top_discriminator_regions.sort_by(|left, right| {
        right
            .differing_experiment_count
            .cmp(&left.differing_experiment_count)
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.total_differing_offset_count.cmp(&left.total_differing_offset_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let differing_regions = top_discriminator_regions.len();
    let total_differing_offset_count = top_discriminator_regions
        .iter()
        .map(|region| region.total_differing_offset_count)
        .sum();
    let total_differing_byte_count = top_discriminator_regions
        .iter()
        .map(|region| region.total_differing_byte_count)
        .sum();

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry {
        report_path: report_path.clone(),
        experiment_directory: report.experiment_directory.clone(),
        root_directory: report.root_directory.clone(),
        left_summary: report.left_summary.clone(),
        right_summary: report.right_summary.clone(),
        baseline_directory: report.baseline_directory.clone(),
        target_directory: report.target_directory.clone(),
        baseline_snapshot_count: report.result.baseline.summary.snapshot_count,
        target_snapshot_count: report.result.target.summary.snapshot_count,
        differing_regions,
        total_differing_offset_count,
        total_differing_byte_count,
        top_regions: report.top_regions,
        top_offsets_per_region: report.top_offsets_per_region,
        top_discriminator_regions,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
    root_directory: &PathBuf,
    reports: &[(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
    )],
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventorySummary
{
    let mut entries = reports
        .iter()
        .map(|(report_path, report)| {
            summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment(
                report_path,
                report,
            )
        })
        .collect::<Vec<_>>();

    entries.sort_by(|left, right| {
        right
            .total_differing_byte_count
            .cmp(&left.total_differing_byte_count)
            .then_with(|| right.differing_regions.cmp(&left.differing_regions))
            .then_with(|| left.report_path.cmp(&right.report_path))
    });

    let label_pair_count = entries
        .iter()
        .map(|entry| {
            (
                entry.left_summary.left_summary.baseline_label.clone(),
                entry.left_summary.left_summary.target_label.clone(),
                entry.left_summary.right_summary.baseline_label.clone(),
                entry.left_summary.right_summary.target_label.clone(),
                entry.right_summary.left_summary.baseline_label.clone(),
                entry.right_summary.left_summary.target_label.clone(),
                entry.right_summary.right_summary.baseline_label.clone(),
                entry.right_summary.right_summary.target_label.clone(),
            )
        })
        .collect::<BTreeSet<_>>()
        .len();

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventorySummary {
        root_directory: root_directory.clone(),
        experiment_count: entries.len(),
        label_pair_count,
        entries,
    }
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
    root_directory: &PathBuf,
    reports: &[(
        PathBuf,
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
    )],
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary
{
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        classifications: Vec<String>,
        differing_experiment_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
    }

    #[derive(Clone, Default)]
    struct RegionAggregate {
        comparison_category: String,
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        classifications: Vec<String>,
        comparison_categories: Vec<String>,
        differing_experiment_count: usize,
        total_differing_offset_count: usize,
        total_differing_byte_count: usize,
        max_offset_differing_byte_count: usize,
        offsets: BTreeMap<usize, OffsetAggregate>,
    }

    #[derive(Clone)]
    struct GroupAggregate {
        left_summary:
            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
        right_summary:
            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
        report_paths: Vec<PathBuf>,
        baseline_snapshot_count: usize,
        target_snapshot_count: usize,
        regions: BTreeMap<(u64, u64), RegionAggregate>,
    }

    let mut groups = BTreeMap::<
        (String, String, String, String, String, String, String, String),
        GroupAggregate,
    >::new();

    for (report_path, report) in reports {
        let key = (
            report.left_summary.left_summary.baseline_label.clone(),
            report.left_summary.left_summary.target_label.clone(),
            report.left_summary.right_summary.baseline_label.clone(),
            report.left_summary.right_summary.target_label.clone(),
            report.right_summary.left_summary.baseline_label.clone(),
            report.right_summary.left_summary.target_label.clone(),
            report.right_summary.right_summary.baseline_label.clone(),
            report.right_summary.right_summary.target_label.clone(),
        );
        let group = groups.entry(key).or_insert_with(|| GroupAggregate {
            left_summary: report.left_summary.clone(),
            right_summary: report.right_summary.clone(),
            report_paths: Vec::new(),
            baseline_snapshot_count: 0,
            target_snapshot_count: 0,
            regions: BTreeMap::new(),
        });
        group.report_paths.push(report_path.clone());
        group.baseline_snapshot_count += report.result.baseline.summary.snapshot_count;
        group.target_snapshot_count += report.result.target.summary.snapshot_count;

        for (category, region) in collect_region_deltas(&report.result.comparison) {
            let region_entry = group
                .regions
                .entry((region.base_address, region.end_address))
                .or_default();
            if region_entry.comparison_category.is_empty()
                || region_entry.comparison_category == "unknown"
            {
                region_entry.comparison_category = category.to_string();
            }
            region_entry.base_address_hex = region.base_address_hex.clone();
            region_entry.end_address_hex = region.end_address_hex.clone();
            region_entry.signatures = union_sorted(&region_entry.signatures, &region.signatures);
            if region_entry.selection_reason.is_empty()
                || region_entry.selection_reason == "unknown"
            {
                region_entry.selection_reason = region.selection_reason.clone();
            }
            region_entry.classifications =
                union_sorted(&region_entry.classifications, &region.classifications);
            region_entry.comparison_categories = union_sorted(
                &region_entry.comparison_categories,
                &[category.to_string()],
            );
            region_entry.differing_experiment_count += 1;
            region_entry.total_differing_offset_count += region
                .left_total_differing_offset_count
                .max(region.right_total_differing_offset_count);
            region_entry.total_differing_byte_count += region
                .left_total_differing_byte_count
                .max(region.right_total_differing_byte_count);
            region_entry.max_offset_differing_byte_count = region_entry
                .max_offset_differing_byte_count
                .max(
                    region
                        .left_max_offset_differing_byte_count
                        .max(region.right_max_offset_differing_byte_count),
                );

            for offset in &region.offset_deltas {
                let offset_entry = region_entry.offsets.entry(offset.offset).or_default();
                offset_entry.offset_hex = offset.offset_hex.clone();
                offset_entry.address = offset.address;
                offset_entry.address_hex = offset.address_hex.clone();
                offset_entry.classifications =
                    union_sorted(&offset_entry.classifications, &offset.classifications);
                offset_entry.differing_experiment_count += 1;
                offset_entry.total_differing_byte_count += offset
                    .left_total_differing_byte_count
                    .max(offset.right_total_differing_byte_count);
                offset_entry.max_differing_byte_count = offset_entry
                    .max_differing_byte_count
                    .max(
                        offset
                            .left_max_differing_byte_count
                            .max(offset.right_max_differing_byte_count),
                    );
            }
        }
    }

    let mut groups = groups
        .into_values()
        .map(|group| {
            let mut top_discriminator_regions = group
                .regions
                .into_iter()
                .map(|((base_address, end_address), region)| {
                    let mut top_offsets = region
                        .offsets
                        .into_iter()
                        .map(|(offset, value)| {
                            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset {
                                offset,
                                offset_hex: value.offset_hex,
                                address: value.address,
                                address_hex: value.address_hex,
                                classifications: value.classifications,
                                differing_experiment_count: value.differing_experiment_count,
                                total_differing_byte_count: value.total_differing_byte_count,
                                max_differing_byte_count: value.max_differing_byte_count,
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

                    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion {
                        comparison_category: if region.comparison_category.is_empty() {
                            "unknown".to_string()
                        } else {
                            region.comparison_category
                        },
                        base_address,
                        base_address_hex: region.base_address_hex,
                        end_address,
                        end_address_hex: region.end_address_hex,
                        signatures: region.signatures,
                        selection_reason: if region.selection_reason.is_empty() {
                            "unknown".to_string()
                        } else {
                            region.selection_reason
                        },
                        classifications: region.classifications,
                        comparison_categories: region.comparison_categories,
                        differing_experiment_count: region.differing_experiment_count,
                        total_differing_offset_count: region.total_differing_offset_count,
                        total_differing_byte_count: region.total_differing_byte_count,
                        max_offset_differing_byte_count: region.max_offset_differing_byte_count,
                        top_offsets,
                    }
                })
                .collect::<Vec<_>>();
            top_discriminator_regions.sort_by(|left, right| {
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
                            .total_differing_offset_count
                            .cmp(&left.total_differing_offset_count)
                    })
                    .then_with(|| left.base_address.cmp(&right.base_address))
            });

            let differing_regions = top_discriminator_regions.len();
            let total_differing_offset_count = top_discriminator_regions
                .iter()
                .map(|region| region.total_differing_offset_count)
                .sum();
            let total_differing_byte_count = top_discriminator_regions
                .iter()
                .map(|region| region.total_differing_byte_count)
                .sum();

            YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
                left_summary: group.left_summary,
                right_summary: group.right_summary,
                experiment_count: group.report_paths.len(),
                report_paths: group.report_paths,
                baseline_snapshot_count: group.baseline_snapshot_count,
                target_snapshot_count: group.target_snapshot_count,
                differing_regions,
                total_differing_offset_count,
                total_differing_byte_count,
                top_discriminator_regions,
            }
        })
        .collect::<Vec<_>>();

    groups.sort_by(|left, right| {
        right
            .total_differing_byte_count
            .cmp(&left.total_differing_byte_count)
            .then_with(|| right.experiment_count.cmp(&left.experiment_count))
            .then_with(|| left.report_paths.cmp(&right.report_paths))
    });

    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary {
        root_directory: root_directory.clone(),
        group_count: groups.len(),
        groups,
    }
}
