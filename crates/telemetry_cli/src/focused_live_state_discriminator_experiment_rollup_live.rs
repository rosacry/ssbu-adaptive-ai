use std::{fs, path::PathBuf};

use super::live::build_yuzu_focused_region_byte_probe_scalar_view;
use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::read_process_memory_bytes;
use crate::util::current_unix_ms;

pub(crate) fn build_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
    report: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport, String>
{
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session.selected_process.as_ref().ok_or_else(|| {
        "no active yuzu process selected for state candidate discriminator experiment label-pair experiment label-pair snapshot"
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
                                "failed to read state candidate discriminator experiment label-pair experiment label-pair bytes at {}: {error}",
                                offset.address_hex
                            )
                        })?;

                    Ok(
                        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveOffsetValue {
                            offset: offset.offset,
                            offset_hex: offset.offset_hex.clone(),
                            address: offset.address,
                            address_hex: offset.address_hex.clone(),
                            classifications: offset.classifications.clone(),
                            score: offset.score,
                            differing_experiment_count_delta: offset.differing_experiment_count_delta,
                            total_differing_byte_count_delta: offset.total_differing_byte_count_delta,
                            max_differing_byte_count_delta: offset.max_differing_byte_count_delta,
                            live: build_yuzu_focused_region_byte_probe_scalar_view(
                                offset.address,
                                &bytes,
                            ),
                        },
                    )
                })
                .collect::<Result<Vec<_>, String>>()?;

            Ok(
                YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveRegionSnapshot {
                    comparison_category: region.comparison_category.clone(),
                    base_address: region.base_address,
                    base_address_hex: region.base_address_hex.clone(),
                    end_address: region.end_address,
                    end_address_hex: region.end_address_hex.clone(),
                    signatures: region.signatures.clone(),
                    selection_reason: region.selection_reason.clone(),
                    classifications: region.classifications.clone(),
                    comparison_categories: region.comparison_categories.clone(),
                    score: region.score,
                    differing_experiment_count_delta: region.differing_experiment_count_delta,
                    total_differing_offset_count_delta: region.total_differing_offset_count_delta,
                    total_differing_byte_count_delta: region.total_differing_byte_count_delta,
                    max_offset_differing_byte_count_delta: region
                        .max_offset_differing_byte_count_delta,
                    offsets,
                },
            )
        })
        .collect::<Result<Vec<_>, String>>()?;

    Ok(
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
            root_directory: report.root_directory.clone(),
            left_summary: report.left_summary.clone(),
            right_summary: report.right_summary.clone(),
            captured_at_unix_ms: current_unix_ms()?,
            selected_process: Some(process.clone()),
            top_regions: report.top_regions,
            top_offsets_per_region: report.top_offsets_per_region,
            regions,
        },
    )
}

pub(crate) fn write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!(
            "failed to serialize focused region byte probe state candidate discriminator experiment label-pair experiment label-pair snapshot: {error}"
        )
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state candidate discriminator experiment label-pair experiment label-pair snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state candidate discriminator experiment label-pair experiment label-pair snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
