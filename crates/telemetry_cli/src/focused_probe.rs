use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::analysis::{
    compare_yuzu_focused_region_byte_experiment_labels,
    compare_yuzu_focused_region_byte_series_summaries,
    decode_yuzu_focused_region_bytes,
};
use super::types::*;
use crate::focused::{
    analyze_yuzu_focused_region_byte_snapshots, load_yuzu_focused_region_byte_snapshot_directory,
};

#[derive(Clone)]
struct DecodedFocusedRegionSnapshot {
    region: YuzuFocusedRegionSelection,
    bytes: Vec<u8>,
    unreadable_ranges: Vec<YuzuFocusedRegionByteUnreadableRange>,
}

fn focused_snapshot_byte_is_unreadable(
    unreadable_ranges: &[YuzuFocusedRegionByteUnreadableRange],
    offset: usize,
) -> bool {
    unreadable_ranges
        .iter()
        .any(|range| offset >= range.start_offset && offset < range.end_offset)
}

fn decode_focused_snapshot_report(
    report: &YuzuFocusedRegionByteSnapshotReport,
) -> Result<BTreeMap<(u64, u64), DecodedFocusedRegionSnapshot>, String> {
    report
        .regions
        .iter()
        .map(|snapshot| {
            let bytes = decode_yuzu_focused_region_bytes(snapshot)?;
            Ok((
                (snapshot.region.base_address, snapshot.region.end_address),
                DecodedFocusedRegionSnapshot {
                    region: snapshot.region.clone(),
                    bytes,
                    unreadable_ranges: snapshot.unreadable_ranges.clone(),
                },
            ))
        })
        .collect()
}

