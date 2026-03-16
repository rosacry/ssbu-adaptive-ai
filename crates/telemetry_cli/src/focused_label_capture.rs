use std::path::PathBuf;

use super::{
    YuzuFocusedRegionByteExperimentCaptureReport, YuzuFocusedRegionSelection,
    capture_yuzu_focused_region_byte_experiment, read_yuzu_focused_region_byte_experiment_report,
    write_yuzu_focused_region_byte_experiment_report,
};

pub(crate) fn set_yuzu_focused_region_byte_experiment_label(
    report_path: &PathBuf,
    label: &str,
) -> Result<YuzuFocusedRegionByteExperimentCaptureReport, String> {
    let mut report = read_yuzu_focused_region_byte_experiment_report(report_path)?;
    report.experiment_label = Some(label.to_string());
    write_yuzu_focused_region_byte_experiment_report(report_path, &report)?;
    Ok(report)
}

pub(crate) fn capture_yuzu_focused_region_byte_experiment_with_label(
    source_report_path: &PathBuf,
    label: &str,
    output_root: &PathBuf,
    selected_regions: Vec<YuzuFocusedRegionSelection>,
    count: usize,
    interval_ms: u64,
    pause_ms: u64,
    mod_name: Option<&str>,
) -> Result<YuzuFocusedRegionByteExperimentCaptureReport, String> {
    let mut report = capture_yuzu_focused_region_byte_experiment(
        source_report_path,
        output_root,
        selected_regions,
        count,
        interval_ms,
        pause_ms,
        mod_name,
    )?;
    report.experiment_label = Some(label.to_string());
    write_yuzu_focused_region_byte_experiment_report(&report.report_path, &report)?;
    Ok(report)
}
