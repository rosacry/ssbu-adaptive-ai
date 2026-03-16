use std::fs;

use super::*;

#[test]
fn state_candidate_discriminator_experiment_status_serializes_round_trip() {
    let temp_root = std::env::temp_dir().join(format!(
        "ssbu-state-candidate-discriminator-experiment-status-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root).expect("create temp root");

    let status_path = temp_root.join("status.json");
    let status = YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentStatus {
        phase: "capturing_baseline".to_string(),
        experiment_directory: temp_root.clone(),
        baseline_directory: temp_root.join("baseline"),
        target_directory: temp_root.join("target"),
        status_path: status_path.clone(),
        report_path: temp_root.join("report.json"),
        last_updated_unix_ms: 10,
        baseline_snapshot_count: 1,
        target_snapshot_count: 0,
    };

    let bytes = serde_json::to_vec_pretty(&status).expect("serialize");
    fs::write(&status_path, bytes).expect("write");
    let parsed: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentStatus =
        serde_json::from_slice(&fs::read(&status_path).expect("read")).expect("parse");

    assert_eq!(parsed, status);

    let _ = fs::remove_dir_all(&temp_root);
}
