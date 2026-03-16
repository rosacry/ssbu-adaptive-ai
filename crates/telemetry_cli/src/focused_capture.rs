use std::{
    collections::BTreeSet,
    fs,
    path::PathBuf,
    thread,
};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use sha2::{Digest, Sha256};

use super::analysis::{
    compare_yuzu_focused_region_byte_series_summaries,
    summarize_yuzu_focused_region_byte_snapshots,
};
use super::types::*;
use crate::host::inspect_yuzu_session;
use crate::memory::{self, read_process_memory_bytes};
use crate::signatures::{BuiltinSignatureDefinition, yuzu_builtin_signatures};
use crate::util::{current_unix_ms, prepare_json_capture_directory, sorted_strings};
use crate::yuzu_memory::{
    RenderedExactRegionHotspotDelta, RenderedRegionPatternScan, RenderedRegionScanError,
    RenderedRegionSignatureScan, YuzuMemoryExperimentAnalysis, YuzuMemoryExperimentCaptureReport,
    YuzuMemoryExperimentStatus, YuzuMemoryScanReport, YuzuMemorySeriesCaptureReport,
    YuzuMemoryTransitionCaptureReport, build_region_hotspots,
    build_yuzu_memory_experiment_paths, compare_yuzu_memory_snapshot_summaries,
    load_yuzu_memory_snapshot_directory, scan_buffer_matches, snapshot_file_name,
    summarize_yuzu_memory_snapshots, write_yuzu_experiment_status, write_yuzu_memory_snapshot,
    write_yuzu_transition_report,
};

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

