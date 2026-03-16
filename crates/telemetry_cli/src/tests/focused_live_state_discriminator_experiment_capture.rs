use std::path::PathBuf;

use super::*;

#[test]
fn state_candidate_discriminator_experiment_label_pair_experiment_status_serializes() {
    let status =
        YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus {
            phase: "capturing_baseline".to_string(),
            experiment_directory: PathBuf::from("experiments/exp-1"),
            baseline_directory: PathBuf::from("experiments/exp-1/baseline"),
            target_directory: PathBuf::from("experiments/exp-1/target"),
            status_path: PathBuf::from("experiments/exp-1/status.json"),
            report_path: PathBuf::from("experiments/exp-1/report.json"),
            last_updated_unix_ms: 10,
            baseline_snapshot_count: 2,
            target_snapshot_count: 0,
        };

    let bytes = serde_json::to_vec_pretty(&status).expect("serialize");
    let parsed: YuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentStatus =
        serde_json::from_slice(&bytes).expect("parse");

    assert_eq!(parsed, status);
}
