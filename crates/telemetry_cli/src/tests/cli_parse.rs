use std::path::PathBuf;

use crate::cli::{Command, parse_bool_flag, parse_command};
use crate::host::{self, EmulatorModuleInfo};
use crate::host_cli::find_process_module;
use crate::yuzu_cli::yuzu_session_is_attachable;

#[test]
fn parse_summarize_command() {
    let args = vec!["summarize".to_string(), "captures/match-001.jsonl".to_string()];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::Summarize {
            capture_path: PathBuf::from("captures/match-001.jsonl")
        }
    );
}

#[test]
fn yuzu_session_is_attachable_when_process_is_present() {
    let session = host::YuzuSessionSummary {
        processes: vec![host::EmulatorProcessInfo {
            family: host::EmulatorFamily::Yuzu,
            process_name: "yuzu".to_string(),
            pid: 1,
            path: None,
            main_window_title: Some("yuzu 1734".to_string()),
        }],
        selected_process: Some(host::EmulatorProcessInfo {
            family: host::EmulatorFamily::Yuzu,
            process_name: "yuzu".to_string(),
            pid: 1,
            path: None,
            main_window_title: Some("yuzu 1734".to_string()),
        }),
        ultimate_window_detected: false,
        mods_root: None,
        target_mod_root: None,
        target_plugin_path: None,
        target_data_root: None,
        target_config_path: None,
        target_observations_root: None,
        target_state_signals_root: None,
        plugin_deployed: false,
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

    assert!(yuzu_session_is_attachable(&session));
}

#[test]
fn parse_show_yuzu_discovery_status() {
    let command =
        parse_command(&["show-yuzu-discovery-status".to_string()]).expect("parse command");
    assert_eq!(command, Command::ShowYuzuDiscoveryStatus);
}

#[test]
fn parse_set_runtime_candidate_source_mode_command() {
    let command = parse_command(&[
        "set-runtime-candidate-source-mode".to_string(),
        "config/plugin.json".to_string(),
        "manifest_generated".to_string(),
    ])
    .expect("parse command");

    assert_eq!(
        command,
        Command::SetRuntimeCandidateSourceMode {
            config_path: PathBuf::from("config/plugin.json"),
            mode: "manifest_generated".to_string(),
        }
    );
}

#[test]
fn parse_summarize_yuzu_discovery_runs() {
    let command =
        parse_command(&["summarize-yuzu-discovery-runs".to_string()]).expect("parse command");
    assert_eq!(
        command,
        Command::SummarizeYuzuDiscoveryRuns {
            root_directory: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_discovery_runs_with_root() {
    let command = parse_command(&[
        "summarize-yuzu-discovery-runs".to_string(),
        "temp/discovery-runs".to_string(),
    ])
    .expect("parse command");
    assert_eq!(
        command,
        Command::SummarizeYuzuDiscoveryRuns {
            root_directory: Some(PathBuf::from("temp/discovery-runs")),
        }
    );
}

#[test]
fn parse_show_latest_yuzu_discovery_run() {
    let command =
        parse_command(&["show-latest-yuzu-discovery-run".to_string()]).expect("parse command");
    assert_eq!(
        command,
        Command::ShowLatestYuzuDiscoveryRun {
            root_directory: None,
        }
    );
}

#[test]
fn parse_show_latest_yuzu_discovery_run_with_root() {
    let command = parse_command(&[
        "show-latest-yuzu-discovery-run".to_string(),
        "temp/discovery-runs".to_string(),
    ])
    .expect("parse command");
    assert_eq!(
        command,
        Command::ShowLatestYuzuDiscoveryRun {
            root_directory: Some(PathBuf::from("temp/discovery-runs")),
        }
    );
}

#[test]
fn parse_capture_yuzu_discovery_next_step() {
    let command =
        parse_command(&["capture-yuzu-discovery-next-step".to_string()]).expect("parse command");
    assert_eq!(command, Command::CaptureYuzuDiscoveryNextStep { mod_name: None });
}

#[test]
fn parse_capture_yuzu_discovery_next_step_with_mod_name() {
    let command = parse_command(&[
        "capture-yuzu-discovery-next-step".to_string(),
        "SSBU Adaptive AI".to_string(),
    ])
    .expect("parse command");
    assert_eq!(
        command,
        Command::CaptureYuzuDiscoveryNextStep {
            mod_name: Some("SSBU Adaptive AI".to_string())
        }
    );
}

#[test]
fn parse_rebuild_profile_with_output_command() {
    let args = vec![
        "rebuild-profile".to_string(),
        "captures/match-001.jsonl".to_string(),
        "profiles/player1.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RebuildProfile {
            capture_path: PathBuf::from("captures/match-001.jsonl"),
            output_path: Some(PathBuf::from("profiles/player1.json"))
        }
    );
}

#[test]
fn parse_replay_observations_command() {
    let args = vec![
        "replay-observations".to_string(),
        "config/plugin.json".to_string(),
        "observations/session.jsonl".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ReplayObservations {
            config_path: PathBuf::from("config/plugin.json"),
            observations_path: PathBuf::from("observations/session.jsonl"),
        }
    );
}

#[test]
fn parse_show_emulator_processes_command() {
    let command = parse_command(&["show-emulator-processes".to_string()]).expect("parse");

    assert_eq!(command, Command::ShowEmulatorProcesses);
}

#[test]
fn parse_show_yuzu_session_with_mod_name() {
    let args = vec![
        "show-yuzu-session".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ShowYuzuSession {
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_show_yuzu_active_state_signal_manifest() {
    let command = parse_command(&["show-yuzu-active-state-signal-manifest".to_string()])
        .expect("parse");

    assert_eq!(
        command,
        Command::ShowYuzuActiveStateSignalManifest { mod_name: None }
    );
}

#[test]
fn parse_show_yuzu_active_state_signal_manifest_with_mod_name() {
    let args = vec![
        "show-yuzu-active-state-signal-manifest".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ShowYuzuActiveStateSignalManifest {
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_scan_yuzu_signatures_with_mod_name() {
    let args = vec![
        "scan-yuzu-signatures".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanYuzuSignatures {
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_scan_yuzu_memory_with_mod_name() {
    let args = vec![
        "scan-yuzu-memory".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanYuzuMemory {
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_snapshot_yuzu_memory_with_mod_name() {
    let args = vec![
        "snapshot-yuzu-memory".to_string(),
        "scan.json".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuMemory {
            output_path: PathBuf::from("scan.json"),
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_memory_series_with_mod_name() {
    let args = vec![
        "capture-yuzu-memory-series".to_string(),
        "snaps".to_string(),
        "3".to_string(),
        "50".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuMemorySeries {
            output_directory: PathBuf::from("snaps"),
            count: 3,
            interval_ms: 50,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_memory_transition_with_mod_name() {
    let args = vec![
        "capture-yuzu-memory-transition".to_string(),
        "baseline".to_string(),
        "target".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuMemoryTransition {
            baseline_directory: PathBuf::from("baseline"),
            target_directory: PathBuf::from("target"),
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_await_yuzu_memory_transition_with_mod_name() {
    let args = vec![
        "await-yuzu-memory-transition".to_string(),
        "baseline".to_string(),
        "target".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "30000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AwaitYuzuMemoryTransition {
            baseline_directory: PathBuf::from("baseline"),
            target_directory: PathBuf::from("target"),
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            timeout_ms: 30000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_memory_experiment_with_mod_name() {
    let args = vec![
        "capture-yuzu-memory-experiment".to_string(),
        "experiments".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuMemoryExperiment {
            output_root: PathBuf::from("experiments"),
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_memory_focused_experiment_with_mod_name() {
    let args = vec![
        "capture-yuzu-memory-focused-experiment".to_string(),
        "experiments/report.json".to_string(),
        "focused".to_string(),
        "4".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuMemoryFocusedExperiment {
            source_report_path: PathBuf::from("experiments/report.json"),
            output_root: PathBuf::from("focused"),
            region_limit: 4,
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_bytes_with_mod_name() {
    let args = vec![
        "snapshot-yuzu-focused-region-bytes".to_string(),
        "experiments/report.json".to_string(),
        "focused-bytes.json".to_string(),
        "4".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionBytes {
            source_report_path: PathBuf::from("experiments/report.json"),
            output_path: PathBuf::from("focused-bytes.json"),
            region_limit: 4,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_bytes_command() {
    let args = vec![
        "compare-yuzu-focused-region-bytes".to_string(),
        "left.json".to_string(),
        "right.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionBytes {
            left_path: PathBuf::from("left.json"),
            right_path: PathBuf::from("right.json"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_series_with_mod_name() {
    let args = vec![
        "capture-yuzu-focused-region-byte-series".to_string(),
        "experiments/report.json".to_string(),
        "byte-series".to_string(),
        "4".to_string(),
        "3".to_string(),
        "50".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteSeries {
            source_report_path: PathBuf::from("experiments/report.json"),
            output_directory: PathBuf::from("byte-series"),
            region_limit: 4,
            count: 3,
            interval_ms: 50,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_experiment_with_mod_name() {
    let args = vec![
        "capture-yuzu-focused-region-byte-experiment".to_string(),
        "experiments/report.json".to_string(),
        "byte-experiments".to_string(),
        "4".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteExperiment {
            source_report_path: PathBuf::from("experiments/report.json"),
            output_root: PathBuf::from("byte-experiments"),
            region_limit: 4,
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_experiment_with_label_command() {
    let args = vec![
        "capture-yuzu-focused-region-byte-experiment-with-label".to_string(),
        "experiments/report.json".to_string(),
        "training_idle".to_string(),
        "byte-experiments".to_string(),
        "4".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteExperimentWithLabel {
            source_report_path: PathBuf::from("experiments/report.json"),
            label: "training_idle".to_string(),
            output_root: PathBuf::from("byte-experiments"),
            region_limit: 4,
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_set_yuzu_focused_region_byte_experiment_label_command() {
    let args = vec![
        "set-yuzu-focused-region-byte-experiment-label".to_string(),
        "experiment/report.json".to_string(),
        "menu_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SetYuzuFocusedRegionByteExperimentLabel {
            report_path: PathBuf::from("experiment/report.json"),
            label: "menu_idle".to_string(),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_experiments_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-experiments".to_string(),
        "byte-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteExperiments {
            root_directory: PathBuf::from("byte-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_experiment_labels_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-experiment-labels".to_string(),
        "byte-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteExperimentLabels {
            root_directory: PathBuf::from("byte-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_experiment_labels_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-experiment-labels".to_string(),
        "byte-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteExperimentLabels {
            root_directory: PathBuf::from("byte-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_experiments_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-experiments".to_string(),
        "baseline-report.json".to_string(),
        "target-report.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteExperiments {
            baseline_report_path: PathBuf::from("baseline-report.json"),
            target_report_path: PathBuf::from("target-report.json"),
        }
    );
}

#[test]
fn parse_analyze_yuzu_focused_region_byte_series_command_with_explicit_top_offsets() {
    let args = vec![
        "analyze-yuzu-focused-region-byte-series".to_string(),
        "byte-series".to_string(),
        "8".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuFocusedRegionByteSeries {
            directory: PathBuf::from("byte-series"),
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_series_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-series".to_string(),
        "byte-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteSeries {
            directory: PathBuf::from("byte-series"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_series_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-series".to_string(),
        "baseline-series".to_string(),
        "target-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteSeries {
            baseline_directory: PathBuf::from("baseline-series"),
            target_directory: PathBuf::from("target-series"),
        }
    );
}

#[test]
fn parse_await_yuzu_memory_experiment_with_mod_name() {
    let args = vec![
        "await-yuzu-memory-experiment".to_string(),
        "experiments".to_string(),
        "3".to_string(),
        "50".to_string(),
        "1000".to_string(),
        "30000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AwaitYuzuMemoryExperiment {
            output_root: PathBuf::from("experiments"),
            count: 3,
            interval_ms: 50,
            pause_ms: 1000,
            timeout_ms: 30000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_analyze_yuzu_memory_experiment_command() {
    let args = vec![
        "analyze-yuzu-memory-experiment".to_string(),
        "experiments/report.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuMemoryExperiment {
            report_path: PathBuf::from("experiments/report.json"),
        }
    );
}

#[test]
fn parse_await_yuzu_memory_series_with_mod_name() {
    let args = vec![
        "await-yuzu-memory-series".to_string(),
        "snaps".to_string(),
        "3".to_string(),
        "50".to_string(),
        "30000".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AwaitYuzuMemorySeries {
            output_directory: PathBuf::from("snaps"),
            count: 3,
            interval_ms: 50,
            timeout_ms: 30000,
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_compare_yuzu_memory_snapshots_command() {
    let args = vec![
        "compare-yuzu-memory-snapshots".to_string(),
        "left.json".to_string(),
        "right.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuMemorySnapshots {
            left_path: PathBuf::from("left.json"),
            right_path: PathBuf::from("right.json"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_memory_snapshots_command() {
    let args = vec![
        "summarize-yuzu-memory-snapshots".to_string(),
        "snapshots".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuMemorySnapshots {
            directory: PathBuf::from("snapshots"),
        }
    );
}

#[test]
fn parse_compare_yuzu_memory_snapshot_sets_command() {
    let args = vec![
        "compare-yuzu-memory-snapshot-sets".to_string(),
        "baseline".to_string(),
        "target".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuMemorySnapshotSets {
            baseline_directory: PathBuf::from("baseline"),
            target_directory: PathBuf::from("target"),
        }
    );
}

#[test]
fn parse_show_process_memory_map_command() {
    let args = vec!["show-process-memory-map".to_string(), "4242".to_string()];
    let command = parse_command(&args).expect("parse");

    assert_eq!(command, Command::ShowProcessMemoryMap { pid: 4242 });
}

#[test]
fn parse_show_process_modules_command() {
    let args = vec!["show-process-modules".to_string(), "4242".to_string()];
    let command = parse_command(&args).expect("parse");

    assert_eq!(command, Command::ShowProcessModules { pid: 4242 });
}

#[test]
fn parse_read_process_memory_command_with_hex_address() {
    let args = vec![
        "read-process-memory".to_string(),
        "4242".to_string(),
        "0x140000000".to_string(),
        "64".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ReadProcessMemory {
            pid: 4242,
            address: 0x140000000,
            length: 64,
        }
    );
}

#[test]
fn parse_scan_process_memory_command_with_pattern_tokens() {
    let args = vec![
        "scan-process-memory".to_string(),
        "4242".to_string(),
        "0x140000000".to_string(),
        "4096".to_string(),
        "4D".to_string(),
        "5A".to_string(),
        "??".to_string(),
        "00".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanProcessMemory {
            pid: 4242,
            address: 0x140000000,
            length: 4096,
            pattern: "4D 5A ?? 00".to_string(),
        }
    );
}

#[test]
fn parse_scan_process_regions_command_with_pattern_tokens() {
    let args = vec![
        "scan-process-regions".to_string(),
        "4242".to_string(),
        "4D".to_string(),
        "5A".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanProcessRegions {
            pid: 4242,
            pattern: "4D 5A".to_string(),
        }
    );
}

#[test]
fn parse_scan_process_modules_command_with_pattern_tokens() {
    let args = vec![
        "scan-process-modules".to_string(),
        "4242".to_string(),
        "4D".to_string(),
        "5A".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanProcessModules {
            pid: 4242,
            pattern: "4D 5A".to_string(),
        }
    );
}

#[test]
fn parse_read_process_module_command_with_hex_offset() {
    let args = vec![
        "read-process-module".to_string(),
        "4242".to_string(),
        "main.dll".to_string(),
        "0x120".to_string(),
        "64".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ReadProcessModule {
            pid: 4242,
            module_name: "main.dll".to_string(),
            offset: 0x120,
            length: 64,
        }
    );
}

#[test]
fn parse_scan_process_module_command_with_pattern_tokens() {
    let args = vec![
        "scan-process-module".to_string(),
        "4242".to_string(),
        "main.dll".to_string(),
        "4D5A".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ScanProcessModule {
            pid: 4242,
            module_name: "main.dll".to_string(),
            pattern: "4D5A".to_string(),
        }
    );
}

#[test]
fn parse_set_observation_traces_command() {
    let args = vec![
        "set-observation-traces".to_string(),
        "config/plugin.json".to_string(),
        "true".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SetObservationTraces {
            config_path: PathBuf::from("config/plugin.json"),
            enabled: true,
        }
    );
}

#[test]
fn parse_bool_flag_accepts_toggle_aliases() {
    assert_eq!(parse_bool_flag("on").expect("parse"), true);
    assert_eq!(parse_bool_flag("disabled").expect("parse"), false);
}

#[test]
fn find_process_module_matches_base_file_name_case_insensitively() {
    let modules = vec![EmulatorModuleInfo {
        module_name: "main.dll".to_string(),
        file_name: "C:\\yuzu\\main.dll".to_string(),
        base_address: Some("0x140000000".to_string()),
        module_memory_size: Some(4096),
    }];

    let module = find_process_module(&modules, "MAIN.DLL").expect("find module");

    assert_eq!(module.module_name, "main.dll");
}


#[test]
fn parse_invalid_command_returns_usage() {
    let error = parse_command(&["unknown".to_string()]).expect_err("usage");

    assert!(error.contains("telemetry_cli summarize"));
}

#[test]
fn parse_recommend_capture_command() {
    let args = vec!["recommend-capture".to_string(), "captures/match-001.jsonl".to_string()];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendCapture {
            capture_path: PathBuf::from("captures/match-001.jsonl")
        }
    );
}

#[test]
fn parse_set_active_persona_command() {
    let args = vec![
        "set-active-persona".to_string(),
        "config/plugin.json".to_string(),
        "aggressive_falcon".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SetActivePersona {
            config_path: PathBuf::from("config/plugin.json"),
            persona_name: "aggressive_falcon".to_string(),
        }
    );
}

#[test]
fn parse_show_latest_adaptive_match_command() {
    let args = vec![
        "show-latest-adaptive-match".to_string(),
        "sd:/ultimate/ssbu-adaptive-ai".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ShowLatestAdaptiveMatch {
            data_root: PathBuf::from("sd:/ultimate/ssbu-adaptive-ai"),
        }
    );
}

#[test]
fn parse_clear_profile_command() {
    let args = vec![
        "clear-profile".to_string(),
        "sd:/ultimate/ssbu-adaptive-ai".to_string(),
        "player1_default".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::ClearProfile {
            data_root: PathBuf::from("sd:/ultimate/ssbu-adaptive-ai"),
            opponent_key: "player1_default".to_string(),
        }
    );
}

#[test]
fn parse_deploy_yuzu_command_with_mod_name() {
    let args = vec![
        "deploy-yuzu".to_string(),
        "target/aarch64-skyline-switch/release/plugin.nro".to_string(),
        "SSBU Adaptive AI".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::DeployYuzu {
            plugin_path: PathBuf::from("target/aarch64-skyline-switch/release/plugin.nro"),
            mod_name: Some("SSBU Adaptive AI".to_string()),
        }
    );
}

#[test]
fn parse_fit_persona_command() {
    let args = vec![
        "fit-persona".to_string(),
        "captures/match-001.jsonl".to_string(),
        "aggressive_falcon".to_string(),
        "personas/falcon.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::FitPersona {
            capture_path: PathBuf::from("captures/match-001.jsonl"),
            persona_name: "aggressive_falcon".to_string(),
            output_path: Some(PathBuf::from("personas/falcon.json")),
        }
    );
}

#[test]
fn parse_simulate_policy_command_with_persona() {
    let args = vec![
        "simulate-policy".to_string(),
        "profiles/player1.json".to_string(),
        "candidates/neutral.json".to_string(),
        "120".to_string(),
        "personas/falcon.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulatePolicy {
            profile_path: PathBuf::from("profiles/player1.json"),
            candidates_path: PathBuf::from("candidates/neutral.json"),
            frame_index: 120,
            persona_path: Some(PathBuf::from("personas/falcon.json")),
        }
    );
}

#[test]
fn parse_simulate_active_policy_command() {
    let args = vec![
        "simulate-active-policy".to_string(),
        "config/plugin.json".to_string(),
        "profiles/player1.json".to_string(),
        "candidates/neutral.json".to_string(),
        "120".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulateActivePolicy {
            config_path: PathBuf::from("config/plugin.json"),
            profile_path: PathBuf::from("profiles/player1.json"),
            candidates_path: PathBuf::from("candidates/neutral.json"),
            frame_index: 120,
        }
    );
}

#[test]
fn parse_simulate_active_candidate_pool_command() {
    let args = vec![
        "simulate-active-candidate-pool".to_string(),
        "config/plugin.json".to_string(),
        "profiles/player1.json".to_string(),
        "candidates/neutral.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulateActiveCandidatePool {
            config_path: PathBuf::from("config/plugin.json"),
            profile_path: PathBuf::from("profiles/player1.json"),
            candidates_path: PathBuf::from("candidates/neutral.json"),
        }
    );
}

#[test]
fn parse_simulate_active_generated_policy_command() {
    let args = vec![
        "simulate-active-generated-policy".to_string(),
        "config/plugin.json".to_string(),
        "profiles/player1.json".to_string(),
        "120".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulateActiveGeneratedPolicy {
            config_path: PathBuf::from("config/plugin.json"),
            profile_path: PathBuf::from("profiles/player1.json"),
            frame_index: 120,
        }
    );
}

#[test]
fn parse_simulate_active_generated_control_state_command() {
    let args = vec![
        "simulate-active-generated-control-state".to_string(),
        "config/plugin.json".to_string(),
        "profiles/player1.json".to_string(),
        "120".to_string(),
        "right".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulateActiveGeneratedControlState {
            config_path: PathBuf::from("config/plugin.json"),
            profile_path: PathBuf::from("profiles/player1.json"),
            frame_index: 120,
            facing: "right".to_string(),
        }
    );
}

#[test]
fn parse_simulate_active_generated_control_sequence_command() {
    let args = vec![
        "simulate-active-generated-control-sequence".to_string(),
        "config/plugin.json".to_string(),
        "profiles/player1.json".to_string(),
        "120".to_string(),
        "left".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SimulateActiveGeneratedControlSequence {
            config_path: PathBuf::from("config/plugin.json"),
            profile_path: PathBuf::from("profiles/player1.json"),
            frame_index: 120,
            facing: "left".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_regions_command_defaults_limit() {
    let args = vec![
        "recommend-yuzu-focused-regions".to_string(),
        "experiments/report.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegions {
            source_report_path: PathBuf::from("experiments/report.json"),
            region_limit: 4,
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probes_command_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probes".to_string(),
        "focused/report.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbes {
            report_path: PathBuf::from("focused/report.json"),
            top_regions: 8,
            top_offsets_per_region: 16,
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probes_for_labels_command_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probes-for-labels".to_string(),
        "focused-root".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbesForLabels {
            root_directory: PathBuf::from("focused-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            top_regions: 8,
            top_offsets_per_region: 16,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_values_command_defaults() {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-values".to_string(),
        "focused/report.json".to_string(),
        "live-probes.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeValues {
            report_path: PathBuf::from("focused/report.json"),
            output_path: PathBuf::from("live-probes.json"),
            top_regions: 8,
            top_offsets_per_region: 16,
            mod_name: None,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_values_for_labels_command_defaults() {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-values-for-labels".to_string(),
        "focused-root".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "live-probes.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
            root_directory: PathBuf::from("focused-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_path: PathBuf::from("live-probes.json"),
            top_regions: 8,
            top_offsets_per_region: 16,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_experiment_command_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-experiment".to_string(),
        "focused/report.json".to_string(),
        "probe-experiments".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeExperiment {
            report_path: PathBuf::from("focused/report.json"),
            output_root: PathBuf::from("probe-experiments"),
            pause_ms: 1000,
            top_regions: 8,
            top_offsets_per_region: 16,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_experiment_for_labels_command_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-experiment-for-labels".to_string(),
        "focused-root".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "probe-experiments".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
            root_directory: PathBuf::from("focused-root"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_root: PathBuf::from("probe-experiments"),
            pause_ms: 1000,
            top_regions: 8,
            top_offsets_per_region: 16,
            mod_name: None,
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_values_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-values".to_string(),
        "left.json".to_string(),
        "right.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeValues {
            left_path: PathBuf::from("left.json"),
            right_path: PathBuf::from("right.json"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_experiments_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-experiments".to_string(),
        "probe-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeExperiments {
            root_directory: PathBuf::from("probe-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_experiment_label_pairs_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-experiment-label-pairs".to_string(),
        "probe-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeExperimentLabelPairs {
            root_directory: PathBuf::from("probe-experiments"),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_live_watchlist_command_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-live-watchlist".to_string(),
        "probe-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
            root_directory: PathBuf::from("probe-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_live_watchlist_values_command_defaults() {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-live-watchlist-values".to_string(),
        "probe-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "watchlist-values.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
            root_directory: PathBuf::from("probe-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_path: PathBuf::from("watchlist-values.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_live_watchlist_series_command_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-live-watchlist-series".to_string(),
        "probe-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "watch-series".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
            root_directory: PathBuf::from("probe-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_directory: PathBuf::from("watch-series"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_live_series_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-live-series".to_string(),
        "watch-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeLiveSeries {
            directory: PathBuf::from("watch-series"),
        }
    );
}

#[test]
fn parse_analyze_yuzu_focused_region_byte_probe_live_series_scalars_command_defaults() {
    let args = vec![
        "analyze-yuzu-focused-region-byte-probe-live-series-scalars".to_string(),
        "watch-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
            directory: PathBuf::from("watch-series"),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_hypotheses_defaults() {
    let args = vec![
        "analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses"
            .to_string(),
        "state/report.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
            report_path: PathBuf::from("state/report.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_hypotheses_defaults() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses".to_string(),
        "state-candidate-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
            root_directory: PathBuf::from("state-candidate-experiments"),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_hypothesis_label_pairs_defaults()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs"
            .to_string(),
        "state-candidate-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
            root_directory: PathBuf::from("state-candidate-experiments"),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_hypothesis_label_pairs_defaults()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs"
            .to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_values_defaults() {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "watch-values.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_path: PathBuf::from("watch-values.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_series_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "hypothesis-series".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_directory: PathBuf::from("hypothesis-series"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_series_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-live-series".to_string(),
        "hypothesis-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
            directory: PathBuf::from("hypothesis-series"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_live_series_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-live-series".to_string(),
        "left-series".to_string(),
        "right-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
            left_directory: PathBuf::from("left-series"),
            right_directory: PathBuf::from("right-series"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "hypothesis-experiments".to_string(),
        "5".to_string(),
        "250".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_root: PathBuf::from("hypothesis-experiments"),
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 4,
            top_offsets_per_region: 8,
            top_interpretations_per_offset: 3,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiments_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiments"
            .to_string(),
        "hypothesis-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiments {
            root_directory: PathBuf::from("hypothesis-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_label_pairs_command()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs"
            .to_string(),
        "hypothesis-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
            root_directory: PathBuf::from("hypothesis-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_label_pairs_command()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs"
            .to_string(),
        "hypothesis-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
            root_directory: PathBuf::from("hypothesis-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminators_defaults()
{
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators"
            .to_string(),
        "hypothesis-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
            root_directory: PathBuf::from("hypothesis-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_values_defaults()
{
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values"
            .to_string(),
        "hypothesis-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "snapshot.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
            root_directory: PathBuf::from("hypothesis-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
            output_path: PathBuf::from("snapshot.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_series_defaults()
{
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series"
            .to_string(),
        "hypothesis-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "series-dir".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            root_directory: PathBuf::from("hypothesis-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
            output_directory: PathBuf::from("series-dir"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_series()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series"
            .to_string(),
        "series-dir".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            directory: PathBuf::from("series-dir"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_series()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series"
            .to_string(),
        "left-series".to_string(),
        "right-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            left_directory: PathBuf::from("left-series"),
            right_directory: PathBuf::from("right-series"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_defaults()
{
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment"
            .to_string(),
        "hypothesis-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "experiment-root".to_string(),
        "5".to_string(),
        "250".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
            root_directory: PathBuf::from("hypothesis-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "menu_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "training_idle".to_string(),
            output_root: PathBuf::from("experiment-root"),
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiments_command()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiments"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiments {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pairs_command()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pairs_command()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "menu_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "training_idle".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "menu_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "match_live".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminators_defaults()
{
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "menu_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "training_idle".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "menu_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "match_live".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_values_defaults()
{
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "snapshot.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "menu_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "training_idle".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "menu_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "match_live".to_string(),
            output_path: PathBuf::from("snapshot.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_series_defaults()
{
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "series-dir".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "menu_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "training_idle".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "menu_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "match_live".to_string(),
            output_directory: PathBuf::from("series-dir"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_series()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "series-dir".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory: PathBuf::from("series-dir"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_series()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "left-series".to_string(),
        "right-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory: PathBuf::from("left-series"),
            right_directory: PathBuf::from("right-series"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_experiment_defaults()
{
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment"
            .to_string(),
        "hypothesis-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "rollup-experiments".to_string(),
        "5".to_string(),
        "250".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
            root_directory: PathBuf::from("hypothesis-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "menu_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "training_idle".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "menu_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "match_live".to_string(),
            output_root: PathBuf::from("rollup-experiments"),
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_experiments()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiments"
            .to_string(),
        "rollup-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiments {
            root_directory: PathBuf::from("rollup-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pairs()
{
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs"
            .to_string(),
        "rollup-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("rollup-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pairs()
{
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs"
            .to_string(),
        "rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "menu_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "training_idle".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "menu_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "match_live".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "menu_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "training_idle".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "menu_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "grand_finals".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators_defaults()
{
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators"
            .to_string(),
        "rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory: PathBuf::from("rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "menu_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "training_idle".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "menu_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "match_live".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "menu_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "training_idle".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "menu_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "grand_finals".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_candidates_command_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-candidates".to_string(),
        "probe-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "watch-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidates {
            root_directory: PathBuf::from("probe-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            series_directory: PathBuf::from("watch-series"),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_experiment_command_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-experiment".to_string(),
        "probe-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "state-candidates".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
            root_directory: PathBuf::from("probe-experiments"),
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            output_root: PathBuf::from("state-candidates"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_experiments_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-experiments".to_string(),
        "state-candidate-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateExperiments {
            root_directory: PathBuf::from("state-candidate-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pairs_command() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pairs".to_string(),
        "state-candidate-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
            root_directory: PathBuf::from("state-candidate-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs_command() {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pairs".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "training_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "match_live".to_string(),
        }
    );
}

#[test]
fn parse_synthesize_yuzu_focused_region_byte_probe_state_model_defaults() {
    let args = vec![
        "synthesize-yuzu-focused-region-byte-probe-state-model".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "match_live".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_synthesize_yuzu_focused_region_byte_probe_state_model_with_limits() {
    let args = vec![
        "synthesize-yuzu-focused-region-byte-probe-state-model".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "match_live".to_string(),
        "6".to_string(),
        "12".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
            root_directory: PathBuf::from("state-candidate-experiments"),
            baseline_label: "menu_idle".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            top_regions: 6,
            top_offsets_per_region: 12,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_model_watchlist_values_defaults() {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values".to_string(),
        "state-model.json".to_string(),
        "snapshot.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateModelWatchlistValues {
            input_path: PathBuf::from("state-model.json"),
            output_path: PathBuf::from("snapshot.json"),
            mod_name: None,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_active_state_signal_manifest_values_defaults() {
    let args = vec![
        "snapshot-yuzu-active-state-signal-manifest-values".to_string(),
        "active-state-signals.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuActiveStateSignalManifestValues {
            output_path: PathBuf::from("active-state-signals.json"),
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_active_state_signal_manifest_series_defaults() {
    let args = vec![
        "capture-yuzu-active-state-signal-manifest-series".to_string(),
        "active-state-signals".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuActiveStateSignalManifestSeries {
            output_directory: PathBuf::from("active-state-signals"),
            count: 5,
            interval_ms: 250,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_active_state_signal_manifest_series() {
    let args = vec![
        "summarize-yuzu-active-state-signal-manifest-series".to_string(),
        "active-state-signals".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuActiveStateSignalManifestSeries {
            directory: PathBuf::from("active-state-signals"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_model_watchlist_series_defaults() {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-model-watchlist-series".to_string(),
        "state-model.json".to_string(),
        "state-model-series".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
            input_path: PathBuf::from("state-model.json"),
            output_directory: PathBuf::from("state-model-series"),
            count: 5,
            interval_ms: 250,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_model_watchlist_series() {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-model-watchlist-series".to_string(),
        "state-model-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
            directory: PathBuf::from("state-model-series"),
        }
    );
}

#[test]
fn parse_analyze_yuzu_focused_region_byte_probe_state_model_defaults() {
    let args = vec![
        "analyze-yuzu-focused-region-byte-probe-state-model".to_string(),
        "state-model.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuFocusedRegionByteProbeStateModel {
            input_path: PathBuf::from("state-model.json"),
            series_directory: None,
        }
    );
}

#[test]
fn parse_analyze_yuzu_focused_region_byte_probe_state_model_with_series_directory() {
    let args = vec![
        "analyze-yuzu-focused-region-byte-probe-state-model".to_string(),
        "state-model.json".to_string(),
        "state-model-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::AnalyzeYuzuFocusedRegionByteProbeStateModel {
            input_path: PathBuf::from("state-model.json"),
            series_directory: Some(PathBuf::from("state-model-series")),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators_defaults() {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators".to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "training_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "match_live".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_values_defaults(
) {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values"
            .to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "snapshot.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "training_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "match_live".to_string(),
            output_path: PathBuf::from("snapshot.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_series_defaults(
) {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series"
            .to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "state-candidate-series".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "training_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "match_live".to_string(),
            output_directory: PathBuf::from("state-candidate-series"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_series() {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series"
            .to_string(),
        "left-series".to_string(),
        "right-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
            left_directory: PathBuf::from("left-series"),
            right_directory: PathBuf::from("right-series"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_defaults(
) {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment"
            .to_string(),
        "state-candidate-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "5".to_string(),
        "250".to_string(),
        "1000".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
            root_directory: PathBuf::from("state-candidate-experiments"),
            left_baseline_label: "menu_idle".to_string(),
            left_target_label: "training_idle".to_string(),
            right_baseline_label: "menu_idle".to_string(),
            right_target_label: "match_live".to_string(),
            output_root: PathBuf::from("state-candidate-discriminator-experiments"),
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiments(
) {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiments"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiments {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
) {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
) {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "training_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "match_live".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "training_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "grand_finals".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
) {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminators"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "4".to_string(),
        "8".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "training_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "match_live".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "training_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "grand_finals".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_values(
) {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "live.json".to_string(),
        "4".to_string(),
        "8".to_string(),
        "main".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "training_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "match_live".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "training_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "grand_finals".to_string(),
            output_path: PathBuf::from("live.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: Some("main".to_string()),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
) {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "series".to_string(),
        "5".to_string(),
        "250".to_string(),
        "4".to_string(),
        "8".to_string(),
        "main".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "training_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "match_live".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "training_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "grand_finals".to_string(),
            output_directory: PathBuf::from("series"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: Some("main".to_string()),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
) {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory: PathBuf::from("series"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
) {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series"
            .to_string(),
        "left-series".to_string(),
        "right-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory: PathBuf::from("left-series"),
            right_directory: PathBuf::from("right-series"),
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment(
) {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment"
            .to_string(),
        "state-candidate-discriminator-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "output-root".to_string(),
        "5".to_string(),
        "250".to_string(),
        "1000".to_string(),
        "4".to_string(),
        "8".to_string(),
        "main".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
            root_directory: PathBuf::from("state-candidate-discriminator-experiments"),
            left_left_baseline_label: "menu_idle".to_string(),
            left_left_target_label: "training_idle".to_string(),
            left_right_baseline_label: "menu_idle".to_string(),
            left_right_target_label: "match_live".to_string(),
            right_left_baseline_label: "menu_idle".to_string(),
            right_left_target_label: "training_idle".to_string(),
            right_right_baseline_label: "menu_idle".to_string(),
            right_right_target_label: "grand_finals".to_string(),
            output_root: PathBuf::from("output-root"),
            count: 5,
            interval_ms: 250,
            pause_ms: 1000,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: Some("main".to_string()),
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiments(
) {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiments"
            .to_string(),
        "state-candidate-discriminator-rollup-experiments".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiments {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
) {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs"
            .to_string(),
        "state-candidate-discriminator-rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "top_8".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "training_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "match_live".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "training_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "grand_finals".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "training_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "match_live".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "training_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "top_8".to_string(),
        }
    );
}

#[test]
fn parse_recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
) {
    let args = vec![
        "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators"
            .to_string(),
        "state-candidate-discriminator-rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "top_8".to_string(),
        "4".to_string(),
        "8".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory: PathBuf::from("state-candidate-discriminator-rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "training_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "match_live".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "training_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "grand_finals".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "training_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "match_live".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "training_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "top_8".to_string(),
            top_regions: 4,
            top_offsets_per_region: 8,
        }
    );
}

#[test]
fn parse_snapshot_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_values_defaults(
) {
    let args = vec![
        "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values".to_string(),
        "rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "state-candidate-rollup-live.json".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory: PathBuf::from("rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "menu_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "training_idle".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "menu_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "match_live".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "menu_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "training_idle".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "menu_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "grand_finals".to_string(),
            output_path: PathBuf::from("state-candidate-rollup-live.json"),
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_series_defaults(
) {
    let args = vec![
        "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series".to_string(),
        "rollup-experiments".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "match_live".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "training_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "menu_idle".to_string(),
        "grand_finals".to_string(),
        "state-candidate-rollup-series".to_string(),
        "5".to_string(),
        "250".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory: PathBuf::from("rollup-experiments"),
            left_left_left_baseline_label: "menu_idle".to_string(),
            left_left_left_target_label: "menu_idle".to_string(),
            left_left_right_baseline_label: "menu_idle".to_string(),
            left_left_right_target_label: "training_idle".to_string(),
            left_right_left_baseline_label: "menu_idle".to_string(),
            left_right_left_target_label: "menu_idle".to_string(),
            left_right_right_baseline_label: "menu_idle".to_string(),
            left_right_right_target_label: "match_live".to_string(),
            right_left_left_baseline_label: "menu_idle".to_string(),
            right_left_left_target_label: "menu_idle".to_string(),
            right_left_right_baseline_label: "menu_idle".to_string(),
            right_left_right_target_label: "training_idle".to_string(),
            right_right_left_baseline_label: "menu_idle".to_string(),
            right_right_left_target_label: "menu_idle".to_string(),
            right_right_right_baseline_label: "menu_idle".to_string(),
            right_right_right_target_label: "grand_finals".to_string(),
            output_directory: PathBuf::from("state-candidate-rollup-series"),
            count: 5,
            interval_ms: 250,
            top_regions: 4,
            top_offsets_per_region: 8,
            mod_name: None,
        }
    );
}

#[test]
fn parse_summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_series(
) {
    let args = vec![
        "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series".to_string(),
        "state-candidate-rollup-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory: PathBuf::from("state-candidate-rollup-series"),
        }
    );
}

#[test]
fn parse_compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_series(
) {
    let args = vec![
        "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series".to_string(),
        "left-rollup-series".to_string(),
        "right-rollup-series".to_string(),
    ];
    let command = parse_command(&args).expect("parse");

    assert_eq!(
        command,
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory: PathBuf::from("left-rollup-series"),
            right_directory: PathBuf::from("right-rollup-series"),
        }
    );
}
