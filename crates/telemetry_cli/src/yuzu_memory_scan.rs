use std::collections::BTreeMap;

use super::types::*;
use crate::host::{inspect_yuzu_session, EmulatorModuleInfo};
use crate::memory::{
    self, ProcessMemoryRegion, list_process_memory_regions, read_process_memory_bytes, scan_bytes,
};
use crate::signatures::{BuiltinSignatureDefinition, yuzu_builtin_signatures};
use crate::util::{
    current_unix_ms, format_address, parse_module_base_address, parse_module_memory_size,
};

pub(crate) fn render_pattern_matches(
    base_address: u64,
    offsets: &[usize],
) -> Result<Vec<RenderedPatternMatch>, String> {
    offsets
        .iter()
        .map(|offset| {
            let offset_u64 = u64::try_from(*offset)
                .map_err(|_| format!("pattern offset does not fit in u64: {offset}"))?;
            let address = base_address
                .checked_add(offset_u64)
                .ok_or_else(|| format!("match address overflow at offset {offset:#x}"))?;
            Ok(RenderedPatternMatch {
                offset: *offset,
                offset_hex: format_address(offset_u64),
                address,
                address_hex: format_address(address),
            })
        })
        .collect()
}

pub(crate) fn scan_buffer_matches(
    base_address: u64,
    bytes: &[u8],
    pattern: &memory::BytePattern,
) -> Result<(Vec<RenderedPatternMatch>, bool), String> {
    let matches = scan_bytes(bytes, pattern, MAX_SCAN_MATCHES + 1);
    let truncated = matches.len() > MAX_SCAN_MATCHES;
    let rendered_matches = render_pattern_matches(
        base_address,
        &matches[..matches.len().min(MAX_SCAN_MATCHES)],
    )?;
    Ok((rendered_matches, truncated))
}

pub(crate) fn scan_process_module(
    pid: u32,
    module: &EmulatorModuleInfo,
    pattern: &memory::BytePattern,
) -> Result<Option<RenderedModulePatternScan>, String> {
    let base_address = parse_module_base_address(module)?;
    let module_size = parse_module_memory_size(module)?;
    let bytes = read_process_memory_bytes(pid, base_address, module_size)
        .map_err(|error| format!("failed to read process module memory: {error}"))?;
    let (rendered_matches, truncated) = scan_buffer_matches(base_address, &bytes, pattern)?;

    if rendered_matches.is_empty() {
        return Ok(None);
    }

    Ok(Some(RenderedModulePatternScan {
        module_name: module.module_name.clone(),
        file_name: module.file_name.clone(),
        base_address,
        base_address_hex: format_address(base_address),
        module_size,
        match_count: rendered_matches.len(),
        truncated,
        matches: rendered_matches,
    }))
}

pub(crate) fn scan_process_region(
    pid: u32,
    region: &ProcessMemoryRegion,
    pattern: &memory::BytePattern,
) -> Result<Option<RenderedRegionPatternScan>, String> {
    let region_size = usize::try_from(region.region_size)
        .map_err(|_| format!("region size is too large for host usize at {:#x}", region.base_address))?;
    let bytes = read_process_memory_bytes(pid, region.base_address, region_size)
        .map_err(|error| format!("failed to read process region memory: {error}"))?;
    let (rendered_matches, truncated) = scan_buffer_matches(region.base_address, &bytes, pattern)?;

    if rendered_matches.is_empty() {
        return Ok(None);
    }

    Ok(Some(RenderedRegionPatternScan {
        base_address: region.base_address,
        base_address_hex: format_address(region.base_address),
        end_address: region.end_address,
        end_address_hex: format_address(region.end_address),
        region_size,
        protection: region.protection.clone(),
        kind: region.kind.clone(),
        match_count: rendered_matches.len(),
        truncated,
        matches: rendered_matches,
    }))
}

pub(crate) fn scan_signature_definition(
    pid: u32,
    modules: &[EmulatorModuleInfo],
    signature: BuiltinSignatureDefinition,
) -> Result<RenderedSignatureScan, String> {
    let mut results = Vec::new();
    let mut errors = Vec::new();
    let mut match_count_total = 0usize;

    for module in modules {
        match scan_process_module(pid, module, &signature.pattern) {
            Ok(Some(scan)) => {
                match_count_total = match_count_total.saturating_add(scan.match_count);
                results.push(scan);
            }
            Ok(None) => {}
            Err(error) => errors.push(RenderedModuleScanError {
                module_name: module.module_name.clone(),
                file_name: module.file_name.clone(),
                error,
            }),
        }
    }

    Ok(RenderedSignatureScan {
        signature_name: signature.name.to_string(),
        description: signature.description.to_string(),
        pattern: signature.pattern.to_display_string(),
        modules_with_matches: results.len(),
        match_count_total,
        results,
        errors,
    })
}

