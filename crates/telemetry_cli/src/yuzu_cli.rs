use std::{fs, path::PathBuf, thread, time::SystemTime};

use crate::cli::Command;
use crate::focused::*;
use crate::host::{self, inspect_yuzu_session};
use crate::util::prepare_json_capture_directory;
use crate::yuzu_memory::*;

const DEFAULT_AWAIT_YUZU_POLL_MS: u64 = 500;
const DISCOVERY_TRANSITION_UPDATE_INTERVAL_MS: u64 = 1000;

fn should_emit_transition_progress(remaining_ms: u64) -> bool {
    let remaining_seconds = remaining_ms.div_ceil(1000);
    remaining_seconds <= 5 || remaining_seconds.is_multiple_of(5)
}

fn execute_yuzu_memory_transition_capture_with_progress(
    plan: &YuzuDiscoveryNextCapturePlan,
    mod_name: Option<&str>,
) -> Result<YuzuMemoryExperimentCaptureReport, String> {
    if let Some(source_report_path) = plan.source_report_path.as_ref() {
        return execute_yuzu_memory_target_capture_with_source_baseline(
            plan,
            source_report_path,
            mod_name,
        );
    }

    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(&plan.memory_experiment_root)?;
    let mut status = YuzuMemoryExperimentStatus {
        phase: "capturing_baseline".to_string(),
        experiment_directory: experiment_directory.clone(),
        baseline_directory: baseline_directory.clone(),
        target_directory: target_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: elapsed_since(SystemTime::UNIX_EPOCH)?,
        baseline_snapshot_count: 0,
        target_snapshot_count: 0,
    };
    write_yuzu_experiment_status(&status)?;
    eprintln!("[telemetry_cli] Capturing baseline memory snapshot series now.");
    eprintln!(
        "[telemetry_cli] Full-memory discovery refresh uses {} snapshot(s) per side. Each snapshot can still take a few minutes.",
        plan.count
    );
    eprintln!(
        "[telemetry_cli] Stay on '{}' until the terminal explicitly says the baseline memory series is complete.",
        plan.baseline_label
    );

    let baseline =
        capture_yuzu_memory_series(&baseline_directory, plan.count, plan.interval_ms, mod_name)?;
    status.phase = "awaiting_target_transition".to_string();
    status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_experiment_status(&status)?;

    if plan.pause_ms > 0 {
        eprintln!(
            "[telemetry_cli] Baseline memory series complete for {} -> {}. Captured {} snapshots.",
            plan.baseline_label,
            plan.target_label,
            baseline.summary.snapshot_count
        );
        eprintln!(
            "[telemetry_cli] Move Ultimate into '{}' now. Waiting {} ms before the target memory series.",
            plan.target_label, plan.pause_ms
        );
        let started_at = SystemTime::now();
        let mut last_reported_remaining_ms = u64::MAX;
        loop {
            let waited_ms = elapsed_since(started_at)?;
            let remaining_ms = plan.pause_ms.saturating_sub(waited_ms);
            status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
            write_yuzu_experiment_status(&status)?;

            if remaining_ms == 0 {
                break;
            }

            if should_emit_transition_progress(remaining_ms)
                && remaining_ms < last_reported_remaining_ms
            {
                eprintln!(
                    "[telemetry_cli] {} -> {}: switch to '{}' now. {}s remaining before target memory series.",
                    plan.baseline_label,
                    plan.target_label,
                    plan.target_label,
                    remaining_ms.div_ceil(1000)
                );
                last_reported_remaining_ms = remaining_ms;
            }

            thread::sleep(std::time::Duration::from_millis(
                remaining_ms.min(DISCOVERY_TRANSITION_UPDATE_INTERVAL_MS),
            ));
        }
    }

    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
    write_yuzu_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Capturing target memory snapshot series now for {} -> {}.",
        plan.baseline_label, plan.target_label
    );

    let target =
        capture_yuzu_memory_series(&target_directory, plan.count, plan.interval_ms, mod_name)?;
    status.target_snapshot_count = target.summary.snapshot_count;
    let comparison = compare_yuzu_memory_snapshot_summaries(&baseline.summary, &target.summary);
    let report = YuzuMemoryTransitionCaptureReport {
        baseline,
        target,
        pause_ms: plan.pause_ms,
        comparison,
    };
    write_yuzu_transition_report(&report_path, &report)?;
    status.phase = "complete".to_string();
    status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
    write_yuzu_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Memory transition experiment complete for {} -> {}: {}",
        plan.baseline_label,
        plan.target_label,
        report_path.display()
    );

    Ok(YuzuMemoryExperimentCaptureReport {
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        report_path,
        result: report,
    })
}

fn clone_yuzu_memory_series_into_directory(
    source: &YuzuMemorySeriesCaptureReport,
    output_directory: &PathBuf,
) -> Result<YuzuMemorySeriesCaptureReport, String> {
    prepare_json_capture_directory(output_directory, "snapshot series")?;

    let source_reports = load_yuzu_memory_scan_reports(&source.snapshot_paths)?;
    let mut snapshot_paths = Vec::with_capacity(source_reports.len());
    for (index, report) in source_reports.iter().enumerate() {
        let snapshot_path = output_directory.join(snapshot_file_name(index, report));
        write_yuzu_memory_snapshot(&snapshot_path, report)?;
        snapshot_paths.push(snapshot_path);
    }

    let snapshots = load_yuzu_memory_snapshot_directory(output_directory)?;
    let summary = summarize_yuzu_memory_snapshots(output_directory, &snapshots);

    Ok(YuzuMemorySeriesCaptureReport {
        directory: output_directory.clone(),
        requested_count: source.requested_count,
        interval_ms: source.interval_ms,
        snapshot_paths,
        summary,
    })
}

