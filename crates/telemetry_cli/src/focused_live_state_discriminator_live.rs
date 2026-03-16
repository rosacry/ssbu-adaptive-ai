use std::{fs, path::PathBuf};

use super::live::build_yuzu_focused_region_byte_probe_scalar_view;
use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::read_process_memory_bytes;
use crate::util::current_unix_ms;

pub(crate) fn build_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot(
    report: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport, String>
{
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session.selected_process.as_ref().ok_or_else(|| {
        "no active yuzu process selected for state candidate label-pair discriminator snapshot"
            .to_string()
    })?;

    let regions = report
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
                    let bytes = read_process_memory_bytes(process.pid, offset.address, byte_len)
                        .map_err(|error| {
                            format!(
                                "failed to read state candidate label-pair discriminator bytes at {}: {error}",
                                offset.address_hex
                            )
                        })?;

                    Ok(YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveOffsetValue {
                        offset: offset.offset,
                        offset_hex: offset.offset_hex.clone(),
                        address: offset.address,
                        address_hex: offset.address_hex.clone(),
                        classifications: offset.classifications.clone(),
                        score: offset.score,
                        occurrence_count_delta: offset.occurrence_count_delta,
                        total_combined_score_delta: offset.total_combined_score_delta,
                        max_combined_score_delta: offset.max_combined_score_delta,
                        live: build_yuzu_focused_region_byte_probe_scalar_view(
                            offset.address,
                            &bytes,
                        ),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;

            Ok(
                YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveRegionSnapshot {
                    comparison_category: region.comparison_category.clone(),
                    base_address: region.base_address,
                    base_address_hex: region.base_address_hex.clone(),
                    end_address: region.end_address,
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    classifications: region.classifications.clone(),
                    score: region.score,
                    occurrence_count_delta: region.occurrence_count_delta,
                    total_combined_score_delta: region.total_combined_score_delta,
                    max_combined_score_delta: region.max_combined_score_delta,
                    offsets,
                },
            )
        })
        .collect::<Result<Vec<_>, String>>()?;

    Ok(YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport {
        root_directory: report.root_directory.clone(),
        left_summary: report.left_summary.clone(),
        right_summary: report.right_summary.clone(),
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: Some(process.clone()),
        top_regions: report.top_regions,
        top_offsets_per_region: report.top_offsets_per_region,
        regions,
    })
}

pub(crate) fn write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!(
            "failed to serialize focused region byte probe state candidate label-pair discriminator snapshot: {error}"
        )
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state candidate label-pair discriminator snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state candidate label-pair discriminator snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
