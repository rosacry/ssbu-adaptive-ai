use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use super::{
    analyze_yuzu_focused_region_byte_probe_state_model,
    default_yuzu_discovery_runs_root,
    load_yuzu_discovery_next_capture_execution_reports,
    load_yuzu_focused_region_byte_experiment_reports,
    load_yuzu_focused_region_byte_probe_live_experiment_reports,
    load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports,
    load_and_summarize_yuzu_focused_region_byte_probe_state_model_snapshot_directory,
    summarize_yuzu_focused_region_byte_experiment_label_reports,
    summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports,
    summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports,
    synthesize_yuzu_focused_region_byte_probe_state_model,
};
use crate::{
    host::{self, EmulatorProcessInfo, YuzuSessionSummary},
    util::current_unix_ms,
};

const FOCUSED_BYTE_EXPERIMENTS_DIR_NAME: &str = "ssbu-focused-byte-experiments";
const LIVE_PROBE_EXPERIMENTS_DIR_NAME: &str = "ssbu-live-probe-experiments";
const STATE_CANDIDATE_EXPERIMENTS_DIR_NAME: &str = "ssbu-state-candidate-experiments";
const MEMORY_EXPERIMENTS_DIR_NAME: &str = "ssbu-yuzu-memory-experiments";
const DEFAULT_BASELINE_LABEL: &str = "menu_idle_smoke";
const DEFAULT_TRAINING_LABEL: &str = "training_idle";
const DEFAULT_MATCH_LABEL: &str = "match_live";
const DEFAULT_TRAINING_ACTIVE_LABEL: &str = "training_active";
const STATE_MODEL_WATCH_SERIES_DIR_NAME: &str = "ssbu-state-model-watch-series";

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryLabelPairCount {
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) live_probe_experiment_count: usize,
    pub(crate) state_candidate_experiment_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryLabelCount {
    pub(crate) label: String,
    pub(crate) focused_byte_experiment_count: usize,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryRootStatus {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) exists: bool,
    pub(crate) experiment_count: usize,
    pub(crate) label_pair_count: usize,
    pub(crate) label_pairs: Vec<YuzuDiscoveryLabelPairCount>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub(crate) struct YuzuDiscoveryNextCaptureRecommendation {
    pub(crate) stage: String,
    pub(crate) baseline_label: String,
    pub(crate) target_label: String,
    pub(crate) rationale: String,
    pub(crate) required_game_state: String,
    pub(crate) operator_steps: Vec<String>,
    pub(crate) report_path: Option<PathBuf>,
    pub(crate) source_report_path: Option<PathBuf>,
    pub(crate) memory_experiment_root: PathBuf,
    pub(crate) focused_byte_root: PathBuf,
    pub(crate) live_probe_root: PathBuf,
    pub(crate) state_candidate_root: PathBuf,
    pub(crate) suggested_commands: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuDiscoverySessionOverview {
    pub(crate) process_count: usize,
    pub(crate) selected_process: Option<EmulatorProcessInfo>,
    pub(crate) ultimate_window_detected: bool,
    pub(crate) module_count: usize,
    pub(crate) plugin_deployed: bool,
    pub(crate) config_exists: bool,
    pub(crate) observation_tracing_enabled: bool,
    pub(crate) target_plugin_path: Option<String>,
    pub(crate) target_data_root: Option<String>,
    pub(crate) target_config_path: Option<String>,
    pub(crate) target_observations_root: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct YuzuDiscoveryStatusReport {
    pub(crate) generated_at_unix_ms: u64,
    pub(crate) temp_root: PathBuf,
    pub(crate) session: Option<YuzuDiscoverySessionOverview>,
    pub(crate) session_error: Option<String>,
    pub(crate) roots: Vec<YuzuDiscoveryRootStatus>,
    pub(crate) focused_byte_labels: Vec<YuzuDiscoveryLabelCount>,
    pub(crate) labels: Vec<String>,
    pub(crate) label_pairs: Vec<YuzuDiscoveryLabelPairCount>,
    pub(crate) next_capture: Option<YuzuDiscoveryNextCaptureRecommendation>,
}

fn summarize_yuzu_discovery_session(session: YuzuSessionSummary) -> YuzuDiscoverySessionOverview {
    YuzuDiscoverySessionOverview {
        process_count: session.processes.len(),
        selected_process: session.selected_process,
        ultimate_window_detected: session.ultimate_window_detected,
        module_count: session.module_count,
        plugin_deployed: session.plugin_deployed,
        config_exists: session.config_exists,
        observation_tracing_enabled: session.observation_tracing_enabled,
        target_plugin_path: session.target_plugin_path,
        target_data_root: session.target_data_root,
        target_config_path: session.target_config_path,
        target_observations_root: session.target_observations_root,
    }
}

fn quote_shell_arg(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

fn generic_next_step_command() -> String {
    "cargo run -p telemetry_cli -- capture-yuzu-discovery-next-step".to_string()
}

fn describe_required_game_state(stage: &str, baseline_label: &str, target_label: &str) -> String {
    match stage {
        "focused_byte_label_assignment" => "no specific game state required".to_string(),
        "focused_byte_label_capture" => match target_label {
            "menu_idle_smoke" => {
                "Ultimate open on the main Smash menu with the scene idle and no cursor movement"
                    .to_string()
            }
            "training_idle" => {
                "Ultimate open in training mode, idle on stage with no inputs during capture"
                    .to_string()
            }
            "match_live" => {
                "Ultimate open in an actual live match during the capture window".to_string()
            }
            _ => format!("Ultimate open in the target state matching '{target_label}'"),
        },
        "live_probe_capture" => format!(
            "start in '{baseline_label}', then move Ultimate into '{target_label}' during the capture pause"
        ),
        "memory_transition_capture" => format!(
            "start in '{baseline_label}', then move Ultimate into '{target_label}' during the capture pause"
        ),
        "state_candidate_capture" => {
            format!("hold Ultimate in '{target_label}' while the short live series is captured")
        }
        _ => "inspect the current recommendation before capture".to_string(),
    }
}

fn describe_operator_steps(stage: &str, baseline_label: &str, target_label: &str) -> Vec<String> {
    match stage {
        "focused_byte_label_assignment" => vec![
            "No live emulator action is required.".to_string(),
            "The command will label the most recent unlabeled focused-byte report.".to_string(),
        ],
        "focused_byte_label_capture" => match target_label {
            "menu_idle_smoke" => vec![
                "Open Ultimate on the main Smash menu.".to_string(),
                "Leave the menu scene idle with no cursor movement or inputs.".to_string(),
                "Run the capture and keep the scene stable until it finishes.".to_string(),
            ],
            "training_idle" => vec![
                "Open Ultimate in training mode.".to_string(),
                "Place the character on stage and leave the game idle with no inputs."
                    .to_string(),
                "Run the capture and keep the scene stable until it finishes.".to_string(),
            ],
            "match_live" => vec![
                "Open an actual live match in Ultimate.".to_string(),
                "Run the capture while normal match play is active.".to_string(),
                "Do not pause or return to menus until the capture completes.".to_string(),
            ],
            _ => vec![
                format!("Open Ultimate in the target state '{target_label}'."),
                "Run the capture and keep the state stable until it finishes.".to_string(),
            ],
        },
        "live_probe_capture" => vec![
            format!("Before starting, place Ultimate in the baseline state '{baseline_label}'."),
            "Run the capture command and let it take the baseline snapshot immediately."
                .to_string(),
            format!(
                "During the extended pause, move Ultimate into the target state '{target_label}' and leave it stable before the target snapshot."
            ),
        ],
        "memory_transition_capture" => vec![
            format!("Before starting, place Ultimate in the baseline state '{baseline_label}'."),
            "Run the capture command and let it take the baseline memory snapshots immediately."
                .to_string(),
            format!(
                "During the extended pause, move Ultimate into the target state '{target_label}' and leave it stable before the target memory snapshots."
            ),
        ],
        "state_candidate_capture" => vec![
            format!("Open Ultimate directly in the target state '{target_label}'."),
            "Run the capture and keep the scene stable for the full short live series."
                .to_string(),
        ],
        _ => vec!["Inspect the recommended stage before running the capture.".to_string()],
    }
}

fn describe_target_only_memory_required_game_state(
    baseline_label: &str,
    target_label: &str,
) -> String {
    match target_label {
        DEFAULT_TRAINING_ACTIVE_LABEL => format!(
            "hold Ultimate in '{target_label}' while a repeatable movement, attack, or defensive loop remains active for the target memory snapshot, using the existing '{baseline_label}' baseline source"
        ),
        _ => format!(
            "hold Ultimate in '{target_label}' while the target memory snapshot is captured from the existing '{baseline_label}' baseline source"
        ),
    }
}

fn describe_target_only_memory_operator_steps(target_label: &str) -> Vec<String> {
    match target_label {
        DEFAULT_TRAINING_ACTIVE_LABEL => vec![
            "Open Ultimate directly in training mode.".to_string(),
            "Start a repeatable active loop such as dash in and out, short-hop aerials, shielding, rolling, or a training recording/CPU routine.".to_string(),
            "Run the capture and keep that active pattern going until the target memory snapshot completes.".to_string(),
        ],
        _ => vec![
            format!("Open Ultimate directly in the target state '{target_label}'."),
            "Run the capture and keep the scene stable until the target memory snapshot completes."
                .to_string(),
        ],
    }
}

fn default_root(name: &str) -> PathBuf {
    env::temp_dir().join(name)
}

fn append_pair_count(
    pairs: &mut BTreeMap<(String, String), YuzuDiscoveryLabelPairCount>,
    baseline_label: &str,
    target_label: &str,
    live_probe_experiment_count: usize,
    state_candidate_experiment_count: usize,
) {
    let entry = pairs
        .entry((baseline_label.to_string(), target_label.to_string()))
        .or_insert_with(|| YuzuDiscoveryLabelPairCount {
            baseline_label: baseline_label.to_string(),
            target_label: target_label.to_string(),
            live_probe_experiment_count: 0,
            state_candidate_experiment_count: 0,
        });
    entry.live_probe_experiment_count += live_probe_experiment_count;
    entry.state_candidate_experiment_count += state_candidate_experiment_count;
}

fn focused_byte_report_recency(
    report: &super::YuzuFocusedRegionByteExperimentCaptureReport,
) -> u64 {
    report
        .result
        .target
        .summary
        .latest_captured_at_unix_ms
        .or(report.result.baseline.summary.latest_captured_at_unix_ms)
        .or(report.result.target.summary.earliest_captured_at_unix_ms)
        .or(report.result.baseline.summary.earliest_captured_at_unix_ms)
        .unwrap_or(0)
}

fn build_focused_byte_source_report_paths(
    reports: &[(PathBuf, super::YuzuFocusedRegionByteExperimentCaptureReport)],
) -> BTreeMap<String, PathBuf> {
    let mut entries = BTreeMap::<String, (u64, PathBuf)>::new();
    for (_report_path, report) in reports {
        let Some(label) = report.experiment_label.as_ref() else {
            continue;
        };
        let recency = focused_byte_report_recency(report);
        let replace = entries
            .get(label)
            .is_none_or(|(current_recency, _)| recency >= *current_recency);
        if replace {
            entries.insert(label.clone(), (recency, report.source_report_path.clone()));
        }
    }
    entries
        .into_iter()
        .map(|(label, (_recency, source_report_path))| (label, source_report_path))
        .collect()
}

fn build_focused_byte_label_recency_map(
    summary: &super::YuzuFocusedRegionByteExperimentLabelInventorySummary,
) -> BTreeMap<String, u64> {
    summary
        .groups
        .iter()
        .filter_map(|group| {
            group
                .latest_captured_at_unix_ms
                .map(|recency| (group.label.clone(), recency))
        })
        .collect()
}

fn collect_report_paths(root: &PathBuf, report_name: &str) -> Result<Vec<PathBuf>, String> {
    let mut stack = vec![root.clone()];
    let mut report_paths = Vec::new();

    while let Some(directory) = stack.pop() {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) => {
                return Err(format!(
                    "failed to enumerate discovery root {}: {error}",
                    directory.display()
                ))
            }
        };

        for entry in entries {
            let path = entry
                .map_err(|error| {
                    format!(
                        "failed to enumerate discovery root {}: {error}",
                        directory.display()
                    )
                })?
                .path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(report_name))
            {
                report_paths.push(path);
            }
        }
    }

    report_paths.sort();
    Ok(report_paths)
}

fn yuzu_memory_experiment_report_recency(
    report: &crate::yuzu_memory::YuzuMemoryExperimentCaptureReport,
) -> u64 {
    report
        .result
        .target
        .summary
        .latest_captured_at_unix_ms
        .or(report.result.target.summary.earliest_captured_at_unix_ms)
        .or(report.result.baseline.summary.latest_captured_at_unix_ms)
        .or(report.result.baseline.summary.earliest_captured_at_unix_ms)
        .unwrap_or(0)
}

fn load_yuzu_memory_experiment_reports(
    root: &PathBuf,
) -> Result<Vec<(PathBuf, crate::yuzu_memory::YuzuMemoryExperimentCaptureReport)>, String> {
    if !root.exists() {
        return Ok(Vec::new());
    }

    collect_report_paths(root, "report.json")?
        .into_iter()
        .filter_map(|path| {
            let bytes = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                Err(_) => return None,
            };
            let report = match serde_json::from_slice::<crate::yuzu_memory::YuzuMemoryExperimentCaptureReport>(&bytes) {
                Ok(report) => report,
                Err(_) => {
                    let transition = match serde_json::from_slice::<crate::yuzu_memory::YuzuMemoryTransitionCaptureReport>(&bytes) {
                        Ok(report) => report,
                        Err(_) => return None,
                    };
                    let experiment_directory = path.parent()?.to_path_buf();
                    crate::yuzu_memory::YuzuMemoryExperimentCaptureReport {
                        experiment_directory: experiment_directory.clone(),
                        baseline_directory: experiment_directory.join("baseline"),
                        target_directory: experiment_directory.join("target"),
                        status_path: experiment_directory.join("status.json"),
                        report_path: path.clone(),
                        result: transition,
                    }
                }
            };
            Some(Ok((path, report)))
        })
        .collect()
}