fn execute_yuzu_memory_target_capture_with_source_baseline(
    plan: &YuzuDiscoveryNextCapturePlan,
    source_report_path: &PathBuf,
    mod_name: Option<&str>,
) -> Result<YuzuMemoryExperimentCaptureReport, String> {
    let source_report = read_yuzu_transition_source_report(source_report_path)?;
    let (experiment_directory, baseline_directory, target_directory, status_path, report_path) =
        build_yuzu_memory_experiment_paths(&plan.memory_experiment_root)?;
    let mut status = YuzuMemoryExperimentStatus {
        phase: "preparing_baseline_source".to_string(),
        experiment_directory: experiment_directory.clone(),
        baseline_directory: baseline_directory.clone(),
        target_directory: target_directory.clone(),
        status_path: status_path.clone(),
        report_path: report_path.clone(),
        last_updated_unix_ms: elapsed_since(SystemTime::UNIX_EPOCH)?,
        baseline_snapshot_count: 0,
        target_snapshot_count: 0,
    };
    write_yuzu_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Reusing existing baseline memory source from {}.",
        source_report_path.display()
    );
    eprintln!(
        "[telemetry_cli] Open Ultimate directly in '{}' and keep it stable while the target memory snapshot is captured.",
        plan.target_label
    );

    let baseline = clone_yuzu_memory_series_into_directory(&source_report.baseline, &baseline_directory)?;
    status.phase = "capturing_target".to_string();
    status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
    status.baseline_snapshot_count = baseline.summary.snapshot_count;
    write_yuzu_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Baseline source prepared for {} -> {}. Capturing target memory snapshot series now.",
        plan.baseline_label, plan.target_label
    );

    let target =
        capture_yuzu_memory_series(&target_directory, plan.count, plan.interval_ms, mod_name)?;
    status.target_snapshot_count = target.summary.snapshot_count;
    let comparison = compare_yuzu_memory_snapshot_summaries(&baseline.summary, &target.summary);
    let report = YuzuMemoryTransitionCaptureReport {
        baseline,
        target,
        pause_ms: 0,
        comparison,
    };
    write_yuzu_transition_report(&report_path, &report)?;
    status.phase = "complete".to_string();
    status.last_updated_unix_ms = elapsed_since(SystemTime::UNIX_EPOCH)?;
    write_yuzu_experiment_status(&status)?;
    eprintln!(
        "[telemetry_cli] Target-side memory refresh complete for {} -> {}: {}",
        plan.baseline_label,
        plan.target_label,
        report_path.display()
    );

    Ok(YuzuMemoryExperimentCaptureReport {
        experiment_directory,
        baseline_directory,
        target_directory,
        status_path,
        report_path,
        result: report,
    })
}

fn load_yuzu_focused_region_byte_probe_source(
    report_path: &PathBuf,
    top_offsets_per_region: usize,
) -> Result<
    (
        YuzuFocusedRegionByteExperimentCaptureReport,
        YuzuFocusedRegionByteSeriesAnalysis,
        YuzuFocusedRegionByteSeriesAnalysis,
    ),
    String,
> {
    let report = read_yuzu_focused_region_byte_experiment_report(report_path)?;
    let baseline_snapshots =
        load_yuzu_focused_region_byte_snapshot_directory(&report.result.baseline.directory)?;
    let target_snapshots =
        load_yuzu_focused_region_byte_snapshot_directory(&report.result.target.directory)?;
    let baseline_analysis = analyze_yuzu_focused_region_byte_snapshots(
        &report.result.baseline.directory,
        &baseline_snapshots,
        top_offsets_per_region,
    )?;
    let target_analysis = analyze_yuzu_focused_region_byte_snapshots(
        &report.result.target.directory,
        &target_snapshots,
        top_offsets_per_region,
    )?;
    Ok((report, baseline_analysis, target_analysis))
}

