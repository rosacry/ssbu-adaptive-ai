use adaptive_core::policy::derive_state_signal_behavior_guidance;
use skyline_plugin::{
    config::PluginConfig,
    deploy::{
        DEFAULT_DATA_DIR_NAME, DEFAULT_MOD_NAME, YuzuInstallPaths, deploy_to_yuzu,
        initialize_yuzu_layout,
    },
};

use crate::cli::Command;
use crate::focused::{
    build_yuzu_discovery_status_report, default_yuzu_discovery_runs_root,
    latest_yuzu_discovery_next_capture_execution_report,
    load_active_yuzu_state_signal_manifest, load_yuzu_discovery_next_capture_execution_reports,
    summarize_yuzu_discovery_next_capture_execution_reports,
};
use crate::host::{
    EmulatorModuleInfo, discover_emulator_processes, inspect_process_modules, inspect_yuzu_session,
};
use crate::memory::{
    self, ProcessMemoryRegion, list_process_memory_regions, parse_byte_pattern,
    read_process_memory_bytes,
};
use crate::signatures::yuzu_builtin_signatures;
use crate::util::{encode_hex, format_address, parse_module_base_address, parse_module_memory_size};
use crate::yuzu_memory::{
    MAX_REGION_SCAN_BYTES, RenderedModulePatternScan, RenderedModuleScanError,
    RenderedRegionScanError, scan_buffer_matches, scan_process_module, scan_process_region,
    scan_signature_definition,
};

#[derive(serde::Serialize)]
pub(crate) struct RenderedMemoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: u64,
    pub(crate) state: memory::MemoryRegionState,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) readable: bool,
    pub(crate) writable: bool,
    pub(crate) executable: bool,
}