fn latest_yuzu_memory_experiment_report_path(
    reports: &[(PathBuf, crate::yuzu_memory::YuzuMemoryExperimentCaptureReport)],
) -> Option<PathBuf> {
    reports
        .iter()
        .max_by(|left, right| {
            yuzu_memory_experiment_report_recency(&left.1)
                .cmp(&yuzu_memory_experiment_report_recency(&right.1))
                .then_with(|| left.0.cmp(&right.0))
        })
        .map(|(path, _report)| path.clone())
}

fn build_memory_experiment_baseline_source_paths(
    reports: &[(PathBuf, super::YuzuDiscoveryNextCaptureExecutionReport)],
) -> BTreeMap<PathBuf, PathBuf> {
    let mut entries = BTreeMap::new();

    for (_report_path, report) in reports {
        if report.plan.stage != "memory_transition_capture" || report.error.is_some() {
            continue;
        }
        let Some(source_report_path) = report.plan.source_report_path.as_ref() else {
            continue;
        };
        let Some(result) = report.result.as_ref() else {
            continue;
        };
        let Some(memory_report_path) = result.get("report_path").and_then(|value| value.as_str())
        else {
            continue;
        };
        entries.insert(PathBuf::from(memory_report_path), source_report_path.clone());
    }

    entries
}

