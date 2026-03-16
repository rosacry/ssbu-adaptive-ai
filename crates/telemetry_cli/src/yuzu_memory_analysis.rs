use std::{collections::BTreeMap, path::PathBuf};

use super::capture::load_yuzu_memory_scan_reports;
use super::types::*;
use crate::util::{difference_sorted, intersect_sorted, sorted_strings, union_sorted};

pub(crate) fn summarize_exact_region_hotspots(
    reports: &[YuzuMemoryScanReport],
) -> Vec<RenderedExactRegionHotspotStability> {
    let mut stability = BTreeMap::<(u64, u64), RenderedExactRegionHotspotStability>::new();

    for report in reports {
        for hotspot in &report.region_hotspots {
            let entry = stability
                .entry((hotspot.base_address, hotspot.end_address))
                .or_insert_with(|| RenderedExactRegionHotspotStability {
                    base_address: hotspot.base_address,
                    base_address_hex: hotspot.base_address_hex.clone(),
                    end_address: hotspot.end_address,
                    end_address_hex: hotspot.end_address_hex.clone(),
                    region_size: hotspot.region_size,
                    protection: hotspot.protection.clone(),
                    kind: hotspot.kind.clone(),
                    occurrences: 0,
                    total_snapshots: reports.len(),
                    signatures: Vec::new(),
                    total_match_count: 0,
                });
            entry.occurrences += 1;
            entry.signatures = union_sorted(&entry.signatures, &hotspot.signatures);
            entry.total_match_count = entry
                .total_match_count
                .saturating_add(hotspot.total_match_count);
        }
    }

    let mut stability = stability.into_values().collect::<Vec<_>>();
    stability.sort_by(|left, right| {
        right
            .occurrences
            .cmp(&left.occurrences)
            .then_with(|| right.total_match_count.cmp(&left.total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    stability
}

pub(crate) fn analyze_exact_region_deltas(
    baseline: &[RenderedExactRegionHotspotStability],
    target: &[RenderedExactRegionHotspotStability],
) -> (
    Vec<RenderedExactRegionHotspotDelta>,
    Vec<RenderedExactRegionHotspotDelta>,
    Vec<RenderedExactRegionHotspotDelta>,
) {
    let baseline_snapshot_count = baseline.first().map(|region| region.total_snapshots).unwrap_or(0);
    let target_snapshot_count = target.first().map(|region| region.total_snapshots).unwrap_or(0);
    let baseline_by_address = baseline
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let target_by_address = target
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();

    let mut stable_regions = Vec::new();
    let mut new_regions = Vec::new();
    let mut disappeared_regions = Vec::new();

    for target_region in target {
        let key = (target_region.base_address, target_region.end_address);
        if let Some(baseline_region) = baseline_by_address.get(&key) {
            stable_regions.push(RenderedExactRegionHotspotDelta {
                base_address: target_region.base_address,
                base_address_hex: target_region.base_address_hex.clone(),
                end_address: target_region.end_address,
                end_address_hex: target_region.end_address_hex.clone(),
                region_size: target_region.region_size,
                protection: target_region.protection.clone(),
                kind: target_region.kind.clone(),
                baseline_occurrences: baseline_region.occurrences,
                target_occurrences: target_region.occurrences,
                baseline_total_snapshots: baseline_region.total_snapshots,
                target_total_snapshots: target_region.total_snapshots,
                baseline_signatures: baseline_region.signatures.clone(),
                target_signatures: target_region.signatures.clone(),
                common_signatures: intersect_sorted(
                    &baseline_region.signatures,
                    &target_region.signatures,
                ),
                new_signatures: difference_sorted(
                    &target_region.signatures,
                    &baseline_region.signatures,
                ),
                lost_signatures: difference_sorted(
                    &baseline_region.signatures,
                    &target_region.signatures,
                ),
                baseline_total_match_count: baseline_region.total_match_count,
                target_total_match_count: target_region.total_match_count,
            });
        } else {
            new_regions.push(RenderedExactRegionHotspotDelta {
                base_address: target_region.base_address,
                base_address_hex: target_region.base_address_hex.clone(),
                end_address: target_region.end_address,
                end_address_hex: target_region.end_address_hex.clone(),
                region_size: target_region.region_size,
                protection: target_region.protection.clone(),
                kind: target_region.kind.clone(),
                baseline_occurrences: 0,
                target_occurrences: target_region.occurrences,
                baseline_total_snapshots: baseline_snapshot_count,
                target_total_snapshots: target_region.total_snapshots,
                baseline_signatures: Vec::new(),
                target_signatures: target_region.signatures.clone(),
                common_signatures: Vec::new(),
                new_signatures: target_region.signatures.clone(),
                lost_signatures: Vec::new(),
                baseline_total_match_count: 0,
                target_total_match_count: target_region.total_match_count,
            });
        }
    }

    for baseline_region in baseline {
        let key = (baseline_region.base_address, baseline_region.end_address);
        if target_by_address.contains_key(&key) {
            continue;
        }
        disappeared_regions.push(RenderedExactRegionHotspotDelta {
            base_address: baseline_region.base_address,
            base_address_hex: baseline_region.base_address_hex.clone(),
            end_address: baseline_region.end_address,
            end_address_hex: baseline_region.end_address_hex.clone(),
            region_size: baseline_region.region_size,
            protection: baseline_region.protection.clone(),
            kind: baseline_region.kind.clone(),
            baseline_occurrences: baseline_region.occurrences,
            target_occurrences: 0,
            baseline_total_snapshots: baseline_region.total_snapshots,
            target_total_snapshots: target_snapshot_count,
            baseline_signatures: baseline_region.signatures.clone(),
            target_signatures: Vec::new(),
            common_signatures: Vec::new(),
            new_signatures: Vec::new(),
            lost_signatures: baseline_region.signatures.clone(),
            baseline_total_match_count: baseline_region.total_match_count,
            target_total_match_count: 0,
        });
    }

    stable_regions.sort_by(|left, right| {
        let right_delta = right
            .target_total_match_count
            .saturating_sub(right.baseline_total_match_count);
        let left_delta = left
            .target_total_match_count
            .saturating_sub(left.baseline_total_match_count);
        right_delta
            .cmp(&left_delta)
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    new_regions.sort_by(|left, right| {
        right
            .target_total_match_count
            .cmp(&left.target_total_match_count)
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    disappeared_regions.sort_by(|left, right| {
        right
            .baseline_total_match_count
            .cmp(&left.baseline_total_match_count)
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    (stable_regions, new_regions, disappeared_regions)
}

pub(crate) fn analyze_yuzu_memory_experiment(
    report_path: &PathBuf,
    report: &YuzuMemoryTransitionCaptureReport,
) -> Result<YuzuMemoryExperimentAnalysis, String> {
    let baseline_reports = load_yuzu_memory_scan_reports(&report.baseline.snapshot_paths)?;
    let target_reports = load_yuzu_memory_scan_reports(&report.target.snapshot_paths)?;
    let baseline_regions = summarize_exact_region_hotspots(&baseline_reports);
    let target_regions = summarize_exact_region_hotspots(&target_reports);
    let (stable_regions, new_regions, disappeared_regions) =
        analyze_exact_region_deltas(&baseline_regions, &target_regions);

    Ok(YuzuMemoryExperimentAnalysis {
        report_path: report_path.clone(),
        baseline_snapshot_count: report.baseline.summary.snapshot_count,
        target_snapshot_count: report.target.summary.snapshot_count,
        stable_regions,
        new_regions,
        disappeared_regions,
    })
}

pub(crate) fn compare_yuzu_memory_snapshots(
    left_path: &PathBuf,
    left: &YuzuMemoryScanReport,
    right_path: &PathBuf,
    right: &YuzuMemoryScanReport,
) -> YuzuMemorySnapshotComparison {
    let module_overlap = compare_module_hotspots(&left.module_hotspots, &right.module_hotspots);
    let region_overlap = compare_region_hotspots(&left.region_hotspots, &right.region_hotspots);

    YuzuMemorySnapshotComparison {
        left_path: left_path.clone(),
        right_path: right_path.clone(),
        left_captured_at_unix_ms: left.captured_at_unix_ms,
        right_captured_at_unix_ms: right.captured_at_unix_ms,
        left_selected_process: left.selected_process.clone(),
        right_selected_process: right.selected_process.clone(),
        module_overlap,
        region_overlap,
    }
}

pub(crate) fn compare_module_hotspots(
    left: &[RenderedModuleHotspot],
    right: &[RenderedModuleHotspot],
) -> Vec<RenderedModuleHotspotComparison> {
    let right_by_file = right
        .iter()
        .map(|hotspot| (hotspot.file_name.to_ascii_lowercase(), hotspot))
        .collect::<BTreeMap<_, _>>();
    let mut overlaps = Vec::new();

    for left_hotspot in left {
        let Some(right_hotspot) = right_by_file.get(&left_hotspot.file_name.to_ascii_lowercase())
        else {
            continue;
        };
        let common_signatures =
            intersect_sorted(&left_hotspot.signatures, &right_hotspot.signatures);
        if common_signatures.is_empty() {
            continue;
        }

        overlaps.push(RenderedModuleHotspotComparison {
            file_name: left_hotspot.file_name.clone(),
            module_name: left_hotspot.module_name.clone(),
            common_signatures,
            left_signature_count: left_hotspot.signature_count,
            right_signature_count: right_hotspot.signature_count,
            left_total_match_count: left_hotspot.total_match_count,
            right_total_match_count: right_hotspot.total_match_count,
        });
    }

    overlaps.sort_by(|left, right| {
        right
            .common_signatures
            .len()
            .cmp(&left.common_signatures.len())
            .then_with(|| {
                (right.left_total_match_count + right.right_total_match_count)
                    .cmp(&(left.left_total_match_count + left.right_total_match_count))
            })
            .then_with(|| left.file_name.cmp(&right.file_name))
    });
    overlaps
}

pub(crate) fn compare_region_hotspots(
    left: &[RenderedRegionHotspot],
    right: &[RenderedRegionHotspot],
) -> Vec<RenderedRegionHotspotComparison> {
    let mut right_by_shape =
        BTreeMap::<(usize, Option<String>, Option<String>), Vec<&RenderedRegionHotspot>>::new();
    for hotspot in right {
        right_by_shape
            .entry((hotspot.region_size, hotspot.protection.clone(), hotspot.kind.clone()))
            .or_default()
            .push(hotspot);
    }

    let mut overlaps = Vec::new();
    for left_hotspot in left {
        let key = (
            left_hotspot.region_size,
            left_hotspot.protection.clone(),
            left_hotspot.kind.clone(),
        );
        let Some(candidates) = right_by_shape.get(&key) else {
            continue;
        };

        let mut best_common = Vec::new();
        let mut best_candidate = None;
        for candidate in candidates {
            let common = intersect_sorted(&left_hotspot.signatures, &candidate.signatures);
            if common.len() > best_common.len() {
                best_common = common;
                best_candidate = Some(*candidate);
            }
        }

        let Some(right_hotspot) = best_candidate else {
            continue;
        };
        if best_common.is_empty() {
            continue;
        }

        overlaps.push(RenderedRegionHotspotComparison {
            region_size: left_hotspot.region_size,
            protection: left_hotspot.protection.clone(),
            kind: left_hotspot.kind.clone(),
            common_signatures: best_common,
            left_signature_count: left_hotspot.signature_count,
            right_signature_count: right_hotspot.signature_count,
            left_total_match_count: left_hotspot.total_match_count,
            right_total_match_count: right_hotspot.total_match_count,
        });
    }

    overlaps.sort_by(|left, right| {
        right
            .common_signatures
            .len()
            .cmp(&left.common_signatures.len())
            .then_with(|| {
                (right.left_total_match_count + right.right_total_match_count)
                    .cmp(&(left.left_total_match_count + left.right_total_match_count))
            })
            .then_with(|| left.region_size.cmp(&right.region_size))
    });
    overlaps
}

pub(crate) fn summarize_yuzu_memory_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuMemoryScanReport)],
) -> YuzuMemorySnapshotSummary {
    let mut module_stability = BTreeMap::<String, RenderedModuleHotspotStability>::new();
    let mut region_stability = BTreeMap::<
        (usize, Option<String>, Option<String>, Vec<String>),
        RenderedRegionHotspotStability,
    >::new();
    let mut earliest: Option<u64> = None;
    let mut latest: Option<u64> = None;
    let mut selected_process_count = 0usize;

    for (_path, report) in snapshots {
        earliest = Some(match earliest {
            Some(value) => value.min(report.captured_at_unix_ms),
            None => report.captured_at_unix_ms,
        });
        latest = Some(match latest {
            Some(value) => value.max(report.captured_at_unix_ms),
            None => report.captured_at_unix_ms,
        });
        if report.selected_process.is_some() {
            selected_process_count += 1;
        }

        for hotspot in &report.module_hotspots {
            let entry = module_stability
                .entry(hotspot.file_name.to_ascii_lowercase())
                .or_insert_with(|| RenderedModuleHotspotStability {
                    file_name: hotspot.file_name.clone(),
                    module_name: hotspot.module_name.clone(),
                    occurrences: 0,
                    total_snapshots: snapshots.len(),
                    signatures: Vec::new(),
                    total_match_count: 0,
                });
            entry.occurrences += 1;
            entry.total_match_count =
                entry.total_match_count.saturating_add(hotspot.total_match_count);
            entry.signatures = union_sorted(&entry.signatures, &hotspot.signatures);
        }

        for hotspot in &report.region_hotspots {
            let key = (
                hotspot.region_size,
                hotspot.protection.clone(),
                hotspot.kind.clone(),
                sorted_strings(&hotspot.signatures),
            );
            let entry = region_stability
                .entry(key)
                .or_insert_with(|| RenderedRegionHotspotStability {
                    region_size: hotspot.region_size,
                    protection: hotspot.protection.clone(),
                    kind: hotspot.kind.clone(),
                    occurrences: 0,
                    total_snapshots: snapshots.len(),
                    signatures: sorted_strings(&hotspot.signatures),
                    total_match_count: 0,
                });
            entry.occurrences += 1;
            entry.total_match_count =
                entry.total_match_count.saturating_add(hotspot.total_match_count);
        }
    }

    let mut module_stability = module_stability.into_values().collect::<Vec<_>>();
    module_stability.sort_by(|left, right| {
        right
            .occurrences
            .cmp(&left.occurrences)
            .then_with(|| right.total_match_count.cmp(&left.total_match_count))
            .then_with(|| left.file_name.cmp(&right.file_name))
    });

    let mut region_stability = region_stability.into_values().collect::<Vec<_>>();
    region_stability.sort_by(|left, right| {
        right
            .occurrences
            .cmp(&left.occurrences)
            .then_with(|| right.total_match_count.cmp(&left.total_match_count))
            .then_with(|| left.region_size.cmp(&right.region_size))
    });

    YuzuMemorySnapshotSummary {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        earliest_captured_at_unix_ms: earliest,
        latest_captured_at_unix_ms: latest,
        selected_process_count,
        module_stability,
        region_stability,
    }
}

pub(crate) fn compare_yuzu_memory_snapshot_summaries(
    baseline: &YuzuMemorySnapshotSummary,
    target: &YuzuMemorySnapshotSummary,
) -> YuzuMemorySnapshotSetComparison {
    let baseline_modules = baseline
        .module_stability
        .iter()
        .map(|stability| (stability.file_name.to_ascii_lowercase(), stability))
        .collect::<BTreeMap<_, _>>();
    let mut new_module_hotspots = Vec::new();
    let mut strengthened_module_hotspots = Vec::new();

    for hotspot in &target.module_stability {
        let Some(baseline_hotspot) = baseline_modules.get(&hotspot.file_name.to_ascii_lowercase())
        else {
            new_module_hotspots.push(RenderedModuleStabilityDelta {
                file_name: hotspot.file_name.clone(),
                module_name: hotspot.module_name.clone(),
                baseline_occurrences: 0,
                target_occurrences: hotspot.occurrences,
                baseline_total_snapshots: baseline.snapshot_count,
                target_total_snapshots: target.snapshot_count,
                baseline_signatures: Vec::new(),
                target_signatures: hotspot.signatures.clone(),
                common_signatures: Vec::new(),
                new_signatures: hotspot.signatures.clone(),
                baseline_total_match_count: 0,
                target_total_match_count: hotspot.total_match_count,
            });
            continue;
        };

        let common_signatures = intersect_sorted(&baseline_hotspot.signatures, &hotspot.signatures);
        let new_signatures = difference_sorted(&hotspot.signatures, &baseline_hotspot.signatures);
        if hotspot.occurrences > baseline_hotspot.occurrences
            || hotspot.total_match_count > baseline_hotspot.total_match_count
            || !new_signatures.is_empty()
        {
            strengthened_module_hotspots.push(RenderedModuleStabilityDelta {
                file_name: hotspot.file_name.clone(),
                module_name: hotspot.module_name.clone(),
                baseline_occurrences: baseline_hotspot.occurrences,
                target_occurrences: hotspot.occurrences,
                baseline_total_snapshots: baseline.snapshot_count,
                target_total_snapshots: target.snapshot_count,
                baseline_signatures: baseline_hotspot.signatures.clone(),
                target_signatures: hotspot.signatures.clone(),
                common_signatures,
                new_signatures,
                baseline_total_match_count: baseline_hotspot.total_match_count,
                target_total_match_count: hotspot.total_match_count,
            });
        }
    }

    let mut new_region_hotspots = Vec::new();
    let mut strengthened_region_hotspots = Vec::new();

    for hotspot in &target.region_stability {
        let baseline_hotspot = baseline
            .region_stability
            .iter()
            .filter(|candidate| {
                candidate.region_size == hotspot.region_size
                    && candidate.protection == hotspot.protection
                    && candidate.kind == hotspot.kind
            })
            .max_by(|left, right| {
                let left_common = intersect_sorted(&left.signatures, &hotspot.signatures).len();
                let right_common = intersect_sorted(&right.signatures, &hotspot.signatures).len();
                left_common
                    .cmp(&right_common)
                    .then_with(|| left.occurrences.cmp(&right.occurrences))
                    .then_with(|| left.total_match_count.cmp(&right.total_match_count))
            })
            .filter(|candidate| !intersect_sorted(&candidate.signatures, &hotspot.signatures).is_empty());

        let Some(baseline_hotspot) = baseline_hotspot else {
            new_region_hotspots.push(RenderedRegionStabilityDelta {
                region_size: hotspot.region_size,
                protection: hotspot.protection.clone(),
                kind: hotspot.kind.clone(),
                baseline_occurrences: 0,
                target_occurrences: hotspot.occurrences,
                baseline_total_snapshots: baseline.snapshot_count,
                target_total_snapshots: target.snapshot_count,
                baseline_signatures: Vec::new(),
                target_signatures: hotspot.signatures.clone(),
                common_signatures: Vec::new(),
                new_signatures: hotspot.signatures.clone(),
                baseline_total_match_count: 0,
                target_total_match_count: hotspot.total_match_count,
            });
            continue;
        };

        let common_signatures = intersect_sorted(&baseline_hotspot.signatures, &hotspot.signatures);
        let new_signatures = difference_sorted(&hotspot.signatures, &baseline_hotspot.signatures);
        if hotspot.occurrences > baseline_hotspot.occurrences
            || hotspot.total_match_count > baseline_hotspot.total_match_count
            || !new_signatures.is_empty()
        {
            strengthened_region_hotspots.push(RenderedRegionStabilityDelta {
                region_size: hotspot.region_size,
                protection: hotspot.protection.clone(),
                kind: hotspot.kind.clone(),
                baseline_occurrences: baseline_hotspot.occurrences,
                target_occurrences: hotspot.occurrences,
                baseline_total_snapshots: baseline.snapshot_count,
                target_total_snapshots: target.snapshot_count,
                baseline_signatures: baseline_hotspot.signatures.clone(),
                target_signatures: hotspot.signatures.clone(),
                common_signatures,
                new_signatures,
                baseline_total_match_count: baseline_hotspot.total_match_count,
                target_total_match_count: hotspot.total_match_count,
            });
        }
    }

    new_module_hotspots.sort_by(|left, right| {
        right
            .target_occurrences
            .cmp(&left.target_occurrences)
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.file_name.cmp(&right.file_name))
    });
    strengthened_module_hotspots.sort_by(|left, right| {
        right
            .target_occurrences
            .cmp(&left.target_occurrences)
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.file_name.cmp(&right.file_name))
    });
    new_region_hotspots.sort_by(|left, right| {
        right
            .target_occurrences
            .cmp(&left.target_occurrences)
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.region_size.cmp(&right.region_size))
    });
    strengthened_region_hotspots.sort_by(|left, right| {
        right
            .target_occurrences
            .cmp(&left.target_occurrences)
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.region_size.cmp(&right.region_size))
    });

    YuzuMemorySnapshotSetComparison {
        baseline_directory: baseline.directory.clone(),
        target_directory: target.directory.clone(),
        baseline_snapshot_count: baseline.snapshot_count,
        target_snapshot_count: target.snapshot_count,
        new_module_hotspots,
        strengthened_module_hotspots,
        new_region_hotspots,
        strengthened_region_hotspots,
    }
}
