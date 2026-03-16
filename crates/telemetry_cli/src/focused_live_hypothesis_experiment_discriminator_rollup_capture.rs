use std::{fs, path::PathBuf, thread};

use super::live_hypothesis_experiment_discriminator_rollup_series::capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_series;
use super::live_hypothesis_experiment_series_compare::compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series;
use super::types::*;
use crate::util::current_unix_ms;
use crate::yuzu_memory::build_yuzu_memory_experiment_paths;

fn write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_status(
    status: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(status).map_err(|error| {
        format!(
            "failed to serialize focused region byte probe state hypothesis discriminator experiment label-pair experiment status: {error}"
        )
    })?;
    if let Some(parent) = status.status_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state hypothesis discriminator experiment label-pair directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(&status.status_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state hypothesis discriminator experiment label-pair status {}: {error}",
            status.status_path.display()
        )
    })?;
    Ok(())
}

fn write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_report(
    output_path: &PathBuf,
    report: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport,
) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(report).map_err(|error| {
        format!(
            "failed to serialize focused region byte probe state hypothesis discriminator experiment label-pair report: {error}"
        )
    })?;
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            format!(
                "failed to create focused region byte probe state hypothesis discriminator experiment label-pair report directory {}: {error}",
                parent.display()
            )
        })?;
    }
    fs::write(output_path, bytes).map_err(|error| {
        format!(
            "failed to write focused region byte probe state hypothesis discriminator experiment label-pair report {}: {error}",
            output_path.display()
        )
    })?;
    Ok(())
}

pub(crate) fn capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment(
    report: &YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorReport,
    output_root: &PathBuf,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport, String>
{
    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(output_root)?;
    let mut status =
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus {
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
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_status(&status)?;

    let baseline =
        capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_series(
            report,
            &baseline_directory,
            count,
            interval_ms,
            mod_name,
        )?;

    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_status(&status)?;

    if pause_ms > 0 {
        thread::sleep(std::time::Duration::from_millis(pause_ms));
    }

    let target =
        capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_series(
            report,
            &target_directory,
            count,
            interval_ms,
            mod_name,
        )?;

    let comparison = compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
        &baseline.summary,
        &target.summary,
    );
    let report =
        YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentCaptureReport {
            root_directory: report.root_directory.clone(),
            left_summary: report.left_summary.clone(),
            right_summary: report.right_summary.clone(),
            experiment_directory,
            baseline_directory,
            target_directory,
            status_path,
            experiment_report_path: report_path.clone(),
            top_regions: report.top_regions,
            top_offsets_per_region: report.top_offsets_per_region,
            result:
                YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentDiscriminatorExperimentLabelPairDiscriminatorTransitionReport {
                    baseline,
                    target,
                    pause_ms,
                    comparison,
                },
        };
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_report(
        &report_path,
        &report,
    )?;

    status.phase = "complete".to_string();
    status.last_updated_unix_ms = current_unix_ms()?;
    status.target_snapshot_count = report.result.target.summary.snapshot_count;
    write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_status(&status)?;

    Ok(report)
}
