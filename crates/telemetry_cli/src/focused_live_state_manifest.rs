use std::{fs, path::PathBuf};

use adaptive_core::state_signals::{
    JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion,
};
use skyline_plugin::{
    config::JsonConfigStore,
    deploy::{DEFAULT_DATA_DIR_NAME, DEFAULT_MOD_NAME, YuzuInstallPaths, initialize_yuzu_layout},
};
use time::OffsetDateTime;

use super::types::{
    YuzuFocusedRegionByteProbeStateModelDecisionOffset,
    YuzuFocusedRegionByteProbeStateModelDecisionRegion,
    YuzuFocusedRegionByteProbeStateModelDecisionReport,
};

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub(crate) struct InstalledYuzuStateSignalManifestReport {
    pub(crate) decision_report_path: PathBuf,
    pub(crate) manifest_name: String,
    pub(crate) manifest_path: PathBuf,
    pub(crate) config_path: PathBuf,
    pub(crate) data_root: PathBuf,
    pub(crate) state_signals_root: PathBuf,
    pub(crate) integration_ready_region_count: usize,
    pub(crate) live_watch_region_count: usize,
}

fn build_state_signal_offset(
    offset: &YuzuFocusedRegionByteProbeStateModelDecisionOffset,
) -> StateSignalOffset {
    StateSignalOffset {
        offset: offset.offset,
        offset_hex: offset.offset_hex.clone(),
        address: offset.address,
        address_hex: offset.address_hex.clone(),
        classifications: offset.classifications.clone(),
        model_score: offset.model_score,
        decision: offset.decision.clone(),
        live_changed_transition_count: offset.live_changed_transition_count,
        live_total_differing_byte_count: offset.live_total_differing_byte_count,
    }
}

fn build_state_signal_region(
    region: &YuzuFocusedRegionByteProbeStateModelDecisionRegion,
) -> StateSignalRegion {
    StateSignalRegion {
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
        top_offsets: region
            .top_offsets
            .iter()
            .map(build_state_signal_offset)
            .collect(),
    }
}

pub(crate) fn build_state_signal_manifest(
    manifest_name: &str,
    decision_report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateModelDecisionReport,
) -> StateSignalManifest {
    StateSignalManifest {
        manifest_version: StateSignalManifest::VERSION,
        manifest_name: manifest_name.to_string(),
        generated_at: OffsetDateTime::now_utc(),
        source_decision_report_path: Some(decision_report_path.clone()),
        baseline_label: report.baseline_label.clone(),
        training_label: report.training_label.clone(),
        match_label: report.match_label.clone(),
        next_action: report.next_action.action.clone(),
        next_action_rationale: report.next_action.rationale.clone(),
        integration_ready_regions: report
            .integration_ready_regions
            .iter()
            .map(build_state_signal_region)
            .collect(),
        live_watch_regions: report
            .live_watch_regions
            .iter()
            .map(build_state_signal_region)
            .collect(),
    }
}

pub(crate) fn read_yuzu_focused_region_byte_probe_state_model_decision_report(
    input_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeStateModelDecisionReport, String> {
    let bytes = fs::read(input_path).map_err(|error| {
        format!(
            "failed to read focused region byte probe state model decision report {}: {error}",
            input_path.display()
        )
    })?;
    let json_bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&bytes);
    serde_json::from_slice(json_bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte probe state model decision report {}: {error}",
            input_path.display()
        )
    })
}

