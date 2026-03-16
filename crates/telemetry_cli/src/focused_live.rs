use std::{fs, path::PathBuf};

use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::read_process_memory_bytes;
use crate::util::current_unix_ms;

fn preview_hex(bytes: &[u8]) -> String {
    bytes.iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn build_yuzu_focused_region_byte_probe_scalar_view(
    address: u64,
    bytes: &[u8],
) -> YuzuFocusedRegionByteProbeScalarView {
    let u16_le = bytes.get(..2).map(|slice| u16::from_le_bytes([slice[0], slice[1]]));
    let u32_le = bytes
        .get(..4)
        .map(|slice| u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]));
    let u64_le = bytes.get(..8).map(|slice| {
        u64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ])
    });
    let i32_le = u32_le.map(|value| i32::from_le_bytes(value.to_le_bytes()));
    let i64_le = u64_le.map(|value| i64::from_le_bytes(value.to_le_bytes()));
    let f32_le = u32_le
        .map(f32::from_bits)
        .filter(|value| value.is_finite());
    let f64_le = u64_le
        .map(f64::from_bits)
        .filter(|value| value.is_finite());

    YuzuFocusedRegionByteProbeScalarView {
        address,
        address_hex: format!("0x{address:X}"),
        byte_len: bytes.len(),
        bytes: bytes.to_vec(),
        preview_hex: preview_hex(bytes),
        u8_value: bytes.first().copied(),
        u16_le,
        u32_le,
        u64_le,
        i32_le,
        i64_le,
        f32_le,
        f64_le,
    }
}

fn build_yuzu_focused_region_byte_probe_live_regions(
    recommendations: &[YuzuFocusedRegionByteProbeRecommendation],
    mod_name: Option<&str>,
) -> Result<
    (
        crate::host::EmulatorProcessInfo,
        Vec<YuzuFocusedRegionByteProbeLiveRegionSnapshot>,
    ),
    String,
> {
    if recommendations.is_empty() {
        return Err("no focused live-probe recommendations contained usable offsets".to_string());
    }

    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session
        .selected_process
        .as_ref()
        .ok_or_else(|| "no active yuzu process selected for live probe snapshot".to_string())?;

    let regions = recommendations
        .iter()
        .map(|region| {
            let offsets = region
                .top_offsets
                .iter()
                .map(|offset| {
                    let length = region
                        .end_address
                        .saturating_sub(offset.address)
                        .min(8) as usize;
                    let byte_len = length.max(1);
                    let bytes = read_process_memory_bytes(process.pid, offset.address, byte_len)
                        .map_err(|error| {
                            format!(
                                "failed to read live probe bytes at {}: {error}",
                                offset.address_hex
                            )
                        })?;
                    Ok(YuzuFocusedRegionByteProbeOffsetLiveValue {
                        offset: offset.offset,
                        offset_hex: offset.offset_hex.clone(),
                        changed_transition_count: offset.changed_transition_count,
                        observed_values_hex: offset.observed_values_hex.clone(),
                        live: build_yuzu_focused_region_byte_probe_scalar_view(offset.address, &bytes),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;

            Ok(YuzuFocusedRegionByteProbeLiveRegionSnapshot {
                reason: region.reason.clone(),
                offset_source: region.offset_source.clone(),
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                end_address: region.end_address,
                end_address_hex: region.end_address_hex.clone(),
                region_size: region.region_size,
                protection: region.protection.clone(),
                kind: region.kind.clone(),
                signatures: region.signatures.clone(),
                selection_reason: region.selection_reason.clone(),
                baseline_changed_transition_count: region.baseline_changed_transition_count,
                target_changed_transition_count: region.target_changed_transition_count,
                baseline_total_differing_byte_count: region.baseline_total_differing_byte_count,
                target_total_differing_byte_count: region.target_total_differing_byte_count,
                changed_offset_count: region.changed_offset_count,
                offsets,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;

    Ok((process.clone(), regions))
}

pub(crate) fn build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendations(
    recommendation_source_kind: &str,
    report_path: Option<PathBuf>,
    source_report_path: Option<PathBuf>,
    experiment_label: Option<String>,
    root_directory: Option<PathBuf>,
    baseline_label: Option<String>,
    target_label: Option<String>,
    top_regions: usize,
    top_offsets_per_region: usize,
    recommendations: &[YuzuFocusedRegionByteProbeRecommendation],
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String> {
    let (process, regions) =
        build_yuzu_focused_region_byte_probe_live_regions(recommendations, mod_name)?;

    Ok(YuzuFocusedRegionByteProbeLiveSnapshotReport {
        recommendation_source_kind: recommendation_source_kind.to_string(),
        report_path,
        source_report_path,
        experiment_label,
        root_directory,
        baseline_label,
        target_label,
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: Some(process),
        top_regions,
        top_offsets_per_region,
        regions,
    })
}

pub(crate) fn build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendation(
    recommendation: &YuzuFocusedRegionByteProbeRecommendationReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String> {
    build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendations(
        "experiment",
        Some(recommendation.report_path.clone()),
        Some(recommendation.source_report_path.clone()),
        recommendation.experiment_label.clone(),
        None,
        None,
        None,
        recommendation.top_regions,
        recommendation.top_offsets_per_region,
        &recommendation.recommendations,
        mod_name,
    )
}

pub(crate) fn build_yuzu_focused_region_byte_label_probe_live_snapshot(
    report: &YuzuFocusedRegionByteLabelProbeRecommendationReport,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String> {
    build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendations(
        "label_comparison",
        None,
        None,
        None,
        Some(report.root_directory.clone()),
        Some(report.baseline_label.clone()),
        Some(report.target_label.clone()),
        report.top_regions,
        report.top_offsets_per_region,
        &report.recommendations,
        mod_name,
    )
}

pub(crate) fn write_yuzu_focused_region_byte_probe_live_snapshot(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize live focused probe snapshot: {error}"))?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create live focused probe snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write live focused probe snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}

pub(crate) fn read_yuzu_focused_region_byte_probe_live_snapshot(
    input_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String> {
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read live focused probe snapshot {}: {error}",
            input_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse live focused probe snapshot {}: {error}",
            input_path.display()
        )
    })
}
