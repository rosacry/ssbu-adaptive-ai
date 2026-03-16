use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    thread,
};

use super::live_hypothesis_experiment_live::{
    build_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot,
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot,
};
use super::types::*;
use crate::util::{prepare_json_capture_directory, union_sorted};

fn discriminator_snapshot_file_name(index: usize, captured_at_unix_ms: u64) -> String {
    format!("hypothesis-discriminator-live-{index:04}-{captured_at_unix_ms}.json")
}

fn decode_preview_hex(preview_hex: &str) -> Result<Vec<u8>, String> {
    if preview_hex.trim().is_empty() {
        return Ok(Vec::new());
    }

    preview_hex
        .split_whitespace()
        .map(|part| {
            u8::from_str_radix(part, 16)
                .map_err(|error| format!("failed to parse preview byte {part}: {error}"))
        })
        .collect()
}

fn decode_scalar_bytes(view: &YuzuFocusedRegionByteProbeScalarView) -> Result<Vec<u8>, String> {
    let bytes = if view.bytes.is_empty() {
        decode_preview_hex(&view.preview_hex)?
    } else {
        view.bytes.clone()
    };

    if bytes.len() != view.byte_len {
        return Err(format!(
            "live discriminator byte length mismatch at {}: expected {}, decoded {}",
            view.address_hex,
            view.byte_len,
            bytes.len()
        ));
    }

    Ok(bytes)
}

fn differing_byte_count(
    left: &YuzuFocusedRegionByteProbeScalarView,
    right: &YuzuFocusedRegionByteProbeScalarView,
) -> Result<usize, String> {
    let left_bytes = decode_scalar_bytes(left)?;
    let right_bytes = decode_scalar_bytes(right)?;
    let shared = left_bytes.len().min(right_bytes.len());
    let mut differing = 0usize;
    for index in 0..shared {
        if left_bytes[index] != right_bytes[index] {
            differing += 1;
        }
    }
    Ok(differing.saturating_add(left_bytes.len().max(right_bytes.len()) - shared))
}

pub(crate) fn read_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(
    input_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveSnapshotReport, String>
{
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read focused region byte probe state hypothesis experiment discriminator snapshot {}: {error}",
            input_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte probe state hypothesis experiment discriminator snapshot {}: {error}",
            input_path.display()
        )
    })
}

