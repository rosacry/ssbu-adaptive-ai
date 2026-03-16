use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::host;
use crate::yuzu_memory::{YuzuMemoryExperimentCaptureReport, YuzuMemoryTransitionCaptureReport};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionSelection {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) total_match_count: usize,
    pub(crate) selection_reason: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedMemoryExperimentCaptureReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) region_limit: usize,
    pub(crate) selected_regions: Vec<YuzuFocusedRegionSelection>,
    #[serde(default)]
    pub(crate) focused_report_path: PathBuf,
    pub(crate) experiment: YuzuMemoryExperimentCaptureReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionRecommendationReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) region_limit: usize,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) selected_regions: Vec<YuzuFocusedRegionSelection>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum YuzuExperimentSourceReport {
    Transition(YuzuMemoryTransitionCaptureReport),
    Focused(YuzuFocusedMemoryExperimentCaptureReport),
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteUnreadableRange {
    pub(crate) start_offset: usize,
    pub(crate) end_offset: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSnapshot {
    pub(crate) region: YuzuFocusedRegionSelection,
    pub(crate) byte_len: usize,
    pub(crate) sha256_hex: String,
    pub(crate) preview_hex: String,
    pub(crate) bytes_base64: String,
    #[serde(default)]
    pub(crate) unreadable_ranges: Vec<YuzuFocusedRegionByteUnreadableRange>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSnapshotReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) region_limit: usize,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) regions: Vec<YuzuFocusedRegionByteSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteVolatility {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) changed_transition_count: usize,
    pub(crate) observed_values_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSeriesRegionAnalysis {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) changed_offset_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSeriesAnalysis {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteSeriesRegionAnalysis>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSeriesCaptureReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) region_limit: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuFocusedRegionByteSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteTransitionReport {
    pub(crate) baseline: YuzuFocusedRegionByteSeriesCaptureReport,
    pub(crate) target: YuzuFocusedRegionByteSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison: YuzuFocusedRegionByteSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteVolatilityDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) baseline_snapshot_presence_count: usize,
    pub(crate) target_snapshot_presence_count: usize,
    pub(crate) baseline_transition_count: usize,
    pub(crate) target_transition_count: usize,
    pub(crate) baseline_changed_transition_count: usize,
    pub(crate) target_changed_transition_count: usize,
    pub(crate) baseline_unchanged_transition_count: usize,
    pub(crate) target_unchanged_transition_count: usize,
    pub(crate) baseline_total_differing_byte_count: usize,
    pub(crate) target_total_differing_byte_count: usize,
    pub(crate) baseline_max_differing_byte_count: usize,
    pub(crate) target_max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteSeriesComparisonReport {
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) increased_volatility_regions: Vec<YuzuFocusedRegionByteVolatilityDelta>,
    pub(crate) decreased_volatility_regions: Vec<YuzuFocusedRegionByteVolatilityDelta>,
    pub(crate) baseline_only_regions: Vec<YuzuFocusedRegionByteVolatilityDelta>,
    pub(crate) target_only_regions: Vec<YuzuFocusedRegionByteVolatilityDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentCaptureReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) region_limit: usize,
    #[serde(default)]
    pub(crate) experiment_label: Option<String>,
    pub(crate) selected_regions: Vec<YuzuFocusedRegionSelection>,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) report_path: PathBuf,
    pub(crate) result: YuzuFocusedRegionByteTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentSummary {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) source_report_path: PathBuf,
    pub(crate) experiment_label: Option<String>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentComparisonReport {
    pub(crate) baseline_report_path: PathBuf,
    pub(crate) target_report_path: PathBuf,
    pub(crate) baseline_summary: YuzuFocusedRegionByteExperimentSummary,
    pub(crate) target_summary: YuzuFocusedRegionByteExperimentSummary,
    pub(crate) comparison: YuzuFocusedRegionByteSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentInventoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) source_report_path: PathBuf,
    pub(crate) experiment_label: Option<String>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) total_regions: usize,
    pub(crate) changed_regions: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_region_differing_byte_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) labeled_count: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentLabelSummary {
    pub(crate) label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) changed_regions: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_region_differing_byte_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteExperimentInventoryRegion>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentLabelInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) unlabeled_experiment_count: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteExperimentLabelSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteExperimentLabelComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) baseline_summary: YuzuFocusedRegionByteExperimentLabelSummary,
    pub(crate) target_summary: YuzuFocusedRegionByteExperimentLabelSummary,
    pub(crate) comparison: YuzuFocusedRegionByteSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeRecommendation {
    pub(crate) reason: String,
    pub(crate) offset_source: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) baseline_changed_transition_count: usize,
    pub(crate) target_changed_transition_count: usize,
    pub(crate) baseline_total_differing_byte_count: usize,
    pub(crate) target_total_differing_byte_count: usize,
    pub(crate) changed_offset_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeRecommendationReport {
    pub(crate) report_path: PathBuf,
    pub(crate) source_report_path: PathBuf,
    pub(crate) experiment_label: Option<String>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) recommendations: Vec<YuzuFocusedRegionByteProbeRecommendation>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteLabelProbeRecommendationReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) baseline_experiment_count: usize,
    pub(crate) target_experiment_count: usize,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) recommendations: Vec<YuzuFocusedRegionByteProbeRecommendation>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeScalarView {
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) byte_len: usize,
    #[serde(default)]
    pub(crate) bytes: Vec<u8>,
    pub(crate) preview_hex: String,
    pub(crate) u8_value: Option<u8>,
    pub(crate) u16_le: Option<u16>,
    pub(crate) u32_le: Option<u32>,
    pub(crate) u64_le: Option<u64>,
    pub(crate) i32_le: Option<i32>,
    pub(crate) i64_le: Option<i64>,
    pub(crate) f32_le: Option<f32>,
    pub(crate) f64_le: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeOffsetLiveValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) changed_transition_count: usize,
    pub(crate) observed_values_hex: Vec<String>,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveRegionSnapshot {
    pub(crate) reason: String,
    pub(crate) offset_source: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) baseline_changed_transition_count: usize,
    pub(crate) target_changed_transition_count: usize,
    pub(crate) baseline_total_differing_byte_count: usize,
    pub(crate) target_total_differing_byte_count: usize,
    pub(crate) changed_offset_count: usize,
    pub(crate) offsets: Vec<YuzuFocusedRegionByteProbeOffsetLiveValue>,
}

