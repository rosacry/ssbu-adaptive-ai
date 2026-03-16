use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    thread,
};

use super::live_state_manifest_live::*;
use crate::util::{prepare_json_capture_directory, union_sorted};

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) decision: String,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestSeriesRegionVolatility {
    pub(crate) origin_group: String,
    pub(crate) role: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) decision: String,
    pub(crate) reason: String,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) readable_snapshot_count: usize,
    pub(crate) unreadable_snapshot_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) skipped_transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuActiveStateSignalManifestSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuActiveStateSignalManifestSeriesRegionVolatility>,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestSeriesCaptureReport {
    pub(crate) manifest_path: PathBuf,
    pub(crate) manifest_name: String,
    pub(crate) baseline_label: String,
    pub(crate) training_label: String,
    pub(crate) match_label: String,
    pub(crate) next_action: String,
    pub(crate) next_action_rationale: String,
    pub(crate) integration_ready_region_count: usize,
    pub(crate) live_watch_region_count: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuActiveStateSignalManifestSeriesSummary,
}

fn active_state_signal_manifest_snapshot_file_name(index: usize, captured_at_unix_ms: u64) -> String {
    format!("state-signals-{index:04}-{captured_at_unix_ms}.json")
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

fn decode_scalar_bytes(
    view: &super::types::YuzuFocusedRegionByteProbeScalarView,
) -> Result<Vec<u8>, String> {
    let bytes = if view.bytes.is_empty() {
        decode_preview_hex(&view.preview_hex)?
    } else {
        view.bytes.clone()
    };

    if bytes.len() != view.byte_len {
        return Err(format!(
            "active state-signal byte length mismatch at {}: expected {}, decoded {}",
            view.address_hex,
            view.byte_len,
            bytes.len()
        ));
    }

    Ok(bytes)
}

fn differing_byte_count(
    left: &super::types::YuzuFocusedRegionByteProbeScalarView,
    right: &super::types::YuzuFocusedRegionByteProbeScalarView,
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

pub(crate) fn load_yuzu_active_state_signal_manifest_snapshot_directory(
    directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuActiveStateSignalManifestLiveSnapshotReport)>, String> {
    let mut snapshot_paths = fs::read_dir(directory)
        .map_err(|error| {
            format!(
                "failed to read active state-signal manifest snapshot directory {}: {error}",
                directory.display()
            )
        })?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            format!(
                "failed to enumerate active state-signal manifest snapshot directory {}: {error}",
                directory.display()
            )
        })?;
    snapshot_paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"));
    snapshot_paths.sort();

    snapshot_paths
        .into_iter()
        .map(|path| {
            let report = read_yuzu_active_state_signal_manifest_snapshot(&path)?;
            Ok((path, report))
        })
        .collect()
}

