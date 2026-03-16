use std::{fs, path::PathBuf, thread, time::Duration};

use super::live::{
    build_yuzu_focused_region_byte_label_probe_live_snapshot,
    build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendation,
    write_yuzu_focused_region_byte_probe_live_snapshot,
};
use super::live_analysis::compare_yuzu_focused_region_byte_probe_live_snapshots;
use super::types::*;
use crate::util::current_unix_ms;
use crate::yuzu_memory::build_yuzu_memory_experiment_paths;

fn live_probe_snapshot_file_name() -> &'static str {
    "live-probes.json"
}

const LIVE_PROBE_PAUSE_UPDATE_INTERVAL_MS: u64 = 1000;

fn format_live_probe_label_pair(
    baseline_label: Option<&str>,
    target_label: Option<&str>,
) -> String {
    match (baseline_label, target_label) {
        (Some(baseline_label), Some(target_label)) => {
            format!("{baseline_label} -> {target_label}")
        }
        (Some(baseline_label), None) => format!("{baseline_label} -> target"),
        (None, Some(target_label)) => format!("baseline -> {target_label}"),
        (None, None) => "baseline -> target".to_string(),
    }
}

fn build_live_probe_transition_instruction(
    baseline_label: Option<&str>,
    target_label: Option<&str>,
    remaining_ms: u64,
) -> String {
    let baseline_label = baseline_label.unwrap_or("baseline");
    let target_label = target_label.unwrap_or("target");
    format!(
        "Move Ultimate from '{baseline_label}' into '{target_label}' now and leave it stable for the target snapshot in {remaining_ms} ms."
    )
}

fn should_emit_pause_progress(remaining_ms: u64) -> bool {
    let remaining_seconds = remaining_ms.div_ceil(1000);
    remaining_seconds <= 5 || remaining_seconds.is_multiple_of(5)
}

fn run_live_probe_transition_pause(
    status: &mut YuzuFocusedRegionByteProbeLiveExperimentStatus,
    label_pair: &str,
) -> Result<(), String> {
    let target_capture_due_at_unix_ms = status
        .target_capture_due_at_unix_ms
        .ok_or_else(|| "live-probe transition pause is missing a target due time".to_string())?;
    let target_label = status.target_label.as_deref().unwrap_or("target");
    let mut last_reported_remaining_ms = u64::MAX;

    loop {
        let now = current_unix_ms()?;
        let remaining_ms = target_capture_due_at_unix_ms.saturating_sub(now);

        status.last_updated_unix_ms = now;
        status.pause_remaining_ms = Some(remaining_ms);
        status.phase_instruction = Some(build_live_probe_transition_instruction(
            status.baseline_label.as_deref(),
            status.target_label.as_deref(),
            remaining_ms,
        ));
        write_yuzu_focused_region_byte_probe_live_experiment_status(status)?;

        if remaining_ms == 0 {
            break;
        }

        if should_emit_pause_progress(remaining_ms)
            && remaining_ms < last_reported_remaining_ms
        {
            let remaining_seconds = remaining_ms.div_ceil(1000);
            eprintln!(
                "[telemetry_cli] {label_pair}: switch to '{target_label}' now. {}s remaining before target snapshot.",
                remaining_seconds
            );
            last_reported_remaining_ms = remaining_ms;
        }

        thread::sleep(Duration::from_millis(
            remaining_ms.min(LIVE_PROBE_PAUSE_UPDATE_INTERVAL_MS),
        ));
    }

    Ok(())
}

