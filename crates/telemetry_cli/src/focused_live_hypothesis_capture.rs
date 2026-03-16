use std::{fs, path::PathBuf, thread};

use super::live_hypothesis_series::capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_series;
use super::live_hypothesis_series_compare::compare_yuzu_focused_region_byte_probe_state_hypothesis_live_series;
use super::live_hypothesis_watch::recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist;
use super::types::*;
use crate::util::current_unix_ms;
use crate::yuzu_memory::build_yuzu_memory_experiment_paths;

fn write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_status(
    status: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentStatus,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(status).map_err(|error| {
        format!("failed to serialize focused region byte probe state hypothesis experiment status: {error}")
    })?;
    if let Some(parent) = status.status_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state hypothesis experiment directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(&status.status_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state hypothesis experiment status {}: {error}",
            status.status_path.display()
        )
    })?;
    Ok(())
}

fn write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_report(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize focused region byte probe state hypothesis experiment report: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state hypothesis experiment report directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state hypothesis experiment report {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment(
    summary: &YuzuFocusedRegionByteProbeStateHypothesisLabelPairInventorySummary,
    baseline_label: &str,
    target_label: &str,
    output_root: &PathBuf,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    top_regions: usize,
    top_offsets_per_region: usize,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport, String> {
    let watchlist = recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
        summary,
        baseline_label,
        target_label,
        top_regions,
        top_offsets_per_region,
    )?;

    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(output_root)?;
    let mut status = YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentStatus {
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
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_status(&status)?;

    let baseline = capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_series(
        &watchlist,
        &baseline_directory,
        count,
        interval_ms,
        mod_name,
    )?;

    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_status(&status)?;

    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }

    let target = capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_series(
        &watchlist,
        &target_directory,
        count,
        interval_ms,
        mod_name,
    )?;

    let comparison = compare_yuzu_focused_region_byte_probe_state_hypothesis_live_series(
        &baseline.summary,
        &target.summary,
    );
    let report = YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentCaptureReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.to_string(),
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        experiment_report_path: report_path.clone(),
        top_regions: summary.top_regions,
        top_offsets_per_region: summary.top_offsets_per_region,
        top_interpretations_per_offset: summary.top_interpretations_per_offset,
        result: YuzuFocusedRegionByteProbeStateHypothesisLiveTransitionReport {
            baseline,
            target,
            pause_ms,
            comparison,
        },
    };
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_report(
        &report_path,
        &report,
    )?;

    status.phase = "complete".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.target_snapshot_count = report.result.target.summary.snapshot_count;
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_status(&status)?;

    Ok(report)
}