fn default_probe_live_snapshot_source_kind() -> String {
    "experiment".to_string()
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveSnapshotReport {
    #[serde(default = "default_probe_live_snapshot_source_kind")]
    pub(crate) recommendation_source_kind: String,
    #[serde(default)]
    pub(crate) report_path: Option<PathBuf>,
    #[serde(default)]
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) experiment_label: Option<String>,
    #[serde(default)]
    pub(crate) root_directory: Option<PathBuf>,
    #[serde(default)]
    pub(crate) baseline_label: Option<String>,
    #[serde(default)]
    pub(crate) target_label: Option<String>,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeOffsetLiveDiff {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_changed_transition_count: Option<usize>,
    pub(crate) right_changed_transition_count: Option<usize>,
    pub(crate) left_observed_values_hex: Vec<String>,
    pub(crate) right_observed_values_hex: Vec<String>,
    pub(crate) left_preview_hex: Option<String>,
    pub(crate) right_preview_hex: Option<String>,
    pub(crate) differing_byte_count: usize,
    pub(crate) first_diff_byte_index: Option<usize>,
    pub(crate) first_diff_byte_index_hex: Option<String>,
    pub(crate) first_diff_address: Option<u64>,
    pub(crate) first_diff_address_hex: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveRegionDiff {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) protection: Option<String>,
    pub(crate) kind: Option<String>,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) compared_offset_count: usize,
    pub(crate) differing_offset_count: usize,
    pub(crate) offset_diffs: Vec<YuzuFocusedRegionByteProbeOffsetLiveDiff>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveComparisonReport {
    pub(crate) left_path: PathBuf,
    pub(crate) right_path: PathBuf,
    pub(crate) left_recommendation_source_kind: String,
    pub(crate) right_recommendation_source_kind: String,
    pub(crate) left_experiment_label: Option<String>,
    pub(crate) right_experiment_label: Option<String>,
    pub(crate) left_baseline_label: Option<String>,
    pub(crate) left_target_label: Option<String>,
    pub(crate) right_baseline_label: Option<String>,
    pub(crate) right_target_label: Option<String>,
    pub(crate) left_captured_at_unix_ms: u64,
    pub(crate) right_captured_at_unix_ms: u64,
    pub(crate) left_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) right_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) compared_region_count: usize,
    pub(crate) differing_region_count: usize,
    pub(crate) region_diffs: Vec<YuzuFocusedRegionByteProbeLiveRegionDiff>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveCaptureSummary {
    pub(crate) recommendation_source_kind: String,
    pub(crate) report_path: Option<PathBuf>,
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) experiment_label: Option<String>,
    pub(crate) root_directory: Option<PathBuf>,
    pub(crate) baseline_label: Option<String>,
    pub(crate) target_label: Option<String>,
    pub(crate) output_path: PathBuf,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) region_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveTransitionReport {
    pub(crate) baseline: YuzuFocusedRegionByteProbeLiveCaptureSummary,
    pub(crate) target: YuzuFocusedRegionByteProbeLiveCaptureSummary,
    pub(crate) pause_ms: u64,
    pub(crate) comparison: YuzuFocusedRegionByteProbeLiveComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentStatus {
    pub(crate) phase: String,
    #[serde(default)]
    pub(crate) phase_instruction: Option<String>,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) report_path: PathBuf,
    pub(crate) last_updated_unix_ms: u64,
    #[serde(default)]
    pub(crate) baseline_label: Option<String>,
    #[serde(default)]
    pub(crate) target_label: Option<String>,
    pub(crate) baseline_region_count: usize,
    pub(crate) target_region_count: usize,
    #[serde(default)]
    pub(crate) pause_ms: u64,
    #[serde(default)]
    pub(crate) pause_started_at_unix_ms: Option<u64>,
    #[serde(default)]
    pub(crate) target_capture_due_at_unix_ms: Option<u64>,
    #[serde(default)]
    pub(crate) pause_remaining_ms: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentCaptureReport {
    pub(crate) recommendation_source_kind: String,
    pub(crate) report_path: Option<PathBuf>,
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) experiment_label: Option<String>,
    pub(crate) root_directory: Option<PathBuf>,
    pub(crate) baseline_label: Option<String>,
    pub(crate) target_label: Option<String>,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) result: YuzuFocusedRegionByteProbeLiveTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeLiveExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) recommendation_source_kind: String,
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) experiment_label: Option<String>,
    pub(crate) root_directory: Option<PathBuf>,
    pub(crate) baseline_label: Option<String>,
    pub(crate) target_label: Option<String>,
    pub(crate) baseline_output_path: PathBuf,
    pub(crate) target_output_path: PathBuf,
    pub(crate) earliest_captured_at_unix_ms: u64,
    pub(crate) latest_captured_at_unix_ms: u64,
    pub(crate) total_regions: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) labeled_pair_count: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteProbeLiveExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary {
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) earliest_captured_at_unix_ms: u64,
    pub(crate) latest_captured_at_unix_ms: u64,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) unlabeled_experiment_count: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteProbeLiveExperimentLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveWatchlistReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeLiveExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveSeriesRegionVolatility {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeLiveSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteProbeLiveSeriesRegionVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuFocusedRegionByteProbeLiveSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateSignalScore {
    pub(crate) historical_presence_ratio: f64,
    pub(crate) live_change_ratio: f64,
    pub(crate) historical_intensity: f64,
    pub(crate) live_intensity: f64,
    pub(crate) combined: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classification: String,
    pub(crate) historical_differing_experiment_count: usize,
    pub(crate) historical_total_differing_byte_count: usize,
    pub(crate) historical_max_differing_byte_count: usize,
    pub(crate) live_changed_transition_count: usize,
    pub(crate) live_total_differing_byte_count: usize,
    pub(crate) live_max_differing_byte_count: usize,
    pub(crate) score: YuzuFocusedRegionByteProbeStateSignalScore,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classification: String,
    pub(crate) historical_differing_experiment_count: usize,
    pub(crate) historical_total_differing_offset_count: usize,
    pub(crate) historical_total_differing_byte_count: usize,
    pub(crate) live_snapshot_presence_count: usize,
    pub(crate) live_transition_count: usize,
    pub(crate) live_changed_transition_count: usize,
    pub(crate) live_total_differing_offset_count: usize,
    pub(crate) live_total_differing_byte_count: usize,
    pub(crate) score: YuzuFocusedRegionByteProbeStateSignalScore,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) series_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) series_snapshot_count: usize,
    pub(crate) series_transition_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) candidate_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentStatus {
    pub(crate) phase: String,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) series_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) report_path: PathBuf,
    pub(crate) last_updated_unix_ms: u64,
    pub(crate) snapshot_count: usize,
    pub(crate) candidate_region_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) series_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) series: YuzuFocusedRegionByteProbeLiveWatchlistSeriesCaptureReport,
    pub(crate) result: YuzuFocusedRegionByteProbeStateCandidateReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) total_combined_score: f64,
    pub(crate) max_combined_score: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) total_combined_score: f64,
    pub(crate) max_combined_score: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) series_directory: PathBuf,
    pub(crate) series_snapshot_count: usize,
    pub(crate) series_transition_count: usize,
    pub(crate) candidate_region_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) total_series_snapshot_count: usize,
    pub(crate) total_series_transition_count: usize,
    pub(crate) candidate_region_count: usize,
    pub(crate) top_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) left_occurrence_count: usize,
    pub(crate) right_occurrence_count: usize,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) left_total_combined_score: f64,
    pub(crate) right_total_combined_score: f64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) left_max_combined_score: f64,
    pub(crate) right_max_combined_score: f64,
    pub(crate) max_combined_score_delta: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) left_occurrence_count: usize,
    pub(crate) right_occurrence_count: usize,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) left_total_combined_score: f64,
    pub(crate) right_total_combined_score: f64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) left_max_combined_score: f64,
    pub(crate) right_max_combined_score: f64,
    pub(crate) max_combined_score_delta: f64,
    pub(crate) offset_deltas: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) strengthened_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>,
    pub(crate) weakened_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>,
    pub(crate) changed_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>,
    pub(crate) left_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>,
    pub(crate) right_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) max_combined_score_delta: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorRegion {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) max_combined_score_delta: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) training_occurrence_count: usize,
    pub(crate) match_occurrence_count: usize,
    pub(crate) training_max_combined_score: f64,
    pub(crate) match_max_combined_score: f64,
    pub(crate) model_score: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelRegion {
    pub(crate) role: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) training_present: bool,
    pub(crate) match_present: bool,
    pub(crate) training_occurrence_count: usize,
    pub(crate) match_occurrence_count: usize,
    pub(crate) training_max_combined_score: f64,
    pub(crate) match_max_combined_score: f64,
    pub(crate) model_score: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateModelOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) shared_gameplay_regions: Vec<YuzuFocusedRegionByteProbeStateModelRegion>,
    pub(crate) training_bias_regions: Vec<YuzuFocusedRegionByteProbeStateModelRegion>,
    pub(crate) match_bias_regions: Vec<YuzuFocusedRegionByteProbeStateModelRegion>,
    pub(crate) integration_watchlist: Vec<YuzuFocusedRegionByteProbeStateModelRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) training_occurrence_count: usize,
    pub(crate) match_occurrence_count: usize,
    pub(crate) training_max_combined_score: f64,
    pub(crate) match_max_combined_score: f64,
    pub(crate) model_score: f64,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelLiveRegionSnapshot {
    pub(crate) role: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) training_present: bool,
    pub(crate) match_present: bool,
    pub(crate) training_occurrence_count: usize,
    pub(crate) match_occurrence_count: usize,
    pub(crate) training_max_combined_score: f64,
    pub(crate) match_max_combined_score: f64,
    pub(crate) model_score: f64,
    pub(crate) offsets: Vec<YuzuFocusedRegionByteProbeStateModelLiveOffsetValue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelLiveSnapshotReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateModelLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelSeriesRegionVolatility {
    pub(crate) role: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateModelSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteProbeStateModelSeriesRegionVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelSeriesCaptureReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuFocusedRegionByteProbeStateModelSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelDecisionOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) model_score: f64,
    pub(crate) live_changed_transition_count: Option<usize>,
    pub(crate) live_total_differing_byte_count: Option<usize>,
    pub(crate) live_max_differing_byte_count: Option<usize>,
    pub(crate) decision: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelDecisionRegion {
    pub(crate) role: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) training_present: bool,
    pub(crate) match_present: bool,
    pub(crate) training_occurrence_count: usize,
    pub(crate) match_occurrence_count: usize,
    pub(crate) training_max_combined_score: f64,
    pub(crate) match_max_combined_score: f64,
    pub(crate) model_score: f64,
    pub(crate) live_snapshot_presence_count: Option<usize>,
    pub(crate) live_transition_count: Option<usize>,
    pub(crate) live_changed_transition_count: Option<usize>,
    pub(crate) live_total_differing_offset_count: Option<usize>,
    pub(crate) live_total_differing_byte_count: Option<usize>,
    pub(crate) live_max_offset_differing_byte_count: Option<usize>,
    pub(crate) decision: String,
    pub(crate) reason: String,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateModelDecisionOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelNextAction {
    pub(crate) action: String,
    pub(crate) rationale: String,
    pub(crate) suggested_target_label: Option<String>,
    pub(crate) required_game_state: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateModelDecisionReport {
    pub(crate) source_report_path: PathBuf,
    pub(crate) source_series_directory: Option<PathBuf>,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) training_label: String,
    pub(crate) match_label: String,
    pub(crate) shared_gameplay_region_count: usize,
    pub(crate) training_bias_region_count: usize,
    pub(crate) match_bias_region_count: usize,
    pub(crate) integration_ready_regions: Vec<YuzuFocusedRegionByteProbeStateModelDecisionRegion>,
    pub(crate) live_watch_regions: Vec<YuzuFocusedRegionByteProbeStateModelDecisionRegion>,
    pub(crate) capture_gap_regions: Vec<YuzuFocusedRegionByteProbeStateModelDecisionRegion>,
    pub(crate) next_action: YuzuFocusedRegionByteProbeStateModelNextAction,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) max_combined_score_delta: f64,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveRegionSnapshot {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) occurrence_count_delta: i64,
    pub(crate) total_combined_score_delta: f64,
    pub(crate) max_combined_score_delta: f64,
    pub(crate) offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveOffsetValue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionVolatility {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: f64,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) left_snapshot_presence_count: usize,
    pub(crate) right_snapshot_presence_count: usize,
    pub(crate) left_transition_count: usize,
    pub(crate) right_transition_count: usize,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) offset_deltas: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesComparisonReport {
    pub(crate) left_directory: PathBuf,
    pub(crate) right_directory: PathBuf,
    pub(crate) left_snapshot_count: usize,
    pub(crate) right_snapshot_count: usize,
    pub(crate) increased_volatility_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta>,
    pub(crate) decreased_volatility_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta>,
    pub(crate) changed_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta>,
    pub(crate) left_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta>,
    pub(crate) right_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorSeriesRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentStatus {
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
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorTransitionReport {
    pub(crate) baseline: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) target: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) result: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryRegion {
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_discriminator_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary {
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_discriminator_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) max_differing_byte_count_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_comparison_categories: Vec<String>,
    pub(crate) left_comparison_categories: Vec<String>,
    pub(crate) right_comparison_categories: Vec<String>,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) offset_deltas:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) strengthened_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) weakened_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) changed_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) left_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) right_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_differing_byte_count_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorRegion {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) top_offsets:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_differing_byte_count_delta: i64,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveRegionSnapshot {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) offsets:
        Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveOffsetValue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveRegionSnapshot,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) score: i64,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionVolatility {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetVolatility,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionVolatility,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) left_snapshot_presence_count: usize,
    pub(crate) right_snapshot_presence_count: usize,
    pub(crate) left_transition_count: usize,
    pub(crate) right_transition_count: usize,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) offset_deltas:
        Vec<YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesComparisonReport {
    pub(crate) left_directory: PathBuf,
    pub(crate) right_directory: PathBuf,
    pub(crate) left_snapshot_count: usize,
    pub(crate) right_snapshot_count: usize,
    pub(crate) increased_volatility_regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
    >,
    pub(crate) decreased_volatility_regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
    >,
    pub(crate) changed_regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
    >,
    pub(crate) left_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
    >,
    pub(crate) right_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorSeriesRegionDelta,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus {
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
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorTransitionReport {
    pub(crate) baseline:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) target:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) result:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) classifications: Vec<String>,
    pub(crate) comparison_categories: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_discriminator_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_discriminator_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) max_differing_byte_count_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_comparison_category: Option<String>,
    pub(crate) right_comparison_category: Option<String>,
    pub(crate) common_classifications: Vec<String>,
    pub(crate) left_classifications: Vec<String>,
    pub(crate) right_classifications: Vec<String>,
    pub(crate) common_comparison_categories: Vec<String>,
    pub(crate) left_comparison_categories: Vec<String>,
    pub(crate) right_comparison_categories: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) offset_deltas: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) strengthened_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) weakened_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) changed_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) left_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta>,
    pub(crate) right_only_regions: Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions: Vec<
        YuzuFocusedRegionByteProbeStateCandidateDiscriminatorExperimentDiscriminatorLiveRegionSnapshot,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary:
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveScalarInterpretation {
    pub(crate) kind: String,
    pub(crate) sample_count: usize,
    pub(crate) distinct_value_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) monotonic_non_decreasing: bool,
    pub(crate) min_value_text: String,
    pub(crate) max_value_text: String,
    pub(crate) score: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveScalarOffsetAnalysis {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) sample_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
    pub(crate) top_interpretations: Vec<YuzuFocusedRegionByteProbeLiveScalarInterpretation>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveScalarRegionAnalysis {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) offset_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeLiveScalarOffsetAnalysis>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeLiveScalarSeriesAnalysis {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeLiveScalarRegionAnalysis>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classification: String,
    pub(crate) scalar_kind: Option<String>,
    pub(crate) field_kind: String,
    pub(crate) confidence: f64,
    pub(crate) candidate_score: f64,
    pub(crate) scalar_score: Option<f64>,
    pub(crate) sample_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classification: String,
    pub(crate) confidence: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisReport {
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) series_directory: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) total_confidence: f64,
    pub(crate) max_confidence: f64,
    pub(crate) total_candidate_score: f64,
    pub(crate) max_candidate_score: f64,
    pub(crate) total_scalar_score: f64,
    pub(crate) max_scalar_score: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) total_confidence: f64,
    pub(crate) max_confidence: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) series_directory: PathBuf,
    pub(crate) series_snapshot_count: usize,
    pub(crate) series_transition_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) hypothesis_region_count: usize,
    pub(crate) top_hypothesis_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary {
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) total_series_snapshot_count: usize,
    pub(crate) total_series_transition_count: usize,
    pub(crate) hypothesis_region_count: usize,
    pub(crate) top_hypothesis_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_state_classifications: Vec<String>,
    pub(crate) right_state_classifications: Vec<String>,
    pub(crate) common_state_classifications: Vec<String>,
    pub(crate) left_scalar_kinds: Vec<String>,
    pub(crate) right_scalar_kinds: Vec<String>,
    pub(crate) common_scalar_kinds: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_occurrence_count: usize,
    pub(crate) right_occurrence_count: usize,
    pub(crate) left_max_confidence: f64,
    pub(crate) right_max_confidence: f64,
    pub(crate) confidence_delta: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_region_classifications: Vec<String>,
    pub(crate) right_region_classifications: Vec<String>,
    pub(crate) common_region_classifications: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_occurrence_count: usize,
    pub(crate) right_occurrence_count: usize,
    pub(crate) left_max_confidence: f64,
    pub(crate) right_max_confidence: f64,
    pub(crate) confidence_delta: f64,
    pub(crate) offset_deltas: Vec<YuzuFocusedRegionByteProbeStateHypothesisOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateHypothesisLabelPairSummary,
    pub(crate) strengthened_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>,
    pub(crate) weakened_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>,
    pub(crate) changed_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>,
    pub(crate) left_only_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>,
    pub(crate) right_only_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisWatchOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) max_confidence: f64,
    pub(crate) max_candidate_score: f64,
    pub(crate) max_scalar_score: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisWatchRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) max_confidence: f64,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisWatchOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisWatchlistReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisWatchRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) max_confidence: f64,
    pub(crate) max_candidate_score: f64,
    pub(crate) max_scalar_score: f64,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveRegionSnapshot {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) occurrence_count: usize,
    pub(crate) max_confidence: f64,
    pub(crate) offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveOffsetValue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionVolatility {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveWatchlistSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary: YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) left_snapshot_presence_count: usize,
    pub(crate) right_snapshot_presence_count: usize,
    pub(crate) left_transition_count: usize,
    pub(crate) right_transition_count: usize,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) offset_deltas: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesComparisonReport {
    pub(crate) left_directory: PathBuf,
    pub(crate) right_directory: PathBuf,
    pub(crate) left_snapshot_count: usize,
    pub(crate) right_snapshot_count: usize,
    pub(crate) increased_volatility_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta>,
    pub(crate) decreased_volatility_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta>,
    pub(crate) changed_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta>,
    pub(crate) left_only_regions: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta>,
    pub(crate) right_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentStatus {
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
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveTransitionReport {
    pub(crate) baseline: YuzuFocusedRegionByteProbeStateHypothesisLiveWatchlistSeriesCaptureReport,
    pub(crate) target: YuzuFocusedRegionByteProbeStateHypothesisLiveWatchlistSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison: YuzuFocusedRegionByteProbeStateHypothesisLiveSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) result: YuzuFocusedRegionByteProbeStateHypothesisLiveTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryRegion {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_interpretations_per_offset: usize,
    pub(crate) top_hypothesis_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairSummary {
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_hypothesis_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentInventoryRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups: Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairSummary>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_state_classifications: Vec<String>,
    pub(crate) left_state_classifications: Vec<String>,
    pub(crate) right_state_classifications: Vec<String>,
    pub(crate) common_scalar_kinds: Vec<String>,
    pub(crate) left_scalar_kinds: Vec<String>,
    pub(crate) right_scalar_kinds: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) max_differing_byte_count_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_region_classifications: Vec<String>,
    pub(crate) left_region_classifications: Vec<String>,
    pub(crate) right_region_classifications: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) common_categories: Vec<String>,
    pub(crate) left_categories: Vec<String>,
    pub(crate) right_categories: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) offset_deltas:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) left_summary: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairSummary,
    pub(crate) right_summary: YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentLabelPairSummary,
    pub(crate) strengthened_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta>,
    pub(crate) weakened_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta>,
    pub(crate) changed_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta>,
    pub(crate) left_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta>,
    pub(crate) right_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_differing_byte_count_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorRegion {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) top_offsets:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveOffsetValue {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_differing_byte_count_delta: i64,
    pub(crate) live: YuzuFocusedRegionByteProbeScalarView,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveRegionSnapshot {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) offsets:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveOffsetValue>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) score: i64,
    pub(crate) changed_transition_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) snapshot_presence_count: usize,
    pub(crate) transition_count: usize,
    pub(crate) changed_transition_count: usize,
    pub(crate) unchanged_transition_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) top_offsets:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary {
    pub(crate) directory: PathBuf,
    pub(crate) snapshot_count: usize,
    pub(crate) earliest_captured_at_unix_ms: Option<u64>,
    pub(crate) latest_captured_at_unix_ms: Option<u64>,
    pub(crate) region_volatility:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionVolatility>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) score: i64,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) observed_preview_hex: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) score: i64,
    pub(crate) left_snapshot_presence_count: usize,
    pub(crate) right_snapshot_presence_count: usize,
    pub(crate) left_transition_count: usize,
    pub(crate) right_transition_count: usize,
    pub(crate) left_changed_transition_count: usize,
    pub(crate) right_changed_transition_count: usize,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) offset_deltas:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesOffsetDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport {
    pub(crate) left_directory: PathBuf,
    pub(crate) right_directory: PathBuf,
    pub(crate) left_snapshot_count: usize,
    pub(crate) right_snapshot_count: usize,
    pub(crate) increased_volatility_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>,
    pub(crate) decreased_volatility_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>,
    pub(crate) changed_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>,
    pub(crate) left_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>,
    pub(crate) right_only_regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesRegionDelta>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentStatus {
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
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorTransitionReport {
    pub(crate) baseline:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport,
    pub(crate) target:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) result:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryOffset {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) state_classifications: Vec<String>,
    pub(crate) scalar_kinds: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_differing_byte_count: usize,
    pub(crate) max_score: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryRegion {
    pub(crate) comparison_category: String,
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) region_classifications: Vec<String>,
    pub(crate) field_kinds: Vec<String>,
    pub(crate) categories: Vec<String>,
    pub(crate) differing_experiment_count: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count: usize,
    pub(crate) max_score: i64,
    pub(crate) top_offsets: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryOffset,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_discriminator_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryRegion,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryEntry>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary {
    pub(crate) left_baseline_label: String,
    pub(crate) left_target_label: String,
    pub(crate) right_baseline_label: String,
    pub(crate) right_target_label: String,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_discriminator_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryRegion,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentOffsetDelta {
    pub(crate) offset: usize,
    pub(crate) offset_hex: String,
    pub(crate) address: u64,
    pub(crate) address_hex: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) common_state_classifications: Vec<String>,
    pub(crate) left_state_classifications: Vec<String>,
    pub(crate) right_state_classifications: Vec<String>,
    pub(crate) common_scalar_kinds: Vec<String>,
    pub(crate) left_scalar_kinds: Vec<String>,
    pub(crate) right_scalar_kinds: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_differing_byte_count: usize,
    pub(crate) right_max_differing_byte_count: usize,
    pub(crate) max_differing_byte_count_delta: i64,
    pub(crate) left_max_score: i64,
    pub(crate) right_max_score: i64,
    pub(crate) max_score_delta: i64,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) signatures: Vec<String>,
    pub(crate) selection_reason: String,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_comparison_category: Option<String>,
    pub(crate) right_comparison_category: Option<String>,
    pub(crate) common_region_classifications: Vec<String>,
    pub(crate) left_region_classifications: Vec<String>,
    pub(crate) right_region_classifications: Vec<String>,
    pub(crate) common_field_kinds: Vec<String>,
    pub(crate) left_field_kinds: Vec<String>,
    pub(crate) right_field_kinds: Vec<String>,
    pub(crate) common_categories: Vec<String>,
    pub(crate) left_categories: Vec<String>,
    pub(crate) right_categories: Vec<String>,
    pub(crate) left_differing_experiment_count: usize,
    pub(crate) right_differing_experiment_count: usize,
    pub(crate) differing_experiment_count_delta: i64,
    pub(crate) left_total_differing_offset_count: usize,
    pub(crate) right_total_differing_offset_count: usize,
    pub(crate) total_differing_offset_count_delta: i64,
    pub(crate) left_total_differing_byte_count: usize,
    pub(crate) right_total_differing_byte_count: usize,
    pub(crate) total_differing_byte_count_delta: i64,
    pub(crate) left_max_offset_differing_byte_count: usize,
    pub(crate) right_max_offset_differing_byte_count: usize,
    pub(crate) max_offset_differing_byte_count_delta: i64,
    pub(crate) left_max_score: i64,
    pub(crate) right_max_score: i64,
    pub(crate) max_score_delta: i64,
    pub(crate) offset_deltas: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentOffsetDelta,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) strengthened_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) weakened_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) changed_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) left_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) right_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorLiveSnapshotReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) captured_at_unix_ms: u64,
    pub(crate) selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorLiveRegionSnapshot>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) directory: PathBuf,
    pub(crate) requested_count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) snapshot_paths: Vec<PathBuf>,
    pub(crate) summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesSummary,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus {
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
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorTransitionReport {
    pub(crate) baseline:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) target:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorSeriesCaptureReport,
    pub(crate) pause_ms: u64,
    pub(crate) comparison:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorSeriesComparisonReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) status_path: PathBuf,
    pub(crate) experiment_report_path: PathBuf,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) result:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorTransitionReport,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) experiment_directory: PathBuf,
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) baseline_directory: PathBuf,
    pub(crate) target_directory: PathBuf,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) top_discriminator_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryRegion,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) entries: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentInventoryEntry,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary {
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairSummary,
    pub(crate) experiment_count: usize,
    pub(crate) report_paths: Vec<PathBuf>,
    pub(crate) baseline_snapshot_count: usize,
    pub(crate) target_snapshot_count: usize,
    pub(crate) differing_regions: usize,
    pub(crate) total_differing_offset_count: usize,
    pub(crate) total_differing_byte_count: usize,
    pub(crate) top_discriminator_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentInventoryRegion,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) group_count: usize,
    pub(crate) groups: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairComparisonReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) strengthened_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) weakened_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) changed_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) left_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
    pub(crate) right_only_regions: Vec<
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentRegionDelta,
    >,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorReport {
    pub(crate) root_directory: PathBuf,
    pub(crate) left_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) right_summary:
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairSummary,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
    pub(crate) regions:
        Vec<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorRegion>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteDiff {
    pub(crate) base_address: u64,
    pub(crate) base_address_hex: String,
    pub(crate) end_address: u64,
    pub(crate) end_address_hex: String,
    pub(crate) region_size: usize,
    pub(crate) left_present: bool,
    pub(crate) right_present: bool,
    pub(crate) left_sha256_hex: Option<String>,
    pub(crate) right_sha256_hex: Option<String>,
    pub(crate) differing_byte_count: usize,
    pub(crate) first_diff_offset: Option<usize>,
    pub(crate) first_diff_offset_hex: Option<String>,
    pub(crate) first_diff_address: Option<u64>,
    pub(crate) first_diff_address_hex: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuFocusedRegionByteComparisonReport {
    pub(crate) left_path: PathBuf,
    pub(crate) right_path: PathBuf,
    pub(crate) left_captured_at_unix_ms: u64,
    pub(crate) right_captured_at_unix_ms: u64,
    pub(crate) left_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) right_selected_process: Option<host::EmulatorProcessInfo>,
    pub(crate) compared_region_count: usize,
    pub(crate) differing_region_count: usize,
    pub(crate) region_diffs: Vec<YuzuFocusedRegionByteDiff>,
}