fn build_memory_experiment_pair_report_paths(
    reports: &[(PathBuf, super::YuzuDiscoveryNextCaptureExecutionReport)],
) -> BTreeMap<(String, String), PathBuf> {
    let mut entries = BTreeMap::<(String, String), (u64, PathBuf)>::new();

    for (_report_path, report) in reports {
        if report.plan.stage != "memory_transition_capture" || report.error.is_some() {
            continue;
        }
        let Some(result) = report.result.as_ref() else {
            continue;
        };
        let Some(memory_report_path) = result.get("report_path").and_then(|value| value.as_str())
        else {
            continue;
        };
        let key = (
            report.plan.baseline_label.clone(),
            report.plan.target_label.clone(),
        );
        let recency = report.status_before.generated_at_unix_ms;
        let replace = entries
            .get(&key)
            .is_none_or(|(current_recency, _)| recency >= *current_recency);
        if replace {
            entries.insert(key, (recency, PathBuf::from(memory_report_path)));
        }
    }

    entries
        .into_iter()
        .map(|(key, (_recency, report_path))| (key, report_path))
        .collect()
}

fn latest_unlabeled_focused_byte_report_path(
    reports: &[(PathBuf, super::YuzuFocusedRegionByteExperimentCaptureReport)],
) -> Option<PathBuf> {
    reports
        .iter()
        .filter(|(_report_path, report)| report.experiment_label.is_none())
        .max_by(|left, right| {
            focused_byte_report_recency(&left.1)
                .cmp(&focused_byte_report_recency(&right.1))
                .then_with(|| left.0.cmp(&right.0))
        })
        .map(|(report_path, _report)| report_path.clone())
}

