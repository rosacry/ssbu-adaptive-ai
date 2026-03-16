use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::YuzuDiscoveryStatusReport;
use crate::host::YuzuSessionSummary;
use crate::util::current_unix_ms;

pub(crate) const DISCOVERY_RUNS_DIR_NAME: &str = "ssbu-discovery-runs";

pub(crate) const DEFAULT_DISCOVERY_REGION_LIMIT: usize = 4;
pub(crate) const DEFAULT_DISCOVERY_CAPTURE_COUNT: usize = 5;
pub(crate) const DEFAULT_DISCOVERY_MEMORY_REFRESH_COUNT: usize = 1;
pub(crate) const DEFAULT_DISCOVERY_INTERVAL_MS: u64 = 250;
pub(crate) const DEFAULT_DISCOVERY_CAPTURE_PAUSE_MS: u64 = 1000;
pub(crate) const DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS: u64 = 15000;
pub(crate) const DEFAULT_DISCOVERY_MATCH_TRANSITION_PAUSE_MS: u64 = 60000;
pub(crate) const DEFAULT_DISCOVERY_TOP_REGIONS: usize = 8;
pub(crate) const DEFAULT_DISCOVERY_TOP_OFFSETS_PER_REGION: usize = 16;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuDiscoveryNextCaptureExecutionReport {
    pub(crate) execution_directory: PathBuf,
    pub(crate) execution_report_path: PathBuf,
    pub(crate) status_before: YuzuDiscoveryStatusReport,
    pub(crate) plan: YuzuDiscoveryNextCapturePlan,
    #[serde(default)]
    pub(crate) result: Option<serde_json::Value>,
    #[serde(default)]
    pub(crate) error: Option<String>,
    #[serde(default)]
    pub(crate) status_after: Option<YuzuDiscoveryStatusReport>,
    #[serde(default)]
    pub(crate) status_after_error: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryNextCapturePlan {
    pub(crate) stage: String,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) rationale: String,
    pub(crate) required_game_state: String,
    pub(crate) operator_steps: Vec<String>,
    pub(crate) report_path: Option<PathBuf>,
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) memory_experiment_root: PathBuf,
    pub(crate) focused_byte_root: PathBuf,
    pub(crate) live_probe_root: PathBuf,
    pub(crate) state_candidate_root: PathBuf,
    pub(crate) region_limit: usize,
    pub(crate) count: usize,
    pub(crate) interval_ms: u64,
    pub(crate) pause_ms: u64,
    pub(crate) top_regions: usize,
    pub(crate) top_offsets_per_region: usize,
}

pub(crate) fn build_yuzu_discovery_next_capture_plan(
    status: &YuzuDiscoveryStatusReport,
) -> Result<YuzuDiscoveryNextCapturePlan, String> {
    let recommendation = status
        .next_capture
        .as_ref()
        .ok_or_else(|| "no next discovery capture is currently recommended".to_string())?;

    Ok(YuzuDiscoveryNextCapturePlan {
        stage: recommendation.stage.clone(),
        baseline_label: recommendation.baseline_label.clone(),
        target_label: recommendation.target_label.clone(),
        rationale: recommendation.rationale.clone(),
        required_game_state: recommendation.required_game_state.clone(),
        operator_steps: recommendation.operator_steps.clone(),
        report_path: recommendation.report_path.clone(),
        source_report_path: recommendation.source_report_path.clone(),
        memory_experiment_root: recommendation.memory_experiment_root.clone(),
        focused_byte_root: recommendation.focused_byte_root.clone(),
        live_probe_root: recommendation.live_probe_root.clone(),
        state_candidate_root: recommendation.state_candidate_root.clone(),
        region_limit: DEFAULT_DISCOVERY_REGION_LIMIT,
        count: default_discovery_capture_count(&recommendation.stage),
        interval_ms: DEFAULT_DISCOVERY_INTERVAL_MS,
        pause_ms: default_discovery_pause_ms(
            &recommendation.stage,
            &recommendation.target_label,
            recommendation.source_report_path.is_some(),
        ),
        top_regions: DEFAULT_DISCOVERY_TOP_REGIONS,
        top_offsets_per_region: DEFAULT_DISCOVERY_TOP_OFFSETS_PER_REGION,
    })
}

fn default_discovery_capture_count(stage: &str) -> usize {
    match stage {
        "memory_transition_capture" => DEFAULT_DISCOVERY_MEMORY_REFRESH_COUNT,
        _ => DEFAULT_DISCOVERY_CAPTURE_COUNT,
    }
}

fn default_discovery_pause_ms(
    stage: &str,
    target_label: &str,
    has_source_report_path: bool,
) -> u64 {
    match stage {
        "memory_transition_capture" if has_source_report_path => 0,
        "live_probe_capture" | "memory_transition_capture" if target_label == "match_live" => {
            DEFAULT_DISCOVERY_MATCH_TRANSITION_PAUSE_MS
        }
        "live_probe_capture" | "memory_transition_capture" => DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS,
        _ => DEFAULT_DISCOVERY_CAPTURE_PAUSE_MS,
    }
}

pub(crate) fn yuzu_discovery_stage_requires_live_session(stage: &str) -> bool {
    !matches!(stage, "focused_byte_label_assignment")
}

pub(crate) fn validate_yuzu_discovery_next_capture_plan(
    plan: &YuzuDiscoveryNextCapturePlan,
    session: &YuzuSessionSummary,
) -> Result<(), String> {
    if !yuzu_discovery_stage_requires_live_session(&plan.stage) {
        return Ok(());
    }

    if session.selected_process.is_some() {
        return Ok(());
    }

    Err(format!(
        "cannot execute discovery stage '{}' because no live Yuzu session is attachable; required game state: {}",
        plan.stage, plan.required_game_state
    ))
}

pub(crate) fn build_yuzu_discovery_next_capture_execution_paths(
    temp_root: &PathBuf,
) -> Result<(PathBuf, PathBuf), String> {
    let execution_directory = temp_root
        .join(DISCOVERY_RUNS_DIR_NAME)
        .join(format!("run-{}", current_unix_ms()?));
    let execution_report_path = execution_directory.join("report.json");
    Ok((execution_directory, execution_report_path))
}

pub(crate) fn write_yuzu_discovery_next_capture_execution_report(
    output_path: &PathBuf,
    report: &YuzuDiscoveryNextCaptureExecutionReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize discovery next-step execution report: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create discovery next-step report directory {}: {error}",
                parent.display()
            )
        })?;
    }
    std::fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write discovery next-step execution report {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}
