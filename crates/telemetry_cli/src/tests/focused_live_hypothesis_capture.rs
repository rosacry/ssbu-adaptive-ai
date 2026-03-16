use super::*;

#[test]
fn serialize_state_hypothesis_live_experiment_status() {
    let status = YuzuFocusedRegionByteProbeStateHypothesisLiveExperimentStatus {
        phase: "capturing_baseline".to_string(),
        experiment_directory: PathBuf::from("exp"),
        baseline_directory: PathBuf::from("exp/baseline"),
        target_directory: PathBuf::from("exp/target"),
        status_path: PathBuf::from("exp/status.json"),
        report_path: PathBuf::from("exp/report.json"),
        last_updated_unix_ms: 123,
        baseline_snapshot_count: 1,
        target_snapshot_count: 0,
    };

    let encoded = serde_json::to_string(&status).expect("serialize");
    assert!(encoded.contains("capturing_baseline"));
    assert!(encoded.contains("status.json"));
}