fn has_focused_byte_label(focused_byte_labels: &[YuzuDiscoveryLabelCount], label: &str) -> bool {
    focused_byte_labels.iter().any(|entry| entry.label == label)
}

fn find_label_pair<'a>(
    label_pairs: &'a [YuzuDiscoveryLabelPairCount],
    baseline_label: &str,
    target_label: &str,
) -> Option<&'a YuzuDiscoveryLabelPairCount> {
    label_pairs.iter().find(|pair| {
        pair.baseline_label == baseline_label && pair.target_label == target_label
    })
}

fn has_usable_live_probe_coverage(
    live_probe_summary: &super::YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    focused_byte_label_recency: &BTreeMap<String, u64>,
    baseline_label: &str,
    target_label: &str,
) -> bool {
    live_probe_summary.groups.iter().any(|group| {
        let required_recency = focused_byte_label_recency
            .get(baseline_label)
            .copied()
            .unwrap_or(0)
            .max(
                focused_byte_label_recency
                    .get(target_label)
                    .copied()
                    .unwrap_or(0),
            );
        group.baseline_label == baseline_label
            && group.target_label == target_label
            && group.total_differing_offset_count > 0
            && group.total_differing_byte_count > 0
            && group.latest_captured_at_unix_ms >= required_recency
    })
}

fn select_preferred_baseline_label(
    focused_byte_labels: &[YuzuDiscoveryLabelCount],
    label_pairs: &[YuzuDiscoveryLabelPairCount],
) -> Option<String> {
    if focused_byte_labels
        .iter()
        .any(|entry| entry.label == DEFAULT_BASELINE_LABEL)
    {
        return Some(DEFAULT_BASELINE_LABEL.to_string());
    }

    let mut scores = BTreeMap::<String, usize>::new();
    for entry in focused_byte_labels {
        *scores.entry(entry.label.clone()).or_default() += entry.focused_byte_experiment_count;
    }
    for pair in label_pairs {
        *scores.entry(pair.baseline_label.clone()).or_default() +=
            pair.live_probe_experiment_count * 100 + pair.state_candidate_experiment_count * 1000;
    }

    scores
        .into_iter()
        .max_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(&left.0)))
        .map(|(label, _score)| label)
}

fn select_latest_known_source_report_path(
    focused_byte_labels: &[YuzuDiscoveryLabelCount],
    focused_byte_label_recency: &BTreeMap<String, u64>,
    focused_byte_source_reports: &BTreeMap<String, PathBuf>,
    latest_memory_source: Option<&PathBuf>,
) -> Option<PathBuf> {
    if let Some(latest_memory_source) = latest_memory_source {
        return Some(latest_memory_source.clone());
    }

    focused_byte_labels
        .iter()
        .filter_map(|entry| {
            focused_byte_source_reports
                .get(&entry.label)
                .cloned()
                .map(|path| {
                    (
                        focused_byte_label_recency
                            .get(&entry.label)
                            .copied()
                            .unwrap_or(0),
                        path,
                        entry.label.clone(),
                    )
                })
        })
        .max_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| right.1.cmp(&left.1))
                .then_with(|| right.2.cmp(&left.2))
        })
        .map(|(_recency, path, _label)| path)
}

fn recommended_transition_pause_ms_for_target(target_label: &str) -> u64 {
    if target_label == DEFAULT_MATCH_LABEL {
        super::DEFAULT_DISCOVERY_MATCH_TRANSITION_PAUSE_MS
    } else {
        super::DEFAULT_DISCOVERY_TRANSITION_PAUSE_MS
    }
}