pub(crate) fn build_cross_label_probe_offset_analyses(
    baseline_snapshots: &[YuzuFocusedRegionByteSnapshotReport],
    target_snapshots: &[YuzuFocusedRegionByteSnapshotReport],
    top_offsets_per_region: usize,
) -> Result<BTreeMap<(u64, u64), YuzuFocusedRegionByteSeriesRegionAnalysis>, String> {
    #[derive(Clone)]
    struct OffsetAggregate {
        changed_transition_count: usize,
        observed_values_hex: BTreeSet<String>,
    }

    #[derive(Clone)]
    struct RegionAggregate {
        region: YuzuFocusedRegionSelection,
        snapshot_presence_count: usize,
        transition_count: usize,
        changed_transition_count: usize,
        unchanged_transition_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
        offsets: BTreeMap<usize, OffsetAggregate>,
    }

    let decoded_baseline = baseline_snapshots
        .iter()
        .map(decode_focused_snapshot_report)
        .collect::<Result<Vec<_>, _>>()?;
    let decoded_target = target_snapshots
        .iter()
        .map(decode_focused_snapshot_report)
        .collect::<Result<Vec<_>, _>>()?;

    let mut regions = BTreeMap::<(u64, u64), RegionAggregate>::new();

    for snapshot in decoded_baseline.iter().chain(decoded_target.iter()) {
        for (key, region) in snapshot {
            let entry = regions.entry(*key).or_insert_with(|| RegionAggregate {
                region: region.region.clone(),
                snapshot_presence_count: 0,
                transition_count: 0,
                changed_transition_count: 0,
                unchanged_transition_count: 0,
                total_differing_byte_count: 0,
                max_differing_byte_count: 0,
                offsets: BTreeMap::new(),
            });
            entry.snapshot_presence_count += 1;
        }
    }

    for baseline in &decoded_baseline {
        for target in &decoded_target {
            let keys = baseline
                .keys()
                .chain(target.keys())
                .copied()
                .collect::<BTreeSet<_>>();
            for key in keys {
                let Some(region_entry) = regions.get_mut(&key) else {
                    continue;
                };
                region_entry.transition_count += 1;

                let (Some(left), Some(right)) = (baseline.get(&key), target.get(&key)) else {
                    continue;
                };

                let shared_len = left.bytes.len().min(right.bytes.len());
                let mut differing_byte_count = 0usize;

                for offset in 0..shared_len {
                    if focused_snapshot_byte_is_unreadable(&left.unreadable_ranges, offset)
                        || focused_snapshot_byte_is_unreadable(&right.unreadable_ranges, offset)
                    {
                        continue;
                    }
                    if left.bytes[offset] == right.bytes[offset] {
                        continue;
                    }

                    differing_byte_count += 1;
                    let entry = region_entry.offsets.entry(offset).or_insert_with(|| OffsetAggregate {
                        changed_transition_count: 0,
                        observed_values_hex: BTreeSet::new(),
                    });
                    entry.changed_transition_count += 1;
                    entry
                        .observed_values_hex
                        .insert(format!("{:02X}", left.bytes[offset]));
                    entry
                        .observed_values_hex
                        .insert(format!("{:02X}", right.bytes[offset]));
                }

                if differing_byte_count > 0 {
                    region_entry.changed_transition_count += 1;
                    region_entry.total_differing_byte_count = region_entry
                        .total_differing_byte_count
                        .saturating_add(differing_byte_count);
                    region_entry.max_differing_byte_count = region_entry
                        .max_differing_byte_count
                        .max(differing_byte_count);
                } else {
                    region_entry.unchanged_transition_count += 1;
                }
            }
        }
    }

    Ok(regions
        .into_iter()
        .map(|(key, region)| {
            let mut top_offsets = region
                .offsets
                .into_iter()
                .map(|(offset, aggregate)| YuzuFocusedRegionByteOffsetVolatility {
                    offset,
                    offset_hex: format!("0x{offset:X}"),
                    address: region.region.base_address.saturating_add(offset as u64),
                    address_hex: format!(
                        "0x{:X}",
                        region.region.base_address.saturating_add(offset as u64)
                    ),
                    changed_transition_count: aggregate.changed_transition_count,
                    observed_values_hex: aggregate.observed_values_hex.into_iter().collect(),
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .changed_transition_count
                    .cmp(&left.changed_transition_count)
                    .then_with(|| right.observed_values_hex.len().cmp(&left.observed_values_hex.len()))
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            if top_offsets.len() > top_offsets_per_region {
                top_offsets.truncate(top_offsets_per_region);
            }
            (
                key,
                YuzuFocusedRegionByteSeriesRegionAnalysis {
                    base_address: region.region.base_address,
                    base_address_hex: region.region.base_address_hex,
                    end_address: region.region.end_address,
                    end_address_hex: region.region.end_address_hex,
                    region_size: region.region.region_size,
                    protection: region.region.protection,
                    kind: region.region.kind,
                    signatures: region.region.signatures,
                    selection_reason: region.region.selection_reason,
                    snapshot_presence_count: region.snapshot_presence_count,
                    transition_count: region.transition_count,
                    changed_transition_count: region.changed_transition_count,
                    unchanged_transition_count: region.unchanged_transition_count,
                    total_differing_byte_count: region.total_differing_byte_count,
                    max_differing_byte_count: region.max_differing_byte_count,
                    changed_offset_count: top_offsets.len(),
                    top_offsets,
                },
            )
        })
        .collect())
}

fn render_probe_recommendation_from_delta(
    reason: &str,
    delta: &YuzuFocusedRegionByteVolatilityDelta,
    baseline_analysis: Option<&YuzuFocusedRegionByteSeriesRegionAnalysis>,
    target_analysis: Option<&YuzuFocusedRegionByteSeriesRegionAnalysis>,
) -> YuzuFocusedRegionByteProbeRecommendation {
    let (offset_source, analysis) = target_analysis
        .map(|analysis| ("target", analysis))
        .or_else(|| baseline_analysis.map(|analysis| ("baseline", analysis)))
        .expect("probe recommendation requires baseline or target analysis");

    YuzuFocusedRegionByteProbeRecommendation {
        reason: reason.to_string(),
        offset_source: offset_source.to_string(),
        base_address: delta.base_address,
        base_address_hex: delta.base_address_hex.clone(),
        end_address: delta.end_address,
        end_address_hex: delta.end_address_hex.clone(),
        region_size: delta.region_size,
        protection: delta.protection.clone(),
        kind: delta.kind.clone(),
        signatures: delta.signatures.clone(),
        selection_reason: delta.selection_reason.clone(),
        baseline_changed_transition_count: delta.baseline_changed_transition_count,
        target_changed_transition_count: delta.target_changed_transition_count,
        baseline_total_differing_byte_count: delta.baseline_total_differing_byte_count,
        target_total_differing_byte_count: delta.target_total_differing_byte_count,
        changed_offset_count: analysis.changed_offset_count,
        top_offsets: analysis.top_offsets.clone(),
    }
}

fn render_probe_recommendation_from_target_region(
    reason: &str,
    target_analysis: &YuzuFocusedRegionByteSeriesRegionAnalysis,
    baseline_analysis: Option<&YuzuFocusedRegionByteSeriesRegionAnalysis>,
) -> YuzuFocusedRegionByteProbeRecommendation {
    YuzuFocusedRegionByteProbeRecommendation {
        reason: reason.to_string(),
        offset_source: "target".to_string(),
        base_address: target_analysis.base_address,
        base_address_hex: target_analysis.base_address_hex.clone(),
        end_address: target_analysis.end_address,
        end_address_hex: target_analysis.end_address_hex.clone(),
        region_size: target_analysis.region_size,
        protection: target_analysis.protection.clone(),
        kind: target_analysis.kind.clone(),
        signatures: target_analysis.signatures.clone(),
        selection_reason: target_analysis.selection_reason.clone(),
        baseline_changed_transition_count: baseline_analysis
            .map(|analysis| analysis.changed_transition_count)
            .unwrap_or(0),
        target_changed_transition_count: target_analysis.changed_transition_count,
        baseline_total_differing_byte_count: baseline_analysis
            .map(|analysis| analysis.total_differing_byte_count)
            .unwrap_or(0),
        target_total_differing_byte_count: target_analysis.total_differing_byte_count,
        changed_offset_count: target_analysis.changed_offset_count,
        top_offsets: target_analysis.top_offsets.clone(),
    }
}

pub(crate) fn recommend_yuzu_focused_region_byte_probes(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteExperimentCaptureReport,
    baseline_analysis: &YuzuFocusedRegionByteSeriesAnalysis,
    target_analysis: &YuzuFocusedRegionByteSeriesAnalysis,
    top_regions: usize,
) -> YuzuFocusedRegionByteProbeRecommendationReport {
    let comparison = compare_yuzu_focused_region_byte_series_summaries(
        &report.result.baseline.summary,
        &report.result.target.summary,
    );
    let baseline_by_region = baseline_analysis
        .regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let target_by_region = target_analysis
        .regions
        .iter()
        .map(|region| ((region.base_address, region.end_address), region))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::<(u64, u64)>::new();
    let mut recommendations = Vec::new();

    for delta in &comparison.increased_volatility_regions {
        let key = (delta.base_address, delta.end_address);
        if !seen.insert(key) {
            continue;
        }
        recommendations.push(render_probe_recommendation_from_delta(
            "increased_volatility",
            delta,
            baseline_by_region.get(&key).copied(),
            target_by_region.get(&key).copied(),
        ));
        if recommendations.len() >= top_regions {
            break;
        }
    }

    if recommendations.len() < top_regions {
        for delta in &comparison.target_only_regions {
            let key = (delta.base_address, delta.end_address);
            if !seen.insert(key) {
                continue;
            }
            recommendations.push(render_probe_recommendation_from_delta(
                "target_only",
                delta,
                baseline_by_region.get(&key).copied(),
                target_by_region.get(&key).copied(),
            ));
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    if recommendations.is_empty() {
        for region in &target_analysis.regions {
            if region.changed_transition_count == 0 {
                continue;
            }
            let key = (region.base_address, region.end_address);
            if !seen.insert(key) {
                continue;
            }
            recommendations.push(render_probe_recommendation_from_target_region(
                "target_volatility",
                region,
                baseline_by_region.get(&key).copied(),
            ));
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    if recommendations.is_empty() {
        for region in &target_analysis.regions {
            let key = (region.base_address, region.end_address);
            if !seen.insert(key) {
                continue;
            }
            recommendations.push(render_probe_recommendation_from_target_region(
                "target_presence",
                region,
                baseline_by_region.get(&key).copied(),
            ));
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    YuzuFocusedRegionByteProbeRecommendationReport {
        report_path: report_path.clone(),
        source_report_path: report.source_report_path.clone(),
        experiment_label: report.experiment_label.clone(),
        top_regions,
        top_offsets_per_region: target_analysis.top_offsets_per_region,
        baseline_snapshot_count: report.result.baseline.summary.snapshot_count,
        target_snapshot_count: report.result.target.summary.snapshot_count,
        recommendations,
    }
}

#[derive(Clone)]
struct AggregatedOffsetRegion {
    base_address: u64,
    base_address_hex: String,
    end_address: u64,
    end_address_hex: String,
    region_size: usize,
    protection: Option<String>,
    kind: Option<String>,
    signatures: Vec<String>,
    selection_reason: String,
    changed_offset_set: BTreeSet<usize>,
    offsets: BTreeMap<usize, (usize, BTreeSet<String>)>,
}

fn aggregate_probe_offsets(
    analyses: &[YuzuFocusedRegionByteSeriesAnalysis],
    top_offsets_per_region: usize,
) -> BTreeMap<(u64, u64), YuzuFocusedRegionByteSeriesRegionAnalysis> {
    let mut regions = BTreeMap::<(u64, u64), AggregatedOffsetRegion>::new();

    for analysis in analyses {
        for region in &analysis.regions {
            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| AggregatedOffsetRegion {
                    base_address: region.base_address,
                    base_address_hex: region.base_address_hex.clone(),
                    end_address: region.end_address,
                    end_address_hex: region.end_address_hex.clone(),
                    region_size: region.region_size,
                    protection: region.protection.clone(),
                    kind: region.kind.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    changed_offset_set: BTreeSet::new(),
                    offsets: BTreeMap::new(),
                });
            for offset in &region.top_offsets {
                entry.changed_offset_set.insert(offset.offset);
                let offset_entry = entry
                    .offsets
                    .entry(offset.offset)
                    .or_insert_with(|| (0, BTreeSet::new()));
                offset_entry.0 += offset.changed_transition_count;
                for value in &offset.observed_values_hex {
                    offset_entry.1.insert(value.clone());
                }
            }
        }
    }

    regions
        .into_iter()
        .map(|((base_address, end_address), region)| {
            let mut top_offsets = region
                .offsets
                .into_iter()
                .map(|(offset, (changed_transition_count, observed_values_hex))| {
                    YuzuFocusedRegionByteOffsetVolatility {
                        offset,
                        offset_hex: format!("0x{offset:X}"),
                        address: base_address.saturating_add(offset as u64),
                        address_hex: format!(
                            "0x{:X}",
                            base_address.saturating_add(offset as u64)
                        ),
                        changed_transition_count,
                        observed_values_hex: observed_values_hex.into_iter().collect(),
                    }
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .changed_transition_count
                    .cmp(&left.changed_transition_count)
                    .then_with(|| right.observed_values_hex.len().cmp(&left.observed_values_hex.len()))
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            if top_offsets.len() > top_offsets_per_region {
                top_offsets.truncate(top_offsets_per_region);
            }
            (
                (base_address, end_address),
                YuzuFocusedRegionByteSeriesRegionAnalysis {
                    base_address: region.base_address,
                    base_address_hex: region.base_address_hex,
                    end_address: region.end_address,
                    end_address_hex: region.end_address_hex,
                    region_size: region.region_size,
                    protection: region.protection,
                    kind: region.kind,
                    signatures: region.signatures,
                    selection_reason: region.selection_reason,
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                    changed_offset_count: region.changed_offset_set.len(),
                    top_offsets,
                },
            )
        })
        .collect()
}

fn render_label_probe_recommendation_from_delta(
    reason: &str,
    delta: &YuzuFocusedRegionByteVolatilityDelta,
    target_offsets: Option<&YuzuFocusedRegionByteSeriesRegionAnalysis>,
) -> YuzuFocusedRegionByteProbeRecommendation {
    let target_offsets = target_offsets.expect("label probe recommendation requires target offsets");
    YuzuFocusedRegionByteProbeRecommendation {
        reason: reason.to_string(),
        offset_source: "target_label".to_string(),
        base_address: delta.base_address,
        base_address_hex: delta.base_address_hex.clone(),
        end_address: delta.end_address,
        end_address_hex: delta.end_address_hex.clone(),
        region_size: delta.region_size,
        protection: delta.protection.clone(),
        kind: delta.kind.clone(),
        signatures: delta.signatures.clone(),
        selection_reason: delta.selection_reason.clone(),
        baseline_changed_transition_count: delta.baseline_changed_transition_count,
        target_changed_transition_count: delta.target_changed_transition_count,
        baseline_total_differing_byte_count: delta.baseline_total_differing_byte_count,
        target_total_differing_byte_count: delta.target_total_differing_byte_count,
        changed_offset_count: target_offsets.changed_offset_count,
        top_offsets: target_offsets.top_offsets.clone(),
    }
}

fn region_has_probe_offsets(region: &YuzuFocusedRegionByteSeriesRegionAnalysis) -> bool {
    region.changed_offset_count > 0 && !region.top_offsets.is_empty()
}

pub(crate) fn recommend_yuzu_focused_region_byte_label_probes(
    root_directory: &PathBuf,
    summary: &YuzuFocusedRegionByteExperimentLabelInventorySummary,
    baseline_label: &str,
    target_label: &str,
    baseline_analyses: &[YuzuFocusedRegionByteSeriesAnalysis],
    target_analyses: &[YuzuFocusedRegionByteSeriesAnalysis],
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteLabelProbeRecommendationReport, String> {
    let comparison =
        compare_yuzu_focused_region_byte_experiment_labels(summary, baseline_label, target_label)?;
    let target_offsets = aggregate_probe_offsets(target_analyses, top_offsets_per_region);
    let mut recommendations = Vec::new();
    let mut seen = BTreeSet::<(u64, u64)>::new();

    for delta in &comparison.comparison.increased_volatility_regions {
        let key = (delta.base_address, delta.end_address);
        if !seen.insert(key) {
            continue;
        }
        if let Some(offsets) = target_offsets.get(&key).filter(|offsets| region_has_probe_offsets(offsets)) {
            recommendations.push(render_label_probe_recommendation_from_delta(
                "increased_volatility",
                delta,
                Some(offsets),
            ));
        }
        if recommendations.len() >= top_regions {
            break;
        }
    }

    if recommendations.len() < top_regions {
        for delta in &comparison.comparison.target_only_regions {
            let key = (delta.base_address, delta.end_address);
            if !seen.insert(key) {
                continue;
            }
            if let Some(offsets) = target_offsets.get(&key).filter(|offsets| region_has_probe_offsets(offsets)) {
                recommendations.push(render_label_probe_recommendation_from_delta(
                    "target_only",
                    delta,
                    Some(offsets),
                ));
            }
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    if recommendations.is_empty() {
        let mut fallback_regions = target_offsets.values().collect::<Vec<_>>();
        fallback_regions.sort_by(|left, right| {
            right
                .changed_offset_count
                .cmp(&left.changed_offset_count)
                .then_with(|| right.top_offsets.len().cmp(&left.top_offsets.len()))
                .then_with(|| left.base_address.cmp(&right.base_address))
        });

        for region in fallback_regions {
            if !region_has_probe_offsets(region) {
                continue;
            }
            let key = (region.base_address, region.end_address);
            if !seen.insert(key) {
                continue;
            }
            recommendations.push(YuzuFocusedRegionByteProbeRecommendation {
                reason: "target_label_offsets".to_string(),
                offset_source: "target_label".to_string(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                baseline_changed_transition_count: baseline_analyses.len(),
                target_changed_transition_count: target_analyses.len(),
                baseline_total_differing_byte_count: 0,
                target_total_differing_byte_count: 0,
                changed_offset_count: region.changed_offset_count,
                top_offsets: region.top_offsets.clone(),
            });
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    if recommendations.is_empty() {
        let mut raw_regions = target_analyses
            .iter()
            .flat_map(|analysis| analysis.regions.iter())
            .filter(|region| region.changed_offset_count > 0)
            .collect::<Vec<_>>();
        raw_regions.sort_by(|left, right| {
            right
                .changed_transition_count
                .cmp(&left.changed_transition_count)
                .then_with(|| right.changed_offset_count.cmp(&left.changed_offset_count))
                .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
                .then_with(|| left.base_address.cmp(&right.base_address))
        });

        for region in raw_regions {
            let key = (region.base_address, region.end_address);
            if !seen.insert(key) {
                continue;
            }
            recommendations.push(YuzuFocusedRegionByteProbeRecommendation {
                reason: "target_label_raw_offsets".to_string(),
                offset_source: "target_label".to_string(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                baseline_changed_transition_count: baseline_analyses.len(),
                target_changed_transition_count: target_analyses.len(),
                baseline_total_differing_byte_count: 0,
                target_total_differing_byte_count: region.total_differing_byte_count,
                changed_offset_count: region.changed_offset_count,
                top_offsets: region.top_offsets.clone(),
            });
            if recommendations.len() >= top_regions {
                break;
            }
        }
    }

    Ok(YuzuFocusedRegionByteLabelProbeRecommendationReport {
        root_directory: root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        top_regions,
        top_offsets_per_region,
        baseline_experiment_count: comparison.baseline_summary.experiment_count,
        target_experiment_count: comparison.target_summary.experiment_count,
        baseline_snapshot_count: comparison.baseline_summary.snapshot_count,
        target_snapshot_count: comparison.target_summary.snapshot_count,
        recommendations,
    })
}

pub(crate) fn recommend_yuzu_focused_region_byte_label_probes_from_reports(
    root_directory: &PathBuf,
    summary: &YuzuFocusedRegionByteExperimentLabelInventorySummary,
    reports: &[(PathBuf, YuzuFocusedRegionByteExperimentCaptureReport)],
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteLabelProbeRecommendationReport, String> {
    let mut baseline_analyses = Vec::new();
    let mut target_analyses = Vec::new();
    let mut baseline_label_snapshots = Vec::new();
    let mut target_label_snapshots = Vec::new();

    for (_report_path, report) in reports {
        let Some(label) = report.experiment_label.as_deref() else {
            continue;
        };
        if label != baseline_label && label != target_label {
            continue;
        }

        let baseline_series_snapshots =
            load_yuzu_focused_region_byte_snapshot_directory(&report.result.baseline.directory)?;
        let target_series_snapshots =
            load_yuzu_focused_region_byte_snapshot_directory(&report.result.target.directory)?;
        let baseline_series_analysis = analyze_yuzu_focused_region_byte_snapshots(
            &report.result.baseline.directory,
            &baseline_series_snapshots,
            top_offsets_per_region,
        )?;
        let target_series_analysis = analyze_yuzu_focused_region_byte_snapshots(
            &report.result.target.directory,
            &target_series_snapshots,
            top_offsets_per_region,
        )?;

        if label == baseline_label {
            baseline_analyses.push(baseline_series_analysis.clone());
            baseline_analyses.push(target_series_analysis.clone());
            baseline_label_snapshots.extend(
                baseline_series_snapshots
                    .iter()
                    .map(|(_path, snapshot)| snapshot.clone()),
            );
            baseline_label_snapshots.extend(
                target_series_snapshots
                    .iter()
                    .map(|(_path, snapshot)| snapshot.clone()),
            );
        }
        if label == target_label {
            target_analyses.push(baseline_series_analysis);
            target_analyses.push(target_series_analysis);
            target_label_snapshots.extend(
                baseline_series_snapshots
                    .iter()
                    .map(|(_path, snapshot)| snapshot.clone()),
            );
            target_label_snapshots.extend(
                target_series_snapshots
                    .iter()
                    .map(|(_path, snapshot)| snapshot.clone()),
            );
        }
    }

    let mut report = recommend_yuzu_focused_region_byte_label_probes(
        root_directory,
        summary,
        baseline_label,
        target_label,
        &baseline_analyses,
        &target_analyses,
        top_regions,
        top_offsets_per_region,
    )?;

    if report.recommendations.is_empty() {
        let cross_label_analyses = build_cross_label_probe_offset_analyses(
            &baseline_label_snapshots,
            &target_label_snapshots,
            top_offsets_per_region,
        )?;
        let mut regions = cross_label_analyses.values().collect::<Vec<_>>();
        regions.retain(|region| region_has_probe_offsets(region));
        regions.sort_by(|left, right| {
            right
                .changed_transition_count
                .cmp(&left.changed_transition_count)
                .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
                .then_with(|| right.changed_offset_count.cmp(&left.changed_offset_count))
                .then_with(|| left.base_address.cmp(&right.base_address))
        });

        report.recommendations = regions
            .into_iter()
            .take(top_regions)
            .map(|region| YuzuFocusedRegionByteProbeRecommendation {
                reason: "cross_label_difference".to_string(),
                offset_source: "label_pair".to_string(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                baseline_changed_transition_count: 0,
                target_changed_transition_count: region.changed_transition_count,
                baseline_total_differing_byte_count: 0,
                target_total_differing_byte_count: region.total_differing_byte_count,
                changed_offset_count: region.changed_offset_count,
                top_offsets: region.top_offsets.clone(),
            })
            .collect();
    }

    Ok(report)
}
