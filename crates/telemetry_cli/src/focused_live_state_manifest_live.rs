use std::{fs, path::PathBuf};

use adaptive_core::state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion};

use super::live::build_yuzu_focused_region_byte_probe_scalar_view;
use crate::{
    host::{self, inspect_yuzu_session},
    memory::read_process_memory_bytes,
    util::current_unix_ms,
};

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) decision: String,
    pub(crate) live_changed_transition_count: Option<usize>,
    pub(crate) live_total_differing_byte_count: Option<usize>,
    pub(crate) live: super::types::YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestLiveRegionSnapshot {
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
    pub(crate) live_changed_transition_count: Option<usize>,
    pub(crate) live_total_differing_byte_count: Option<usize>,
    pub(crate) requested_offset_count: usize,
    pub(crate) readable_offset_count: usize,
    pub(crate) unreadable_offset_count: usize,
    pub(crate) offsets: Vec<YuzuActiveStateSignalManifestLiveOffsetValue>,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct YuzuActiveStateSignalManifestLiveSnapshotReport {
    pub(crate) manifest_path: PathBuf,
    pub(crate) manifest_name: String,
    pub(crate) baseline_label: String,
    pub(crate) training_label: String,
    pub(crate) match_label: String,
    pub(crate) next_action: String,
    pub(crate) next_action_rationale: String,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) integration_ready_region_count: usize,
    pub(crate) live_watch_region_count: usize,
    pub(crate) regions: Vec<YuzuActiveStateSignalManifestLiveRegionSnapshot>,
}

fn build_manifest_offset_snapshot(
    region: &StateSignalRegion,
    offset: &StateSignalOffset,
    pid: u32,
) -> Result<YuzuActiveStateSignalManifestLiveOffsetValue, String> {
    let byte_len = region
        .end_address
        .saturating_sub(offset.address)
        .min(8)
        .max(1) as usize;
    let bytes = read_process_memory_bytes(pid, offset.address, byte_len).map_err(|error| {
        format!(
            "failed to read active state-signal manifest bytes at {}: {error}",
            offset.address_hex
        )
    })?;

    Ok(YuzuActiveStateSignalManifestLiveOffsetValue {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        classifications: offset.classifications.clone(),
        model_score: offset.model_score,
        decision: offset.decision.clone(),
        live_changed_transition_count: offset.live_changed_transition_count,
        live_total_differing_byte_count: offset.live_total_differing_byte_count,
        live: build_yuzu_focused_region_byte_probe_scalar_view(offset.address, &bytes),
    })
}

fn build_manifest_region_snapshot(
    origin_group: &str,
    region: &StateSignalRegion,
    pid: u32,
) -> Result<YuzuActiveStateSignalManifestLiveRegionSnapshot, String> {
    let requested_offset_count = region.top_offsets.len();
    let mut offsets = Vec::new();
    for offset in &region.top_offsets {
        if let Ok(snapshot) = build_manifest_offset_snapshot(region, offset, pid) {
            offsets.push(snapshot);
        }
    }
    let readable_offset_count = offsets.len();
    let unreadable_offset_count = requested_offset_count.saturating_sub(readable_offset_count);

    Ok(YuzuActiveStateSignalManifestLiveRegionSnapshot {
        origin_group: origin_group.to_string(),
        role: region.role.clone(),
        base_address: region.base_address,
        base_address_hex: region.base_address_hex.clone(),
        end_address: region.end_address,
        end_address_hex: region.end_address_hex.clone(),
        signatures: region.signatures.clone(),
        selection_reason: region.selection_reason.clone(),
        classifications: region.classifications.clone(),
        model_score: region.model_score,
        decision: region.decision.clone(),
        reason: region.reason.clone(),
        live_changed_transition_count: region.live_changed_transition_count,
        live_total_differing_byte_count: region.live_total_differing_byte_count,
        requested_offset_count,
        readable_offset_count,
        unreadable_offset_count,
        offsets,
    })
}

pub(crate) fn load_active_yuzu_state_signal_manifest(
    mod_name: Option<&str>,
) -> Result<(PathBuf, StateSignalManifest, host::YuzuSessionSummary), String> {
    let session = inspect_yuzu_session(mod_name)
        .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
    let config = session.plugin_config.as_ref().ok_or_else(|| {
        "no plugin config was found while loading the active state-signal manifest".to_string()
    })?;
    let manifest_name = config
        .active_state_signal_manifest
        .as_deref()
        .ok_or_else(|| "no active_state_signal_manifest is configured in the plugin config".to_string())?;

    let store = JsonStateSignalStore::new(config.state_signals_root());
    let manifest_path = store.manifest_path(manifest_name);
    let manifest = store
        .load(manifest_name)
        .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?
        .ok_or_else(|| {
            format!(
                "active state-signal manifest {} does not exist at {}",
                manifest_name,
                manifest_path.display()
            )
        })?;

    Ok((manifest_path, manifest, session))
}

pub(crate) fn build_yuzu_active_state_signal_manifest_snapshot(
    mod_name: Option<&str>,
) -> Result<YuzuActiveStateSignalManifestLiveSnapshotReport, String> {
    let (manifest_path, manifest, session) = load_active_yuzu_state_signal_manifest(mod_name)?;
    let process = session.selected_process.as_ref().ok_or_else(|| {
        "no active yuzu process selected for active state-signal manifest snapshot".to_string()
    })?;

    let mut regions = Vec::new();
    for region in &manifest.integration_ready_regions {
        regions.push(build_manifest_region_snapshot("integration_ready", region, process.pid)?);
    }
    for region in &manifest.live_watch_regions {
        regions.push(build_manifest_region_snapshot("live_watch", region, process.pid)?);
    }

    Ok(YuzuActiveStateSignalManifestLiveSnapshotReport {
        manifest_path,
        manifest_name: manifest.manifest_name.clone(),
        baseline_label: manifest.baseline_label,
        training_label: manifest.training_label,
        match_label: manifest.match_label,
        next_action: manifest.next_action,
        next_action_rationale: manifest.next_action_rationale,
        captured_at_unix_ms: current_unix_ms()?,
        selected_process: Some(process.clone()),
        integration_ready_region_count: manifest.integration_ready_regions.len(),
        live_watch_region_count: manifest.live_watch_regions.len(),
        regions,
    })
}

pub(crate) fn read_yuzu_active_state_signal_manifest_snapshot(
    input_path: &PathBuf,
) -> Result<YuzuActiveStateSignalManifestLiveSnapshotReport, String> {
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read active state-signal manifest snapshot {}: {error}",
            input_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse active state-signal manifest snapshot {}: {error}",
            input_path.display()
        )
    })
}

pub(crate) fn write_yuzu_active_state_signal_manifest_snapshot(
    output_path: &PathBuf,
    report: &YuzuActiveStateSignalManifestLiveSnapshotReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize active state-signal manifest snapshot: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create active state-signal manifest snapshot directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write active state-signal manifest snapshot {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
