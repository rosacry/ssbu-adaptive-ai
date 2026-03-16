use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::host;

pub(crate) const MAX_SCAN_MATCHES: usize = 256;
pub(crate) const MAX_REGION_SCAN_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedPatternMatch {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModulePatternScan {
    pub(crate) module_name: String,
    pub(crate) file_name: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) module_size: usize,
    pub(crate) match_count: usize,
    pub(crate) truncated: bool,
    pub(crate) matches: Vec<RenderedPatternMatch>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModuleScanError {
    pub(crate) module_name: String,
    pub(crate) file_name: String,
    pub(crate) error: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedSignatureScan {
    pub(crate) signature_name: String,
    pub(crate) description: String,
    pub(crate) pattern: String,
    pub(crate) modules_with_matches: usize,
    pub(crate) match_count_total: usize,
    pub(crate) results: Vec<RenderedModulePatternScan>,
    pub(crate) errors: Vec<RenderedModuleScanError>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionSignatureScan {
    pub(crate) signature_name: String,
    pub(crate) description: String,
    pub(crate) pattern: String,
    pub(crate) regions_with_matches: usize,
    pub(crate) match_count_total: usize,
    pub(crate) regions_total: usize,
    pub(crate) regions_scanned: usize,
    pub(crate) skipped_uncommitted: usize,
    pub(crate) skipped_unreadable: usize,
    pub(crate) skipped_too_large: usize,
    pub(crate) results: Vec<RenderedRegionPatternScan>,
    pub(crate) errors: Vec<RenderedRegionScanError>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionPatternScan {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) match_count: usize,
    pub(crate) truncated: bool,
    pub(crate) matches: Vec<RenderedPatternMatch>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionScanError {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) region_size: u64,
    pub(crate) error: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModuleHotspot {
    pub(crate) module_name: String,
    pub(crate) file_name: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) module_size: usize,
    pub(crate) signature_count: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionHotspot {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signature_count: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryScanReport {
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) ultimate_window_detected: bool,
    pub(crate) module_count: usize,
    pub(crate) plugin_deployed: bool,
    pub(crate) observation_tracing_enabled: bool,
    pub(crate) target_plugin_path: Option<String>,
    pub(crate) target_config_path: Option<String>,
    pub(crate) target_observations_root: Option<String>,
    pub(crate) max_region_scan_bytes: usize,
    pub(crate) module_hotspots: Vec<RenderedModuleHotspot>,
    pub(crate) region_hotspots: Vec<RenderedRegionHotspot>,
    pub(crate) module_signature_results: Vec<RenderedSignatureScan>,
    pub(crate) region_signature_results: Vec<RenderedRegionSignatureScan>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModuleHotspotComparison {
    pub(crate) file_name: String,
    pub(crate) module_name: String,
    pub(crate) common_signatures: Vec<String>,
    pub(crate) left_signature_count: usize,
    pub(crate) right_signature_count: usize,
    pub(crate) left_total_match_count: usize,
    pub(crate) right_total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionHotspotComparison {
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) common_signatures: Vec<String>,
    pub(crate) left_signature_count: usize,
    pub(crate) right_signature_count: usize,
    pub(crate) left_total_match_count: usize,
    pub(crate) right_total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemorySnapshotComparison {
    pub(crate) left_path: PathBuf,
    pub(crate) right_path: PathBuf,
    pub(crate) left_captured_at_unix_ms: u64,
    pub(crate) right_captured_at_unix_ms: u64,
    pub(crate) left_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) right_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) module_overlap: Vec<RenderedModuleHotspotComparison>,
    pub(crate) region_overlap: Vec<RenderedRegionHotspotComparison>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModuleHotspotStability {
    pub(crate) file_name: String,
    pub(crate) module_name: String,
    pub(crate) occurrences: usize,
    pub(crate) total_snapshots: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionHotspotStability {
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) occurrences: usize,
    pub(crate) total_snapshots: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemorySnapshotSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) selected_process_count: usize,
    pub(crate) module_stability: Vec<RenderedModuleHotspotStability>,
    pub(crate) region_stability: Vec<RenderedRegionHotspotStability>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemorySeriesCaptureReport {
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuMemorySnapshotSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryAwaitCaptureResult {
    pub(crate) status: String,
    pub(crate) waited_ms: u64,
    pub(crate) poll_interval_ms: u64,
    pub(crate) output_directory: PathBuf,
    pub(crate) result: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryTransitionCaptureReport {
    pub(crate) baseline: YuzuMemorySeriesCaptureReport,
    pub(crate) target: YuzuMemorySeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison: YuzuMemorySnapshotSetComparison,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryAwaitTransitionResult {
    pub(crate) status: String,
    pub(crate) waited_ms: u64,
    pub(crate) poll_interval_ms: u64,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) result: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryExperimentCaptureReport {
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) report_path: PathBuf,
    pub(crate) result: YuzuMemoryTransitionCaptureReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryAwaitExperimentResult {
    pub(crate) status: String,
    pub(crate) waited_ms: u64,
    pub(crate) poll_interval_ms: u64,
    pub(crate) output_root: PathBuf,
    pub(crate) result: serde_json::Value,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryExperimentStatus {
    pub(crate) phase: String,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) report_path: PathBuf,
    pub(crate) last_updated_unix_ms: u64,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedExactRegionHotspotStability {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) occurrences: usize,
    pub(crate) total_snapshots: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedExactRegionHotspotDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) baseline_occurrences: usize,
    pub(crate) target_occurrences: usize,
    pub(crate) baseline_total_snapshots: usize,
    pub(crate) target_total_snapshots: usize,
    pub(crate) baseline_signatures: Vec<String>,
    pub(crate) target_signatures: Vec<String>,
    pub(crate) common_signatures: Vec<String>,
    pub(crate) new_signatures: Vec<String>,
    pub(crate) lost_signatures: Vec<String>,
    pub(crate) baseline_total_match_count: usize,
    pub(crate) target_total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemoryExperimentAnalysis {
    pub(crate) report_path: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) stable_regions: Vec<RenderedExactRegionHotspotDelta>,
    pub(crate) new_regions: Vec<RenderedExactRegionHotspotDelta>,
    pub(crate) disappeared_regions: Vec<RenderedExactRegionHotspotDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedModuleStabilityDelta {
    pub(crate) file_name: String,
    pub(crate) module_name: String,
    pub(crate) baseline_occurrences: usize,
    pub(crate) target_occurrences: usize,
    pub(crate) baseline_total_snapshots: usize,
    pub(crate) target_total_snapshots: usize,
    pub(crate) baseline_signatures: Vec<String>,
    pub(crate) target_signatures: Vec<String>,
    pub(crate) common_signatures: Vec<String>,
    pub(crate) new_signatures: Vec<String>,
    pub(crate) baseline_total_match_count: usize,
    pub(crate) target_total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct RenderedRegionStabilityDelta {
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) baseline_occurrences: usize,
    pub(crate) target_occurrences: usize,
    pub(crate) baseline_total_snapshots: usize,
    pub(crate) target_total_snapshots: usize,
    pub(crate) baseline_signatures: Vec<String>,
    pub(crate) target_signatures: Vec<String>,
    pub(crate) common_signatures: Vec<String>,
    pub(crate) new_signatures: Vec<String>,
    pub(crate) baseline_total_match_count: usize,
    pub(crate) target_total_match_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuMemorySnapshotSetComparison {
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) new_module_hotspots: Vec<RenderedModuleStabilityDelta>,
    pub(crate) strengthened_module_hotspots: Vec<RenderedModuleStabilityDelta>,
    pub(crate) new_region_hotspots: Vec<RenderedRegionStabilityDelta>,
    pub(crate) strengthened_region_hotspots: Vec<RenderedRegionStabilityDelta>,
}