pub(crate) fn handle_command(command: &Command) -> Result<bool, String> {
    match command {
        Command::ShowEmulatorProcesses => {
            let processes = discover_emulator_processes()
                .map_err(|error| format!("failed to inspect emulator processes: {error}"))?;
            let rendered = serde_json::to_string_pretty(&processes)
                .map_err(|error| format!("failed to render emulator processes: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowYuzuSession { mod_name } => {
            let summary = inspect_yuzu_session(mod_name.as_deref())
                .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
            let rendered = serde_json::to_string_pretty(&summary)
                .map_err(|error| format!("failed to render yuzu session: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowYuzuActiveStateSignalManifest { mod_name } => {
            let (manifest_path, manifest, session) =
                load_active_yuzu_state_signal_manifest(mod_name.as_deref())?;
            let behavior_guidance = derive_state_signal_behavior_guidance(&manifest);
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "manifest_path": manifest_path,
                "manifest_name": manifest.manifest_name,
                "baseline_label": manifest.baseline_label,
                "training_label": manifest.training_label,
                "match_label": manifest.match_label,
                "next_action": manifest.next_action,
                "next_action_rationale": manifest.next_action_rationale,
                "integration_ready_region_count": manifest.integration_ready_regions.len(),
                "live_watch_region_count": manifest.live_watch_regions.len(),
                "behavior_guidance": behavior_guidance,
                "manifest": manifest,
                "session": session,
            }))
            .map_err(|error| {
                format!("failed to render active yuzu state-signal manifest: {error}")
            })?;
            println!("{rendered}");
        }
        Command::ShowYuzuDiscoveryStatus => {
            let report = build_yuzu_discovery_status_report()?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render yuzu discovery status: {error}"))?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuDiscoveryRuns { root_directory } => {
            let root_directory = root_directory
                .clone()
                .unwrap_or_else(default_yuzu_discovery_runs_root);
            let reports = load_yuzu_discovery_next_capture_execution_reports(&root_directory)?;
            let summary =
                summarize_yuzu_discovery_next_capture_execution_reports(&root_directory, &reports);
            let rendered = serde_json::to_string_pretty(&summary)
                .map_err(|error| format!("failed to render yuzu discovery runs summary: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowLatestYuzuDiscoveryRun { root_directory } => {
            let root_directory = root_directory
                .clone()
                .unwrap_or_else(default_yuzu_discovery_runs_root);
            let reports = load_yuzu_discovery_next_capture_execution_reports(&root_directory)?;
            let latest = latest_yuzu_discovery_next_capture_execution_report(&reports);
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "root_directory": root_directory,
                "run_count": reports.len(),
                "latest_report_path": latest.as_ref().map(|(path, _)| path),
                "report": latest.as_ref().map(|(_, report)| report),
            }))
            .map_err(|error| format!("failed to render latest yuzu discovery run: {error}"))?;
            println!("{rendered}");
        }
        Command::ScanYuzuSignatures { mod_name } => {
            let session = inspect_yuzu_session(mod_name.as_deref())
                .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
            let signature_results = if let Some(process) = session.selected_process.as_ref() {
                yuzu_builtin_signatures()
                    .into_iter()
                    .map(|signature| {
                        scan_signature_definition(process.pid, &session.modules, signature)
                    })
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                Vec::new()
            };

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "selected_process": session.selected_process,
                "ultimate_window_detected": session.ultimate_window_detected,
                "module_count": session.module_count,
                "plugin_deployed": session.plugin_deployed,
                "observation_tracing_enabled": session.observation_tracing_enabled,
                "target_plugin_path": session.target_plugin_path,
                "target_config_path": session.target_config_path,
                "target_observations_root": session.target_observations_root,
                "signature_results": signature_results,
            }))
            .map_err(|error| format!("failed to render yuzu signature scan: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowProcessModules { pid } => {
            let modules = inspect_process_modules(*pid)
                .map_err(|error| format!("failed to inspect process modules: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "module_count": modules.len(),
                "modules": modules,
            }))
            .map_err(|error| format!("failed to render process modules: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowProcessMemoryMap { pid } => {
            let regions = list_process_memory_regions(*pid)
                .map_err(|error| format!("failed to inspect process memory map: {error}"))?;
            let rendered_regions = regions.iter().map(render_memory_region).collect::<Vec<_>>();
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "region_count": rendered_regions.len(),
                "regions": rendered_regions,
            }))
            .map_err(|error| format!("failed to render process memory map: {error}"))?;
            println!("{rendered}");
        }
        Command::ReadProcessMemory {
            pid,
            address,
            length,
        } => {
            let bytes = read_process_memory_bytes(*pid, *address, *length)
                .map_err(|error| format!("failed to read process memory: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "address": address,
                "address_hex": format_address(*address),
                "requested_length": length,
                "actual_length": bytes.len(),
                "bytes_hex": encode_hex(&bytes),
            }))
            .map_err(|error| format!("failed to render process memory read: {error}"))?;
            println!("{rendered}");
        }
        Command::ScanProcessMemory {
            pid,
            address,
            length,
            pattern,
        } => {
            let pattern = parse_byte_pattern(pattern)
                .map_err(|error| format!("failed to parse byte pattern: {error}"))?;
            let bytes = read_process_memory_bytes(*pid, *address, *length)
                .map_err(|error| format!("failed to read process memory: {error}"))?;
            let (rendered_matches, truncated) = scan_buffer_matches(*address, &bytes, &pattern)?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "address": address,
                "address_hex": format_address(*address),
                "length": length,
                "actual_length": bytes.len(),
                "pattern": pattern.to_display_string(),
                "match_count": rendered_matches.len(),
                "truncated": truncated,
                "matches": rendered_matches,
            }))
            .map_err(|error| format!("failed to render process memory scan: {error}"))?;
            println!("{rendered}");
        }
        Command::ScanProcessRegions { pid, pattern } => {
            let pattern = parse_byte_pattern(pattern)
                .map_err(|error| format!("failed to parse byte pattern: {error}"))?;
            let regions = list_process_memory_regions(*pid)
                .map_err(|error| format!("failed to inspect process memory map: {error}"))?;
            let mut results = Vec::new();
            let mut errors = Vec::new();
            let mut regions_scanned = 0usize;
            let mut skipped_uncommitted = 0usize;
            let mut skipped_unreadable = 0usize;
            let mut skipped_too_large = 0usize;
            let mut match_count_total = 0usize;

            for region in &regions {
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
                match scan_process_region(*pid, region, &pattern) {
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

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "pattern": pattern.to_display_string(),
                "regions_total": regions.len(),
                "regions_scanned": regions_scanned,
                "regions_with_matches": results.len(),
                "match_count_total": match_count_total,
                "max_region_scan_bytes": MAX_REGION_SCAN_BYTES,
                "skipped_uncommitted": skipped_uncommitted,
                "skipped_unreadable": skipped_unreadable,
                "skipped_too_large": skipped_too_large,
                "results": results,
                "errors": errors,
            }))
            .map_err(|error| format!("failed to render process region scan: {error}"))?;
            println!("{rendered}");
        }
        Command::ScanProcessModules { pid, pattern } => {
            let pattern = parse_byte_pattern(pattern)
                .map_err(|error| format!("failed to parse byte pattern: {error}"))?;
            let modules = inspect_process_modules(*pid)
                .map_err(|error| format!("failed to inspect process modules: {error}"))?;
            let mut scans = Vec::new();
            let mut errors = Vec::new();
            let mut match_count_total = 0usize;

            for module in &modules {
                match scan_process_module(*pid, module, &pattern) {
                    Ok(Some(scan)) => {
                        match_count_total = match_count_total.saturating_add(scan.match_count);
                        scans.push(scan);
                    }
                    Ok(None) => {}
                    Err(error) => errors.push(RenderedModuleScanError {
                        module_name: module.module_name.clone(),
                        file_name: module.file_name.clone(),
                        error,
                    }),
                }
            }

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "pattern": pattern.to_display_string(),
                "modules_scanned": modules.len(),
                "modules_with_matches": scans.len(),
                "match_count_total": match_count_total,
                "results": scans,
                "errors": errors,
            }))
            .map_err(|error| format!("failed to render process module scan: {error}"))?;
            println!("{rendered}");
        }
        Command::ReadProcessModule {
            pid,
            module_name,
            offset,
            length,
        } => {
            let modules = inspect_process_modules(*pid)
                .map_err(|error| format!("failed to inspect process modules: {error}"))?;
            let module = find_process_module(&modules, module_name)
                .ok_or_else(|| format!("module not found in process {pid}: {module_name}"))?;
            let base_address = parse_module_base_address(module)?;
            let address = base_address.checked_add(*offset).ok_or_else(|| {
                format!("module offset overflow for {} at {offset:#x}", module.module_name)
            })?;
            let bytes = read_process_memory_bytes(*pid, address, *length)
                .map_err(|error| format!("failed to read process module memory: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "module_name": module.module_name,
                "file_name": module.file_name,
                "base_address": base_address,
                "base_address_hex": format_address(base_address),
                "offset": offset,
                "offset_hex": format_address(*offset),
                "address": address,
                "address_hex": format_address(address),
                "requested_length": length,
                "actual_length": bytes.len(),
                "bytes_hex": encode_hex(&bytes),
            }))
            .map_err(|error| format!("failed to render process module read: {error}"))?;
            println!("{rendered}");
        }
        Command::ScanProcessModule {
            pid,
            module_name,
            pattern,
        } => {
            let pattern = parse_byte_pattern(pattern)
                .map_err(|error| format!("failed to parse byte pattern: {error}"))?;
            let modules = inspect_process_modules(*pid)
                .map_err(|error| format!("failed to inspect process modules: {error}"))?;
            let module = find_process_module(&modules, module_name)
                .ok_or_else(|| format!("module not found in process {pid}: {module_name}"))?;
            let base_address = parse_module_base_address(module)?;
            let module_size = parse_module_memory_size(module)?;
            let scan =
                scan_process_module(*pid, module, &pattern)?.unwrap_or(RenderedModulePatternScan {
                    module_name: module.module_name.clone(),
                    file_name: module.file_name.clone(),
                    base_address,
                    base_address_hex: format_address(base_address),
                    module_size,
                    match_count: 0,
                    truncated: false,
                    matches: Vec::new(),
                });

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "pid": pid,
                "module_name": scan.module_name,
                "file_name": scan.file_name,
                "base_address": scan.base_address,
                "base_address_hex": scan.base_address_hex,
                "module_size": scan.module_size,
                "pattern": pattern.to_display_string(),
                "match_count": scan.match_count,
                "truncated": scan.truncated,
                "matches": scan.matches,
            }))
            .map_err(|error| format!("failed to render process module scan: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowYuzuPaths { mod_name } => {
            let paths = YuzuInstallPaths::detect()
                .map_err(|error| format!("failed to detect yuzu paths: {error}"))?;
            let target = paths.deployment_target(
                mod_name
                    .clone()
                    .unwrap_or_else(|| DEFAULT_MOD_NAME.to_string()),
                DEFAULT_DATA_DIR_NAME,
            );

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "mods_root": paths.mods_root,
                "target_mod_root": target.mod_root,
                "target_plugin_path": target.plugin_path,
                "target_data_root": target.data_root,
                "target_config_path": target.config_path,
                "target_captures_root": target.captures_root,
                "target_observations_root": target.observations_root,
                "target_personas_root": target.personas_root,
                "target_profiles_root": target.profiles_root,
            }))
            .map_err(|error| format!("failed to render yuzu paths: {error}"))?;
            println!("{rendered}");
        }
        Command::InitYuzu { mod_name } => {
            let paths = YuzuInstallPaths::detect()
                .map_err(|error| format!("failed to detect yuzu paths: {error}"))?;
            let target = paths.deployment_target(
                mod_name
                    .clone()
                    .unwrap_or_else(|| DEFAULT_MOD_NAME.to_string()),
                DEFAULT_DATA_DIR_NAME,
            );
            let config = PluginConfig::default();
            let summary = initialize_yuzu_layout(&target, &config)
                .map_err(|error| format!("failed to initialize yuzu layout: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": summary.config_path,
                "data_root": summary.data_root,
                "captures_root": summary.captures_root,
                "observations_root": summary.observations_root,
                "personas_root": summary.personas_root,
                "profiles_root": summary.profiles_root,
            }))
            .map_err(|error| format!("failed to render yuzu init summary: {error}"))?;
            println!("{rendered}");
        }
        Command::DeployYuzu {
            plugin_path,
            mod_name,
        } => {
            let paths = YuzuInstallPaths::detect()
                .map_err(|error| format!("failed to detect yuzu paths: {error}"))?;
            let target = paths.deployment_target(
                mod_name
                    .clone()
                    .unwrap_or_else(|| DEFAULT_MOD_NAME.to_string()),
                DEFAULT_DATA_DIR_NAME,
            );
            let config = PluginConfig::default();
            let summary = deploy_to_yuzu(plugin_path, &target, &config)
                .map_err(|error| format!("failed to deploy to yuzu: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "plugin_path": summary.plugin_path,
                "config_path": summary.config_path,
                "data_root": summary.data_root,
                "observations_root": summary.observations_root,
            }))
            .map_err(|error| format!("failed to render yuzu deploy summary: {error}"))?;
            println!("{rendered}");
        }
        _ => return Ok(false),
    }

    Ok(true)
}

pub(crate) fn find_process_module<'a>(
    modules: &'a [EmulatorModuleInfo],
    module_name: &str,
) -> Option<&'a EmulatorModuleInfo> {
    modules.iter().find(|module| {
        module.module_name.eq_ignore_ascii_case(module_name)
            || module.file_name.eq_ignore_ascii_case(module_name)
            || module
                .file_name
                .rsplit(['\\', '/'])
                .next()
                .is_some_and(|file_name| file_name.eq_ignore_ascii_case(module_name))
    })
}

fn render_memory_region(region: &ProcessMemoryRegion) -> RenderedMemoryRegion {
    RenderedMemoryRegion {
        base_address: region.base_address,
        base_address_hex: format_address(region.base_address),
        end_address: region.end_address,
        end_address_hex: format_address(region.end_address),
        region_size: region.region_size,
        state: region.state,
        protection: region.protection.clone(),
        kind: region.kind.clone(),
        readable: region.readable,
        writable: region.writable,
        executable: region.executable,
    }
}