pub(crate) fn preview_hex(bytes: &[u8], limit: usize) -> String {
    bytes
        .iter()
        .take(limit)
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

const FOCUSED_REGION_READ_CHUNK_BYTES: usize = 0x1000;

fn push_unreadable_range(
    ranges: &mut Vec<YuzuFocusedRegionByteUnreadableRange>,
    start_offset: usize,
    end_offset: usize,
) {
    if start_offset >= end_offset {
        return;
    }

    if let Some(last) = ranges.last_mut() {
        if start_offset <= last.end_offset {
            last.end_offset = last.end_offset.max(end_offset);
            return;
        }
    }

    ranges.push(YuzuFocusedRegionByteUnreadableRange {
        start_offset,
        end_offset,
    });
}

fn read_process_memory_span_lossy(
    pid: u32,
    address: u64,
    length: usize,
) -> Result<(Vec<u8>, Vec<YuzuFocusedRegionByteUnreadableRange>), String> {
    let mut bytes = vec![0u8; length];
    let mut unreadable_ranges = Vec::new();
    let mut offset = 0usize;

    while offset < length {
        let chunk_len = (length - offset).min(FOCUSED_REGION_READ_CHUNK_BYTES);
        let chunk_address = address
            .checked_add(u64::try_from(offset).map_err(|_| {
                format!("focused region span offset does not fit in u64: {offset}")
            })?)
            .ok_or_else(|| {
                format!("focused region span address overflow at {address:#x} + {offset:#x}")
            })?;

        match read_process_memory_bytes(pid, chunk_address, chunk_len) {
            Ok(chunk) => {
                let observed_len = chunk.len().min(chunk_len);
                if observed_len > 0 {
                    bytes[offset..offset + observed_len]
                        .copy_from_slice(&chunk[..observed_len]);
                }
                if observed_len < chunk_len {
                    push_unreadable_range(
                        &mut unreadable_ranges,
                        offset + observed_len,
                        offset + chunk_len,
                    );
                }
            }
            Err(_) => {
                push_unreadable_range(&mut unreadable_ranges, offset, offset + chunk_len);
            }
        }

        offset += chunk_len;
    }

    Ok((bytes, unreadable_ranges))
}

fn read_yuzu_focused_region_bytes_lossy(
    pid: u32,
    memory_regions: &[memory::ProcessMemoryRegion],
    region: &YuzuFocusedRegionSelection,
) -> Result<(Vec<u8>, Vec<YuzuFocusedRegionByteUnreadableRange>), String> {
    let request_start = region.base_address;
    let request_len = region.region_size;
    let request_end = request_start
        .checked_add(u64::try_from(request_len).map_err(|_| {
            format!(
                "focused region size does not fit in u64 at {}: {}",
                region.base_address_hex, request_len
            )
        })?)
        .ok_or_else(|| {
            format!(
                "focused region end address overflow at {} with size {}",
                region.base_address_hex, request_len
            )
        })?;

    let mut bytes = vec![0u8; request_len];
    let mut unreadable_ranges = Vec::new();
    let mut readable_spans = memory_regions
        .iter()
        .filter(|memory_region| {
            memory_region.state == memory::MemoryRegionState::Commit && memory_region.readable
        })
        .filter_map(|memory_region| {
            let span_start = request_start.max(memory_region.base_address);
            let span_end = request_end.min(memory_region.end_address);
            (span_start < span_end).then_some((span_start, span_end))
        })
        .collect::<Vec<_>>();
    readable_spans.sort_unstable_by_key(|(span_start, _)| *span_start);

    let mut cursor = request_start;
    for (span_start, span_end) in readable_spans {
        if span_start > cursor {
            let start_offset = usize::try_from(cursor.saturating_sub(request_start))
                .map_err(|_| format!("focused unreadable start offset too large at {cursor:#x}"))?;
            let end_offset = usize::try_from(span_start.saturating_sub(request_start))
                .map_err(|_| format!("focused unreadable end offset too large at {span_start:#x}"))?;
            push_unreadable_range(&mut unreadable_ranges, start_offset, end_offset);
        }

        let span_offset = usize::try_from(span_start.saturating_sub(request_start))
            .map_err(|_| format!("focused readable span offset too large at {span_start:#x}"))?;
        let span_len = usize::try_from(span_end.saturating_sub(span_start))
            .map_err(|_| format!("focused readable span length too large at {span_start:#x}"))?;
        let (span_bytes, span_unreadable_ranges) =
            read_process_memory_span_lossy(pid, span_start, span_len)?;
        bytes[span_offset..span_offset + span_len].copy_from_slice(&span_bytes);
        for masked_range in span_unreadable_ranges {
            push_unreadable_range(
                &mut unreadable_ranges,
                span_offset + masked_range.start_offset,
                span_offset + masked_range.end_offset,
            );
        }
        cursor = cursor.max(span_end);
    }

    if cursor < request_end {
        let start_offset = usize::try_from(cursor.saturating_sub(request_start))
            .map_err(|_| format!("focused trailing unreadable start offset too large at {cursor:#x}"))?;
        push_unreadable_range(&mut unreadable_ranges, start_offset, request_len);
    }

    Ok((bytes, unreadable_ranges))
}

pub(crate) fn build_yuzu_focused_region_byte_snapshot_report(
    source_report_path: &PathBuf,
    selected_regions: Vec<YuzuFocusedRegionSelection>,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteSnapshotReport, String> {
    if selected_regions.is_empty() {
        return Err("focused region byte snapshot requires at least one selected region".to_string());
    }

    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let process = session
        .selected_process
        .as_ref()
        .ok_or_else(|| "no running Yuzu process selected for focused region byte snapshot".to_string())?;
    let memory_regions = memory::list_process_memory_regions(process.pid)
        .map_err(|error| format!("failed to inspect process memory regions: {error}"))?;

    let mut regions = Vec::with_capacity(selected_regions.len());
    for region in selected_regions {
        let (bytes, unreadable_ranges) =
            read_yuzu_focused_region_bytes_lossy(process.pid, &memory_regions, &region)?;
        regions.push(YuzuFocusedRegionByteSnapshot {
            region,
            byte_len: bytes.len(),
            sha256_hex: sha256_hex(&bytes),
            preview_hex: preview_hex(&bytes, 32),
            bytes_base64: BASE64_STANDARD.encode(&bytes),
            unreadable_ranges,
        });
    }

    Ok(YuzuFocusedRegionByteSnapshotReport {
        source_report_path: source_report_path.clone(),
        region_limit: regions.len(),
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: session.selected_process,
        regions,
    })
}

pub(crate) fn write_yuzu_focused_region_byte_snapshot_report(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize focused region byte snapshot: {error}"))?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create focused byte snapshot directory: {error}"))?;
    }
    fs::write(output_path, bytes)
        .map_err(|error| format!("failed to write focused region byte snapshot: {error}"))?;
    Ok(())
}

pub(crate) fn read_yuzu_focused_region_byte_snapshot_report(
    input_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteSnapshotReport, String> {
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read focused region byte snapshot {}: {error}",
            input_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte snapshot {}: {error}",
            input_path.display()
        )
    })
}

fn focused_region_byte_snapshot_file_name(
    index: usize,
    report: &YuzuFocusedRegionByteSnapshotReport,
) -> String {
    format!("bytes-{index:04}-{}.json", report.captured_at_unix_ms)
}

