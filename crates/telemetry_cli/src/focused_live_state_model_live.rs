use std::{fs, path::PathBuf};

use super::live::build_yuzu_focused_region_byte_probe_scalar_view;
use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::read_process_memory_bytes;
use crate::util::current_unix_ms;

pub(crate) fn read_yuzu_focused_region_byte_probe_state_model_report(
    input_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeStateModelReport, String> {
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read focused region byte probe state model report {}: {error}",
            input_path.display()
        )
    })?;
    let json_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    serde_json::from_slice(json_bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte probe state model report {}: {error}",
            input_path.display()
        )
    })
}

pub(crate) fn build_yuzu_focused_region_byte_probe_state_model_snapshot(
    source_report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateModelReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport, String> {
    if report.integration_watchlist.is_empty() {
        return Err(
            "focused region byte probe state model report contains no integration watchlist regions"
                .to_string(),
        );
    }

    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session.selected_process.as_ref().ok_or_else(|| {
        "no active yuzu process selected for focused region byte probe state model snapshot"
            .to_string()
    })?;

    let regions = report
        .integration_watchlist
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
                    let bytes = read_process_memory_bytes(process.pid, offset.address, byte_len)
                        .map_err(|error| {
                            format!(
                                "failed to read focused region byte probe state model bytes at {}: {error}",
                                offset.address_hex
                            )
                        })?;

                    Ok(YuzuFocusedRegionByteProbeStateModelLiveOffsetValue {
                        offset: offset.offset,
                        offset_hex: offset.offset_hex.clone(),
                        address: offset.address,
                        address_hex: offset.address_hex.clone(),
                        classifications: offset.classifications.clone(),
                        training_occurrence_count: offset.training_occurrence_count,
                        match_occurrence_count: offset.match_occurrence_count,
                        training_max_combined_score: offset.training_max_combined_score,
                        match_max_combined_score: offset.match_max_combined_score,
                        model_score: offset.model_score,
                        live: build_yuzu_focused_region_byte_probe_scalar_view(
                            offset.address,
                            &bytes,
                        ),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;

            Ok(YuzuFocusedRegionByteProbeStateModelLiveRegionSnapshot {
                role: region.role.clone(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                classifications: region.classifications.clone(),
                training_present: region.training_present,
                match_present: region.match_present,
                training_occurrence_count: region.training_occurrence_count,
                match_occurrence_count: region.match_occurrence_count,
                training_max_combined_score: region.training_max_combined_score,
                match_max_combined_score: region.match_max_combined_score,
                model_score: region.model_score,
                offsets,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    Ok(YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport {
        source_report_path: source_report_path.clone(),
        root_directory: report.root_directory.clone(),
        baseline_label: report.baseline_label.clone(),
        training_summary: report.training_summary.clone(),
        match_summary: report.match_summary.clone(),
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: Some(process.clone()),
        top_regions: report.top_regions,
        top_offsets_per_region: report.top_offsets_per_region,
        regions,
    })
}

pub(crate) fn write_yuzu_focused_region_byte_probe_state_model_snapshot(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!(
            "failed to serialize focused region byte probe state model snapshot: {error}"
        )
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state model snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state model snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
