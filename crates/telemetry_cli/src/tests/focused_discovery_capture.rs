use std::path::PathBuf;

use crate::focused::{
    DEFAULT_DISCOVERY_MATCH_TRANSITION_PAUSE_MS, DEFAULT_DISCOVERY_MEMORY_REFRESH_COUNT,
    DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS, DISCOVERY_RUNS_DIR_NAME,
    YuzuDiscoveryNextCaptureRecommendation, YuzuDiscoveryStatusReport,
    build_yuzu_discovery_next_capture_execution_paths,
    build_yuzu_discovery_next_capture_plan, validate_yuzu_discovery_next_capture_plan,
    yuzu_discovery_stage_requires_live_session,
};
use crate::host::YuzuSessionSummary;

#[test]
fn build_yuzu_discovery_next_capture_plan_carries_recommendation_defaults() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "focused_byte_label_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            rationale: "missing target label".to_string(),
            required_game_state: "training mode idle".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: Some(PathBuf::from("source.json")),
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };

    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    assert_eq!(plan.stage, "focused_byte_label_capture");
    assert_eq!(plan.baseline_label, "menu_idle_smoke");
    assert_eq!(plan.target_label, "training_idle");
    assert_eq!(plan.required_game_state, "training mode idle");
    assert_eq!(plan.operator_steps, vec!["step".to_string()]);
    assert_eq!(plan.source_report_path, Some(PathBuf::from("source.json")));
    assert_eq!(plan.memory_experiment_root, PathBuf::from("memory"));
    assert_eq!(plan.region_limit, 4);
    assert_eq!(plan.count, 5);
    assert_eq!(plan.interval_ms, 250);
    assert_eq!(plan.pause_ms, 1000);
    assert_eq!(plan.top_regions, 8);
    assert_eq!(plan.top_offsets_per_region, 16);
}

#[test]
fn build_yuzu_discovery_next_capture_plan_errors_without_recommendation() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: None,
    };

    assert!(build_yuzu_discovery_next_capture_plan(&status).is_err());
}

#[test]
fn yuzu_discovery_stage_requires_live_session_only_for_capture_stages() {
    assert!(!yuzu_discovery_stage_requires_live_session(
        "focused_byte_label_assignment"
    ));
    assert!(yuzu_discovery_stage_requires_live_session(
        "focused_byte_label_capture"
    ));
}

#[test]
fn validate_yuzu_discovery_next_capture_plan_rejects_missing_live_session_when_required() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "focused_byte_label_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            rationale: "missing target label".to_string(),
            required_game_state: "training mode idle".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: Some(PathBuf::from("source.json")),
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };
    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    let session = YuzuSessionSummary {
        processes: Vec::new(),
        selected_process: None,
        ultimate_window_detected: false,
        mods_root: None,
        plugin_deployed: false,
        target_plugin_path: None,
        target_mod_root: None,
        target_data_root: None,
        target_config_path: None,
        target_observations_root: None,
        target_state_signals_root: None,
        config_exists: false,
        observation_tracing_enabled: false,
        active_state_signal_manifest: None,
        active_state_signal_manifest_path: None,
        runtime_candidate_source_mode: None,
        effective_runtime_candidate_source_mode: None,
        module_count: 0,
        modules: Vec::new(),
        plugin_config: None,
    };

    let error = validate_yuzu_discovery_next_capture_plan(&plan, &session).expect_err("error");
    assert!(error.contains("required game state"));
}

#[test]
fn validate_yuzu_discovery_next_capture_plan_allows_label_assignment_without_live_session() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "focused_byte_label_assignment".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "menu_idle_smoke".to_string(),
            rationale: "label existing report".to_string(),
            required_game_state: "none".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: Some(PathBuf::from("report.json")),
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };
    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    let session = YuzuSessionSummary {
        processes: Vec::new(),
        selected_process: None,
        ultimate_window_detected: false,
        mods_root: None,
        plugin_deployed: false,
        target_plugin_path: None,
        target_mod_root: None,
        target_data_root: None,
        target_config_path: None,
        target_observations_root: None,
        target_state_signals_root: None,
        config_exists: false,
        observation_tracing_enabled: false,
        active_state_signal_manifest: None,
        active_state_signal_manifest_path: None,
        runtime_candidate_source_mode: None,
        effective_runtime_candidate_source_mode: None,
        module_count: 0,
        modules: Vec::new(),
        plugin_config: None,
    };

    validate_yuzu_discovery_next_capture_plan(&plan, &session).expect("valid");
}

#[test]
fn build_yuzu_discovery_next_capture_execution_paths_uses_discovery_root() {
    let temp_root = PathBuf::from("temp-root");
    let (execution_directory, execution_report_path) =
        build_yuzu_discovery_next_capture_execution_paths(&temp_root).expect("paths");

    assert!(execution_directory.starts_with(temp_root.join(DISCOVERY_RUNS_DIR_NAME)));
    assert_eq!(execution_report_path, execution_directory.join("report.json"));
}

#[test]
fn build_yuzu_discovery_next_capture_plan_uses_longer_pause_for_live_transition_stage() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "live_probe_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            rationale: "missing live probe pair".to_string(),
            required_game_state: "transition during pause".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };

    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    assert_eq!(plan.pause_ms, DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS);
}

#[test]
fn build_yuzu_discovery_next_capture_plan_uses_match_pause_for_match_live_probe_stage() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "live_probe_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "match_live".to_string(),
            rationale: "missing live probe pair".to_string(),
            required_game_state: "transition during pause".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };

    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    assert_eq!(plan.pause_ms, DEFAULT_DISCOVERY_MATCH_TRANSITION_PAUSE_MS);
}

#[test]
fn build_yuzu_discovery_next_capture_plan_uses_longer_pause_for_memory_transition_stage() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "memory_transition_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            rationale: "refresh broad source".to_string(),
            required_game_state: "transition during pause".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: None,
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };

    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    assert_eq!(plan.pause_ms, DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS);
    assert_eq!(plan.count, DEFAULT_DISCOVERY_MEMORY_REFRESH_COUNT);
}

#[test]
fn build_yuzu_discovery_next_capture_plan_uses_zero_pause_for_source_backed_memory_transition_stage() {
    let status = YuzuDiscoveryStatusReport {
        generated_at_unix_ms: 1,
        temp_root: PathBuf::from("temp"),
        session: None,
        session_error: None,
        roots: Vec::new(),
        focused_byte_labels: Vec::new(),
        labels: Vec::new(),
        label_pairs: Vec::new(),
        next_capture: Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "memory_transition_capture".to_string(),
            baseline_label: "menu_idle_smoke".to_string(),
            target_label: "training_idle".to_string(),
            rationale: "reuse baseline source".to_string(),
            required_game_state: "hold training idle".to_string(),
            operator_steps: vec!["step".to_string()],
            report_path: None,
            source_report_path: Some(PathBuf::from("source.json")),
            memory_experiment_root: PathBuf::from("memory"),
            focused_byte_root: PathBuf::from("focused"),
            live_probe_root: PathBuf::from("live"),
            state_candidate_root: PathBuf::from("state"),
            suggested_commands: vec!["cmd".to_string()],
        }),
    };

    let plan = build_yuzu_discovery_next_capture_plan(&status).expect("plan");
    assert_eq!(plan.pause_ms, 0);
    assert_eq!(plan.count, DEFAULT_DISCOVERY_MEMORY_REFRESH_COUNT);
}
