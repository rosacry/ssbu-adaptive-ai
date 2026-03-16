use std::{fs, path::PathBuf};

use super::live::build_yuzu_focused_region_byte_probe_scalar_view;
use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::read_process_memory_bytes;
use crate::util::current_unix_ms;

pub(crate) fn recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
    summary: &YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary,
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisWatchlistReport, String> {
    let group = summary
        .groups
        .iter()
        .find(|group| {
            group.baseline_label == baseline_label && group.target_label == target_label
        })
        .ok_or_else(|| {
            format!(
                "no focused region byte probe state hypothesis label pair found for {} -> {}",
                baseline_label, target_label
            )
        })?;

    let mut regions = group
        .top_hypothesis_regions
        .iter()
        .take(top_regions)
        .map(|region| YuzuFocusedRegionByteProbeStateHypothesisWatchRegion {
            base_address: region.base_address,
            base_address_hex: region.base_address_hex.clone(),
            end_address: region.end_address,
            end_address_hex: region.end_address_hex.clone(),
            signatures: region.signatures.clone(),
            selection_reason: region.selection_reason.clone(),
            region_classifications: region.region_classifications.clone(),
            field_kinds: region.field_kinds.clone(),
            occurrence_count: region.occurrence_count,
            max_confidence: region.max_confidence,
            top_offsets: region
                .top_offsets
                .iter()
                .take(top_offsets_per_region)
                .map(|offset| YuzuFocusedRegionByteProbeStateHypothesisWatchOffset {
                    offset: offset.offset,
                    offset_hex: offset.offset_hex.clone(),
                    address: offset.address,
                    address_hex: offset.address_hex.clone(),
                    state_classifications: offset.state_classifications.clone(),
                    scalar_kinds: offset.scalar_kinds.clone(),
                    field_kinds: offset.field_kinds.clone(),
                    occurrence_count: offset.occurrence_count,
                    max_confidence: offset.max_confidence,
                    max_candidate_score: offset.max_candidate_score,
                    max_scalar_score: offset.max_scalar_score,
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    regions.sort_by(|left, right| {
        right
            .max_confidence
            .total_cmp(&left.max_confidence)
            .then_with(|| right.occurrence_count.cmp(&left.occurrence_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    Ok(YuzuFocusedRegionByteProbeStateHypothesisWatchlistReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_count: group.experiment_count,
        top_regions,
        top_offsets_per_region,
        top_interpretations_per_offset: summary.top_interpretations_per_offset,
        regions,
    })
}

pub(crate) fn build_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot(
    watchlist: &YuzuFocusedRegionByteProbeStateHypothesisWatchlistReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport, String> {
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session
        .selected_process
        .as_ref()
        .ok_or_else(|| "no active yuzu process selected for state hypothesis snapshot".to_string())?;

    let regions = watchlist
        .regions
        .iter()
        .map(|region| {
            let offsets = region
                .top_offsets
                .iter()
                .map(|offset| {
                    let byte_len = region
                        .end_address
                        .saturating_sub(offset.address)
                        .min(8)
                        .max(1) as usize;
                    let bytes =
                        read_process_memory_bytes(process.pid, offset.address, byte_len).map_err(
                            |error| {
                                format!(
                                    "failed to read hypothesis watch bytes at {}: {error}",
                                    offset.address_hex
                                )
                            },
                        )?;
                    Ok(YuzuFocusedRegionByteProbeStateHypothesisLiveOffsetValue {
                        offset: offset.offset,
                        offset_hex: offset.offset_hex.clone(),
                        address: offset.address,
                        address_hex: offset.address_hex.clone(),
                        state_classifications: offset.state_classifications.clone(),
                        scalar_kinds: offset.scalar_kinds.clone(),
                        field_kinds: offset.field_kinds.clone(),
                        occurrence_count: offset.occurrence_count,
                        max_confidence: offset.max_confidence,
                        max_candidate_score: offset.max_candidate_score,
                        max_scalar_score: offset.max_scalar_score,
                        live: build_yuzu_focused_region_byte_probe_scalar_view(
                            offset.address,
                            &bytes,
                        ),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;

            Ok(YuzuFocusedRegionByteProbeStateHypothesisLiveRegionSnapshot {
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                region_classifications: region.region_classifications.clone(),
                field_kinds: region.field_kinds.clone(),
                occurrence_count: region.occurrence_count,
                max_confidence: region.max_confidence,
                offsets,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    Ok(YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport {
        root_directory: watchlist.root_directory.clone(),
        baseline_label: watchlist.baseline_label.clone(),
        target_label: watchlist.target_label.clone(),
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: Some(process.clone()),
        top_regions: watchlist.top_regions,
        top_offsets_per_region: watchlist.top_offsets_per_region,
        top_interpretations_per_offset: watchlist.top_interpretations_per_offset,
        regions,
    })
}

pub(crate) fn write_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize focused region byte probe state hypothesis snapshot: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state hypothesis snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state hypothesis snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