pub(crate) fn load_yuzu_focused_region_byte_snapshot_directory(
    directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteSnapshotReport)>, String> {
    let mut snapshot_paths = fs::read_dir(directory)
        .map_err(|error| format!("failed to read focused byte snapshot directory {}: {error}", directory.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("failed to enumerate focused byte snapshot directory {}: {error}", directory.display()))?;
    snapshot_paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"));
    snapshot_paths.sort();

    snapshot_paths
        .into_iter()
        .map(|path| {
            let report = read_yuzu_focused_region_byte_snapshot_report(&path)?;
            Ok((path, report))
        })
        .collect()
}

pub(crate) fn capture_yuzu_focused_region_byte_series(
    source_report_path: &PathBuf,
    output_directory: &PathBuf,
    selected_regions: Vec<YuzuFocusedRegionSelection>,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteSeriesCaptureReport, String> {
    if selected_regions.is_empty() {
        return Err("focused region byte series requires at least one selected region".to_string());
    }

    prepare_json_capture_directory(output_directory, "focused region byte series")?;

    let mut snapshot_paths = Vec::with_capacity(count);
    for index in 0..count {
        let report = build_yuzu_focused_region_byte_snapshot_report(
            source_report_path,
            selected_regions.clone(),
            mod_name,
        )?;
        let snapshot_path = output_directory.join(focused_region_byte_snapshot_file_name(index, &report));
        write_yuzu_focused_region_byte_snapshot_report(&snapshot_path, &report)?;
        snapshot_paths.push(snapshot_path);

        if index + 1 < count && interval_ms > 0 {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
        }
    }

    let snapshots = load_yuzu_focused_region_byte_snapshot_directory(output_directory)?;
    let summary = summarize_yuzu_focused_region_byte_snapshots(output_directory, &snapshots);
    Ok(YuzuFocusedRegionByteSeriesCaptureReport {
        source_report_path: source_report_path.clone(),
        region_limit: selected_regions.len(),
        directory: output_directory.clone(),
        requested_count: count,
        interval_ms,
        snapshot_paths,
        summary,
    })
}

pub(crate) fn write_yuzu_focused_region_byte_experiment_report(
    report_path: &PathBuf,
    report: &YuzuFocusedRegionByteExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize focused region byte experiment report: {error}"))?;
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte experiment directory: {error}"
            )
        })?;
    }
    fs::write(report_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte experiment report: {error}"
        )
    })?;
    Ok(())
}

pub(crate) fn read_yuzu_focused_region_byte_experiment_report(
    report_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteExperimentCaptureReport, String> {
    let bytes = fs::read(report_path).map_err(|error| {
        format!(
            "failed to read focused region byte experiment report {}: {error}",
            report_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte experiment report {}: {error}",
            report_path.display()
        )
    })
}

pub(crate) fn load_yuzu_focused_region_byte_experiment_reports(
    root_directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuFocusedRegionByteExperimentCaptureReport)>, String> {
    let mut stack = vec![root_directory.clone()];
    let mut reports = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| {
            format!(
                "failed to read focused region byte experiment root {}: {error}",
                directory.display()
            )
        })?;

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate focused region byte experiment root {}: {error}",
                        directory.display()
                    )
                })?
                .path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().and_then(|name| name.to_str()) != Some("report.json") {
                continue;
            }
            let bytes = fs::read(&path).map_err(|error| {
                format!(
                    "failed to read focused region byte experiment report {}: {error}",
                    path.display()
                )
            })?;
            if let Ok(report) =
                serde_json::from_slice::<YuzuFocusedRegionByteExperimentCaptureReport>(&bytes)
            {
                reports.push((path, report));
            }
        }
    }

    reports.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(reports)
}