pub(crate) fn recommend_next_yuzu_discovery_capture(
    focused_byte_labels: &[YuzuDiscoveryLabelCount],
    label_pairs: &[YuzuDiscoveryLabelPairCount],
    live_probe_summary: &super::YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary,
    focused_byte_label_recency: &BTreeMap<String, u64>,
    focused_byte_source_reports: &BTreeMap<String, PathBuf>,
    memory_experiment_baseline_sources: &BTreeMap<PathBuf, PathBuf>,
    memory_experiment_pair_reports: &BTreeMap<(String, String), PathBuf>,
    latest_unlabeled_focused_byte_report: Option<&PathBuf>,
    memory_experiment_root: &PathBuf,
    focused_byte_root: &PathBuf,
    live_probe_root: &PathBuf,
    state_candidate_root: &PathBuf,
) -> Option<YuzuDiscoveryNextCaptureRecommendation> {
    if focused_byte_labels.is_empty() {
        let report_path = latest_unlabeled_focused_byte_report?;
        return Some(YuzuDiscoveryNextCaptureRecommendation {
            stage: "focused_byte_label_assignment".to_string(),
            baseline_label: DEFAULT_BASELINE_LABEL.to_string(),
            target_label: DEFAULT_BASELINE_LABEL.to_string(),
            rationale: "focused-byte experiments exist, but none of them are labeled yet".to_string(),
            required_game_state: describe_required_game_state(
                "focused_byte_label_assignment",
                DEFAULT_BASELINE_LABEL,
                DEFAULT_BASELINE_LABEL,
            ),
            operator_steps: describe_operator_steps(
                "focused_byte_label_assignment",
                DEFAULT_BASELINE_LABEL,
                DEFAULT_BASELINE_LABEL,
            ),
            report_path: Some(report_path.clone()),
            source_report_path: None,
            memory_experiment_root: memory_experiment_root.clone(),
            focused_byte_root: focused_byte_root.clone(),
            live_probe_root: live_probe_root.clone(),
            state_candidate_root: state_candidate_root.clone(),
            suggested_commands: vec![
                generic_next_step_command(),
                format!(
                    "cargo run -p telemetry_cli -- set-yuzu-focused-region-byte-experiment-label {} {}",
                    quote_shell_arg(&report_path.display().to_string()),
                    quote_shell_arg(DEFAULT_BASELINE_LABEL),
                ),
            ],
        });
    }

    let baseline_label = select_preferred_baseline_label(focused_byte_labels, label_pairs)?;

    for target_label in [DEFAULT_TRAINING_LABEL, DEFAULT_MATCH_LABEL] {
        if target_label == baseline_label {
            continue;
        }

        let latest_memory_source = memory_experiment_pair_reports
            .get(&(baseline_label.clone(), target_label.to_string()))
            .cloned();
        let latest_memory_baseline_source = latest_memory_source
            .as_ref()
            .and_then(|path| memory_experiment_baseline_sources.get(path));

        if let Some(latest_memory_source) = latest_memory_source.as_ref() {
            for label_to_refresh in [&baseline_label, target_label] {
                if *label_to_refresh == baseline_label && latest_memory_baseline_source.is_some() {
                    continue;
                }

                let label_needs_refresh = focused_byte_source_reports
                    .get(label_to_refresh)
                    .is_none_or(|path| path != latest_memory_source);
                if !label_needs_refresh {
                    continue;
                }

                return Some(YuzuDiscoveryNextCaptureRecommendation {
                    stage: "focused_byte_label_capture".to_string(),
                    baseline_label: baseline_label.clone(),
                    target_label: label_to_refresh.to_string(),
                    rationale: format!(
                        "a newer whole-memory transition source exists for '{baseline_label}' -> '{target_label}', so the focused-byte label '{label_to_refresh}' needs to be refreshed from that source"
                    ),
                    required_game_state: describe_required_game_state(
                        "focused_byte_label_capture",
                        &baseline_label,
                        label_to_refresh,
                    ),
                    operator_steps: describe_operator_steps(
                        "focused_byte_label_capture",
                        &baseline_label,
                        label_to_refresh,
                    ),
                    report_path: None,
                    source_report_path: Some(latest_memory_source.clone()),
                    memory_experiment_root: memory_experiment_root.clone(),
                    focused_byte_root: focused_byte_root.clone(),
                    live_probe_root: live_probe_root.clone(),
                    state_candidate_root: state_candidate_root.clone(),
                    suggested_commands: vec![
                        generic_next_step_command(),
                        format!(
                            "cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-experiment-with-label {} {} {} 4 5 250 1000",
                            quote_shell_arg(&latest_memory_source.display().to_string()),
                            quote_shell_arg(label_to_refresh),
                            quote_shell_arg(&focused_byte_root.display().to_string()),
                        ),
                    ],
                });
            }
        }

        if !has_focused_byte_label(focused_byte_labels, target_label) {
            let source_report_path = select_latest_known_source_report_path(
                focused_byte_labels,
                focused_byte_label_recency,
                focused_byte_source_reports,
                latest_memory_source.as_ref(),
            )?;
            return Some(YuzuDiscoveryNextCaptureRecommendation {
                stage: "focused_byte_label_capture".to_string(),
                baseline_label: baseline_label.clone(),
                target_label: target_label.to_string(),
                rationale: format!(
                    "the focused-byte baseline '{baseline_label}' exists, but the target label '{target_label}' has not been captured yet"
                ),
                required_game_state: describe_required_game_state(
                    "focused_byte_label_capture",
                    &baseline_label,
                    target_label,
                ),
                operator_steps: describe_operator_steps(
                    "focused_byte_label_capture",
                    &baseline_label,
                    target_label,
                ),
                report_path: None,
                source_report_path: Some(source_report_path.clone()),
                memory_experiment_root: memory_experiment_root.clone(),
                focused_byte_root: focused_byte_root.clone(),
                live_probe_root: live_probe_root.clone(),
                state_candidate_root: state_candidate_root.clone(),
                suggested_commands: vec![
                    generic_next_step_command(),
                    format!(
                        "cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-experiment-with-label {} {} {} 4 5 250 1000",
                        quote_shell_arg(&source_report_path.display().to_string()),
                        quote_shell_arg(target_label),
                        quote_shell_arg(&focused_byte_root.display().to_string()),
                    ),
                ],
            });
        }

        let pair = find_label_pair(label_pairs, &baseline_label, target_label);
        let has_live_probe_experiment = pair.is_some_and(|entry| entry.live_probe_experiment_count > 0);
        let has_usable_probe_coverage =
            has_usable_live_probe_coverage(
                live_probe_summary,
                focused_byte_label_recency,
                &baseline_label,
                target_label,
            );
        if !has_usable_probe_coverage && latest_memory_source.is_none() {
            let baseline_source_report_path = select_latest_known_source_report_path(
                focused_byte_labels,
                focused_byte_label_recency,
                focused_byte_source_reports,
                latest_memory_source.as_ref(),
            );
            let (required_game_state, operator_steps, rationale, suggested_commands) =
                if let Some(_source_report_path) = baseline_source_report_path.as_ref() {
                    (
                        describe_target_only_memory_required_game_state(
                            &baseline_label,
                            target_label,
                        ),
                        describe_target_only_memory_operator_steps(target_label),
                        format!(
                            "focused-byte labels exist for '{baseline_label}' and '{target_label}', but the live probe pair has no usable signal yet; reuse the existing '{baseline_label}' whole-memory source to capture a fresh target-side memory snapshot"
                        ),
                        vec![generic_next_step_command()],
                    )
                } else {
                    (
                        describe_required_game_state(
                            "memory_transition_capture",
                            &baseline_label,
                            target_label,
                        ),
                        describe_operator_steps(
                            "memory_transition_capture",
                            &baseline_label,
                            target_label,
                        ),
                        format!(
                            "focused-byte labels exist for '{baseline_label}' and '{target_label}', but no fresh whole-memory transition source has been captured for that pair yet"
                        ),
                        vec![
                            generic_next_step_command(),
                            format!(
                                "cargo run -p telemetry_cli -- capture-yuzu-memory-experiment {} 1 250 15000",
                                quote_shell_arg(&memory_experiment_root.display().to_string()),
                            ),
                        ],
                    )
                };
            return Some(YuzuDiscoveryNextCaptureRecommendation {
                stage: "memory_transition_capture".to_string(),
                baseline_label: baseline_label.clone(),
                target_label: target_label.to_string(),
                rationale,
                required_game_state,
                operator_steps,
                report_path: None,
                source_report_path: baseline_source_report_path,
                memory_experiment_root: memory_experiment_root.clone(),
                focused_byte_root: focused_byte_root.clone(),
                live_probe_root: live_probe_root.clone(),
                state_candidate_root: state_candidate_root.clone(),
                suggested_commands,
            });
        }
        if !has_live_probe_experiment || !has_usable_probe_coverage {
            return Some(YuzuDiscoveryNextCaptureRecommendation {
                stage: "live_probe_capture".to_string(),
                baseline_label: baseline_label.clone(),
                target_label: target_label.to_string(),
                rationale: format!(
                    "focused-byte labels exist for '{baseline_label}' and '{target_label}', but there is not yet a usable live probe capture for that label pair"
                ),
                required_game_state: describe_required_game_state(
                    "live_probe_capture",
                    &baseline_label,
                    target_label,
                ),
                operator_steps: describe_operator_steps(
                    "live_probe_capture",
                    &baseline_label,
                    target_label,
                ),
                report_path: None,
                source_report_path: None,
                memory_experiment_root: memory_experiment_root.clone(),
                focused_byte_root: focused_byte_root.clone(),
                live_probe_root: live_probe_root.clone(),
                state_candidate_root: state_candidate_root.clone(),
                suggested_commands: vec![
                    generic_next_step_command(),
                    format!(
                        "cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-experiment-for-labels {} {} {} {} {} 8 16",
                        quote_shell_arg(&focused_byte_root.display().to_string()),
                        quote_shell_arg(&baseline_label),
                        quote_shell_arg(target_label),
                        quote_shell_arg(&live_probe_root.display().to_string()),
                        recommended_transition_pause_ms_for_target(target_label),
                    ),
                ],
            });
        }

        if pair.is_none_or(|entry| entry.state_candidate_experiment_count == 0) {
            return Some(YuzuDiscoveryNextCaptureRecommendation {
                stage: "state_candidate_capture".to_string(),
                baseline_label: baseline_label.clone(),
                target_label: target_label.to_string(),
                rationale: format!(
                    "live probe coverage exists for '{baseline_label}' -> '{target_label}', but the state-candidate capture is still missing"
                ),
                required_game_state: describe_required_game_state(
                    "state_candidate_capture",
                    &baseline_label,
                    target_label,
                ),
                operator_steps: describe_operator_steps(
                    "state_candidate_capture",
                    &baseline_label,
                    target_label,
                ),
                report_path: None,
                source_report_path: None,
                memory_experiment_root: memory_experiment_root.clone(),
                focused_byte_root: focused_byte_root.clone(),
                live_probe_root: live_probe_root.clone(),
                state_candidate_root: state_candidate_root.clone(),
                suggested_commands: vec![
                    generic_next_step_command(),
                    format!(
                        "cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-experiment {} {} {} {} 5 250 4 8",
                        quote_shell_arg(&live_probe_root.display().to_string()),
                        quote_shell_arg(&baseline_label),
                        quote_shell_arg(target_label),
                        quote_shell_arg(&state_candidate_root.display().to_string()),
                    ),
                ],
            });
        }
    }

    None
}

