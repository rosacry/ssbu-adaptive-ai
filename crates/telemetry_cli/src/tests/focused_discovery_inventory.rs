use std::path::PathBuf;

use crate::focused::{
    YuzuDiscoveryNextCaptureExecutionReport, YuzuDiscoveryNextCapturePlan,
    YuzuDiscoveryNextCaptureRecommendation, YuzuDiscoveryStatusReport,
    latest_yuzu_discovery_next_capture_execution_report,
    summarize_yuzu_discovery_next_capture_execution_reports,
};

fn discovery_status(
    generated_at_unix_ms: u64,
    stage: Option<&str>,
    baseline_label: &str,
    target_label: &str,
) -> YuzuDiscoveryStatusReport {
    YuzuDiscoveryStatusReport {
        generated_at_unix_ms,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: stage.map(|stage| YuzuDiscoveryNextCaptureRecommendation {
            stage: stage.to_string(),
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            rationale: "next".to_string(),
            required_game_state: "state".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    }
}

fn execution_report(
    generated_at_unix_ms: u64,
    stage: &str,
    next_stage_after: Option<&str>,
) -> YuzuDiscoveryNextCaptureExecutionReport {
    YuzuDiscoveryNextCaptureExecutionReport {
        execution_directory: PathBuf::from(format!("runs/run-{generated_at_unix_ms}")),
        execution_report_path: PathBuf::from(format!("runs/run-{generated_at_unix_ms}/report.json")),
        status_before: discovery_status(generated_at_unix_ms, Some(stage), "menu", "training"),
        plan: YuzuDiscoveryNextCapturePlan {
            stage: stage.to_string(),
            baseline_label: "menu".to_string(),
            target_label: "training".to_string(),
            rationale: "rationale".to_string(),
            required_game_state: "state".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            region_limit: 4,
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 8,
            top_offsets_per_region: 16,
        },
        result: Some(serde_json::json!({"ok": true})),
        error: None,
        status_after: Some(discovery_status(
            generated_at_unix_ms + 1,
            next_stage_after,
            "menu",
            "training",
        )),
        status_after_error: None,
    }
}

fn failed_execution_report(generated_at_unix_ms: u64, stage: &str) -> YuzuDiscoveryNextCaptureExecutionReport {
    YuzuDiscoveryNextCaptureExecutionReport {
        execution_directory: PathBuf::from(format!("runs/run-{generated_at_unix_ms}")),
        execution_report_path: PathBuf::from(format!("runs/run-{generated_at_unix_ms}/report.json")),
        status_before: discovery_status(generated_at_unix_ms, Some(stage), "menu", "training"),
        plan: YuzuDiscoveryNextCapturePlan {
            stage: stage.to_string(),
            baseline_label: "menu".to_string(),
            target_label: "training".to_string(),
            rationale: "rationale".to_string(),
            required_game_state: "state".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            region_limit: 4,
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 8,
            top_offsets_per_region: 16,
        },
        result: None,
        error: Some("boom".to_string()),
        status_after: None,
        status_after_error: Some("after failed".to_string()),
    }
}

#[test]
fn summarize_yuzu_discovery_next_capture_execution_reports_counts_advancement_by_stage() {
    let reports = vec![
        (
            PathBuf::from("runs/a/report.json"),
            execution_report(10, "focused_byte_label_capture", Some("live_probe_capture")),
        ),
        (
            PathBuf::from("runs/b/report.json"),
            execution_report(20, "focused_byte_label_capture", Some("focused_byte_label_capture")),
        ),
        (
            PathBuf::from("runs/c/report.json"),
            execution_report(30, "live_probe_capture", Some("state_candidate_capture")),
        ),
        (
            PathBuf::from("runs/d/report.json"),
            failed_execution_report(40, "live_probe_capture"),
        ),
    ];

    let summary = summarize_yuzu_discovery_next_capture_execution_reports(
        &PathBuf::from("runs"),
        &reports,
    );

    assert_eq!(summary.run_count, 4);
    assert_eq!(summary.successful_run_count, 3);
    assert_eq!(summary.failed_run_count, 1);
    assert_eq!(summary.advanced_count, 2);
    assert_eq!(summary.latest_generated_at_unix_ms, Some(40));
    assert_eq!(summary.stage_counts.len(), 2);
    assert_eq!(summary.stage_counts[0].stage, "focused_byte_label_capture");
    assert_eq!(summary.stage_counts[0].run_count, 2);
    assert_eq!(summary.stage_counts[0].successful_run_count, 2);
    assert_eq!(summary.stage_counts[0].failed_run_count, 0);
    assert_eq!(summary.stage_counts[0].advanced_count, 1);
    assert_eq!(summary.stage_counts[1].stage, "live_probe_capture");
    assert_eq!(summary.stage_counts[1].run_count, 2);
    assert_eq!(summary.stage_counts[1].successful_run_count, 1);
    assert_eq!(summary.stage_counts[1].failed_run_count, 1);
    assert_eq!(summary.stage_counts[1].advanced_count, 1);
    assert_eq!(summary.entries[0].generated_at_unix_ms, 40);
    assert!(!summary.entries[0].succeeded);
    assert_eq!(summary.entries[0].error.as_deref(), Some("boom"));
    assert!(!summary.entries[0].pipeline_advanced);
    assert_eq!(summary.entries[1].generated_at_unix_ms, 30);
    assert!(summary.entries[1].succeeded);
    assert!(summary.entries[1].pipeline_advanced);
}

#[test]
fn latest_yuzu_discovery_next_capture_execution_report_returns_newest_entry() {
    let reports = vec![
        (
            PathBuf::from("runs/a/report.json"),
            execution_report(10, "focused_byte_label_capture", Some("live_probe_capture")),
        ),
        (
            PathBuf::from("runs/b/report.json"),
            execution_report(20, "live_probe_capture", Some("state_candidate_capture")),
        ),
    ];

    let latest = latest_yuzu_discovery_next_capture_execution_report(&reports).expect("latest");
    assert_eq!(latest.0, PathBuf::from("runs/b/report.json"));
    assert_eq!(latest.1.plan.stage, "live_probe_capture");
}
