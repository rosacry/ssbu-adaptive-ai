use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    thread,
};

use super::live::{read_yuzu_focused_region_byte_probe_live_snapshot, write_yuzu_focused_region_byte_probe_live_snapshot};
use super::live_analysis::compare_yuzu_focused_region_byte_probe_live_snapshots;
use super::live_watch::build_yuzu_focused_region_byte_probe_live_snapshot_from_watchlist;
use super::types::*;
use crate::util::prepare_json_capture_directory;

fn live_probe_snapshot_file_name(index: usize, captured_at_unix_ms: u64) -> String {
    format!("live-probes-{index:04}-{captured_at_unix_ms}.json")
}

pub(crate) fn load_yuzu_focused_region_byte_probe_live_snapshot_directory(
    directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteProbeLiveSnapshotReport)>, String> {
    let mut snapshot_paths = fs::read_dir(directory)
        .map_err(|error| {
            format!(
                "failed to read focused region byte probe live snapshot directory {}: {error}",
                directory.display()
            )
        })?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| {
            format!(
                "failed to enumerate focused region byte probe live snapshot directory {}: {error}",
                directory.display()
            )
        })?;
    snapshot_paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"));
    snapshot_paths.sort();

    snapshot_paths
        .into_iter()
        .map(|path| {
            let report = read_yuzu_focused_region_byte_probe_live_snapshot(&path)?;
            Ok((path, report))
        })
        .collect()
}

pub(crate) fn summarize_yuzu_focused_region_byte_probe_live_snapshots(
    directory: &PathBuf,
    snapshots: &[(PathBuf, YuzuFocusedRegionByteProbeLiveSnapshotReport)],
) -> YuzuFocusedRegionByteProbeLiveSeriesSummary {
    #[derive(Clone, Default)]
    struct OffsetAggregate {
        offset_hex: String,
        address: u64,
        address_hex: String,
        changed_transition_count: usize,
        total_differing_byte_count: usize,
        max_differing_byte_count: usize,
    }

    #[derive(Clone)]
    struct RegionAggregate {
        base_address_hex: String,
        end_address_hex: String,
        signatures: Vec<String>,
        selection_reason: String,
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
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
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
        let comparison =
            compare_yuzu_focused_region_byte_probe_live_snapshots(left_path, left, right_path, right);
        for region in comparison.region_diffs {
            let entry = regions
                .entry((region.base_address, region.end_address))
                .or_insert_with(|| RegionAggregate {
                    base_address_hex: region.base_address_hex.clone(),
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    snapshot_presence_count: 0,
                    transition_count: 0,
                    changed_transition_count: 0,
                    unchanged_transition_count: 0,
                    total_differing_offset_count: 0,
                    total_differing_byte_count: 0,
                    max_offset_differing_byte_count: 0,
                    offsets: BTreeMap::new(),
                });
            entry.signatures = crate::util::union_sorted(&entry.signatures, &region.signatures);
            entry.transition_count += 1;
            if region.differing_offset_count > 0 || region.left_present != region.right_present {
                entry.changed_transition_count += 1;
                entry.total_differing_offset_count += region.differing_offset_count;
                let region_byte_count = region
                    .offset_diffs
                    .iter()
                    .map(|offset| offset.differing_byte_count)
                    .sum::<usize>();
                entry.total_differing_byte_count += region_byte_count;
                entry.max_offset_differing_byte_count = entry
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
                    if offset.differing_byte_count == 0 && offset.left_present == offset.right_present
                    {
                        continue;
                    }
                    let offset_entry = entry
                        .offsets
                        .entry(offset.offset)
                        .or_insert_with(|| OffsetAggregate {
                            offset_hex: offset.offset_hex.clone(),
                            address: offset.address,
                            address_hex: offset.address_hex.clone(),
                            changed_transition_count: 0,
                            total_differing_byte_count: 0,
                            max_differing_byte_count: 0,
                        });
                    offset_entry.changed_transition_count += 1;
                    offset_entry.total_differing_byte_count += offset.differing_byte_count;
                    offset_entry.max_differing_byte_count = offset_entry
                        .max_differing_byte_count
                        .max(offset.differing_byte_count);
                }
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
                .map(|(offset, aggregate)| YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility {
                    offset,
                    offset_hex: aggregate.offset_hex,
                    address: aggregate.address,
                    address_hex: aggregate.address_hex,
                    changed_transition_count: aggregate.changed_transition_count,
                    total_differing_byte_count: aggregate.total_differing_byte_count,
                    max_differing_byte_count: aggregate.max_differing_byte_count,
                })
                .collect::<Vec<_>>();
            top_offsets.sort_by(|left, right| {
                right
                    .changed_transition_count
                    .cmp(&left.changed_transition_count)
                    .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
                    .then_with(|| right.max_differing_byte_count.cmp(&left.max_differing_byte_count))
                    .then_with(|| left.offset.cmp(&right.offset))
            });
            YuzuFocusedRegionByteProbeLiveSeriesRegionVolatility {
                base_address,
                base_address_hex: region.base_address_hex,
                end_address,
                end_address_hex: region.end_address_hex,
                signatures: region.signatures,
                selection_reason: region.selection_reason,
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
            .then_with(|| right.total_differing_byte_count.cmp(&left.total_differing_byte_count))
            .then_with(|| right.total_differing_offset_count.cmp(&left.total_differing_offset_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    YuzuFocusedRegionByteProbeLiveSeriesSummary {
        directory: directory.clone(),
        snapshot_count: snapshots.len(),
        earliest_captured_at_unix_ms: earliest,
        latest_captured_at_unix_ms: latest,
        region_volatility,
    }
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_live_watchlist_series(
    watchlist: &YuzuFocusedRegionByteProbeLiveWatchlistReport,
    output_directory: &PathBuf,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport, String> {
    prepare_json_capture_directory(output_directory, "focused region byte probe live watchlist series")?;

    let mut snapshot_paths = Vec::with_capacity(count);
    for index in 0..count {
        let snapshot =
            build_yuzu_focused_region_byte_probe_live_snapshot_from_watchlist(watchlist, mod_name)?;
        let snapshot_path =
            output_directory.join(live_probe_snapshot_file_name(index, snapshot.captured_at_unix_ms));
        write_yuzu_focused_region_byte_probe_live_snapshot(&snapshot_path, &snapshot)?;
        snapshot_paths.push(snapshot_path);

        if index + 1 < count && interval_ms > 0 {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
        }
    }

    let snapshots = load_yuzu_focused_region_byte_probe_live_snapshot_directory(output_directory)?;
    let summary = summarize_yuzu_focused_region_byte_probe_live_snapshots(output_directory, &snapshots);
    Ok(YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport {
        root_directory: watchlist.root_directory.clone(),
        baseline_label: watchlist.baseline_label.clone(),
        target_label: watchlist.target_label.clone(),
        top_regions: watchlist.top_regions,
        top_offsets_per_region: watchlist.top_offsets_per_region,
        directory: output_directory.clone(),
        requested_count: count,
        interval_ms,
        snapshot_paths,
        summary,
    })
}