pub(crate) fn recommend_state_model_follow_up_capture(
    baseline_label: &str,
    focused_byte_labels: &[YuzuDiscoveryLabelCount],
    state_candidate_summary: &super::YuzuFocusedRegionByteProbeStateCandidateLabelPairInventorySummary,
    latest_memory_source_report: Option<&PathBuf>,
    memory_experiment_root: &PathBuf,
    focused_byte_root: &PathBuf,
    live_probe_root: &PathBuf,
    state_candidate_root: &PathBuf,
) -> Option<YuzuDiscoveryNextCaptureRecommendation> {
    let has_training_pair = state_candidate_summary.groups.iter().any(|group| {
        group.baseline_label == baseline_label && group.target_label == DEFAULT_TRAINING_LABEL
    });
    let has_match_pair = state_candidate_summary.groups.iter().any(|group| {
        group.baseline_label == baseline_label && group.target_label == DEFAULT_MATCH_LABEL
    });
    if !has_training_pair || !has_match_pair {
        return None;
    }

    let model = synthesize_yuzu_focused_region_byte_probe_state_model(
        state_candidate_summary,
        baseline_label,
        DEFAULT_TRAINING_LABEL,
        DEFAULT_MATCH_LABEL,
        4,
        8,
    )
    .ok()?;
    let series_directory = default_root(STATE_MODEL_WATCH_SERIES_DIR_NAME);
    let series_summary = if series_directory.exists() {
        load_and_summarize_yuzu_focused_region_byte_probe_state_model_snapshot_directory(
            &series_directory,
        )
        .ok()
    } else {
        None
    };
    let decision = analyze_yuzu_focused_region_byte_probe_state_model(
        &PathBuf::from("discovery-state-model.json"),
        &model,
        if series_summary.is_some() {
            Some(&series_directory)
        } else {
            None
        },
        series_summary.as_ref(),
    )
    .ok()?;

    if decision.next_action.action != "capture_new_label" {
        return None;
    }

    let target_label = decision
        .next_action
        .suggested_target_label
        .unwrap_or_else(|| DEFAULT_TRAINING_ACTIVE_LABEL.to_string());
    if target_label == baseline_label
        || focused_byte_labels
            .iter()
            .any(|entry| entry.label == target_label)
    {
        return None;
    }

    Some(YuzuDiscoveryNextCaptureRecommendation {
        stage: "memory_transition_capture".to_string(),
        baseline_label: baseline_label.to_string(),
        target_label: target_label.clone(),
        rationale: decision.next_action.rationale,
        required_game_state: decision.next_action.required_game_state.unwrap_or_else(|| {
            describe_target_only_memory_required_game_state(baseline_label, &target_label)
        }),
        operator_steps: describe_target_only_memory_operator_steps(&target_label),
        report_path: None,
        source_report_path: latest_memory_source_report.cloned(),
        memory_experiment_root: memory_experiment_root.clone(),
        focused_byte_root: focused_byte_root.clone(),
        live_probe_root: live_probe_root.clone(),
        state_candidate_root: state_candidate_root.clone(),
        suggested_commands: vec![generic_next_step_command()],
    })
}