pub(crate) fn capture_yuzu_focused_region_byte_experiment(
    source_report_path: &PathBuf,
    output_root: &PathBuf,
    selected_regions: Vec<YuzuFocusedRegionSelection>,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteExperimentCaptureReport, String> {
    if selected_regions.is_empty() {
        return Err("focused region byte experiment requires at least one selected region".to_string());
    }

    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(output_root)?;
    let mut status = YuzuMemoryExperimentStatus {
        phase: "capturing_baseline".to_string(),
        experiment_directory: experiment_directory.clone(),
        baseline_directory: baseline_directory.clone(),
        target_directory: target_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: current_unix_ms()?,
        baseline_snapshot_count: 0,
        target_snapshot_count: 0,
    };
    write_yuzu_experiment_status(&status)?;

    let baseline = capture_yuzu_focused_region_byte_series(
        source_report_path,
        &baseline_directory,
        selected_regions.clone(),
        count,
        interval_ms,
        mod_name,
    )?;
    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_experiment_status(&status)?;

    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }

    let target = capture_yuzu_focused_region_byte_series(
        source_report_path,
        &target_directory,
        selected_regions.clone(),
        count,
        interval_ms,
        mod_name,
    )?;
    status.target_snapshot_count = target.summary.snapshot_count;
    let comparison = compare_yuzu_focused_region_byte_series_summaries(
        &baseline.summary,
        &target.summary,
    );
    let result = YuzuFocusedRegionByteTransitionReport {
        baseline,
        target,
        pause_ms,
        comparison,
    };
    let report = YuzuFocusedRegionByteExperimentCaptureReport {
        source_report_path: source_report_path.clone(),
        region_limit: selected_regions.len(),
        experiment_label: None,
        selected_regions,
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        report_path: report_path.clone(),
        result,
    };
    write_yuzu_focused_region_byte_experiment_report(&report_path, &report)?;
    status.phase = "complete".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    write_yuzu_experiment_status(&status)?;
    Ok(report)
}

fn scan_focused_process_region(
    pid: u32,
    region: &YuzuFocusedRegionSelection,
    pattern: &memory::BytePattern,
) -> Result<Option<RenderedRegionPatternScan>, String> {
    let bytes = read_process_memory_bytes(pid, region.base_address, region.region_size)
        .map_err(|error| format!("failed to read focused process region memory: {error}"))?;
    let (rendered_matches, truncated) = scan_buffer_matches(region.base_address, &bytes, pattern)?;

    if rendered_matches.is_empty() {
        return Ok(None);
    }

    Ok(Some(RenderedRegionPatternScan {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: region.region_size,
        protection: region.protection.clone(),
        kind: region.kind.clone(),
        match_count: rendered_matches.len(),
        truncated,
        matches: rendered_matches,
    }))
}

fn scan_focused_region_signature_definition(
    pid: u32,
    regions: &[YuzuFocusedRegionSelection],
    signature: BuiltinSignatureDefinition,
) -> Result<RenderedRegionSignatureScan, String> {
    let mut results = Vec::new();
    let mut errors = Vec::new();
    let mut match_count_total = 0usize;

    for region in regions {
        match scan_focused_process_region(pid, region, &signature.pattern) {
            Ok(Some(scan)) => {
                match_count_total = match_count_total.saturating_add(scan.match_count);
                results.push(scan);
            }
            Ok(None) => {}
            Err(error) => errors.push(RenderedRegionScanError {
                base_address: region.base_address,
                base_address_hex: region.base_address_hex.clone(),
                region_size: region.region_size as u64,
                error,
            }),
        }
    }

    Ok(RenderedRegionSignatureScan {
        signature_name: signature.name.to_string(),
        description: signature.description.to_string(),
        pattern: signature.pattern.to_display_string(),
        regions_with_matches: results.len(),
        match_count_total,
        regions_total: regions.len(),
        regions_scanned: regions.len(),
        skipped_uncommitted: 0,
        skipped_unreadable: 0,
        skipped_too_large: 0,
        results,
        errors,
    })
}

