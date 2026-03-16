use super::*;

fn sample_model_region(
    role: &str,
    base_address: u64,
    model_score: f64,
) -> YuzuFocusedRegionByteProbeStateModelRegion {
    YuzuFocusedRegionByteProbeStateModelRegion {
        role: role.to_string(),
        base_address,
        base_address_hex: format!("0x{base_address:X}"),
        end_address: base_address + 0x1000,
        end_address_hex: format!("0x{:X}", base_address + 0x1000),
        signatures: vec!["sig_a".to_string()],
        selection_reason: "stable".to_string(),
        classifications: vec!["live_counter".to_string()],
        training_present: role != "match_bias",
        match_present: role != "training_bias",
        training_occurrence_count: if role == "match_bias" { 0 } else { 2 },
        match_occurrence_count: if role == "training_bias" { 0 } else { 3 },
        training_max_combined_score: if role == "match_bias" { 0.0 } else { model_score - 0.1 },
        match_max_combined_score: if role == "training_bias" { 0.0 } else { model_score },
        model_score,
        top_offsets: vec![YuzuFocusedRegionByteProbeStateModelOffset {
            offset: 0x20,
            offset_hex: "0x20".to_string(),
            address: base_address + 0x20,
            address_hex: format!("0x{:X}", base_address + 0x20),
            classifications: vec!["live_counter".to_string()],
            training_occurrence_count: if role == "match_bias" { 0 } else { 2 },
            match_occurrence_count: if role == "training_bias" { 0 } else { 3 },
            training_max_combined_score: if role == "match_bias" { 0.0 } else { model_score - 0.1 },
            match_max_combined_score: if role == "training_bias" { 0.0 } else { model_score },
            model_score,
        }],
    }
}

fn sample_state_model_report() -> YuzuFocusedRegionByteProbeStateModelReport {
    YuzuFocusedRegionByteProbeStateModelReport {
        root_directory: PathBuf::from("state-root"),
        baseline_label: "menu_idle".to_string(),
        training_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 1,
            report_paths: vec![PathBuf::from("training/report.json")],
            total_series_snapshot_count: 5,
            total_series_transition_count: 4,
            candidate_region_count: 1,
            top_regions: Vec::new(),
        },
        match_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![PathBuf::from("match/report.json")],
            total_series_snapshot_count: 5,
            total_series_transition_count: 4,
            candidate_region_count: 2,
            top_regions: Vec::new(),
        },
        top_regions: 4,
        top_offsets_per_region: 8,
        shared_gameplay_regions: Vec::new(),
        training_bias_regions: vec![sample_model_region("training_bias", 0x3000, 0.66)],
        match_bias_regions: vec![sample_model_region("match_bias", 0x5000, 0.87)],
        integration_watchlist: vec![sample_model_region("match_bias", 0x5000, 0.87)],
    }
}

fn sample_series_summary() -> YuzuFocusedRegionByteProbeStateModelSeriesSummary {
    YuzuFocusedRegionByteProbeStateModelSeriesSummary {
        directory: PathBuf::from("series-dir"),
        snapshot_count: 3,
        earliest_captured_at_unix_ms: Some(1),
        latest_captured_at_unix_ms: Some(3),
        region_volatility: vec![YuzuFocusedRegionByteProbeStateModelSeriesRegionVolatility {
            role: "match_bias".to_string(),
            base_address: 0x5000,
            base_address_hex: "0x5000".to_string(),
            end_address: 0x6000,
            end_address_hex: "0x6000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            classifications: vec!["live_counter".to_string()],
            model_score: 0.87,
            snapshot_presence_count: 3,
            transition_count: 2,
            changed_transition_count: 2,
            unchanged_transition_count: 0,
            total_differing_offset_count: 2,
            total_differing_byte_count: 12,
            max_offset_differing_byte_count: 8,
            top_offsets: vec![YuzuFocusedRegionByteProbeStateModelSeriesOffsetVolatility {
                offset: 0x20,
                offset_hex: "0x20".to_string(),
                address: 0x5020,
                address_hex: "0x5020".to_string(),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.87,
                changed_transition_count: 2,
                total_differing_byte_count: 12,
                max_differing_byte_count: 8,
                observed_preview_hex: vec!["01".to_string(), "02".to_string()],
            }],
        }],
    }
}

#[test]
fn analyze_state_model_marks_match_bias_live_counter_ready_and_prefers_runtime_integration() {
    let report = sample_state_model_report();
    let series_summary = sample_series_summary();

    let decision = analyze_yuzu_focused_region_byte_probe_state_model(
        &PathBuf::from("state-model.json"),
        &report,
        None,
        None,
    )
    .expect("analyze without series");

    assert_eq!(decision.next_action.action, "capture_new_label");
    assert_eq!(
        decision.next_action.suggested_target_label.as_deref(),
        Some("training_active")
    );
    let decision_with_series = analyze_yuzu_focused_region_byte_probe_state_model(
        &PathBuf::from("state-model.json"),
        &report,
        Some(&series_summary.directory),
        Some(&series_summary),
    )
    .expect("analyze with series");
    assert_eq!(decision_with_series.next_action.action, "begin_runtime_integration");
    assert!(
        decision_with_series
            .next_action
            .rationale
            .contains("later refinement")
    );
    assert_eq!(decision_with_series.integration_ready_regions.len(), 1);
    assert_eq!(
        decision_with_series.integration_ready_regions[0].base_address,
        0x5000
    );
    assert_eq!(
        decision_with_series.integration_ready_regions[0].decision,
        "integrate_now"
    );
}

#[test]
fn analyze_state_model_with_shared_region_recommends_runtime_integration() {
    let mut report = sample_state_model_report();
    report.training_bias_regions.clear();
    report.shared_gameplay_regions = vec![sample_model_region("shared_gameplay", 0x1000, 0.74)];
    report.integration_watchlist = vec![sample_model_region("shared_gameplay", 0x1000, 0.74)];

    let decision = analyze_yuzu_focused_region_byte_probe_state_model(
        &PathBuf::from("state-model.json"),
        &report,
        None,
        None,
    )
    .expect("analyze");

    assert_eq!(decision.next_action.action, "begin_runtime_integration");
    assert_eq!(decision.integration_ready_regions.len(), 1);
    assert_eq!(decision.integration_ready_regions[0].decision, "integrate_now");
    assert_eq!(decision.integration_ready_regions[0].base_address, 0x1000);
}