pub(crate) fn build_yuzu_discovery_status_report() -> Result<YuzuDiscoveryStatusReport, String> {
    let temp_root = env::temp_dir();
    let memory_experiment_root = default_root(MEMORY_EXPERIMENTS_DIR_NAME);
    let focused_byte_root = default_root(FOCUSED_BYTE_EXPERIMENTS_DIR_NAME);
    let live_probe_root = default_root(LIVE_PROBE_EXPERIMENTS_DIR_NAME);
    let state_candidate_root = default_root(STATE_CANDIDATE_EXPERIMENTS_DIR_NAME);

    let memory_experiment_reports = load_yuzu_memory_experiment_reports(&memory_experiment_root)?;
    let latest_memory_source_report =
        latest_yuzu_memory_experiment_report_path(&memory_experiment_reports);
    let discovery_run_reports =
        load_yuzu_discovery_next_capture_execution_reports(&default_yuzu_discovery_runs_root())?;
    let memory_experiment_baseline_sources =
        build_memory_experiment_baseline_source_paths(&discovery_run_reports);

    let focused_byte_reports = if focused_byte_root.exists() {
        load_yuzu_focused_region_byte_experiment_reports(&focused_byte_root)?
    } else {
        Vec::new()
    };
    let focused_byte_summary =
        summarize_yuzu_focused_region_byte_experiment_label_reports(&focused_byte_root, &focused_byte_reports);
    let live_probe_reports = if live_probe_root.exists() {
        load_yuzu_focused_region_byte_probe_live_experiment_reports(&live_probe_root)?
    } else {
        Vec::new()
    };
    let state_candidate_reports = if state_candidate_root.exists() {
        load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(&state_candidate_root)?
    } else {
        Vec::new()
    };

    let live_probe_summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
        &live_probe_root,
        &live_probe_reports,
    );
    let state_candidate_summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
            &state_candidate_root,
            &state_candidate_reports,
        );

    let mut pair_map = BTreeMap::<(String, String), YuzuDiscoveryLabelPairCount>::new();
    for group in &live_probe_summary.groups {
        append_pair_count(
            &mut pair_map,
            &group.baseline_label,
            &group.target_label,
            group.experiment_count,
            0,
        );
    }
    for group in &state_candidate_summary.groups {
        append_pair_count(
            &mut pair_map,
            &group.baseline_label,
            &group.target_label,
            0,
            group.experiment_count,
        );
    }

    let label_pairs = pair_map.into_values().collect::<Vec<_>>();
    let focused_byte_label_recency = build_focused_byte_label_recency_map(&focused_byte_summary);
    let focused_byte_labels = focused_byte_summary
        .groups
        .iter()
        .map(|group| YuzuDiscoveryLabelCount {
            label: group.label.clone(),
            focused_byte_experiment_count: group.experiment_count,
        })
        .collect::<Vec<_>>();
    let labels = focused_byte_labels
        .iter()
        .map(|entry| entry.label.clone())
        .chain(
            label_pairs
                .iter()
                .flat_map(|pair| [pair.baseline_label.clone(), pair.target_label.clone()]),
        )
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    let roots = vec![
        YuzuDiscoveryRootStatus {
            name: "memory_experiments".to_string(),
            path: memory_experiment_root.clone(),
            exists: memory_experiment_root.exists(),
            experiment_count: memory_experiment_reports.len(),
            label_pair_count: 0,
            label_pairs: Vec::new(),
        },
        YuzuDiscoveryRootStatus {
            name: "focused_byte_experiments".to_string(),
            path: focused_byte_root.clone(),
            exists: focused_byte_root.exists(),
            experiment_count: focused_byte_reports.len(),
            label_pair_count: 0,
            label_pairs: Vec::new(),
        },
        YuzuDiscoveryRootStatus {
            name: "live_probe_experiments".to_string(),
            path: live_probe_root.clone(),
            exists: live_probe_root.exists(),
            experiment_count: live_probe_reports.len(),
            label_pair_count: live_probe_summary.group_count,
            label_pairs: live_probe_summary
                .groups
                .iter()
                .map(|group| YuzuDiscoveryLabelPairCount {
                    baseline_label: group.baseline_label.clone(),
                    target_label: group.target_label.clone(),
                    live_probe_experiment_count: group.experiment_count,
                    state_candidate_experiment_count: 0,
                })
                .collect(),
        },
        YuzuDiscoveryRootStatus {
            name: "state_candidate_experiments".to_string(),
            path: state_candidate_root.clone(),
            exists: state_candidate_root.exists(),
            experiment_count: state_candidate_reports.len(),
            label_pair_count: state_candidate_summary.group_count,
            label_pairs: state_candidate_summary
                .groups
                .iter()
                .map(|group| YuzuDiscoveryLabelPairCount {
                    baseline_label: group.baseline_label.clone(),
                    target_label: group.target_label.clone(),
                    live_probe_experiment_count: 0,
                    state_candidate_experiment_count: group.experiment_count,
                })
                .collect(),
        },
    ];

    let (session, session_error) = match host::inspect_yuzu_session(None) {
        Ok(session) => (Some(summarize_yuzu_discovery_session(session)), None),
        Err(error) => (None, Some(format!("failed to inspect yuzu session: {error}"))),
    };

    let memory_experiment_pair_reports =
        build_memory_experiment_pair_report_paths(&discovery_run_reports);

    let next_capture = recommend_next_yuzu_discovery_capture(
        &focused_byte_labels,
        &label_pairs,
        &live_probe_summary,
        &focused_byte_label_recency,
        &build_focused_byte_source_report_paths(&focused_byte_reports),
        &memory_experiment_baseline_sources,
        &memory_experiment_pair_reports,
        latest_unlabeled_focused_byte_report_path(&focused_byte_reports).as_ref(),
        &memory_experiment_root,
        &focused_byte_root,
        &live_probe_root,
        &state_candidate_root,
    )
    .or_else(|| {
        let baseline_label = select_preferred_baseline_label(&focused_byte_labels, &label_pairs)?;
        recommend_state_model_follow_up_capture(
            &baseline_label,
            &focused_byte_labels,
            &state_candidate_summary,
            latest_memory_source_report.as_ref(),
            &memory_experiment_root,
            &focused_byte_root,
            &live_probe_root,
            &state_candidate_root,
        )
    });

    Ok(YuzuDiscoveryStatusReport {
        generated_at_unix_ms: current_unix_ms()?,
        temp_root,
        session,
        session_error,
        roots,
        focused_byte_labels,
        labels,
        label_pairs,
        next_capture,
    })
}
