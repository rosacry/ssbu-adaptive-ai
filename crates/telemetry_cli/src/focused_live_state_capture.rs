use std::{fs, path::PathBuf};

use super::live_series::capture_yuzu_focused_region_byte_probe_live_watchlist_series;
use super::live_state::recommend_yuzu_focused_region_byte_probe_state_candidates;
use super::types::*;
use crate::util::current_unix_ms;

fn build_state_candidate_experiment_paths(
    output_root: &PathBuf,
) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf), String> {
    let experiment_directory = output_root.join(format!("experiment-{}", current_unix_ms()?));
    let series_directory = experiment_directory.join("series");
    let status_path = experiment_directory.join("status.json");
    let report_path = experiment_directory.join("report.json");
    Ok((experiment_directory, series_directory, status_path, report_path))
}

fn write_yuzu_focused_region_byte_probe_state_candidate_experiment_status(
    status: &YuzuFocusedRegionByteProbeStateCandidateExperimentStatus,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(status).map_err(|error| {
        format!("failed to serialize focused region byte probe state candidate status: {error}")
    })?;
    if let Some(parent) = status.status_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state candidate directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(&status.status_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state candidate status {}: {error}",
            status.status_path.display()
        )
    })?;
    Ok(())
}

fn write_yuzu_focused_region_byte_probe_state_candidate_experiment_report(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize focused region byte probe state candidate report: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state candidate report directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state candidate report {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}

pub(crate) fn read_yuzu_focused_region_byte_probe_state_candidate_experiment_report(
    report_path: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport, String> {
    let bytes = fs::read(report_path).map_err(|error| {
        format!(
            "failed to read focused region byte probe state candidate report {}: {error}",
            report_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse focused region byte probe state candidate report {}: {error}",
            report_path.display()
        )
    })
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_state_candidate_experiment(
    summary: &YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    watchlist: &YuzuFocusedRegionByteProbeLiveWatchlistReport,
    output_root: &PathBuf,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport, String> {
    let (experiment_directory, series_directory, status_path, report_path) =
        build_state_candidate_experiment_paths(output_root)?;
    let mut status = YuzuFocusedRegionByteProbeStateCandidateExperimentStatus {
        phase: "capturing_series".to_string(),
        experiment_directory: experiment_directory.clone(),
        series_directory: series_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: current_unix_ms()?,
        snapshot_count: 0,
        candidate_region_count: 0,
    };
    write_yuzu_focused_region_byte_probe_state_candidate_experiment_status(&status)?;

    let series = capture_yuzu_focused_region_byte_probe_live_watchlist_series(
        watchlist,
        &series_directory,
        count,
        interval_ms,
        mod_name,
    )?;

    status.phase = "scoring_candidates".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.snapshot_count = series.summary.snapshot_count;
    write_yuzu_focused_region_byte_probe_state_candidate_experiment_status(&status)?;

    let result = recommend_yuzu_focused_region_byte_probe_state_candidates(
        summary,
        &series.summary,
        &watchlist.baseline_label,
        &watchlist.target_label,
        watchlist.top_regions,
        watchlist.top_offsets_per_region,
    )?;

    let report = YuzuFocusedRegionByteProbeStateCandidateExperimentCaptureReport {
        root_directory: summary.root_directory.clone(),
        baseline_label: watchlist.baseline_label.clone(),
        target_label: watchlist.target_label.clone(),
        experiment_directory,
        series_directory,
        status_path,
        experiment_report_path: report_path.clone(),
        series,
        result,
    };
    write_yuzu_focused_region_byte_probe_state_candidate_experiment_report(&report_path, &report)?;

    status.phase = "complete".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.candidate_region_count = report.result.candidate_regions.len();
    write_yuzu_focused_region_byte_probe_state_candidate_experiment_status(&status)?;

    Ok(report)
}