pub(crate) fn summarize_yuzu_active_state_signal_manifest_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuActiveStateSignalManifestLiveSnapshotReport)],
) -> Result<YuzuActiveStateSignalManifestSeriesSummary, String> {
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        classifications: Vec<String>,
        model_score: f64,
        decision: String,
        changed_transition_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
        observed_preview_hex: Vec<String>,
    }

    #[derive(Clone)]
    struct RegionAggregate {
        origin_group: String,
        role: String,
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
        classifications: Vec<String>,
        model_score: f64,
        decision: String,
        reason: String,
        snapshot_presence_count: usize,
        readable_snapshot_count: usize,
        unreadable_snapshot_count: usize,
        transition_count: usize,
        skipped_transition_count: usize,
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
                    origin_group: region.origin_group.clone(),
                    role: region.role.clone(),
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    classifications: region.classifications.clone(),
                    model_score: region.model_score,
                    decision: region.decision.clone(),
                    reason: region.reason.clone(),
                    snapshot_presence_count: 0,
                    readable_snapshot_count: 0,
                    unreadable_snapshot_count: 0,
                    transition_count: 0,
                    skipped_transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            entry.snapshot_presence_count += 1;
            if region.readable_offset_count > 0 {
                entry.readable_snapshot_count += 1;
            } else {
                entry.unreadable_snapshot_count += 1;
            }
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
                    "failed to resolve active state-signal manifest series region in {} and {}",
                    left_path.display(),
                    right_path.display()
                )
            })?;

            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| RegionAggregate {
                    origin_group: region.origin_group.clone(),
                    role: region.role.clone(),
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    classifications: region.classifications.clone(),
                    model_score: region.model_score,
                    decision: region.decision.clone(),
                    reason: region.reason.clone(),
                    snapshot_presence_count: 0,
                    readable_snapshot_count: 0,
                    unreadable_snapshot_count: 0,
                    transition_count: 0,
                    skipped_transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            entry.signatures = union_sorted(&entry.signatures, &region.signatures);
            entry.classifications = union_sorted(&entry.classifications, &region.classifications);
            entry.model_score = entry.model_score.max(region.model_score);

            let left_readable = left_region
                .map(|region| region.readable_offset_count > 0)
                .unwrap_or(false);
            let right_readable = right_region
                .map(|region| region.readable_offset_count > 0)
                .unwrap_or(false);
            if !left_readable || !right_readable {
                entry.skipped_transition_count += 1;
                continue;
            }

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
            let mut region_differing_offset_count = 0usize;
            let mut region_differing_byte_count = 0usize;
            let mut region_max_offset_differing_byte_count = 0usize;

            for offset_key in offset_keys {
                let left_offset = left_offsets.get(&offset_key).copied();
                let right_offset = right_offsets.get(&offset_key).copied();
                let offset = left_offset.or(right_offset).ok_or_else(|| {
                    format!(
                        "failed to resolve active state-signal manifest series offset in {} and {}",
                        left_path.display(),
                        right_path.display()
                    )
                })?;
                let aggregate = entry.offsets.entry(offset_key).or_insert_with(|| OffsetAggregate {
                    offset_hex: offset.offset_hex.clone(),
                    address: offset.address,
                    address_hex: offset.address_hex.clone(),
                    classifications: offset.classifications.clone(),
                    model_score: offset.model_score,
                    decision: offset.decision.clone(),
                    changed_transition_count: 0,
                    total_differing_byte_count: 0,
                    max_differing_byte_count: 0,
                    observed_preview_hex: Vec::new(),
                });
                aggregate.classifications =
                    union_sorted(&aggregate.classifications, &offset.classifications);
                aggregate.model_score = aggregate.model_score.max(offset.model_score);

                if let Some(left_offset) = left_offset {
                    if !aggregate
                        .observed_preview_hex
                        .iter()
                        .any(|preview| preview == &left_offset.live.preview_hex)
                    {
                        aggregate
                            .observed_preview_hex
                            .push(left_offset.live.preview_hex.clone());
                    }
                }
                if let Some(right_offset) = right_offset {
                    if !aggregate
                        .observed_preview_hex
                        .iter()
                        .any(|preview| preview == &right_offset.live.preview_hex)
                    {
                        aggregate
                            .observed_preview_hex
                            .push(right_offset.live.preview_hex.clone());
                    }
                }

                let differing_byte_count = match (left_offset, right_offset) {
                    (Some(left_offset), Some(right_offset)) => {
                        differing_byte_count(&left_offset.live, &right_offset.live)?
                    }
                    (Some(left_offset), None) => left_offset.live.byte_len,
                    (None, Some(right_offset)) => right_offset.live.byte_len,
                    (None, None) => 0,
                };

                if differing_byte_count > 0 {
                    region_changed = true;
                    region_differing_offset_count += 1;
                    region_differing_byte_count += differing_byte_count;
                    region_max_offset_differing_byte_count =
                        region_max_offset_differing_byte_count.max(differing_byte_count);
                    aggregate.changed_transition_count += 1;
                    aggregate.total_differing_byte_count += differing_byte_count;
                    aggregate.max_differing_byte_count =
                        aggregate.max_differing_byte_count.max(differing_byte_count);
                }
            }

            entry.total_differing_offset_count += region_differing_offset_count;
            entry.total_differing_byte_count += region_differing_byte_count;
            entry.max_offset_differing_byte_count = entry
                .max_offset_differing_byte_count
                .max(region_max_offset_differing_byte_count);

            if region_changed {
                entry.changed_transition_count += 1;
            } else {
                entry.unchanged_transition_count += 1;
            }
        }
    }

    let mut region_volatility = regions
        .into_iter()
        .map(|((base_address, end_address), aggregate)| {
            let mut top_offsets = aggregate
                .offsets
                .into_iter()
                .map(|(offset, aggregate)| YuzuActiveStateSignalManifestSeriesOffsetVolatility {
                    offset,
                    offset_hex: aggregate.offset_hex,
                    address: aggregate.address,
                    address_hex: aggregate.address_hex,
                    classifications: aggregate.classifications,
                    model_score: aggregate.model_score,
                    decision: aggregate.decision,
                    changed_transition_count: aggregate.changed_transition_count,
                    total_differing_byte_count: aggregate.total_differing_byte_count,
                    max_differing_byte_count: aggregate.max_differing_byte_count,
                    observed_preview_hex: aggregate.observed_preview_hex,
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
                    .then_with(|| {
                        right
                            .max_differing_byte_count
                            .cmp(&left.max_differing_byte_count)
                    })
                    .then_with(|| right.model_score.total_cmp(&left.model_score))
                    .then_with(|| left.address.cmp(&right.address))
            });

            YuzuActiveStateSignalManifestSeriesRegionVolatility {
                origin_group: aggregate.origin_group,
                role: aggregate.role,
                base_address,
                base_address_hex: aggregate.base_address_hex,
                end_address,
                end_address_hex: aggregate.end_address_hex,
                signatures: aggregate.signatures,
                selection_reason: aggregate.selection_reason,
                classifications: aggregate.classifications,
                model_score: aggregate.model_score,
                decision: aggregate.decision,
                reason: aggregate.reason,
                snapshot_presence_count: aggregate.snapshot_presence_count,
                readable_snapshot_count: aggregate.readable_snapshot_count,
                unreadable_snapshot_count: aggregate.unreadable_snapshot_count,
                transition_count: aggregate.transition_count,
                skipped_transition_count: aggregate.skipped_transition_count,
                changed_transition_count: aggregate.changed_transition_count,
                unchanged_transition_count: aggregate.unchanged_transition_count,
                total_differing_offset_count: aggregate.total_differing_offset_count,
                total_differing_byte_count: aggregate.total_differing_byte_count,
                max_offset_differing_byte_count: aggregate.max_offset_differing_byte_count,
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
            .then_with(|| right.model_score.total_cmp(&left.model_score))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    Ok(YuzuActiveStateSignalManifestSeriesSummary {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        earliest_captured_at_unix_ms: earliest,
        latest_captured_at_unix_ms: latest,
        region_volatility,
    })
}

pub(crate) fn capture_yuzu_active_state_signal_manifest_series(
    output_directory: &PathBuf,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuActiveStateSignalManifestSeriesCaptureReport, String> {
    prepare_json_capture_directory(output_directory, "active state-signal manifest series")?;

    let mut snapshot_paths = Vec::with_capacity(count);
    let mut last_snapshot: Option<YuzuActiveStateSignalManifestLiveSnapshotReport> = None;
    for index in 0..count {
        let snapshot = build_yuzu_active_state_signal_manifest_snapshot(mod_name)?;
        let snapshot_path = output_directory.join(active_state_signal_manifest_snapshot_file_name(
            index,
            snapshot.captured_at_unix_ms,
        ));
        write_yuzu_active_state_signal_manifest_snapshot(&snapshot_path, &snapshot)?;
        snapshot_paths.push(snapshot_path);
        last_snapshot = Some(snapshot);

        if index + 1 < count && interval_ms > 0 {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
        }
    }

    let snapshots = load_yuzu_active_state_signal_manifest_snapshot_directory(output_directory)?;
    let summary =
        summarize_yuzu_active_state_signal_manifest_snapshots(output_directory, &snapshots)?;
    let last_snapshot = last_snapshot.ok_or_else(|| {
        "active state-signal manifest series capture produced no snapshots".to_string()
    })?;

    Ok(YuzuActiveStateSignalManifestSeriesCaptureReport {
        manifest_path: last_snapshot.manifest_path,
        manifest_name: last_snapshot.manifest_name,
        baseline_label: last_snapshot.baseline_label,
        training_label: last_snapshot.training_label,
        match_label: last_snapshot.match_label,
        next_action: last_snapshot.next_action,
        next_action_rationale: last_snapshot.next_action_rationale,
        integration_ready_region_count: last_snapshot.integration_ready_region_count,
        live_watch_region_count: last_snapshot.live_watch_region_count,
        directory: output_directory.clone(),
        requested_count: count,
        interval_ms,
        snapshot_paths,
        summary,
    })
}

pub(crate) fn load_and_summarize_yuzu_active_state_signal_manifest_snapshot_directory(
    directory: &PathBuf,
) -> Result<YuzuActiveStateSignalManifestSeriesSummary, String> {
    let snapshots = load_yuzu_active_state_signal_manifest_snapshot_directory(directory)?;
    summarize_yuzu_active_state_signal_manifest_snapshots(directory, &snapshots)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::focused::live::build_yuzu_focused_region_byte_probe_scalar_view;

    fn sample_manifest_snapshot(
        captured_at_unix_ms: u64,
        live_bytes: &[u8],
    ) -> YuzuActiveStateSignalManifestLiveSnapshotReport {
        YuzuActiveStateSignalManifestLiveSnapshotReport {
            manifest_path: PathBuf::from("state-signals/match_live_bias_v1.json"),
            manifest_name: "match_live_bias_v1".to_string(),
            baseline_label: "menu_idle".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            next_action: "capture_new_label".to_string(),
            next_action_rationale: "need training_active".to_string(),
            captured_at_unix_ms,
            selected_process: None,
            integration_ready_region_count: 1,
            live_watch_region_count: 0,
            regions: vec![YuzuActiveStateSignalManifestLiveRegionSnapshot {
                origin_group: "integration_ready".to_string(),
                role: "match_bias".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "state_model".to_string(),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.93,
                decision: "integrate_now".to_string(),
                reason: "ready".to_string(),
                live_changed_transition_count: Some(4),
                live_total_differing_byte_count: Some(12),
                requested_offset_count: 1,
                readable_offset_count: 1,
                unreadable_offset_count: 0,
                offsets: vec![YuzuActiveStateSignalManifestLiveOffsetValue {
                    offset: 0x10,
                    offset_hex: "0x10".to_string(),
                    address: 0x1010,
                    address_hex: "0x1010".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.93,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(4),
                    live_total_differing_byte_count: Some(12),
                    live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, live_bytes),
                }],
            }],
        }
    }

    #[test]
    fn summarize_active_state_signal_manifest_snapshots_tracks_changed_bytes() {
        let directory = PathBuf::from("active-state-signals");
        let snapshots = vec![
            (
                PathBuf::from("snapshot-0000.json"),
                sample_manifest_snapshot(10, &[1, 0]),
            ),
            (
                PathBuf::from("snapshot-0001.json"),
                sample_manifest_snapshot(20, &[2, 0]),
            ),
        ];

        let summary =
            summarize_yuzu_active_state_signal_manifest_snapshots(&directory, &snapshots)
                .expect("summarize");

        assert_eq!(summary.snapshot_count, 2);
        assert_eq!(summary.region_volatility.len(), 1);
        assert_eq!(summary.region_volatility[0].origin_group, "integration_ready");
        assert_eq!(summary.region_volatility[0].role, "match_bias");
        assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
        assert_eq!(summary.region_volatility[0].total_differing_byte_count, 1);
        assert_eq!(summary.region_volatility[0].top_offsets.len(), 1);
        assert_eq!(summary.region_volatility[0].top_offsets[0].address, 0x1010);
        assert_eq!(
            summary.region_volatility[0].top_offsets[0].total_differing_byte_count,
            1
        );
    }

    #[test]
    fn summarize_active_state_signal_manifest_snapshots_skips_unreadable_transitions() {
        let directory = PathBuf::from("active-state-signals");
        let mut unreadable = sample_manifest_snapshot(20, &[2, 0]);
        unreadable.regions[0].readable_offset_count = 0;
        unreadable.regions[0].unreadable_offset_count = 1;
        unreadable.regions[0].offsets.clear();

        let snapshots = vec![
            (
                PathBuf::from("snapshot-0000.json"),
                sample_manifest_snapshot(10, &[1, 0]),
            ),
            (PathBuf::from("snapshot-0001.json"), unreadable),
        ];

        let summary =
            summarize_yuzu_active_state_signal_manifest_snapshots(&directory, &snapshots)
                .expect("summarize");

        assert_eq!(summary.snapshot_count, 2);
        assert_eq!(summary.region_volatility.len(), 1);
        assert_eq!(summary.region_volatility[0].snapshot_presence_count, 2);
        assert_eq!(summary.region_volatility[0].readable_snapshot_count, 1);
        assert_eq!(summary.region_volatility[0].unreadable_snapshot_count, 1);
        assert_eq!(summary.region_volatility[0].transition_count, 0);
        assert_eq!(summary.region_volatility[0].skipped_transition_count, 1);
        assert_eq!(summary.region_volatility[0].changed_transition_count, 0);
        assert_eq!(summary.region_volatility[0].unchanged_transition_count, 0);
        assert!(summary.region_volatility[0].top_offsets.is_empty());
    }
}