fn execute_yuzu_discovery_next_capture(
    plan: &YuzuDiscoveryNextCapturePlan,
    mod_name: Option<&str>,
) -> Result<serde_json::Value, String> {
    match plan.stage.as_str() {
        "focused_byte_label_assignment" => {
            let report_path = plan
                .report_path
                .as_ref()
                .ok_or_else(|| "discovery plan is missing a report path for label assignment".to_string())?;
            let report =
                set_yuzu_focused_region_byte_experiment_label(report_path, &plan.target_label)?;
            serde_json::to_value(report)
                .map_err(|error| format!("failed to serialize labeled focused-byte report: {error}"))
        }
        "focused_byte_label_capture" => {
            let source_report_path = plan.source_report_path.as_ref().ok_or_else(|| {
                "discovery plan is missing a source report path for focused-byte capture"
                    .to_string()
            })?;
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions =
                select_focused_regions_from_analysis(&analysis, plan.region_limit);
            let report = capture_yuzu_focused_region_byte_experiment_with_label(
                source_report_path,
                &plan.target_label,
                &plan.focused_byte_root,
                selected_regions,
                plan.count,
                plan.interval_ms,
                plan.pause_ms,
                mod_name,
            )?;
            serde_json::to_value(report)
                .map_err(|error| format!("failed to serialize focused-byte capture report: {error}"))
        }
        "memory_transition_capture" => {
            let report = execute_yuzu_memory_transition_capture_with_progress(plan, mod_name)?;
            serde_json::to_value(report)
                .map_err(|error| format!("failed to serialize memory transition capture report: {error}"))
        }
        "live_probe_capture" => {
            let reports = load_yuzu_focused_region_byte_experiment_reports(&plan.focused_byte_root)?;
            let summary = summarize_yuzu_focused_region_byte_experiment_label_reports(
                &plan.focused_byte_root,
                &reports,
            );
            let recommendation = recommend_yuzu_focused_region_byte_label_probes_from_reports(
                &plan.focused_byte_root,
                &summary,
                &reports,
                &plan.baseline_label,
                &plan.target_label,
                plan.top_regions,
                plan.top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_label_probe_live_experiment(
                &recommendation,
                &plan.live_probe_root,
                plan.pause_ms,
                mod_name,
            )?;
            serde_json::to_value(report)
                .map_err(|error| format!("failed to serialize live-probe capture report: {error}"))
        }
        "state_candidate_capture" => {
            let reports =
                load_yuzu_focused_region_byte_probe_live_experiment_reports(&plan.live_probe_root)?;
            let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
                &plan.live_probe_root,
                &reports,
            );
            let watchlist = recommend_yuzu_focused_region_byte_probe_live_watchlist(
                &summary,
                &plan.baseline_label,
                &plan.target_label,
                plan.top_regions,
                plan.top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_probe_state_candidate_experiment(
                &summary,
                &watchlist,
                &plan.state_candidate_root,
                plan.count,
                plan.interval_ms,
                mod_name,
            )?;
            serde_json::to_value(report).map_err(|error| {
                format!("failed to serialize state-candidate capture report: {error}")
            })
        }
        other => Err(format!("unsupported discovery stage: {other}")),
    }
}

fn build_yuzu_focused_region_byte_probe_recommendation(
    report_path: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeRecommendationReport, String> {
    let (report, baseline_analysis, target_analysis) =
        load_yuzu_focused_region_byte_probe_source(report_path, top_offsets_per_region)?;
    Ok(recommend_yuzu_focused_region_byte_probes(
        report_path,
        &report,
        &baseline_analysis,
        &target_analysis,
        top_regions,
    ))
}

fn build_yuzu_focused_region_byte_label_probe_recommendation(
    root_directory: &PathBuf,
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteLabelProbeRecommendationReport, String> {
    let reports = load_yuzu_focused_region_byte_experiment_reports(root_directory)?;
    let summary =
        summarize_yuzu_focused_region_byte_experiment_label_reports(root_directory, &reports);
    recommend_yuzu_focused_region_byte_label_probes_from_reports(
        root_directory,
        &summary,
        &reports,
        baseline_label,
        target_label,
        top_regions,
        top_offsets_per_region,
    )
}

fn build_yuzu_focused_region_byte_probe_live_watchlist(
    root_directory: &PathBuf,
    baseline_label: &str,
    target_label: &str,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeLiveWatchlistReport, String> {
    let reports = load_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory)?;
    let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
        root_directory,
        &reports,
    );
    recommend_yuzu_focused_region_byte_probe_live_watchlist(
        &summary,
        baseline_label,
        target_label,
        top_regions,
        top_offsets_per_region,
    )
}

fn build_yuzu_focused_region_byte_probe_state_candidates(
    root_directory: &PathBuf,
    baseline_label: &str,
    target_label: &str,
    series_directory: &PathBuf,
    top_regions: usize,
    top_offsets_per_region: usize,
) -> Result<YuzuFocusedRegionByteProbeStateCandidateReport, String> {
    let reports = load_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory)?;
    let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
        root_directory,
        &reports,
    );
    let snapshots = load_yuzu_focused_region_byte_probe_live_snapshot_directory(series_directory)?;
    let series =
        summarize_yuzu_focused_region_byte_probe_live_snapshots(series_directory, &snapshots);
    recommend_yuzu_focused_region_byte_probe_state_candidates(
        &summary,
        &series,
        baseline_label,
        target_label,
        top_regions,
        top_offsets_per_region,
    )
}

fn load_yuzu_focused_region_byte_probe_live_label_pair_summary(
    root_directory: &PathBuf,
) -> Result<YuzuFocusedRegionByteProbeLiveExperimentLabelPairInventorySummary, String> {
    let reports = load_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory)?;
    Ok(summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
        root_directory,
        &reports,
    ))
}