pub(crate) fn load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot_directory(
    directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveSnapshotReport)>, String>
{
    let mut snapshot_paths = fs::read_dir(directory)
        .map_err(|error| {
            format!(
                "failed to read focused region byte probe state hypothesis experiment discriminator snapshot directory {}: {error}",
                directory.display()
            )
        })?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            format!(
                "failed to enumerate focused region byte probe state hypothesis experiment discriminator snapshot directory {}: {error}",
                directory.display()
            )
        })?;
    snapshot_paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"));
    snapshot_paths.sort();

    snapshot_paths
        .into_iter()
        .map(|path| {
            let report =
                read_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(&path)?;
            Ok((path, report))
        })
        .collect()
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveSnapshotReport)],
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary, String>
{
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        state_classifications: Vec<String>,
        scalar_kinds: Vec<String>,
        field_kinds: Vec<String>,
        score: i64,
        changed_transition_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
        observed_preview_hex: Vec<String>,
    }

    #[derive(Clone)]
    struct RegionAggregate {
        comparison_category: String,
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        region_classifications: Vec<String>,
        field_kinds: Vec<String>,
        categories: Vec<String>,
        score: i64,
        snapshot_presence_count: usize,
        transition_count: usize,
        changed_transition_count: usize,
        unchanged_transition_count: usize,
        total_differing_offset_count: usize,
        total_differing_byte_count: usize,
        max_offset_differing_byte_count: usize,
        offsets: BTreeMap<usize, OffsetAggregate>,
    }

    let mut earliest: Option<u64> = None;
    let mut latest: Option<u64> = None;
    let mut regions = BTreeMap::<(u64, u64), RegionAggregate>::new();

    for (_path, snapshot) in snapshots {
        earliest = Some(match earliest {
            Some(value) => value.min(snapshot.captured_at_unix_ms),
            None => snapshot.captured_at_unix_ms,
        });
        latest = Some(match latest {
            Some(value) => value.max(snapshot.captured_at_unix_ms),
            None => snapshot.captured_at_unix_ms,
        });

        for region in &snapshot.regions {
            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| RegionAggregate {
                    comparison_category: region.comparison_category.clone(),
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    region_classifications: region.region_classifications.clone(),
                    field_kinds: region.field_kinds.clone(),
                    categories: region.categories.clone(),
                    score: region.score,
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            entry.snapshot_presence_count += 1;
        }
    }

    for window in snapshots.windows(2) {
        let [(left_path, left), (right_path, right)] = window else {
            continue;
        };
        let left_regions = left
            .regions
            .iter()
            .map(|region| ((region.base_address, region.end_address), region))
            .collect::<BTreeMap<_, _>>();
        let right_regions = right
            .regions
            .iter()
            .map(|region| ((region.base_address, region.end_address), region))
            .collect::<BTreeMap<_, _>>();
        let keys = left_regions
            .keys()
            .chain(right_regions.keys())
            .copied()
            .collect::<BTreeSet<_>>();

        for key in keys {
            let left_region = left_regions.get(&key).copied();
            let right_region = right_regions.get(&key).copied();
            let region = left_region.or(right_region).ok_or_else(|| {
                format!(
                    "failed to resolve hypothesis experiment discriminator series region in {} and {}",
                    left_path.display(),
                    right_path.display()
                )
            })?;

            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| RegionAggregate {
                    comparison_category: region.comparison_category.clone(),
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    region_classifications: region.region_classifications.clone(),
                    field_kinds: region.field_kinds.clone(),
                    categories: region.categories.clone(),
                    score: region.score,
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            entry.signatures = union_sorted(&entry.signatures, &region.signatures);
            entry.region_classifications =
                union_sorted(&entry.region_classifications, &region.region_classifications);
            entry.field_kinds = union_sorted(&entry.field_kinds, &region.field_kinds);
            entry.categories = union_sorted(&entry.categories, &region.categories);
            entry.score = entry.score.max(region.score);
            entry.transition_count += 1;

            let left_offsets = left_region
                .map(|region| {
                    region
                        .offsets
                        .iter()
                        .map(|offset| (offset.offset, offset))
                        .collect::<BTreeMap<_, _>>()
                })
                .unwrap_or_default();
            let right_offsets = right_region
                .map(|region| {
                    region
                        .offsets
                        .iter()
                        .map(|offset| (offset.offset, offset))
                        .collect::<BTreeMap<_, _>>()
                })
                .unwrap_or_default();
            let offset_keys = left_offsets
                .keys()
                .chain(right_offsets.keys())
                .copied()
                .collect::<BTreeSet<_>>();

            let mut region_changed = false;
            for offset in offset_keys {
                let left_offset = left_offsets.get(&offset).copied();
                let right_offset = right_offsets.get(&offset).copied();
                let differing_byte_count = match (left_offset, right_offset) {
                    (Some(left_offset), Some(right_offset)) => {
                        differing_byte_count(&left_offset.live, &right_offset.live)?
                    }
                    (Some(left_offset), None) => left_offset.live.byte_len,
                    (None, Some(right_offset)) => right_offset.live.byte_len,
                    (None, None) => 0,
                };

                if differing_byte_count == 0 && left_offset.is_some() == right_offset.is_some() {
                    continue;
                }

                region_changed = true;
                entry.total_differing_offset_count += 1;
                entry.total_differing_byte_count += differing_byte_count;
                entry.max_offset_differing_byte_count = entry
                    .max_offset_differing_byte_count
                    .max(differing_byte_count);

                let left_preview = left_offset.map(|offset| offset.live.preview_hex.clone());
                let right_preview = right_offset.map(|offset| offset.live.preview_hex.clone());
                let mut observed_preview_hex = Vec::new();
                if let Some(preview) = left_preview {
                    observed_preview_hex.push(preview);
                }
                if let Some(preview) = right_preview {
                    observed_preview_hex.push(preview);
                }
                observed_preview_hex.sort();
                observed_preview_hex.dedup();

                let offset_entry = entry.offsets.entry(offset).or_default();
                if offset_entry.offset_hex.is_empty() {
                    offset_entry.offset_hex = left_offset
                        .map(|offset| offset.offset_hex.clone())
                        .or_else(|| right_offset.map(|offset| offset.offset_hex.clone()))
                        .unwrap_or_else(|| format!("0x{offset:X}"));
                }
                if offset_entry.address == 0 {
                    offset_entry.address = left_offset
                        .map(|offset| offset.address)
                        .or_else(|| right_offset.map(|offset| offset.address))
                        .unwrap_or_else(|| region.base_address.saturating_add(offset as u64));
                }
                if offset_entry.address_hex.is_empty() {
                    offset_entry.address_hex = left_offset
                        .map(|offset| offset.address_hex.clone())
                        .or_else(|| right_offset.map(|offset| offset.address_hex.clone()))
                        .unwrap_or_else(|| format!("0x{:X}", offset_entry.address));
                }
                if let Some(offset) = left_offset.or(right_offset) {
                    offset_entry.state_classifications = union_sorted(
                        &offset_entry.state_classifications,
                        &offset.state_classifications,
                    );
                    offset_entry.scalar_kinds =
                        union_sorted(&offset_entry.scalar_kinds, &offset.scalar_kinds);
                    offset_entry.field_kinds =
                        union_sorted(&offset_entry.field_kinds, &offset.field_kinds);
                    offset_entry.score = offset_entry.score.max(offset.score);
                }
                offset_entry.changed_transition_count += 1;
                offset_entry.total_differing_byte_count += differing_byte_count;
                offset_entry.max_differing_byte_count = offset_entry
                    .max_differing_byte_count
                    .max(differing_byte_count);
                offset_entry.observed_preview_hex =
                    union_sorted(&offset_entry.observed_preview_hex, &observed_preview_hex);
            }

            if region_changed {
                entry.changed_transition_count += 1;
            } else {
                entry.unchanged_transition_count += 1;
            }
        }
    }

    let mut region_volatility = regions
        .into_iter()
        .map(|((base_address, end_address), region)| {
            let mut top_offsets = region
                .offsets
                .into_iter()
                .map(|(offset, aggregate)| {
                    YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility {
                        offset,
                        offset_hex: aggregate.offset_hex,
                        address: aggregate.address,
                        address_hex: aggregate.address_hex,
                        state_classifications: aggregate.state_classifications,
                        scalar_kinds: aggregate.scalar_kinds,
                        field_kinds: aggregate.field_kinds,
                        score: aggregate.score,
                        changed_transition_count: aggregate.changed_transition_count,
                        total_differing_byte_count: aggregate.total_differing_byte_count,
                        max_differing_byte_count: aggregate.max_differing_byte_count,
                        observed_preview_hex: aggregate.observed_preview_hex,
                    }
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .changed_transition_count
                    .cmp(&left.changed_transition_count)
                    .then_with(|| {
                        right
                            .total_differing_byte_count
                            .cmp(&left.total_differing_byte_count)
                    })
                    .then_with(|| right.score.cmp(&left.score))
                    .then_with(|| left.offset.cmp(&right.offset))
            });

            YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility {
                comparison_category: region.comparison_category,
                base_address,
                base_address_hex: region.base_address_hex,
                end_address,
                end_address_hex: region.end_address_hex,
                signatures: region.signatures,
                selection_reason: region.selection_reason,
                region_classifications: region.region_classifications,
                field_kinds: region.field_kinds,
                categories: region.categories,
                score: region.score,
                snapshot_presence_count: region.snapshot_presence_count,
                transition_count: region.transition_count,
                changed_transition_count: region.changed_transition_count,
                unchanged_transition_count: region.unchanged_transition_count,
                total_differing_offset_count: region.total_differing_offset_count,
                total_differing_byte_count: region.total_differing_byte_count,
                max_offset_differing_byte_count: region.max_offset_differing_byte_count,
                top_offsets,
            }
        })
        .collect::<Vec<_>>();
    region_volatility.sort_by(|left, right| {
        right
            .changed_transition_count
            .cmp(&left.changed_transition_count)
            .then_with(|| {
                right
                    .total_differing_byte_count
                    .cmp(&left.total_differing_byte_count)
            })
            .then_with(|| right.score.cmp(&left.score))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    Ok(YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        earliest_captured_at_unix_ms: earliest,
        latest_captured_at_unix_ms: latest,
        region_volatility,
    })
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
    report: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorReport,
    output_directory: &PathBuf,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport, String>
{
    prepare_json_capture_directory(
        output_directory,
        "focused region byte probe state hypothesis experiment discriminator series",
    )?;

    let mut snapshot_paths = Vec::with_capacity(count);
    for index in 0..count {
        let snapshot =
            build_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(
                report,
                mod_name,
            )?;
        let snapshot_path =
            output_directory.join(discriminator_snapshot_file_name(index, snapshot.captured_at_unix_ms));
        write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(
            &snapshot_path,
            &snapshot,
        )?;
        snapshot_paths.push(snapshot_path);

        if index + 1 < count && interval_ms > 0 {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
        }
    }

    let snapshots =
        load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot_directory(output_directory)?;
    let summary =
        summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshots(
            output_directory,
            &snapshots,
        )?;

    Ok(
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport {
            root_directory: report.root_directory.clone(),
            left_baseline_label: report.left_baseline_label.clone(),
            left_target_label: report.left_target_label.clone(),
            right_baseline_label: report.right_baseline_label.clone(),
            right_target_label: report.right_target_label.clone(),
            top_regions: report.top_regions,
            top_offsets_per_region: report.top_offsets_per_region,
            directory: output_directory.clone(),
            requested_count: count,
            interval_ms,
            snapshot_paths,
            summary,
        },
    )
}