fn scan_region_signature_definition(
    pid: u32,
    regions: &[ProcessMemoryRegion],
    signature: BuiltinSignatureDefinition,
) -> Result<RenderedRegionSignatureScan, String> {
    let mut results = Vec::new();
    let mut errors = Vec::new();
    let mut regions_scanned = 0usize;
    let mut skipped_uncommitted = 0usize;
    let mut skipped_unreadable = 0usize;
    let mut skipped_too_large = 0usize;
    let mut match_count_total = 0usize;

    for region in regions {
        if region.state != memory::MemoryRegionState::Commit {
            skipped_uncommitted += 1;
            continue;
        }
        if !region.readable {
            skipped_unreadable += 1;
            continue;
        }
        if region.region_size > MAX_REGION_SCAN_BYTES as u64 {
            skipped_too_large += 1;
            continue;
        }

        regions_scanned += 1;
        match scan_process_region(pid, region, &signature.pattern) {
            Ok(Some(scan)) => {
                match_count_total = match_count_total.saturating_add(scan.match_count);
                results.push(scan);
            }
            Ok(None) => {}
            Err(error) => errors.push(RenderedRegionScanError {
                base_address: region.base_address,
                base_address_hex: format_address(region.base_address),
                region_size: region.region_size,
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
        regions_scanned,
        skipped_uncommitted,
        skipped_unreadable,
        skipped_too_large,
        results,
        errors,
    })
}

pub(crate) fn build_module_hotspots(
    signature_results: &[RenderedSignatureScan],
) -> Vec<RenderedModuleHotspot> {
    let mut hotspots = BTreeMap::<(u64, String), RenderedModuleHotspot>::new();

    for signature in signature_results {
        for result in &signature.results {
            let key = (result.base_address, result.file_name.clone());
            let entry = hotspots
                .entry(key)
                .or_insert_with(|| RenderedModuleHotspot {
                    module_name: result.module_name.clone(),
                    file_name: result.file_name.clone(),
                    base_address: result.base_address,
                    base_address_hex: result.base_address_hex.clone(),
                    module_size: result.module_size,
                    signature_count: 0,
                    signatures: Vec::new(),
                    total_match_count: 0,
                });

            entry.signature_count += 1;
            entry.signatures.push(signature.signature_name.clone());
            entry.total_match_count = entry.total_match_count.saturating_add(result.match_count);
        }
    }

    let mut hotspots = hotspots.into_values().collect::<Vec<_>>();
    hotspots.sort_by(|left, right| {
        right
            .signature_count
            .cmp(&left.signature_count)
            .then_with(|| right.total_match_count.cmp(&left.total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    hotspots
}

pub(crate) fn build_region_hotspots(
    signature_results: &[RenderedRegionSignatureScan],
) -> Vec<RenderedRegionHotspot> {
    let mut hotspots = BTreeMap::<(u64, u64), RenderedRegionHotspot>::new();

    for signature in signature_results {
        for result in &signature.results {
            let key = (result.base_address, result.end_address);
            let entry = hotspots
                .entry(key)
                .or_insert_with(|| RenderedRegionHotspot {
                    base_address: result.base_address,
                    base_address_hex: result.base_address_hex.clone(),
                    end_address: result.end_address,
                    end_address_hex: result.end_address_hex.clone(),
                    region_size: result.region_size,
                    protection: result.protection.clone(),
                    kind: result.kind.clone(),
                    signature_count: 0,
                    signatures: Vec::new(),
                    total_match_count: 0,
                });

            entry.signature_count += 1;
            entry.signatures.push(signature.signature_name.clone());
            entry.total_match_count = entry.total_match_count.saturating_add(result.match_count);
        }
    }

    let mut hotspots = hotspots.into_values().collect::<Vec<_>>();
    hotspots.sort_by(|left, right| {
        right
            .signature_count
            .cmp(&left.signature_count)
            .then_with(|| right.total_match_count.cmp(&left.total_match_count))
            .then_with(|| left.base_address.cmp(&right.base_address))
    });
    hotspots
}

pub(crate) fn build_yuzu_memory_scan_report(
    mod_name: Option<&str>,
) -> Result<YuzuMemoryScanReport, String> {
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let (module_signature_results, region_signature_results) =
        if let Some(process) = session.selected_process.as_ref() {
            let signatures = yuzu_builtin_signatures();
            let regions = list_process_memory_regions(process.pid)
                .map_err(|error| format!("failed to inspect process memory map: {error}"))?;
            let module_results = signatures
                .iter()
                .cloned()
                .map(|signature| scan_signature_definition(process.pid, &session.modules, signature))
                .collect::<Result<Vec<_>, _>>()?;
            let region_results = signatures
                .into_iter()
                .map(|signature| scan_region_signature_definition(process.pid, &regions, signature))
                .collect::<Result<Vec<_>, _>>()?;
            (module_results, region_results)
        } else {
            (Vec::new(), Vec::new())
        };
    let module_hotspots = build_module_hotspots(&module_signature_results);
    let region_hotspots = build_region_hotspots(&region_signature_results);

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
        max_region_scan_bytes: MAX_REGION_SCAN_BYTES,
        module_hotspots,
        region_hotspots,
        module_signature_results,
        region_signature_results,
    })
}
