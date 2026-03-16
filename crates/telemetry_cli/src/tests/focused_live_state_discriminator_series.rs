use std::path::PathBuf;

use super::*;

fn sample_state_candidate_discriminator_snapshot(
    captured_at_unix_ms: u64,
    live_bytes: &[u8],
) -> YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport {
    YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorLiveSnapshotReport {
        root_directory: PathBuf::from("state-candidate-experiments"),
        left_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "training_idle".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        right_summary: YuzuFocusedRegionByteProbeStateCandidateLabelPairSummary {
            baseline_label: "menu_idle".to_string(),
            target_label: "match_live".to_string(),
            experiment_count: 1,
            report_paths: vec![],
            total_series_snapshot_count: 2,
            total_series_transition_count: 1,
            candidate_region_count: 1,
            top_regions: vec![],
        },
        captured_at_unix_ms,
        selected_process: None,
        top_regions: 1,
        top_offsets_per_region: 1,
        regions: vec![YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveRegionSnapshot {
            comparison_category: "strengthened".to_string(),
            base_address: 0x1000,
            base_address_hex: "0x1000".to_string(),
            end_address: 0x2000,
            end_address_hex: "0x2000".to_string(),
            signatures: vec!["sig_a".to_string()],
            selection_reason: "stable".to_string(),
            classifications: vec!["transition_anchor".to_string()],
            score: 1.2,
            occurrence_count_delta: 1,
            total_combined_score_delta: 0.2,
            max_combined_score_delta: 0.25,
            offsets: vec![YuzuFocusedRegionByteProbeStateCandidateDiscriminatorLiveOffsetValue {
                offset: 0x10,
                offset_hex: "0x10".to_string(),
                address: 0x1010,
                address_hex: "0x1010".to_string(),
                classifications: vec!["transition_anchor".to_string()],
                score: 1.2,
                occurrence_count_delta: 1,
                total_combined_score_delta: 0.2,
                max_combined_score_delta: 0.25,
                live: build_yuzu_focused_region_byte_probe_scalar_view(0x1010, live_bytes),
            }],
        }],
    }
}

#[test]
fn summarize_state_candidate_discriminator_snapshots_tracks_changed_bytes() {
    let directory = PathBuf::from("state-candidate-series");
    let snapshots = vec![
        (
            PathBuf::from("snapshot-0000.json"),
            sample_state_candidate_discriminator_snapshot(10, &[1, 0]),
        ),
        (
            PathBuf::from("snapshot-0001.json"),
            sample_state_candidate_discriminator_snapshot(20, &[2, 0]),
        ),
    ];

    let summary =
        summarize_yuzu_focused_region_byte_probe_state_candidate_label_pair_discriminator_snapshots(
            &directory,
            &snapshots,
        )
        .expect("summarize");

    assert_eq!(summary.snapshot_count, 2);
    assert_eq!(summary.region_volatility.len(), 1);
    assert_eq!(summary.region_volatility[0].changed_transition_count, 1);
    assert_eq!(summary.region_volatility[0].total_differing_byte_count, 1);
    assert_eq!(summary.region_volatility[0].top_offsets.len(), 1);
    assert_eq!(summary.region_volatility[0].top_offsets[0].address, 0x1010);
    assert_eq!(
        summary.region_volatility[0].top_offsets[0].total_differing_byte_count,
        1
    );
}