fn build_yuzu_memory_focused_scan_report(
    selected_regions: &[YuzuFocusedRegionSelection],
    mod_name: Option<&str>,
) -> Result<YuzuMemoryScanReport, String> {
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let region_signature_results = if let Some(process) = session.selected_process.as_ref() {
        yuzu_builtin_signatures()
            .into_iter()
            .map(|signature| {
                scan_focused_region_signature_definition(process.pid, selected_regions, signature)
            })
            .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    let region_hotspots = build_region_hotspots(&region_signature_results);
    let max_region_scan_bytes = selected_regions
        .iter()
        .map(|region| region.region_size)
        .max()
        .unwrap_or(0);

    Ok(YuzuMemoryScanReport {
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: session.selected_process,
        ultimate_window_detected: session.ultimate_window_detected,
        module_count: session.module_count,
        plugin_deployed: session.plugin_deployed,
        observation_tracing_enabled: session.observation_tracing_enabled,
        target_plugin_path: session.target_plugin_path,
        target_config_path: session.target_config_path,
        target_observations_root: session.target_observations_root,
        max_region_scan_bytes,
        module_hotspots: Vec::new(),
        region_hotspots,
        module_signature_results: Vec::new(),
        region_signature_results,
    })
}

fn capture_yuzu_memory_focused_series(
    output_directory: &PathBuf,
    selected_regions: &[YuzuFocusedRegionSelection],
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuMemorySeriesCaptureReport, String> {
    if selected_regions.is_empty() {
        return Err("focused capture requires at least one selected region".to_string());
    }

    prepare_json_capture_directory(output_directory, "focused snapshot series")?;

    let mut snapshot_paths = Vec::with_capacity(count);
    for index in 0..count {
        let report = build_yuzu_memory_focused_scan_report(selected_regions, mod_name)?;
        let snapshot_path = output_directory.join(snapshot_file_name(index, &report));
        write_yuzu_memory_snapshot(&snapshot_path, &report)?;
        snapshot_paths.push(snapshot_path);

        if index + 1 < count && interval_ms > 0 {
            thread::sleep(std::time::Duration::from_millis(interval_ms));
        }
    }

    let snapshots = load_yuzu_memory_snapshot_directory(output_directory)?;
    let summary = summarize_yuzu_memory_snapshots(output_directory, &snapshots);
    Ok(YuzuMemorySeriesCaptureReport {
        directory: output_directory.clone(),
        requested_count: count,
        interval_ms,
        snapshot_paths,
        summary,
    })
}

pub(crate) fn capture_yuzu_memory_focused_experiment(
    output_root: &PathBuf,
    selected_regions: &[YuzuFocusedRegionSelection],
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuMemoryExperimentCaptureReport, String> {
    if selected_regions.is_empty() {
        return Err("focused experiment requires at least one selected region".to_string());
    }

    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(output_root)?;
    let mut status = YuzuMemoryExperimentStatus {
        phase: "capturing_baseline".to_string(),
        experiment_directory: experiment_directory.clone(),
        baseline_directory: baseline_directory.clone(),
        target_directory: target_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: current_unix_ms()?,
        baseline_snapshot_count: 0,
        target_snapshot_count: 0,
    };
    write_yuzu_experiment_status(&status)?;

    let baseline = capture_yuzu_memory_focused_series(
        &baseline_directory,
        selected_regions,
        count,
        interval_ms,
        mod_name,
    )?;
    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_experiment_status(&status)?;

    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }

    let target = capture_yuzu_memory_focused_series(
        &target_directory,
        selected_regions,
        count,
        interval_ms,
        mod_name,
    )?;
    status.target_snapshot_count = target.summary.snapshot_count;
    let comparison = compare_yuzu_memory_snapshot_summaries(&baseline.summary, &target.summary);
    let report = YuzuMemoryTransitionCaptureReport {
        baseline,
        target,
        pause_ms,
        comparison,
    };
    write_yuzu_transition_report(&report_path, &report)?;
    status.phase = "complete".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    write_yuzu_experiment_status(&status)?;

    Ok(YuzuMemoryExperimentCaptureReport {
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        report_path,
        result: report,
    })
}

pub(crate) fn write_yuzu_focused_experiment_report(
    report_path: &PathBuf,
    report: &YuzuFocusedMemoryExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize focused yuzu experiment report: {error}"))?;
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create focused experiment directory: {error}"))?;
    }
    fs::write(report_path, bytes)
        .map_err(|error| format!("failed to write focused yuzu experiment report: {error}"))?;
    Ok(())
}

fn focused_region_is_private_read_write(
    protection: Option<&str>,
    kind: Option<&str>,
) -> bool {
    protection.is_some_and(|value| value.eq_ignore_ascii_case("read_write"))
        && kind.is_some_and(|value| value.eq_ignore_ascii_case("private"))
}

fn stable_region_growth(region: &RenderedExactRegionHotspotDelta) -> usize {
    region
        .target_total_match_count
        .saturating_sub(region.baseline_total_match_count)
}

fn render_focused_region_selection(
    region: &RenderedExactRegionHotspotDelta,
    selection_reason: &str,
) -> YuzuFocusedRegionSelection {
    YuzuFocusedRegionSelection {
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        region_size: region.region_size,
        protection: region.protection.clone(),
        kind: region.kind.clone(),
        signatures: sorted_strings(&region.target_signatures),
        total_match_count: region.target_total_match_count,
        selection_reason: selection_reason.to_string(),
    }
}

fn push_unique_focused_regions(
    selected: &mut Vec<YuzuFocusedRegionSelection>,
    seen: &mut BTreeSet<(u64, u64)>,
    regions: &[&RenderedExactRegionHotspotDelta],
    selection_reason: &str,
    region_limit: usize,
) {
    for region in regions {
        let key = (region.base_address, region.end_address);
        if !seen.insert(key) {
            continue;
        }
        selected.push(render_focused_region_selection(region, selection_reason));
        if selected.len() >= region_limit {
            break;
        }
    }
}

pub(crate) fn select_focused_regions_from_analysis(
    analysis: &YuzuMemoryExperimentAnalysis,
    region_limit: usize,
) -> Vec<YuzuFocusedRegionSelection> {
    if region_limit == 0 {
        return Vec::new();
    }

    let mut stable_preferred = analysis
        .stable_regions
        .iter()
        .filter(|region| {
            focused_region_is_private_read_write(region.protection.as_deref(), region.kind.as_deref())
                && (stable_region_growth(region) > 0 || !region.new_signatures.is_empty())
        })
        .collect::<Vec<_>>();
    stable_preferred.sort_by(|left, right| {
        stable_region_growth(right)
            .cmp(&stable_region_growth(left))
            .then_with(|| right.target_signatures.len().cmp(&left.target_signatures.len()))
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let mut new_preferred = analysis
        .new_regions
        .iter()
        .filter(|region| {
            focused_region_is_private_read_write(region.protection.as_deref(), region.kind.as_deref())
        })
        .collect::<Vec<_>>();
    new_preferred.sort_by(|left, right| {
        right
            .target_total_match_count
            .cmp(&left.target_total_match_count)
            .then_with(|| right.target_signatures.len().cmp(&left.target_signatures.len()))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let mut stable_fallback = analysis
        .stable_regions
        .iter()
        .filter(|region| {
            !focused_region_is_private_read_write(region.protection.as_deref(), region.kind.as_deref())
                || (stable_region_growth(region) == 0 && region.new_signatures.is_empty())
        })
        .collect::<Vec<_>>();
    stable_fallback.sort_by(|left, right| {
        focused_region_is_private_read_write(right.protection.as_deref(), right.kind.as_deref())
            .cmp(&focused_region_is_private_read_write(
                left.protection.as_deref(),
                left.kind.as_deref(),
            ))
            .then_with(|| stable_region_growth(right).cmp(&stable_region_growth(left)))
            .then_with(|| right.target_signatures.len().cmp(&left.target_signatures.len()))
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let mut new_fallback = analysis
        .new_regions
        .iter()
        .filter(|region| {
            !focused_region_is_private_read_write(region.protection.as_deref(), region.kind.as_deref())
        })
        .collect::<Vec<_>>();
    new_fallback.sort_by(|left, right| {
        focused_region_is_private_read_write(right.protection.as_deref(), right.kind.as_deref())
            .cmp(&focused_region_is_private_read_write(
                left.protection.as_deref(),
                left.kind.as_deref(),
            ))
            .then_with(|| right.target_total_match_count.cmp(&left.target_total_match_count))
            .then_with(|| right.target_signatures.len().cmp(&left.target_signatures.len()))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });

    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    push_unique_focused_regions(
        &mut selected,
        &mut seen,
        &stable_preferred,
        "stable",
        region_limit,
    );
    if selected.len() >= region_limit {
        return selected;
    }
    push_unique_focused_regions(
        &mut selected,
        &mut seen,
        &new_preferred,
        "new",
        region_limit,
    );
    if selected.len() >= region_limit {
        return selected;
    }
    push_unique_focused_regions(
        &mut selected,
        &mut seen,
        &stable_fallback,
        "stable",
        region_limit,
    );
    if selected.len() >= region_limit {
        return selected;
    }
    push_unique_focused_regions(
        &mut selected,
        &mut seen,
        &new_fallback,
        "new",
        region_limit,
    );
    selected
}

pub(crate) fn recommend_yuzu_focused_regions(
    source_report_path: &PathBuf,
    analysis: &YuzuMemoryExperimentAnalysis,
    region_limit: usize,
) -> YuzuFocusedRegionRecommendationReport {
    YuzuFocusedRegionRecommendationReport {
        source_report_path: source_report_path.clone(),
        region_limit,
        baseline_snapshot_count: analysis.baseline_snapshot_count,
        target_snapshot_count: analysis.target_snapshot_count,
        selected_regions: select_focused_regions_from_analysis(analysis, region_limit),
    }
}