pub(crate) fn install_yuzu_state_signal_manifest(
    decision_report_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateModelDecisionReport,
    manifest_name: &str,
    mod_name: Option<&str>,
) -> Result<InstalledYuzuStateSignalManifestReport, String> {
    let install_paths = YuzuInstallPaths::detect().map_err(|error| {
        format!("failed to detect Yuzu install paths for state-signal manifest install: {error}")
    })?;
    let target = install_paths.deployment_target(
        mod_name.unwrap_or(DEFAULT_MOD_NAME),
        DEFAULT_DATA_DIR_NAME,
    );
    let config_store = JsonConfigStore::new(&target.config_path);
    let mut config = config_store.load_or_create_default().map_err(|error| {
        format!("failed to load plugin config for state-signal manifest install: {error}")
    })?;
    config.data_root = target.data_root.clone();
    config.active_state_signal_manifest = Some(manifest_name.to_string());
    initialize_yuzu_layout(&target, &config).map_err(|error| {
        format!("failed to initialize Yuzu layout for state-signal manifest install: {error}")
    })?;

    let manifest = build_state_signal_manifest(manifest_name, decision_report_path, report);
    let store = JsonStateSignalStore::new(config.state_signals_root());
    let manifest_path = store.save(&manifest).map_err(|error| {
        format!("failed to save state-signal manifest into Yuzu data root: {error}")
    })?;
    config_store.save(&config).map_err(|error| {
        format!("failed to persist active state-signal manifest in plugin config: {error}")
    })?;

    Ok(InstalledYuzuStateSignalManifestReport {
        decision_report_path: decision_report_path.clone(),
        manifest_name: manifest_name.to_string(),
        manifest_path,
        config_path: target.config_path,
        data_root: target.data_root,
        state_signals_root: config.state_signals_root(),
        integration_ready_region_count: manifest.integration_ready_regions.len(),
        live_watch_region_count: manifest.live_watch_regions.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focused::types::{
        YuzuFocusedRegionByteProbeStateModelDecisionOffset,
        YuzuFocusedRegionByteProbeStateModelDecisionRegion,
        YuzuFocusedRegionByteProbeStateModelNextAction,
    };

    fn sample_decision_region(base_address: u64, decision: &str) -> YuzuFocusedRegionByteProbeStateModelDecisionRegion {
        YuzuFocusedRegionByteProbeStateModelDecisionRegion {
            role: "match_bias".to_string(),
            base_address,
            base_address_hex: format!("0x{base_address:X}"),
            end_address: base_address + 0x1000,
            end_address_hex: format!("0x{:X}", base_address + 0x1000),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "new".to_string(),
            classifications: vec!["live_counter".to_string()],
            training_present: false,
            match_present: true,
            training_occurrence_count: 0,
            match_occurrence_count: 1,
            training_max_combined_score: 0.0,
            match_max_combined_score: 0.95,
            model_score: 0.95,
            live_snapshot_presence_count: Some(5),
            live_transition_count: Some(4),
            live_changed_transition_count: Some(4),
            live_total_differing_offset_count: Some(6),
            live_total_differing_byte_count: Some(12),
            live_max_offset_differing_byte_count: Some(4),
            decision: decision.to_string(),
            reason: "ready".to_string(),
            top_offsets: vec![YuzuFocusedRegionByteProbeStateModelDecisionOffset {
                offset: 0x20,
                offset_hex: "0x20".to_string(),
                address: base_address + 0x20,
                address_hex: format!("0x{:X}", base_address + 0x20),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.95,
                live_changed_transition_count: Some(4),
                live_total_differing_byte_count: Some(12),
                live_max_differing_byte_count: Some(4),
                decision: decision.to_string(),
            }],
        }
    }

    #[test]
    fn build_state_signal_manifest_preserves_ready_and_watch_regions() {
        let decision = YuzuFocusedRegionByteProbeStateModelDecisionReport {
            source_report_path: PathBuf::from("state-model.json"),
            source_series_directory: Some(PathBuf::from("series-dir")),
            root_directory: PathBuf::from("state-root"),
            baseline_label: "menu_idle_smoke".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            shared_gameplay_region_count: 0,
            training_bias_region_count: 0,
            match_bias_region_count: 2,
            integration_ready_regions: vec![sample_decision_region(0x5000, "integrate_now")],
            live_watch_regions: vec![sample_decision_region(0x7000, "watch_live")],
            capture_gap_regions: Vec::new(),
            next_action: YuzuFocusedRegionByteProbeStateModelNextAction {
                action: "capture_new_label".to_string(),
                rationale: "need training_active".to_string(),
                suggested_target_label: Some("training_active".to_string()),
                required_game_state: Some("loop".to_string()),
            },
        };

        let manifest = build_state_signal_manifest(
            "match_vs_training",
            &PathBuf::from("decision.json"),
            &decision,
        );

        assert_eq!(manifest.manifest_name, "match_vs_training");
        assert_eq!(manifest.integration_ready_regions.len(), 1);
        assert_eq!(manifest.integration_ready_regions[0].base_address, 0x5000);
        assert_eq!(manifest.live_watch_regions.len(), 1);
        assert_eq!(manifest.next_action, "capture_new_label");
    }
}