fn summarize_yuzu_focused_region_byte_probe_live_snapshot(
    output_path: &PathBuf,
    snapshot: &YuzuFocusedRegionByteProbeLiveSnapshotReport,
) -> YuzuFocusedRegionByteProbeLiveCaptureSummary {
    YuzuFocusedRegionByteProbeLiveCaptureSummary {
        recommendation_source_kind: snapshot.recommendation_source_kind.clone(),
        report_path: snapshot.report_path.clone(),
        source_report_path: snapshot.source_report_path.clone(),
        experiment_label: snapshot.experiment_label.clone(),
        root_directory: snapshot.root_directory.clone(),
        baseline_label: snapshot.baseline_label.clone(),
        target_label: snapshot.target_label.clone(),
        output_path: output_path.clone(),
        captured_at_unix_ms: snapshot.captured_at_unix_ms,
        selected_process: snapshot.selected_process.clone(),
        top_regions: snapshot.top_regions,
        top_offsets_per_region: snapshot.top_offsets_per_region,
        region_count: snapshot.regions.len(),
    }
}

fn write_yuzu_focused_region_byte_probe_live_experiment_status(
    status: &YuzuFocusedRegionByteProbeLiveExperimentStatus,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(status).map_err(|error| {
        format!("failed to serialize focused region byte probe live experiment status: {error}")
    })?;
    if let Some(parent) = status.status_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe live experiment directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(&status.status_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe live experiment status {}: {error}",
            status.status_path.display()
        )
    })?;
    Ok(())
}

