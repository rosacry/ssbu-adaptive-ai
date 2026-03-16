use std::{collections::BTreeMap, env, fs, path::PathBuf};

use serde::Serialize;

use super::{
    DISCOVERY_RUNS_DIR_NAME, YuzuDiscoveryNextCaptureExecutionReport,
    YuzuDiscoveryStatusReport,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryRunStageCount {
    pub(crate) stage: String,
    pub(crate) run_count: usize,
    pub(crate) successful_run_count: usize,
    pub(crate) failed_run_count: usize,
    pub(crate) advanced_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryRunInventoryEntry {
    pub(crate) report_path: PathBuf,
    pub(crate) execution_directory: PathBuf,
    pub(crate) stage: String,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) required_game_state: String,
    pub(crate) generated_at_unix_ms: u64,
    pub(crate) next_stage_after: Option<String>,
    pub(crate) succeeded: bool,
    pub(crate) error: Option<String>,
    pub(crate) status_after_error: Option<String>,
    pub(crate) pipeline_advanced: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryRunInventorySummary {
    pub(crate) root_directory: PathBuf,
    pub(crate) run_count: usize,
    pub(crate) successful_run_count: usize,
    pub(crate) failed_run_count: usize,
    pub(crate) advanced_count: usize,
    pub(crate) latest_generated_at_unix_ms: Option<u64>,
    pub(crate) stage_counts: Vec<YuzuDiscoveryRunStageCount>,
    pub(crate) entries: Vec<YuzuDiscoveryRunInventoryEntry>,
}

pub(crate) fn default_yuzu_discovery_runs_root() -> PathBuf {
    env::temp_dir().join(DISCOVERY_RUNS_DIR_NAME)
}

pub(crate) fn read_yuzu_discovery_next_capture_execution_report(
    report_path: &PathBuf,
) -> Result<YuzuDiscoveryNextCaptureExecutionReport, String> {
    let bytes = fs::read(report_path).map_err(|error| {
        format!(
            "failed to read discovery next-step execution report {}: {error}",
            report_path.display()
        )
    })?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!(
            "failed to parse discovery next-step execution report {}: {error}",
            report_path.display()
        )
    })
}

pub(crate) fn load_yuzu_discovery_next_capture_execution_reports(
    root_directory: &PathBuf,
) -> Result<Vec<(PathBuf, YuzuDiscoveryNextCaptureExecutionReport)>, String> {
    if !root_directory.exists() {
        return Ok(Vec::new());
    }

    let mut stack = vec![root_directory.clone()];
    let mut reports = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory).map_err(|error| {
            format!(
                "failed to read discovery run root {}: {error}",
                directory.display()
            )
        })?;

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate discovery run root {}: {error}",
                        directory.display()
                    )
                })?
                .path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().and_then(|name| name.to_str()) != Some("report.json") {
                continue;
            }
            if let Ok(report) = read_yuzu_discovery_next_capture_execution_report(&path) {
                reports.push((path, report));
            }
        }
    }

    reports.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(reports)
}

fn next_capture_key(status: &YuzuDiscoveryStatusReport) -> Option<(&str, &str, &str)> {
    status.next_capture.as_ref().map(|next| {
        (
            next.stage.as_str(),
            next.baseline_label.as_str(),
            next.target_label.as_str(),
        )
    })
}

fn execution_succeeded(report: &YuzuDiscoveryNextCaptureExecutionReport) -> bool {
    report.error.is_none() && report.result.is_some()
}

fn pipeline_advanced(report: &YuzuDiscoveryNextCaptureExecutionReport) -> bool {
    report.status_after.as_ref().is_some_and(|status_after| {
        next_capture_key(&report.status_before) != next_capture_key(status_after)
    })
}

pub(crate) fn summarize_yuzu_discovery_next_capture_execution_reports(
    root_directory: &PathBuf,
    reports: &[(PathBuf, YuzuDiscoveryNextCaptureExecutionReport)],
) -> YuzuDiscoveryRunInventorySummary {
    let mut stage_counts = BTreeMap::<String, YuzuDiscoveryRunStageCount>::new();
    let mut entries = reports
        .iter()
        .map(|(report_path, report)| {
            let advanced = pipeline_advanced(report);
            let succeeded = execution_succeeded(report);
            let stage_entry = stage_counts.entry(report.plan.stage.clone()).or_insert_with(|| {
                YuzuDiscoveryRunStageCount {
                    stage: report.plan.stage.clone(),
                    run_count: 0,
                    successful_run_count: 0,
                    failed_run_count: 0,
                    advanced_count: 0,
                }
            });
            stage_entry.run_count += 1;
            if succeeded {
                stage_entry.successful_run_count += 1;
            } else {
                stage_entry.failed_run_count += 1;
            }
            if advanced {
                stage_entry.advanced_count += 1;
            }

            YuzuDiscoveryRunInventoryEntry {
                report_path: report_path.clone(),
                execution_directory: report.execution_directory.clone(),
                stage: report.plan.stage.clone(),
                baseline_label: report.plan.baseline_label.clone(),
                target_label: report.plan.target_label.clone(),
                required_game_state: report.plan.required_game_state.clone(),
                generated_at_unix_ms: report.status_before.generated_at_unix_ms,
                next_stage_after: report
                    .status_after
                    .as_ref()
                    .and_then(|status_after| {
                        status_after
                            .next_capture
                            .as_ref()
                            .map(|next| next.stage.clone())
                    }),
                succeeded,
                error: report.error.clone(),
                status_after_error: report.status_after_error.clone(),
                pipeline_advanced: advanced,
            }
        })
        .collect::<Vec<_>>();

    entries.sort_by(|left, right| {
        right
            .generated_at_unix_ms
            .cmp(&left.generated_at_unix_ms)
            .then_with(|| left.report_path.cmp(&right.report_path))
    });

    let mut stage_counts = stage_counts.into_values().collect::<Vec<_>>();
    stage_counts.sort_by(|left, right| {
        right
            .run_count
            .cmp(&left.run_count)
            .then_with(|| right.advanced_count.cmp(&left.advanced_count))
            .then_with(|| left.stage.cmp(&right.stage))
    });

    YuzuDiscoveryRunInventorySummary {
        root_directory: root_directory.clone(),
        run_count: entries.len(),
        successful_run_count: entries.iter().filter(|entry| entry.succeeded).count(),
        failed_run_count: entries.iter().filter(|entry| !entry.succeeded).count(),
        advanced_count: entries.iter().filter(|entry| entry.pipeline_advanced).count(),
        latest_generated_at_unix_ms: entries.first().map(|entry| entry.generated_at_unix_ms),
        stage_counts,
        entries,
    }
}

pub(crate) fn latest_yuzu_discovery_next_capture_execution_report(
    reports: &[(PathBuf, YuzuDiscoveryNextCaptureExecutionReport)],
) -> Option<(PathBuf, YuzuDiscoveryNextCaptureExecutionReport)> {
    reports
        .iter()
        .max_by(|left, right| {
            left.1
                .status_before
                .generated_at_unix_ms
                .cmp(&right.1.status_before.generated_at_unix_ms)
                .then_with(|| left.0.cmp(&right.0))
        })
        .map(|(path, report)| (path.clone(), report.clone()))
}
