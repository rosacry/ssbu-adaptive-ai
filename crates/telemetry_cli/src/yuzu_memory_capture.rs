use std::{fs, path::PathBuf, thread};

use super::analysis::{compare_yuzu_memory_snapshot_summaries, summarize_yuzu_memory_snapshots};
use super::scan::build_yuzu_memory_scan_report;
use super::types::*;
use crate::util::{current_unix_ms, prepare_json_capture_directory};

pub(crate) fn capture_yuzu_memory_series(
    output_directory: &PathBuf,
    count: usize,
    interval_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuMemorySeriesCaptureReport, String> {
    prepare_json_capture_directory(output_directory, "snapshot series")?;

    let mut snapshot_paths = Vec::with_capacity(count);
    for index in 0..count {
        let report = build_yuzu_memory_scan_report(mod_name)?;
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

pub(crate) fn capture_yuzu_memory_transition(
    baseline_directory: &PathBuf,
    target_directory: &PathBuf,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuMemoryTransitionCaptureReport, String> {
    let baseline = capture_yuzu_memory_series(baseline_directory, count, interval_ms, mod_name)?;
    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }
    let target = capture_yuzu_memory_series(target_directory, count, interval_ms, mod_name)?;
    let comparison = compare_yuzu_memory_snapshot_summaries(&baseline.summary, &target.summary);

    Ok(YuzuMemoryTransitionCaptureReport {
        baseline,
        target,
        pause_ms,
        comparison,
    })
}

pub(crate) fn build_yuzu_memory_experiment_paths(
    output_root: &PathBuf,
) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf, PathBuf), String> {
    let experiment_directory = output_root.join(format!("experiment-{}", current_unix_ms()?));
    let baseline_directory = experiment_directory.join("baseline");
    let target_directory = experiment_directory.join("target");
    let status_path = experiment_directory.join("status.json");
    let report_path = experiment_directory.join("report.json");
    Ok((
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        report_path,
    ))
}

pub(crate) fn write_yuzu_transition_report(
    report_path: &PathBuf,
    report: &YuzuMemoryTransitionCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize yuzu transition report: {error}"))?;
    if let Some(parent) = report_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create experiment directory: {error}"))?;
    }
    fs::write(report_path, bytes)
        .map_err(|error| format!("failed to write yuzu transition report: {error}"))?;
    Ok(())
}

pub(crate) fn write_yuzu_experiment_status(
    status: &YuzuMemoryExperimentStatus,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(status)
        .map_err(|error| format!("failed to serialize yuzu experiment status: {error}"))?;
    if let Some(parent) = status.status_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create experiment directory: {error}"))?;
    }
    fs::write(&status.status_path, bytes)
        .map_err(|error| format!("failed to write yuzu experiment status: {error}"))?;
    Ok(())
}

pub(crate) fn capture_yuzu_memory_experiment(
    output_root: &PathBuf,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuMemoryExperimentCaptureReport, String> {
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

    let baseline = capture_yuzu_memory_series(&baseline_directory, count, interval_ms, mod_name)?;
    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_experiment_status(&status)?;

    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }

    let target = capture_yuzu_memory_series(&target_directory, count, interval_ms, mod_name)?;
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

pub(crate) fn load_yuzu_memory_scan_reports(
    snapshot_paths: &[PathBuf],
) -> Result<Vec<YuzuMemoryScanReport>, String> {
    snapshot_paths
        .iter()
        .map(|path| {
            let bytes = fs::read(path)
                .map_err(|error| format!("failed to read snapshot {}: {error}", path.display()))?;
            serde_json::from_slice(&bytes)
                .map_err(|error| format!("failed to parse snapshot {}: {error}", path.display()))
        })
        .collect()
}

pub(crate) fn write_yuzu_memory_snapshot(
    output_path: &PathBuf,
    report: &YuzuMemoryScanReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report)
        .map_err(|error| format!("failed to serialize yuzu memory scan: {error}"))?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create output directory: {error}"))?;
    }
    fs::write(output_path, bytes)
        .map_err(|error| format!("failed to write yuzu memory snapshot: {error}"))?;
    Ok(())
}

pub(crate) fn snapshot_file_name(index: usize, report: &YuzuMemoryScanReport) -> String {
    format!("scan-{index:04}-{}.json", report.captured_at_unix_ms)
}

pub(crate) fn load_yuzu_memory_snapshot_directory(
    directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuMemoryScanReport)>, String> {
    let mut snapshot_paths = fs::read_dir(directory)
        .map_err(|error| format!("failed to read snapshot directory {}: {error}", directory.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("failed to enumerate snapshot directory {}: {error}", directory.display()))?;
    snapshot_paths.retain(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"));
    snapshot_paths.sort();

    snapshot_paths
        .into_iter()
        .map(|path| {
            let bytes =
                fs::read(&path).map_err(|error| format!("failed to read snapshot {}: {error}", path.display()))?;
            let report: YuzuMemoryScanReport = serde_json::from_slice(&bytes)
                .map_err(|error| format!("failed to parse snapshot {}: {error}", path.display()))?;
            Ok((path, report))
        })
        .collect()
}