pub(crate) fn handle_command(command: &Command) -> Result<bool, String> {
    match command {
        Command::ScanYuzuMemory { mod_name } => {
            let report = build_yuzu_memory_scan_report(mod_name.as_deref())?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render yuzu memory scan: {error}"))?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuMemory {
            output_path,
            mod_name,
        } => {
            let report = build_yuzu_memory_scan_report(mod_name.as_deref())?;
            write_yuzu_memory_snapshot(output_path, &report)?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuMemorySeries {
            output_directory,
            count,
            interval_ms,
            mod_name,
        } => {
            let report = capture_yuzu_memory_series(
                output_directory,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render yuzu memory series capture: {error}"))?;
            println!("{rendered}");
        }
        Command::CaptureYuzuMemoryTransition {
            baseline_directory,
            target_directory,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        } => {
            let report = capture_yuzu_memory_transition(
                baseline_directory,
                target_directory,
                *count,
                *interval_ms,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render yuzu transition capture: {error}"))?;
            println!("{rendered}");
        }
        Command::AwaitYuzuMemoryTransition {
            baseline_directory,
            target_directory,
            count,
            interval_ms,
            pause_ms,
            timeout_ms,
            mod_name,
        } => {
            let started_at = SystemTime::now();
            let poll_interval_ms = DEFAULT_AWAIT_YUZU_POLL_MS;

            loop {
                let session = inspect_yuzu_session(mod_name.as_deref())
                    .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
                let waited_ms = elapsed_since(started_at)?;

                if yuzu_session_is_attachable(&session) {
                    let report = capture_yuzu_memory_transition(
                        baseline_directory,
                        target_directory,
                        *count,
                        *interval_ms,
                        *pause_ms,
                        mod_name.as_deref(),
                    )?;
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitTransitionResult {
                        status: "captured".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        baseline_directory: baseline_directory.clone(),
                        target_directory: target_directory.clone(),
                        result: serde_json::to_value(report).map_err(|error| {
                            format!(
                                "failed to serialize yuzu memory transition capture: {error}"
                            )
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu transition capture: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                if waited_ms >= *timeout_ms {
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitTransitionResult {
                        status: "timed_out".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        baseline_directory: baseline_directory.clone(),
                        target_directory: target_directory.clone(),
                        result: serde_json::to_value(&session).map_err(|error| {
                            format!("failed to serialize yuzu session summary: {error}")
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu transition timeout: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                let remaining_ms = timeout_ms.saturating_sub(waited_ms);
                let sleep_ms = remaining_ms.min(poll_interval_ms);
                thread::sleep(std::time::Duration::from_millis(sleep_ms));
            }
        }
        Command::CaptureYuzuMemoryExperiment {
            output_root,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        } => {
            let report = capture_yuzu_memory_experiment(
                output_root,
                *count,
                *interval_ms,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render yuzu memory experiment: {error}"))?;
            println!("{rendered}");
        }
        Command::CaptureYuzuMemoryFocusedExperiment {
            source_report_path,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions = select_focused_regions_from_analysis(&analysis, *region_limit);
            let experiment = capture_yuzu_memory_focused_experiment(
                output_root,
                &selected_regions,
                *count,
                *interval_ms,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let focused_report_path = experiment.experiment_directory.join("focused-report.json");
            let focused_report = YuzuFocusedMemoryExperimentCaptureReport {
                source_report_path: source_report_path.clone(),
                region_limit: *region_limit,
                selected_regions,
                focused_report_path: focused_report_path.clone(),
                experiment,
            };
            write_yuzu_focused_experiment_report(&focused_report_path, &focused_report)?;
            let rendered = serde_json::to_string_pretty(&focused_report).map_err(|error| {
                format!("failed to render focused yuzu memory experiment: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuDiscoveryNextStep { mod_name } => {
            let status_before = build_yuzu_discovery_status_report()?;
            let plan = build_yuzu_discovery_next_capture_plan(&status_before)?;
            let (execution_directory, execution_report_path) =
                build_yuzu_discovery_next_capture_execution_paths(&status_before.temp_root)?;
            eprintln!(
                "[telemetry_cli] Discovery next step: {} ({} -> {}).",
                plan.stage, plan.baseline_label, plan.target_label
            );
            eprintln!(
                "[telemetry_cli] Required game state: {}",
                plan.required_game_state
            );
            for (index, step) in plan.operator_steps.iter().enumerate() {
                eprintln!("[telemetry_cli] {}. {}", index + 1, step);
            }
            if plan.pause_ms > 0 {
                eprintln!(
                    "[telemetry_cli] Planned transition pause: {} ms.",
                    plan.pause_ms
                );
            }
            eprintln!(
                "[telemetry_cli] Discovery execution report will be written to {}.",
                execution_report_path.display()
            );
            let execution_result = (|| -> Result<serde_json::Value, String> {
                let session = inspect_yuzu_session(mod_name.as_deref())
                    .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
                validate_yuzu_discovery_next_capture_plan(&plan, &session)?;
                execute_yuzu_discovery_next_capture(&plan, mod_name.as_deref())
            })();
            let status_after_result = build_yuzu_discovery_status_report();
            let report = YuzuDiscoveryNextCaptureExecutionReport {
                execution_directory,
                execution_report_path,
                status_before,
                plan,
                result: execution_result.as_ref().ok().cloned(),
                error: execution_result.as_ref().err().cloned(),
                status_after: status_after_result.as_ref().ok().cloned(),
                status_after_error: status_after_result.as_ref().err().cloned(),
            };
            write_yuzu_discovery_next_capture_execution_report(
                &report.execution_report_path,
                &report,
            )?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render discovery next-step capture: {error}"))?;
            println!("{rendered}");
            if let Err(error) = execution_result {
                return Err(format!("discovery next-step capture failed: {error}"));
            }
        }
        Command::RecommendYuzuFocusedRegions {
            source_report_path,
            region_limit,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let report =
                recommend_yuzu_focused_regions(source_report_path, &analysis, *region_limit);
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render focused region recommendations: {error}"))?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionBytes {
            source_report_path,
            output_path,
            region_limit,
            mod_name,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions = select_focused_regions_from_analysis(&analysis, *region_limit);
            let report = build_yuzu_focused_region_byte_snapshot_report(
                source_report_path,
                selected_regions,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_snapshot_report(output_path, &report)?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteSeries {
            source_report_path,
            output_directory,
            region_limit,
            count,
            interval_ms,
            mod_name,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions = select_focused_regions_from_analysis(&analysis, *region_limit);
            let report = capture_yuzu_focused_region_byte_series(
                source_report_path,
                output_directory,
                selected_regions,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render focused region byte series: {error}"))?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteExperiment {
            source_report_path,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions = select_focused_regions_from_analysis(&analysis, *region_limit);
            let report = capture_yuzu_focused_region_byte_experiment(
                source_report_path,
                output_root,
                selected_regions,
                *count,
                *interval_ms,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte experiment: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteExperimentWithLabel {
            source_report_path,
            label,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        } => {
            let source_report = read_yuzu_transition_source_report(source_report_path)?;
            let analysis = analyze_yuzu_memory_experiment(source_report_path, &source_report)?;
            let selected_regions = select_focused_regions_from_analysis(&analysis, *region_limit);
            let report = capture_yuzu_focused_region_byte_experiment_with_label(
                source_report_path,
                label,
                output_root,
                selected_regions,
                *count,
                *interval_ms,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render labeled focused region byte experiment: {error}")
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbes {
            report_path,
            top_regions,
            top_offsets_per_region,
        } => {
            let recommendation = build_yuzu_focused_region_byte_probe_recommendation(
                report_path,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&recommendation).map_err(|error| {
                format!("failed to render focused region byte probe recommendations: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeValues {
            report_path,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let recommendation = build_yuzu_focused_region_byte_probe_recommendation(
                report_path,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let snapshot = build_yuzu_focused_region_byte_probe_live_snapshot_from_recommendation(
                &recommendation,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_probe_live_snapshot(output_path, &snapshot)?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeExperiment {
            report_path,
            output_root,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let recommendation = build_yuzu_focused_region_byte_probe_recommendation(
                report_path,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_probe_live_experiment(
                &recommendation,
                output_root,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte live probe experiment: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let recommendation = build_yuzu_focused_region_byte_label_probe_recommendation(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let snapshot = build_yuzu_focused_region_byte_label_probe_live_snapshot(
                &recommendation,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_probe_live_snapshot(output_path, &snapshot)?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
            root_directory,
            baseline_label,
            target_label,
            output_root,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let recommendation = build_yuzu_focused_region_byte_label_probe_recommendation(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_label_probe_live_experiment(
                &recommendation,
                output_root,
                *pause_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte live label probe experiment: {error}")
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbesForLabels {
            root_directory,
            baseline_label,
            target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let report = build_yuzu_focused_region_byte_label_probe_recommendation(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte label probe recommendations: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeValues {
            left_path,
            right_path,
        } => {
            let left = read_yuzu_focused_region_byte_probe_live_snapshot(left_path)?;
            let right = read_yuzu_focused_region_byte_probe_live_snapshot(right_path)?;
            let report = compare_yuzu_focused_region_byte_probe_live_snapshots(
                left_path, &left, right_path, &right,
            );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte live probe comparison: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeExperiments { root_directory } => {
            let reports = load_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory)?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory, &reports);
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!("failed to render focused region byte live probe experiment inventory: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeExperimentLabelPairs { root_directory } => {
            let reports = load_yuzu_focused_region_byte_probe_live_experiment_reports(root_directory)?;
            let summary = summarize_yuzu_focused_region_byte_probe_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte live probe experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
            root_directory,
            baseline_label,
            target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let report = build_yuzu_focused_region_byte_probe_live_watchlist(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte probe live watchlist: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let watchlist = build_yuzu_focused_region_byte_probe_live_watchlist(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let snapshot = build_yuzu_focused_region_byte_probe_live_snapshot_from_watchlist(
                &watchlist,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_probe_live_snapshot(output_path, &snapshot)?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let watchlist = build_yuzu_focused_region_byte_probe_live_watchlist(
                root_directory,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_probe_live_watchlist_series(
                &watchlist,
                output_directory,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte probe live watchlist series: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeLiveSeries { directory } => {
            let snapshots = load_yuzu_focused_region_byte_probe_live_snapshot_directory(directory)?;
            let report = summarize_yuzu_focused_region_byte_probe_live_snapshots(directory, &snapshots);
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte probe live series summary: {error}")
            })?;
            println!("{rendered}");
        }
        Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
            directory,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let snapshots = load_yuzu_focused_region_byte_probe_live_snapshot_directory(directory)?;
            let report = analyze_yuzu_focused_region_byte_probe_live_series_scalars(
                directory,
                &snapshots,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte probe live scalar analysis: {error}")
            })?;
            println!("{rendered}");
        }
        Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
            report_path,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let report =
                analyze_yuzu_focused_region_byte_probe_state_candidate_experiment_hypotheses(
                    report_path,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate hypotheses: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
            root_directory,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_experiment_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
            root_directory,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let report = compare_yuzu_focused_region_byte_probe_state_hypothesis_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
            root_directory,
            baseline_label,
            target_label,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let watchlist = recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
                &summary,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&watchlist).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis watchlist: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
            mod_name,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let watchlist = recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
                &summary,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let snapshot = build_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot(
                &watchlist,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
            mod_name,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let watchlist = recommend_yuzu_focused_region_byte_probe_state_hypothesis_watchlist(
                &summary,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let report =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_series(
                    &watchlist,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisLiveSeries { directory } => {
            let snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot_directory(
                    directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis live series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot_directory(
                    left_directory,
                )?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshot_directory(
                    right_directory,
                )?;
            let left =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let report = compare_yuzu_focused_region_byte_probe_state_hypothesis_live_series(
                &left, &right,
            );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis live series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
            root_directory,
            baseline_label,
            target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
            mod_name,
        } => {
            let reports = load_yuzu_focused_region_byte_probe_state_hypothesis_reports(
                root_directory,
                *top_regions,
                *top_offsets_per_region,
                *top_interpretations_per_offset,
            )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_label_pair_reports(
                    root_directory,
                    *top_regions,
                    *top_offsets_per_region,
                    *top_interpretations_per_offset,
                    &reports,
                );
            let report =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_watchlist_experiment(
                    &summary,
                    baseline_label,
                    target_label,
                    output_root,
                    *count,
                    *interval_ms,
                    *pause_ms,
                    *top_regions,
                    *top_offsets_per_region,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiments {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let report =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pairs(
                    &summary,
                    left_baseline_label,
                    left_target_label,
                    right_baseline_label,
                    right_target_label,
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pairs(
                    &summary,
                    left_baseline_label,
                    left_target_label,
                    right_baseline_label,
                    right_target_label,
                )?;
            let report = recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminators(
                &comparison,
                *top_regions,
                *top_offsets_per_region,
            );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pairs(
                    &summary,
                    left_baseline_label,
                    left_target_label,
                    right_baseline_label,
                    right_target_label,
                )?;
            let discriminators =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let snapshot =
                build_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(
                    &discriminators,
                    mod_name.as_deref(),
                )?;
            write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pairs(
                    &summary,
                    left_baseline_label,
                    left_target_label,
                    right_baseline_label,
                    right_target_label,
                )?;
            let discriminators =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let report =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
                    &discriminators,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment discriminator series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            directory,
        } => {
            let snapshots = load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot_directory(directory)?;
            let report =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment discriminator series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot_directory(left_directory)?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshot_directory(right_directory)?;
            let left =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let report =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
                    &left,
                    &right,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis experiment discriminator series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_reports(
                    root_directory,
                )?;
            let summary = summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pair_reports(
                root_directory,
                &reports,
            );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_label_pairs(
                    &summary,
                    left_baseline_label,
                    left_target_label,
                    right_baseline_label,
                    right_target_label,
                )?;
            let discriminators =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let report =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment(
                    &discriminators,
                    output_root,
                    *count,
                    *interval_ms,
                    *pause_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiments {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let snapshot =
                build_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot(
                    &report,
                    mod_name.as_deref(),
                )?;
            write_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let capture =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_series(
                    &report,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory,
        } => {
            let snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    left_directory,
                )?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    right_directory,
                )?;
            let left_summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right_summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_series(
                    &left_summary,
                    &right_summary,
                );
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let capture =
                capture_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment(
                    &report,
                    output_root,
                    *count,
                    *interval_ms,
                    *pause_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiments {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair experiment label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_hypothesis_live_experiment_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state hypothesis discriminator experiment label-pair experiment label-pair discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidates {
            root_directory,
            baseline_label,
            target_label,
            series_directory,
            top_regions,
            top_offsets_per_region,
        } => {
            let report = build_yuzu_focused_region_byte_probe_state_candidates(
                root_directory,
                baseline_label,
                target_label,
                series_directory,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte probe state candidates: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
            root_directory,
            baseline_label,
            target_label,
            output_root,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let summary = load_yuzu_focused_region_byte_probe_live_label_pair_summary(root_directory)?;
            let watchlist = recommend_yuzu_focused_region_byte_probe_live_watchlist(
                &summary,
                baseline_label,
                target_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let report = capture_yuzu_focused_region_byte_probe_state_candidate_experiment(
                &summary,
                &watchlist,
                output_root,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateExperiments { root_directory } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
            root_directory,
            baseline_label,
            training_label,
            match_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let report = synthesize_yuzu_focused_region_byte_probe_state_model(
                &summary,
                baseline_label,
                training_label,
                match_label,
                *top_regions,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state model synthesis: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateModelWatchlistValues {
            input_path,
            output_path,
            mod_name,
        } => {
            let report = read_yuzu_focused_region_byte_probe_state_model_report(input_path)?;
            let snapshot = build_yuzu_focused_region_byte_probe_state_model_snapshot(
                input_path,
                &report,
                mod_name.as_deref(),
            )?;
            write_yuzu_focused_region_byte_probe_state_model_snapshot(output_path, &snapshot)?;
            let rendered = serde_json::to_string_pretty(&snapshot).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state model snapshot: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
            input_path,
            output_directory,
            count,
            interval_ms,
            mod_name,
        } => {
            let report = read_yuzu_focused_region_byte_probe_state_model_report(input_path)?;
            let capture = capture_yuzu_focused_region_byte_probe_state_model_series(
                input_path,
                &report,
                output_directory,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state model series capture: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateModelWatchlistSeries { directory } => {
            let summary =
                load_and_summarize_yuzu_focused_region_byte_probe_state_model_snapshot_directory(
                    directory,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state model series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::AnalyzeYuzuFocusedRegionByteProbeStateModel {
            input_path,
            series_directory,
        } => {
            let report = analyze_yuzu_focused_region_byte_probe_state_model_from_paths(
                input_path,
                series_directory.as_ref(),
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state model decision report: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::InstallYuzuFocusedRegionByteProbeStateModelManifest {
            input_path,
            manifest_name,
            mod_name,
        } => {
            let report =
                read_yuzu_focused_region_byte_probe_state_model_decision_report(input_path)?;
            let installed = install_yuzu_state_signal_manifest(
                input_path,
                &report,
                manifest_name,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&installed).map_err(|error| {
                format!("failed to render installed state-signal manifest report: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuActiveStateSignalManifestValues { output_path, mod_name } => {
            let snapshot =
                build_yuzu_active_state_signal_manifest_snapshot(mod_name.as_deref())?;
            write_yuzu_active_state_signal_manifest_snapshot(output_path, &snapshot)?;
            let rendered = serde_json::to_string_pretty(&snapshot).map_err(|error| {
                format!(
                    "failed to render active state-signal manifest snapshot: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuActiveStateSignalManifestSeries {
            output_directory,
            count,
            interval_ms,
            mod_name,
        } => {
            let capture = capture_yuzu_active_state_signal_manifest_series(
                output_directory,
                *count,
                *interval_ms,
                mod_name.as_deref(),
            )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render active state-signal manifest series capture: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuActiveStateSignalManifestSeries { directory } => {
            let summary =
                load_and_summarize_yuzu_active_state_signal_manifest_snapshot_directory(
                    directory,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render active state-signal manifest series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let snapshot =
                build_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot(
                    &report,
                    mod_name.as_deref(),
                )?;
            write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let capture =
                capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_series(
                    &report,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
            directory,
        } => {
            let snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot_directory(
                    directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot_directory(
                    left_directory,
                )?;
            let left_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshot_directory(
                    right_directory,
                )?;
            let right_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let report =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_series(
                    &left_summary,
                    &right_summary,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison = compare_yuzu_focused_region_byte_probe_state_candidate_label_pairs(
                &summary,
                left_baseline_label,
                left_target_label,
                right_baseline_label,
                right_target_label,
            )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let experiment =
                capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment(
                    &report,
                    output_root,
                    *count,
                    *interval_ms,
                    *pause_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&experiment).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiments {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate label-pair discriminator experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let snapshot =
                build_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
                    &report,
                    mod_name.as_deref(),
                )?;
            write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let capture =
                capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
                    &report,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory,
        } => {
            let snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    left_directory,
                )?;
            let left_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    right_directory,
                )?;
            let right_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let report =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
                    &left_summary,
                    &right_summary,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_baseline_label,
                    left_left_target_label,
                    left_right_baseline_label,
                    left_right_target_label,
                    right_left_baseline_label,
                    right_left_target_label,
                    right_right_baseline_label,
                    right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let experiment =
                capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment(
                    &report,
                    output_root,
                    *count,
                    *interval_ms,
                    *pause_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&experiment).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiments {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
            top_regions,
            top_offsets_per_region,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair discriminators: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let snapshot =
                build_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
                    &report,
                    mod_name.as_deref(),
                )?;
            write_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot(
                output_path,
                &snapshot,
            )?;
            println!("{}", output_path.display());
        }
        Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            root_directory,
            left_left_left_baseline_label,
            left_left_left_target_label,
            left_left_right_baseline_label,
            left_left_right_target_label,
            left_right_left_baseline_label,
            left_right_left_target_label,
            left_right_right_baseline_label,
            left_right_right_target_label,
            right_left_left_baseline_label,
            right_left_left_target_label,
            right_left_right_baseline_label,
            right_left_right_target_label,
            right_right_left_baseline_label,
            right_right_left_target_label,
            right_right_right_baseline_label,
            right_right_right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        } => {
            let reports =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_reports(
                    root_directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_reports(
                    root_directory,
                    &reports,
                );
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pairs(
                    &summary,
                    left_left_left_baseline_label,
                    left_left_left_target_label,
                    left_left_right_baseline_label,
                    left_left_right_target_label,
                    left_right_left_baseline_label,
                    left_right_left_target_label,
                    left_right_right_baseline_label,
                    left_right_right_target_label,
                    right_left_left_baseline_label,
                    right_left_left_target_label,
                    right_left_right_baseline_label,
                    right_left_right_target_label,
                    right_right_left_baseline_label,
                    right_right_left_target_label,
                    right_right_right_baseline_label,
                    right_right_right_target_label,
                )?;
            let report =
                recommend_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminators(
                    &comparison,
                    *top_regions,
                    *top_offsets_per_region,
                );
            let capture =
                capture_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_series(
                    &report,
                    output_directory,
                    *count,
                    *interval_ms,
                    mod_name.as_deref(),
                )?;
            let rendered = serde_json::to_string_pretty(&capture).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair series: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            directory,
        } => {
            let snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    directory,
                )?;
            let summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    directory,
                    &snapshots,
                )?;
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair series summary: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
            left_directory,
            right_directory,
        } => {
            let left_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    left_directory,
                )?;
            let right_snapshots =
                load_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshot_directory(
                    right_directory,
                )?;
            let left_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    left_directory,
                    &left_snapshots,
                )?;
            let right_summary =
                summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_experiment_label_pair_discriminator_snapshots(
                    right_directory,
                    &right_snapshots,
                )?;
            let comparison =
                compare_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_experiment_label_pair_discriminator_series(
                    &left_summary,
                    &right_summary,
                );
            let rendered = serde_json::to_string_pretty(&comparison).map_err(|error| {
                format!(
                    "failed to render focused region byte probe state candidate discriminator experiment label-pair experiment label-pair series comparison: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::SetYuzuFocusedRegionByteExperimentLabel { report_path, label } => {
            set_yuzu_focused_region_byte_experiment_label(report_path, label)?;
            println!("{}", report_path.display());
        }
        Command::SummarizeYuzuFocusedRegionByteExperiments { root_directory } => {
            let entries = load_yuzu_focused_region_byte_experiment_reports(root_directory)?;
            let summary =
                summarize_yuzu_focused_region_byte_experiment_reports(root_directory, &entries);
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!("failed to render focused region byte experiment inventory: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteExperimentLabels { root_directory } => {
            let entries = load_yuzu_focused_region_byte_experiment_reports(root_directory)?;
            let summary =
                summarize_yuzu_focused_region_byte_experiment_label_reports(root_directory, &entries);
            let rendered = serde_json::to_string_pretty(&summary).map_err(|error| {
                format!(
                    "failed to render focused region byte experiment label inventory: {error}"
                )
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteExperimentLabels {
            root_directory,
            baseline_label,
            target_label,
        } => {
            let entries = load_yuzu_focused_region_byte_experiment_reports(root_directory)?;
            let summary =
                summarize_yuzu_focused_region_byte_experiment_label_reports(root_directory, &entries);
            let report = compare_yuzu_focused_region_byte_experiment_labels(
                &summary,
                baseline_label,
                target_label,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte experiment label comparison: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteExperiments {
            baseline_report_path,
            target_report_path,
        } => {
            let baseline = read_yuzu_focused_region_byte_experiment_report(baseline_report_path)?;
            let target = read_yuzu_focused_region_byte_experiment_report(target_report_path)?;
            let report = compare_yuzu_focused_region_byte_experiments(
                baseline_report_path,
                &baseline,
                target_report_path,
                &target,
            );
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte experiment comparison: {error}")
            })?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuFocusedRegionByteSeries { directory } => {
            let snapshots = load_yuzu_focused_region_byte_snapshot_directory(directory)?;
            let report = summarize_yuzu_focused_region_byte_snapshots(directory, &snapshots);
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte series summary: {error}")
            })?;
            println!("{rendered}");
        }
        Command::AnalyzeYuzuFocusedRegionByteSeries {
            directory,
            top_offsets_per_region,
        } => {
            let snapshots = load_yuzu_focused_region_byte_snapshot_directory(directory)?;
            let report = analyze_yuzu_focused_region_byte_snapshots(
                directory,
                &snapshots,
                *top_offsets_per_region,
            )?;
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte series analysis: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionByteSeries {
            baseline_directory,
            target_directory,
        } => {
            let baseline_snapshots =
                load_yuzu_focused_region_byte_snapshot_directory(baseline_directory)?;
            let target_snapshots =
                load_yuzu_focused_region_byte_snapshot_directory(target_directory)?;
            let baseline =
                summarize_yuzu_focused_region_byte_snapshots(baseline_directory, &baseline_snapshots);
            let target =
                summarize_yuzu_focused_region_byte_snapshots(target_directory, &target_snapshots);
            let report = compare_yuzu_focused_region_byte_series_summaries(&baseline, &target);
            let rendered = serde_json::to_string_pretty(&report).map_err(|error| {
                format!("failed to render focused region byte series comparison: {error}")
            })?;
            println!("{rendered}");
        }
        Command::CompareYuzuFocusedRegionBytes {
            left_path,
            right_path,
        } => {
            let left = read_yuzu_focused_region_byte_snapshot_report(left_path)?;
            let right = read_yuzu_focused_region_byte_snapshot_report(right_path)?;
            let report =
                compare_yuzu_focused_region_byte_snapshots(left_path, &left, right_path, &right);
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render focused region byte comparison: {error}"))?;
            println!("{rendered}");
        }
        Command::AwaitYuzuMemoryExperiment {
            output_root,
            count,
            interval_ms,
            pause_ms,
            timeout_ms,
            mod_name,
        } => {
            let started_at = SystemTime::now();
            let poll_interval_ms = DEFAULT_AWAIT_YUZU_POLL_MS;

            loop {
                let session = inspect_yuzu_session(mod_name.as_deref())
                    .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
                let waited_ms = elapsed_since(started_at)?;

                if yuzu_session_is_attachable(&session) {
                    let report = capture_yuzu_memory_experiment(
                        output_root,
                        *count,
                        *interval_ms,
                        *pause_ms,
                        mod_name.as_deref(),
                    )?;
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitExperimentResult {
                        status: "captured".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        output_root: output_root.clone(),
                        result: serde_json::to_value(report).map_err(|error| {
                            format!("failed to serialize yuzu memory experiment capture: {error}")
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu experiment capture: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                if waited_ms >= *timeout_ms {
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitExperimentResult {
                        status: "timed_out".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        output_root: output_root.clone(),
                        result: serde_json::to_value(&session).map_err(|error| {
                            format!("failed to serialize yuzu session summary: {error}")
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu experiment timeout: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                let remaining_ms = timeout_ms.saturating_sub(waited_ms);
                let sleep_ms = remaining_ms.min(poll_interval_ms);
                thread::sleep(std::time::Duration::from_millis(sleep_ms));
            }
        }
        Command::AnalyzeYuzuMemoryExperiment { report_path } => {
            let report = read_yuzu_transition_source_report(report_path)?;
            let analysis = analyze_yuzu_memory_experiment(report_path, &report)?;
            let rendered = serde_json::to_string_pretty(&analysis)
                .map_err(|error| format!("failed to render experiment analysis: {error}"))?;
            println!("{rendered}");
        }
        Command::AwaitYuzuMemorySeries {
            output_directory,
            count,
            interval_ms,
            timeout_ms,
            mod_name,
        } => {
            let started_at = SystemTime::now();
            let poll_interval_ms = DEFAULT_AWAIT_YUZU_POLL_MS;

            loop {
                let session = inspect_yuzu_session(mod_name.as_deref())
                    .map_err(|error| format!("failed to inspect yuzu session: {error}"))?;
                let waited_ms = elapsed_since(started_at)?;

                if yuzu_session_is_attachable(&session) {
                    let report = capture_yuzu_memory_series(
                        output_directory,
                        *count,
                        *interval_ms,
                        mod_name.as_deref(),
                    )?;
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitCaptureResult {
                        status: "captured".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        output_directory: output_directory.clone(),
                        result: serde_json::to_value(report).map_err(|error| {
                            format!("failed to serialize yuzu memory series capture: {error}")
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu series capture: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                if waited_ms >= *timeout_ms {
                    let rendered = serde_json::to_string_pretty(&YuzuMemoryAwaitCaptureResult {
                        status: "timed_out".to_string(),
                        waited_ms,
                        poll_interval_ms,
                        output_directory: output_directory.clone(),
                        result: serde_json::to_value(&session).map_err(|error| {
                            format!("failed to serialize yuzu session summary: {error}")
                        })?,
                    })
                    .map_err(|error| {
                        format!("failed to render awaited yuzu series timeout: {error}")
                    })?;
                    println!("{rendered}");
                    break;
                }

                let remaining_ms = timeout_ms.saturating_sub(waited_ms);
                let sleep_ms = remaining_ms.min(poll_interval_ms);
                thread::sleep(std::time::Duration::from_millis(sleep_ms));
            }
        }
        Command::CompareYuzuMemorySnapshots {
            left_path,
            right_path,
        } => {
            let left_bytes = fs::read(left_path)
                .map_err(|error| format!("failed to read left snapshot: {error}"))?;
            let right_bytes = fs::read(right_path)
                .map_err(|error| format!("failed to read right snapshot: {error}"))?;
            let left_report: YuzuMemoryScanReport = serde_json::from_slice(&left_bytes)
                .map_err(|error| format!("failed to parse left snapshot: {error}"))?;
            let right_report: YuzuMemoryScanReport = serde_json::from_slice(&right_bytes)
                .map_err(|error| format!("failed to parse right snapshot: {error}"))?;
            let comparison =
                compare_yuzu_memory_snapshots(left_path, &left_report, right_path, &right_report);
            let rendered = serde_json::to_string_pretty(&comparison)
                .map_err(|error| format!("failed to render snapshot comparison: {error}"))?;
            println!("{rendered}");
        }
        Command::SummarizeYuzuMemorySnapshots { directory } => {
            let reports = load_yuzu_memory_snapshot_directory(directory)?;
            let summary = summarize_yuzu_memory_snapshots(directory, &reports);
            let rendered = serde_json::to_string_pretty(&summary)
                .map_err(|error| format!("failed to render snapshot summary: {error}"))?;
            println!("{rendered}");
        }
        Command::CompareYuzuMemorySnapshotSets {
            baseline_directory,
            target_directory,
        } => {
            let baseline_reports = load_yuzu_memory_snapshot_directory(baseline_directory)?;
            let target_reports = load_yuzu_memory_snapshot_directory(target_directory)?;
            let baseline_summary =
                summarize_yuzu_memory_snapshots(baseline_directory, &baseline_reports);
            let target_summary =
                summarize_yuzu_memory_snapshots(target_directory, &target_reports);
            let comparison =
                compare_yuzu_memory_snapshot_summaries(&baseline_summary, &target_summary);
            let rendered = serde_json::to_string_pretty(&comparison)
                .map_err(|error| format!("failed to render snapshot set comparison: {error}"))?;
            println!("{rendered}");
        }
        _ => return Ok(false),
    }

    Ok(true)
}

pub(crate) fn parse_yuzu_transition_source_report(
    bytes: &[u8],
    report_path: &PathBuf,
) -> Result<YuzuMemoryTransitionCaptureReport, String> {
    let source: YuzuExperimentSourceReport = serde_json::from_slice(bytes).map_err(|error| {
        format!(
            "failed to parse experiment report {}: {error}",
            report_path.display()
        )
    })?;
    Ok(match source {
        YuzuExperimentSourceReport::Transition(report) => report,
        YuzuExperimentSourceReport::Focused(report) => report.experiment.result,
    })
}

pub(crate) fn read_yuzu_transition_source_report(
    report_path: &PathBuf,
) -> Result<YuzuMemoryTransitionCaptureReport, String> {
    let bytes = fs::read(report_path).map_err(|error| {
        format!(
            "failed to read experiment report {}: {error}",
            report_path.display()
        )
    })?;
    parse_yuzu_transition_source_report(&bytes, report_path)
}

fn elapsed_since(started_at: SystemTime) -> Result<u64, String> {
    let duration = SystemTime::now()
        .duration_since(started_at)
        .map_err(|error| format!("system clock error: {error}"))?;
    u64::try_from(duration.as_millis())
        .map_err(|_| "elapsed time exceeds u64 millisecond range".to_string())
}

pub(crate) fn yuzu_session_is_attachable(session: &host::YuzuSessionSummary) -> bool {
    session.selected_process.is_some()
}