fn write_yuzu_focused_region_byte_probe_live_experiment_report(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeLiveExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!("failed to serialize focused region byte probe live experiment report: {error}")
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe live experiment report directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe live experiment report {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}

fn capture_yuzu_focused_region_byte_probe_live_experiment_with_builder(
    output_root: &PathBuf,
    pause_ms: u64,
    mut build_snapshot: impl FnMut() -> Result<YuzuFocusedRegionByteProbeLiveSnapshotReport, String>,
) -> Result<YuzuFocusedRegionByteProbeLiveExperimentCaptureReport, String> {
    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(output_root)?;
    let mut status = YuzuFocusedRegionByteProbeLiveExperimentStatus {
        phase: "capturing_baseline".to_string(),
        phase_instruction: Some("Capturing baseline live-probe snapshot now.".to_string()),
        experiment_directory: experiment_directory.clone(),
        baseline_directory: baseline_directory.clone(),
        target_directory: target_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: current_unix_ms()?,
        baseline_label: None,
        target_label: None,
        baseline_region_count: 0,
        target_region_count: 0,
        pause_ms,
        pause_started_at_unix_ms: None,
        target_capture_due_at_unix_ms: None,
        pause_remaining_ms: None,
    };
    write_yuzu_focused_region_byte_probe_live_experiment_status(&status)?;
    eprintln!("[telemetry_cli] Capturing baseline live-probe snapshot now.");

    let baseline_snapshot = build_snapshot()?;
    let baseline_path = baseline_directory.join(live_probe_snapshot_file_name());
    write_yuzu_focused_region_byte_probe_live_snapshot(&baseline_path, &baseline_snapshot)?;
    let baseline = summarize_yuzu_focused_region_byte_probe_live_snapshot(&baseline_path, &baseline_snapshot);

    let label_pair = format_live_probe_label_pair(
        baseline_snapshot.baseline_label.as_deref(),
        baseline_snapshot.target_label.as_deref(),
    );
    status.baseline_label = baseline_snapshot.baseline_label.clone();
    status.target_label = baseline_snapshot.target_label.clone();
    status.baseline_region_count = baseline.region_count;
    status.last_updated_unix_ms = current_unix_ms()?;
    if pause_ms > 0 {
        let pause_started_at_unix_ms = status.last_updated_unix_ms;
        let target_capture_due_at_unix_ms = pause_started_at_unix_ms.saturating_add(pause_ms);
        status.phase = "awaiting_target_transition".to_string();
        status.phase_instruction = Some(build_live_probe_transition_instruction(
            status.baseline_label.as_deref(),
            status.target_label.as_deref(),
            pause_ms,
        ));
        status.pause_started_at_unix_ms = Some(pause_started_at_unix_ms);
        status.target_capture_due_at_unix_ms = Some(target_capture_due_at_unix_ms);
        status.pause_remaining_ms = Some(pause_ms);
    } else {
        status.phase = "capturing_target".to_string();
        status.phase_instruction = Some("Capturing target live-probe snapshot now.".to_string());
    }
    write_yuzu_focused_region_byte_probe_live_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Baseline snapshot complete for {label_pair}. Captured {} regions.",
        baseline.region_count
    );

    if pause_ms > 0 {
        let target_label = status.target_label.as_deref().unwrap_or("target");
        eprintln!(
            "[telemetry_cli] Move Ultimate into '{target_label}' now. Waiting {pause_ms} ms before the target snapshot."
        );
        run_live_probe_transition_pause(&mut status, &label_pair)?;
        status.phase = "capturing_target".to_string();
        status.phase_instruction = Some("Capturing target live-probe snapshot now.".to_string());
        status.last_updated_unix_ms = current_unix_ms()?;
        status.pause_started_at_unix_ms = None;
        status.target_capture_due_at_unix_ms = None;
        status.pause_remaining_ms = None;
        write_yuzu_focused_region_byte_probe_live_experiment_status(&status)?;
    }
    eprintln!("[telemetry_cli] Capturing target live-probe snapshot now for {label_pair}.");

    let target_snapshot = build_snapshot()?;
    let target_path = target_directory.join(live_probe_snapshot_file_name());
    write_yuzu_focused_region_byte_probe_live_snapshot(&target_path, &target_snapshot)?;
    let target = summarize_yuzu_focused_region_byte_probe_live_snapshot(&target_path, &target_snapshot);
    let comparison = compare_yuzu_focused_region_byte_probe_live_snapshots(
        &baseline_path,
        &baseline_snapshot,
        &target_path,
        &target_snapshot,
    );
    let report = YuzuFocusedRegionByteProbeLiveExperimentCaptureReport {
        recommendation_source_kind: baseline_snapshot.recommendation_source_kind.clone(),
        report_path: baseline_snapshot.report_path.clone(),
        source_report_path: baseline_snapshot.source_report_path.clone(),
        experiment_label: baseline_snapshot.experiment_label.clone(),
        root_directory: baseline_snapshot.root_directory.clone(),
        baseline_label: baseline_snapshot.baseline_label.clone(),
        target_label: baseline_snapshot.target_label.clone(),
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        experiment_report_path: report_path.clone(),
        result: YuzuFocusedRegionByteProbeLiveTransitionReport {
            baseline,
            target,
            pause_ms,
            comparison,
        },
    };
    write_yuzu_focused_region_byte_probe_live_experiment_report(&report_path, &report)?;
    status.phase = "complete".to_string();
    status.phase_instruction = Some("Live-probe experiment complete.".to_string());
    status.last_updated_unix_ms = current_unix_ms()?;
    status.target_region_count = report.result.target.region_count;
    status.pause_started_at_unix_ms = None;
    status.target_capture_due_at_unix_ms = None;
    status.pause_remaining_ms = None;
    write_yuzu_focused_region_byte_probe_live_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Live-probe experiment complete for {label_pair}: {}",
        report_path.display()
    );
    Ok(report)
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_live_experiment(
    recommendation: &YuzuFocusedRegionByteProbeRecommendationReport,
    output_root: &PathBuf,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveExperimentCaptureReport, String> {
    capture_yuzu_focused_region_byte_probe_live_experiment_with_builder(output_root, pause_ms, || {
        build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendation(
            recommendation,
            mod_name,
        )
    })
}

pub(crate) fn capture_yuzu_focused_region_byte_label_probe_live_experiment(
    recommendation: &YuzuFocusedRegionByteLabelProbeRecommendationReport,
    output_root: &PathBuf,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeLiveExperimentCaptureReport, String> {
    capture_yuzu_focused_region_byte_probe_live_experiment_with_builder(output_root, pause_ms, || {
        build_yuzu_focused_region_byte_label_probe_live_snapshot(recommendation, mod_name)
    })
}
