use std::path::PathBuf;

#[derive(Debug, PartialEq)]
pub(crate) enum Command {
    Summarize {
        capture_path: PathBuf,
    },
    RebuildProfile {
        capture_path: PathBuf,
        output_path: Option<PathBuf>,
    },
    InitConfig {
        output_path: PathBuf,
    },
    ReplayObservations {
        config_path: PathBuf,
        observations_path: PathBuf,
    },
    ShowEmulatorProcesses,
    ShowYuzuSession {
        mod_name: Option<String>,
    },
    ShowYuzuActiveStateSignalManifest {
        mod_name: Option<String>,
    },
    ShowYuzuDiscoveryStatus,
    SummarizeYuzuDiscoveryRuns {
        root_directory: Option<PathBuf>,
    },
    ShowLatestYuzuDiscoveryRun {
        root_directory: Option<PathBuf>,
    },
    CaptureYuzuDiscoveryNextStep {
        mod_name: Option<String>,
    },
    ScanYuzuSignatures {
        mod_name: Option<String>,
    },
    ScanYuzuMemory {
        mod_name: Option<String>,
    },
    SnapshotYuzuMemory {
        output_path: PathBuf,
        mod_name: Option<String>,
    },
    CaptureYuzuMemorySeries {
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        mod_name: Option<String>,
    },
    CaptureYuzuMemoryTransition {
        baseline_directory: PathBuf,
        target_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        mod_name: Option<String>,
    },
    AwaitYuzuMemoryTransition {
        baseline_directory: PathBuf,
        target_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        timeout_ms: u64,
        mod_name: Option<String>,
    },
    CaptureYuzuMemoryExperiment {
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        mod_name: Option<String>,
    },
    CaptureYuzuMemoryFocusedExperiment {
        source_report_path: PathBuf,
        output_root: PathBuf,
        region_limit: usize,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        mod_name: Option<String>,
    },
    RecommendYuzuFocusedRegions {
        source_report_path: PathBuf,
        region_limit: usize,
    },
    SnapshotYuzuFocusedRegionBytes {
        source_report_path: PathBuf,
        output_path: PathBuf,
        region_limit: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteSeries {
        source_report_path: PathBuf,
        output_directory: PathBuf,
        region_limit: usize,
        count: usize,
        interval_ms: u64,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteExperiment {
        source_report_path: PathBuf,
        output_root: PathBuf,
        region_limit: usize,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteExperimentWithLabel {
        source_report_path: PathBuf,
        label: String,
        output_root: PathBuf,
        region_limit: usize,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        mod_name: Option<String>,
    },
    RecommendYuzuFocusedRegionByteProbes {
        report_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeValues {
        report_path: PathBuf,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeExperiment {
        report_path: PathBuf,
        output_root: PathBuf,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_root: PathBuf,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    RecommendYuzuFocusedRegionByteProbesForLabels {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    CompareYuzuFocusedRegionByteProbeValues {
        left_path: PathBuf,
        right_path: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeExperimentLabelPairs {
        root_directory: PathBuf,
    },
    RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeLiveSeries {
        directory: PathBuf,
    },
    AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
        directory: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
        report_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
        root_directory: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
        root_directory: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        top_interpretations_per_offset: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
    },
    RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
    },
    RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
    },
    RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    RecommendYuzuFocusedRegionByteProbeStateCandidates {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        series_directory: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
    },
    SynthesizeYuzuFocusedRegionByteProbeStateModel {
        root_directory: PathBuf,
        baseline_label: String,
        training_label: String,
        match_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateModelWatchlistValues {
        input_path: PathBuf,
        output_path: PathBuf,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
        input_path: PathBuf,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
        directory: PathBuf,
    },
    AnalyzeYuzuFocusedRegionByteProbeStateModel {
        input_path: PathBuf,
        series_directory: Option<PathBuf>,
    },
    InstallYuzuFocusedRegionByteProbeStateModelManifest {
        input_path: PathBuf,
        manifest_name: String,
        mod_name: Option<String>,
    },
    SnapshotYuzuActiveStateSignalManifestValues {
        output_path: PathBuf,
        mod_name: Option<String>,
    },
    CaptureYuzuActiveStateSignalManifestSeries {
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        mod_name: Option<String>,
    },
    SummarizeYuzuActiveStateSignalManifestSeries {
        directory: PathBuf,
    },
    RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
        root_directory: PathBuf,
        left_baseline_label: String,
        left_target_label: String,
        right_baseline_label: String,
        right_target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
    },
    RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminators {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
        root_directory: PathBuf,
        left_left_baseline_label: String,
        left_left_target_label: String,
        left_right_baseline_label: String,
        left_right_target_label: String,
        right_left_baseline_label: String,
        right_left_target_label: String,
        right_right_baseline_label: String,
        right_right_target_label: String,
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
    },
    RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
        top_regions: usize,
        top_offsets_per_region: usize,
    },
    SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
        output_path: PathBuf,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        root_directory: PathBuf,
        left_left_left_baseline_label: String,
        left_left_left_target_label: String,
        left_left_right_baseline_label: String,
        left_left_right_target_label: String,
        left_right_left_baseline_label: String,
        left_right_left_target_label: String,
        left_right_right_baseline_label: String,
        left_right_right_target_label: String,
        right_left_left_baseline_label: String,
        right_left_left_target_label: String,
        right_left_right_baseline_label: String,
        right_left_right_target_label: String,
        right_right_left_baseline_label: String,
        right_right_left_target_label: String,
        right_right_right_baseline_label: String,
        right_right_right_target_label: String,
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        top_regions: usize,
        top_offsets_per_region: usize,
        mod_name: Option<String>,
    },
    SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
        left_directory: PathBuf,
        right_directory: PathBuf,
    },
    SetYuzuFocusedRegionByteExperimentLabel {
        report_path: PathBuf,
        label: String,
    },
    SummarizeYuzuFocusedRegionByteExperiments {
        root_directory: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteExperimentLabels {
        root_directory: PathBuf,
    },
    CompareYuzuFocusedRegionByteExperimentLabels {
        root_directory: PathBuf,
        baseline_label: String,
        target_label: String,
    },
    CompareYuzuFocusedRegionByteExperiments {
        baseline_report_path: PathBuf,
        target_report_path: PathBuf,
    },
    SummarizeYuzuFocusedRegionByteSeries {
        directory: PathBuf,
    },
    AnalyzeYuzuFocusedRegionByteSeries {
        directory: PathBuf,
        top_offsets_per_region: usize,
    },
    CompareYuzuFocusedRegionByteSeries {
        baseline_directory: PathBuf,
        target_directory: PathBuf,
    },
    CompareYuzuFocusedRegionBytes {
        left_path: PathBuf,
        right_path: PathBuf,
    },
    AwaitYuzuMemoryExperiment {
        output_root: PathBuf,
        count: usize,
        interval_ms: u64,
        pause_ms: u64,
        timeout_ms: u64,
        mod_name: Option<String>,
    },
    AnalyzeYuzuMemoryExperiment {
        report_path: PathBuf,
    },
    AwaitYuzuMemorySeries {
        output_directory: PathBuf,
        count: usize,
        interval_ms: u64,
        timeout_ms: u64,
        mod_name: Option<String>,
    },
    CompareYuzuMemorySnapshots {
        left_path: PathBuf,
        right_path: PathBuf,
    },
    SummarizeYuzuMemorySnapshots {
        directory: PathBuf,
    },
    CompareYuzuMemorySnapshotSets {
        baseline_directory: PathBuf,
        target_directory: PathBuf,
    },
    ShowProcessModules {
        pid: u32,
    },
    ShowProcessMemoryMap {
        pid: u32,
    },
    ReadProcessMemory {
        pid: u32,
        address: u64,
        length: usize,
    },
    ScanProcessMemory {
        pid: u32,
        address: u64,
        length: usize,
        pattern: String,
    },
    ScanProcessRegions {
        pid: u32,
        pattern: String,
    },
    ScanProcessModules {
        pid: u32,
        pattern: String,
    },
    ReadProcessModule {
        pid: u32,
        module_name: String,
        offset: u64,
        length: usize,
    },
    ScanProcessModule {
        pid: u32,
        module_name: String,
        pattern: String,
    },
    SetObservationTraces {
        config_path: PathBuf,
        enabled: bool,
    },
    ShowConfig {
        config_path: PathBuf,
    },
    SetRuntimeCandidateSourceMode {
        config_path: PathBuf,
        mode: String,
    },
    SetActivePersona {
        config_path: PathBuf,
        persona_name: String,
    },
    ClearActivePersona {
        config_path: PathBuf,
    },
    RecommendCapture {
        capture_path: PathBuf,
    },
    RecommendProfile {
        profile_path: PathBuf,
    },
    FitPersona {
        capture_path: PathBuf,
        persona_name: String,
        output_path: Option<PathBuf>,
    },
    SimulatePolicy {
        profile_path: PathBuf,
        candidates_path: PathBuf,
        frame_index: u64,
        persona_path: Option<PathBuf>,
    },
    SimulateActivePolicy {
        config_path: PathBuf,
        profile_path: PathBuf,
        candidates_path: PathBuf,
        frame_index: u64,
    },
    SimulateActiveCandidatePool {
        config_path: PathBuf,
        profile_path: PathBuf,
        candidates_path: PathBuf,
    },
    SimulateActiveGeneratedPolicy {
        config_path: PathBuf,
        profile_path: PathBuf,
        frame_index: u64,
    },
    SimulateActiveGeneratedControlState {
        config_path: PathBuf,
        profile_path: PathBuf,
        frame_index: u64,
        facing: String,
    },
    SimulateActiveGeneratedControlSequence {
        config_path: PathBuf,
        profile_path: PathBuf,
        frame_index: u64,
        facing: String,
    },
    ShowLatestAdaptiveMatch {
        data_root: PathBuf,
    },
    ListProfiles {
        data_root: PathBuf,
    },
    ClearProfile {
        data_root: PathBuf,
        opponent_key: String,
    },
    ListPersonas {
        data_root: PathBuf,
    },
    ClearPersona {
        data_root: PathBuf,
        persona_name: String,
    },
    ShowYuzuPaths {
        mod_name: Option<String>,
    },
    InitYuzu {
        mod_name: Option<String>,
    },
    DeployYuzu {
        plugin_path: PathBuf,
        mod_name: Option<String>,
    },
}

pub(crate) fn parse_command(args: &[String]) -> Result<Command, String> {
    match args {
        [command, capture_path] if command == "summarize" => Ok(Command::Summarize {
            capture_path: PathBuf::from(capture_path),
        }),
        [command, capture_path] if command == "rebuild-profile" => Ok(Command::RebuildProfile {
            capture_path: PathBuf::from(capture_path),
            output_path: None,
        }),
        [command, capture_path, output_path] if command == "rebuild-profile" => {
            Ok(Command::RebuildProfile {
                capture_path: PathBuf::from(capture_path),
                output_path: Some(PathBuf::from(output_path)),
            })
        }
        [command, output_path] if command == "init-config" => Ok(Command::InitConfig {
            output_path: PathBuf::from(output_path),
        }),
        [command, config_path, observations_path] if command == "replay-observations" => {
            Ok(Command::ReplayObservations {
                config_path: PathBuf::from(config_path),
                observations_path: PathBuf::from(observations_path),
            })
        }
        [command] if command == "show-emulator-processes" => Ok(Command::ShowEmulatorProcesses),
        [command] if command == "show-yuzu-session" => Ok(Command::ShowYuzuSession {
            mod_name: None,
        }),
        [command, mod_name] if command == "show-yuzu-session" => Ok(Command::ShowYuzuSession {
            mod_name: Some(mod_name.clone()),
        }),
        [command] if command == "show-yuzu-active-state-signal-manifest" => {
            Ok(Command::ShowYuzuActiveStateSignalManifest { mod_name: None })
        }
        [command, mod_name] if command == "show-yuzu-active-state-signal-manifest" => {
            Ok(Command::ShowYuzuActiveStateSignalManifest {
                mod_name: Some(mod_name.clone()),
            })
        }
        [command] if command == "show-yuzu-discovery-status" => {
            Ok(Command::ShowYuzuDiscoveryStatus)
        },
        [command] if command == "summarize-yuzu-discovery-runs" => {
            Ok(Command::SummarizeYuzuDiscoveryRuns {
                root_directory: None,
            })
        }
        [command, root_directory] if command == "summarize-yuzu-discovery-runs" => {
            Ok(Command::SummarizeYuzuDiscoveryRuns {
                root_directory: Some(PathBuf::from(root_directory)),
            })
        }
        [command] if command == "show-latest-yuzu-discovery-run" => {
            Ok(Command::ShowLatestYuzuDiscoveryRun {
                root_directory: None,
            })
        }
        [command, root_directory] if command == "show-latest-yuzu-discovery-run" => {
            Ok(Command::ShowLatestYuzuDiscoveryRun {
                root_directory: Some(PathBuf::from(root_directory)),
            })
        }
        [command] if command == "capture-yuzu-discovery-next-step" => {
            Ok(Command::CaptureYuzuDiscoveryNextStep { mod_name: None })
        }
        [command, mod_name] if command == "capture-yuzu-discovery-next-step" => {
            Ok(Command::CaptureYuzuDiscoveryNextStep {
                mod_name: Some(mod_name.clone()),
            })
        }
        [command] if command == "scan-yuzu-signatures" => Ok(Command::ScanYuzuSignatures {
            mod_name: None,
        }),
        [command, mod_name] if command == "scan-yuzu-signatures" => Ok(Command::ScanYuzuSignatures {
            mod_name: Some(mod_name.clone()),
        }),
        [command] if command == "scan-yuzu-memory" => Ok(Command::ScanYuzuMemory {
            mod_name: None,
        }),
        [command, mod_name] if command == "scan-yuzu-memory" => Ok(Command::ScanYuzuMemory {
            mod_name: Some(mod_name.clone()),
        }),
        [command, output_path] if command == "snapshot-yuzu-memory" => {
            Ok(Command::SnapshotYuzuMemory {
                output_path: PathBuf::from(output_path),
                mod_name: None,
            })
        }
        [command, output_path, mod_name] if command == "snapshot-yuzu-memory" => {
            Ok(Command::SnapshotYuzuMemory {
                output_path: PathBuf::from(output_path),
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, output_directory, count, interval_ms]
            if command == "capture-yuzu-memory-series" =>
        {
            Ok(Command::CaptureYuzuMemorySeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: None,
            })
        }
        [command, output_directory, count, interval_ms, mod_name]
            if command == "capture-yuzu-memory-series" =>
        {
            Ok(Command::CaptureYuzuMemorySeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, baseline_directory, target_directory, count, interval_ms, pause_ms]
            if command == "capture-yuzu-memory-transition" =>
        {
            Ok(Command::CaptureYuzuMemoryTransition {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: None,
            })
        }
        [command, baseline_directory, target_directory, count, interval_ms, pause_ms, mod_name]
            if command == "capture-yuzu-memory-transition" =>
        {
            Ok(Command::CaptureYuzuMemoryTransition {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, baseline_directory, target_directory, count, interval_ms, pause_ms, timeout_ms]
            if command == "await-yuzu-memory-transition" =>
        {
            Ok(Command::AwaitYuzuMemoryTransition {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: None,
            })
        }
        [
            command,
            baseline_directory,
            target_directory,
            count,
            interval_ms,
            pause_ms,
            timeout_ms,
            mod_name,
        ] if command == "await-yuzu-memory-transition" => {
            Ok(Command::AwaitYuzuMemoryTransition {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, output_root, count, interval_ms, pause_ms]
            if command == "capture-yuzu-memory-experiment" =>
        {
            Ok(Command::CaptureYuzuMemoryExperiment {
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: None,
            })
        }
        [command, output_root, count, interval_ms, pause_ms, mod_name]
            if command == "capture-yuzu-memory-experiment" =>
        {
            Ok(Command::CaptureYuzuMemoryExperiment {
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, source_report_path, output_root, region_limit, count, interval_ms, pause_ms]
            if command == "capture-yuzu-memory-focused-experiment" =>
        {
            Ok(Command::CaptureYuzuMemoryFocusedExperiment {
                source_report_path: PathBuf::from(source_report_path),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: None,
            })
        }
        [
            command,
            source_report_path,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        ] if command == "capture-yuzu-memory-focused-experiment" => {
            Ok(Command::CaptureYuzuMemoryFocusedExperiment {
                source_report_path: PathBuf::from(source_report_path),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, source_report_path] if command == "recommend-yuzu-focused-regions" => {
            Ok(Command::RecommendYuzuFocusedRegions {
                source_report_path: PathBuf::from(source_report_path),
                region_limit: 4,
            })
        }
        [command, source_report_path, region_limit]
            if command == "recommend-yuzu-focused-regions" =>
        {
            Ok(Command::RecommendYuzuFocusedRegions {
                source_report_path: PathBuf::from(source_report_path),
                region_limit: parse_length(region_limit)?,
            })
        }
        [command, source_report_path, output_path, region_limit]
            if command == "snapshot-yuzu-focused-region-bytes" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionBytes {
                source_report_path: PathBuf::from(source_report_path),
                output_path: PathBuf::from(output_path),
                region_limit: parse_length(region_limit)?,
                mod_name: None,
            })
        }
        [command, source_report_path, output_path, region_limit, mod_name]
            if command == "snapshot-yuzu-focused-region-bytes" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionBytes {
                source_report_path: PathBuf::from(source_report_path),
                output_path: PathBuf::from(output_path),
                region_limit: parse_length(region_limit)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, source_report_path, output_directory, region_limit, count, interval_ms]
            if command == "capture-yuzu-focused-region-byte-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteSeries {
                source_report_path: PathBuf::from(source_report_path),
                output_directory: PathBuf::from(output_directory),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: None,
            })
        }
        [
            command,
            source_report_path,
            output_directory,
            region_limit,
            count,
            interval_ms,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteSeries {
                source_report_path: PathBuf::from(source_report_path),
                output_directory: PathBuf::from(output_directory),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, source_report_path, output_root, region_limit, count, interval_ms, pause_ms]
            if command == "capture-yuzu-focused-region-byte-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteExperiment {
                source_report_path: PathBuf::from(source_report_path),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: None,
            })
        }
        [
            command,
            source_report_path,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteExperiment {
                source_report_path: PathBuf::from(source_report_path),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [
            command,
            source_report_path,
            label,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
        ] if command == "capture-yuzu-focused-region-byte-experiment-with-label" => {
            Ok(Command::CaptureYuzuFocusedRegionByteExperimentWithLabel {
                source_report_path: PathBuf::from(source_report_path),
                label: label.clone(),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: None,
            })
        }
        [
            command,
            source_report_path,
            label,
            output_root,
            region_limit,
            count,
            interval_ms,
            pause_ms,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-experiment-with-label" => {
            Ok(Command::CaptureYuzuFocusedRegionByteExperimentWithLabel {
                source_report_path: PathBuf::from(source_report_path),
                label: label.clone(),
                output_root: PathBuf::from(output_root),
                region_limit: parse_length(region_limit)?,
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, report_path] if command == "recommend-yuzu-focused-region-byte-probes" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbes {
                report_path: PathBuf::from(report_path),
                top_regions: 8,
                top_offsets_per_region: 16,
            })
        }
        [command, report_path, top_regions]
            if command == "recommend-yuzu-focused-region-byte-probes" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbes {
                report_path: PathBuf::from(report_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
            })
        }
        [command, report_path, top_regions, top_offsets_per_region]
            if command == "recommend-yuzu-focused-region-byte-probes" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbes {
                report_path: PathBuf::from(report_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, report_path, output_path]
            if command == "snapshot-yuzu-focused-region-byte-probe-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValues {
                report_path: PathBuf::from(report_path),
                output_path: PathBuf::from(output_path),
                top_regions: 8,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, report_path, output_path, top_regions]
            if command == "snapshot-yuzu-focused-region-byte-probe-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValues {
                report_path: PathBuf::from(report_path),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, report_path, output_path, top_regions, top_offsets_per_region]
            if command == "snapshot-yuzu-focused-region-byte-probe-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValues {
                report_path: PathBuf::from(report_path),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [command, report_path, output_path, top_regions, top_offsets_per_region, mod_name]
            if command == "snapshot-yuzu-focused-region-byte-probe-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValues {
                report_path: PathBuf::from(report_path),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, report_path, output_root, pause_ms]
            if command == "capture-yuzu-focused-region-byte-probe-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperiment {
                report_path: PathBuf::from(report_path),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: 8,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, report_path, output_root, pause_ms, top_regions]
            if command == "capture-yuzu-focused-region-byte-probe-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperiment {
                report_path: PathBuf::from(report_path),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, report_path, output_root, pause_ms, top_regions, top_offsets_per_region]
            if command == "capture-yuzu-focused-region-byte-probe-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperiment {
                report_path: PathBuf::from(report_path),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            report_path,
            output_root,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-probe-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperiment {
                report_path: PathBuf::from(report_path),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory, baseline_label, target_label, output_path]
            if command == "snapshot-yuzu-focused-region-byte-probe-values-for-labels" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: 8,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions]
            if command == "snapshot-yuzu-focused-region-byte-probe-values-for-labels" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-values-for-labels" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-values-for-labels" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeValuesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory, baseline_label, target_label, output_root, pause_ms]
            if command == "capture-yuzu-focused-region-byte-probe-experiment-for-labels" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: 8,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [command, root_directory, baseline_label, target_label, output_root, pause_ms, top_regions]
            if command == "capture-yuzu-focused-region-byte-probe-experiment-for-labels" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_root,
            pause_ms,
            top_regions,
            top_offsets_per_region,
        ] if command == "capture-yuzu-focused-region-byte-probe-experiment-for-labels" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_root,
            pause_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-probe-experiment-for-labels" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeExperimentForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory, baseline_label, target_label]
            if command == "recommend-yuzu-focused-region-byte-probes-for-labels" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: 8,
                top_offsets_per_region: 16,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions]
            if command == "recommend-yuzu-focused-region-byte-probes-for-labels" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 16,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions, top_offsets_per_region]
            if command == "recommend-yuzu-focused-region-byte-probes-for-labels" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbesForLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, left_path, right_path]
            if command == "compare-yuzu-focused-region-byte-probe-values" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeValues {
                left_path: PathBuf::from(left_path),
                right_path: PathBuf::from(right_path),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-experiments" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-experiment-label-pairs" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeExperimentLabelPairs {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory, baseline_label, target_label]
            if command == "recommend-yuzu-focused-region-byte-probe-live-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: 4,
                top_offsets_per_region: 8,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions]
            if command == "recommend-yuzu-focused-region-byte-probe-live-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions, top_offsets_per_region]
            if command == "recommend-yuzu-focused-region-byte-probe-live-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeLiveWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, root_directory, baseline_label, target_label, output_path]
            if command == "snapshot-yuzu-focused-region-byte-probe-live-watchlist-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions]
            if command == "snapshot-yuzu-focused-region-byte-probe-live-watchlist-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-live-watchlist-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-live-watchlist-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeLiveWatchlistValues {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
        ] if command == "capture-yuzu-focused-region-byte-probe-live-watchlist-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
        ] if command == "capture-yuzu-focused-region-byte-probe-live-watchlist-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
        ] if command == "capture-yuzu-focused-region-byte-probe-live-watchlist-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-probe-live-watchlist-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeLiveWatchlistSeries {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory] if command == "summarize-yuzu-focused-region-byte-probe-live-series" => {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeLiveSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, directory] if command == "analyze-yuzu-focused-region-byte-probe-live-series-scalars" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
                directory: PathBuf::from(directory),
                top_regions: 4,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, directory, top_regions]
            if command == "analyze-yuzu-focused-region-byte-probe-live-series-scalars" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
                directory: PathBuf::from(directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, directory, top_regions, top_offsets_per_region]
            if command == "analyze-yuzu-focused-region-byte-probe-live-series-scalars" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
                directory: PathBuf::from(directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: 3,
            })
        }
        [command, directory, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "analyze-yuzu-focused-region-byte-probe-live-series-scalars" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeLiveSeriesScalars {
                directory: PathBuf::from(directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
            })
        }
        [command, report_path]
            if command == "analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
                report_path: PathBuf::from(report_path),
                top_regions: 4,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, report_path, top_regions]
            if command == "analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
                report_path: PathBuf::from(report_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, report_path, top_regions, top_offsets_per_region]
            if command == "analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
                report_path: PathBuf::from(report_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: 3,
            })
        }
        [command, report_path, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateCandidateExperimentHypotheses {
                report_path: PathBuf::from(report_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
                root_directory: PathBuf::from(root_directory),
                top_regions: 4,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, top_regions]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
                root_directory: PathBuf::from(root_directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, top_regions, top_offsets_per_region]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
                root_directory: PathBuf::from(root_directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypotheses {
                root_directory: PathBuf::from(root_directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [command, root_directory, top_regions]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [command, root_directory, top_regions, top_offsets_per_region]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [command, root_directory, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: 3,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
            top_interpretations_per_offset,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateCandidateHypothesisLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                },
            )
        }
        [command, root_directory, baseline_label, target_label]
            if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: 4,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions]
            if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions, top_offsets_per_region]
            if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: 3,
            })
        }
        [command, root_directory, baseline_label, target_label, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlist {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
            })
        }
        [command, root_directory, baseline_label, target_label, output_path]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions, top_offsets_per_region]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_path, top_regions, top_offsets_per_region, top_interpretations_per_offset, mod_name]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistValues {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_directory, count, interval_ms]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_directory, count, interval_ms, top_regions]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_directory, count, interval_ms, top_regions, top_offsets_per_region]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_directory, count, interval_ms, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_directory, count, interval_ms, top_regions, top_offsets_per_region, top_interpretations_per_offset, mod_name]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistSeries {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-live-series" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-live-series" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateHypothesisLiveSeries {
                left_directory: PathBuf::from(left_directory),
                right_directory: PathBuf::from(right_directory),
            })
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms, pause_ms]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms, pause_ms, top_regions]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms, pause_ms, top_regions, top_offsets_per_region]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: 3,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms, pause_ms, top_regions, top_offsets_per_region, top_interpretations_per_offset]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: None,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms, pause_ms, top_regions, top_offsets_per_region, top_interpretations_per_offset, mod_name]
            if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiment {
                    root_directory: PathBuf::from(root_directory),
                    baseline_label: baseline_label.clone(),
                    target_label: target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    top_interpretations_per_offset: parse_length(top_interpretations_per_offset)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiments" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    directory: PathBuf::from(directory),
                },
            )
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorSeries {
                    left_directory: PathBuf::from(left_directory),
                    right_directory: PathBuf::from(right_directory),
                },
            )
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_baseline_label: left_baseline_label.clone(),
                    left_target_label: left_target_label.clone(),
                    right_baseline_label: right_baseline_label.clone(),
                    right_target_label: right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiments" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperiments {
                    root_directory: PathBuf::from(root_directory),
                },
            )
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                },
            )
        }
        [
            command,
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                },
            )
        }
        [
            command,
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                },
            )
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(
                Command::SnapshotYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorValues {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_path: PathBuf::from(output_path),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_directory: PathBuf::from(output_directory),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    directory: PathBuf::from(directory),
                },
            )
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorSeries {
                    left_directory: PathBuf::from(left_directory),
                    right_directory: PathBuf::from(right_directory),
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: 4,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: None,
                },
            )
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(
                Command::CaptureYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                    root_directory: PathBuf::from(root_directory),
                    left_left_baseline_label: left_left_baseline_label.clone(),
                    left_left_target_label: left_left_target_label.clone(),
                    left_right_baseline_label: left_right_baseline_label.clone(),
                    left_right_target_label: left_right_target_label.clone(),
                    right_left_baseline_label: right_left_baseline_label.clone(),
                    right_left_target_label: right_left_target_label.clone(),
                    right_right_baseline_label: right_right_baseline_label.clone(),
                    right_right_target_label: right_right_target_label.clone(),
                    output_root: PathBuf::from(output_root),
                    count: parse_length(count)?,
                    interval_ms: parse_interval_ms(interval_ms)?,
                    pause_ms: parse_interval_ms(pause_ms)?,
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                    mod_name: Some(mod_name.clone()),
                },
            )
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiments" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperiments {
                    root_directory: PathBuf::from(root_directory),
                },
            )
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(
                Command::SummarizeYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                },
            )
        }
        [
            command,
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
        ] if command == "compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(
                Command::CompareYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
                    root_directory: PathBuf::from(root_directory),
                    left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                    left_left_left_target_label: left_left_left_target_label.clone(),
                    left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                    left_left_right_target_label: left_left_right_target_label.clone(),
                    left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                    left_right_left_target_label: left_right_left_target_label.clone(),
                    left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                    left_right_right_target_label: left_right_right_target_label.clone(),
                    right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                    right_left_left_target_label: right_left_left_target_label.clone(),
                    right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                    right_left_right_target_label: right_left_right_target_label.clone(),
                    right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                    right_right_left_target_label: right_right_left_target_label.clone(),
                    right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                    right_right_right_target_label: right_right_right_target_label.clone(),
                },
            )
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                    left_left_left_target_label: left_left_left_target_label.clone(),
                    left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                    left_left_right_target_label: left_left_right_target_label.clone(),
                    left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                    left_right_left_target_label: left_right_left_target_label.clone(),
                    left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                    left_right_right_target_label: left_right_right_target_label.clone(),
                    right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                    right_left_left_target_label: right_left_left_target_label.clone(),
                    right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                    right_left_right_target_label: right_left_right_target_label.clone(),
                    right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                    right_right_left_target_label: right_right_left_target_label.clone(),
                    right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                    right_right_right_target_label: right_right_right_target_label.clone(),
                    top_regions: 4,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                    left_left_left_target_label: left_left_left_target_label.clone(),
                    left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                    left_left_right_target_label: left_left_right_target_label.clone(),
                    left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                    left_right_left_target_label: left_right_left_target_label.clone(),
                    left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                    left_right_right_target_label: left_right_right_target_label.clone(),
                    right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                    right_left_left_target_label: right_left_left_target_label.clone(),
                    right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                    right_left_right_target_label: right_left_right_target_label.clone(),
                    right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                    right_right_left_target_label: right_right_left_target_label.clone(),
                    right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                    right_right_right_target_label: right_right_right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: 8,
                },
            )
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(
                Command::RecommendYuzuFocusedRegionByteProbeStateHypothesisWatchlistExperimentDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                    root_directory: PathBuf::from(root_directory),
                    left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                    left_left_left_target_label: left_left_left_target_label.clone(),
                    left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                    left_left_right_target_label: left_left_right_target_label.clone(),
                    left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                    left_right_left_target_label: left_right_left_target_label.clone(),
                    left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                    left_right_right_target_label: left_right_right_target_label.clone(),
                    right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                    right_left_left_target_label: right_left_left_target_label.clone(),
                    right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                    right_left_right_target_label: right_left_right_target_label.clone(),
                    right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                    right_right_left_target_label: right_right_left_target_label.clone(),
                    right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                    right_right_right_target_label: right_right_right_target_label.clone(),
                    top_regions: parse_length(top_regions)?,
                    top_offsets_per_region: parse_length(top_offsets_per_region)?,
                },
            )
        }
        [command, root_directory, baseline_label, target_label, series_directory]
            if command == "recommend-yuzu-focused-region-byte-probe-state-candidates" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidates {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                series_directory: PathBuf::from(series_directory),
                top_regions: 4,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            series_directory,
            top_regions,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidates" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidates {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                series_directory: PathBuf::from(series_directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            series_directory,
            top_regions,
            top_offsets_per_region,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidates" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidates {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                series_directory: PathBuf::from(series_directory),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, root_directory, baseline_label, target_label, output_root, count, interval_ms]
            if command == "capture-yuzu-focused-region-byte-probe-state-candidate-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_root,
            count,
            interval_ms,
            top_regions,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_root,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            target_label,
            output_root,
            count,
            interval_ms,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateExperiment {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-experiments" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pairs" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pairs" => {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairs {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
            })
        }
        [command, root_directory, baseline_label, training_label, match_label]
            if command == "synthesize-yuzu-focused-region-byte-probe-state-model" =>
        {
            Ok(Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                training_label: training_label.clone(),
                match_label: match_label.clone(),
                top_regions: 4,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            training_label,
            match_label,
            top_regions,
        ] if command == "synthesize-yuzu-focused-region-byte-probe-state-model" => {
            Ok(Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                training_label: training_label.clone(),
                match_label: match_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            baseline_label,
            training_label,
            match_label,
            top_regions,
            top_offsets_per_region,
        ] if command == "synthesize-yuzu-focused-region-byte-probe-state-model" => {
            Ok(Command::SynthesizeYuzuFocusedRegionByteProbeStateModel {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                training_label: training_label.clone(),
                match_label: match_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, input_path, output_path]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateModelWatchlistValues {
                input_path: PathBuf::from(input_path),
                output_path: PathBuf::from(output_path),
                mod_name: None,
            })
        }
        [command, input_path, output_path, mod_name]
            if command == "snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateModelWatchlistValues {
                input_path: PathBuf::from(input_path),
                output_path: PathBuf::from(output_path),
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, input_path, output_directory, count, interval_ms]
            if command == "capture-yuzu-focused-region-byte-probe-state-model-watchlist-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
                input_path: PathBuf::from(input_path),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: None,
            })
        }
        [command, input_path, output_directory, count, interval_ms, mod_name]
            if command == "capture-yuzu-focused-region-byte-probe-state-model-watchlist-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
                input_path: PathBuf::from(input_path),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-model-watchlist-series" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateModelWatchlistSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, input_path]
            if command == "analyze-yuzu-focused-region-byte-probe-state-model" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateModel {
                input_path: PathBuf::from(input_path),
                series_directory: None,
            })
        }
        [command, input_path, series_directory]
            if command == "analyze-yuzu-focused-region-byte-probe-state-model" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteProbeStateModel {
                input_path: PathBuf::from(input_path),
                series_directory: Some(PathBuf::from(series_directory)),
            })
        }
        [command, input_path, manifest_name]
            if command == "install-yuzu-focused-region-byte-probe-state-model-manifest" =>
        {
            Ok(Command::InstallYuzuFocusedRegionByteProbeStateModelManifest {
                input_path: PathBuf::from(input_path),
                manifest_name: manifest_name.clone(),
                mod_name: None,
            })
        }
        [command, input_path, manifest_name, mod_name]
            if command == "install-yuzu-focused-region-byte-probe-state-model-manifest" =>
        {
            Ok(Command::InstallYuzuFocusedRegionByteProbeStateModelManifest {
                input_path: PathBuf::from(input_path),
                manifest_name: manifest_name.clone(),
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, output_path] if command == "snapshot-yuzu-active-state-signal-manifest-values" => {
            Ok(Command::SnapshotYuzuActiveStateSignalManifestValues {
                output_path: PathBuf::from(output_path),
                mod_name: None,
            })
        }
        [command, output_path, mod_name]
            if command == "snapshot-yuzu-active-state-signal-manifest-values" =>
        {
            Ok(Command::SnapshotYuzuActiveStateSignalManifestValues {
                output_path: PathBuf::from(output_path),
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, output_directory, count, interval_ms]
            if command == "capture-yuzu-active-state-signal-manifest-series" =>
        {
            Ok(Command::CaptureYuzuActiveStateSignalManifestSeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: None,
            })
        }
        [command, output_directory, count, interval_ms, mod_name]
            if command == "capture-yuzu-active-state-signal-manifest-series" =>
        {
            Ok(Command::CaptureYuzuActiveStateSignalManifestSeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory] if command == "summarize-yuzu-active-state-signal-manifest-series" => {
            Ok(Command::SummarizeYuzuActiveStateSignalManifestSeries {
                directory: PathBuf::from(directory),
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                top_regions: 4,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            top_regions,
            top_offsets_per_region,
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators" => {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_path,
            top_regions,
            top_offsets_per_region,
            mod_name,
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values" => {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_directory,
            count,
            interval_ms,
            top_regions,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorSeries {
                left_directory: PathBuf::from(left_directory),
                right_directory: PathBuf::from(right_directory),
            })
        }
        [
            command,
            root_directory,
            left_baseline_label,
            left_target_label,
            right_baseline_label,
            right_target_label,
            output_root,
            count,
            interval_ms,
            pause_ms,
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment" => {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_baseline_label: left_baseline_label.clone(),
                left_target_label: left_target_label.clone(),
                right_baseline_label: right_baseline_label.clone(),
                right_target_label: right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiments" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [
            command,
            root_directory,
            left_left_baseline_label,
            left_left_target_label,
            left_right_baseline_label,
            left_right_target_label,
            right_left_baseline_label,
            right_left_target_label,
            right_right_baseline_label,
            right_right_target_label,
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairs {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
            })
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                left_directory: PathBuf::from(left_directory),
                right_directory: PathBuf::from(right_directory),
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiment {
                root_directory: PathBuf::from(root_directory),
                left_left_baseline_label: left_left_baseline_label.clone(),
                left_left_target_label: left_left_target_label.clone(),
                left_right_baseline_label: left_right_baseline_label.clone(),
                left_right_target_label: left_right_target_label.clone(),
                right_left_baseline_label: right_left_baseline_label.clone(),
                right_left_target_label: right_left_target_label.clone(),
                right_right_baseline_label: right_right_baseline_label.clone(),
                right_right_target_label: right_right_target_label.clone(),
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiments" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [
            command,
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
        ] if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairs {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
            })
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                top_regions: 4,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
            })
        }
        [
            command,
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
        ] if command == "recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators" =>
        {
            Ok(Command::RecommendYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminators {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values" =>
        {
            Ok(Command::SnapshotYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorValues {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_path: PathBuf::from(output_path),
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: 4,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: 8,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: None,
            })
        }
        [
            command,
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
        ] if command == "capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CaptureYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                root_directory: PathBuf::from(root_directory),
                left_left_left_baseline_label: left_left_left_baseline_label.clone(),
                left_left_left_target_label: left_left_left_target_label.clone(),
                left_left_right_baseline_label: left_left_right_baseline_label.clone(),
                left_left_right_target_label: left_left_right_target_label.clone(),
                left_right_left_baseline_label: left_right_left_baseline_label.clone(),
                left_right_left_target_label: left_right_left_target_label.clone(),
                left_right_right_baseline_label: left_right_right_baseline_label.clone(),
                left_right_right_target_label: left_right_right_target_label.clone(),
                right_left_left_baseline_label: right_left_left_baseline_label.clone(),
                right_left_left_target_label: right_left_left_target_label.clone(),
                right_left_right_baseline_label: right_left_right_baseline_label.clone(),
                right_left_right_target_label: right_left_right_target_label.clone(),
                right_right_left_baseline_label: right_right_left_baseline_label.clone(),
                right_right_left_target_label: right_right_left_target_label.clone(),
                right_right_right_baseline_label: right_right_right_baseline_label.clone(),
                right_right_right_target_label: right_right_right_target_label.clone(),
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                top_regions: parse_length(top_regions)?,
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, directory]
            if command == "summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, left_directory, right_directory]
            if command == "compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteProbeStateCandidateLabelPairDiscriminatorExperimentLabelPairDiscriminatorExperimentLabelPairDiscriminatorSeries {
                left_directory: PathBuf::from(left_directory),
                right_directory: PathBuf::from(right_directory),
            })
        }
        [command, report_path, label] if command == "set-yuzu-focused-region-byte-experiment-label" =>
        {
            Ok(Command::SetYuzuFocusedRegionByteExperimentLabel {
                report_path: PathBuf::from(report_path),
                label: label.clone(),
            })
        }
        [command, root_directory] if command == "summarize-yuzu-focused-region-byte-experiments" => {
            Ok(Command::SummarizeYuzuFocusedRegionByteExperiments {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory]
            if command == "summarize-yuzu-focused-region-byte-experiment-labels" =>
        {
            Ok(Command::SummarizeYuzuFocusedRegionByteExperimentLabels {
                root_directory: PathBuf::from(root_directory),
            })
        }
        [command, root_directory, baseline_label, target_label]
            if command == "compare-yuzu-focused-region-byte-experiment-labels" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteExperimentLabels {
                root_directory: PathBuf::from(root_directory),
                baseline_label: baseline_label.clone(),
                target_label: target_label.clone(),
            })
        }
        [command, baseline_report_path, target_report_path]
            if command == "compare-yuzu-focused-region-byte-experiments" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteExperiments {
                baseline_report_path: PathBuf::from(baseline_report_path),
                target_report_path: PathBuf::from(target_report_path),
            })
        }
        [command, directory] if command == "summarize-yuzu-focused-region-byte-series" => {
            Ok(Command::SummarizeYuzuFocusedRegionByteSeries {
                directory: PathBuf::from(directory),
            })
        }
        [command, directory] if command == "analyze-yuzu-focused-region-byte-series" => {
            Ok(Command::AnalyzeYuzuFocusedRegionByteSeries {
                directory: PathBuf::from(directory),
                top_offsets_per_region: 16,
            })
        }
        [command, directory, top_offsets_per_region]
            if command == "analyze-yuzu-focused-region-byte-series" =>
        {
            Ok(Command::AnalyzeYuzuFocusedRegionByteSeries {
                directory: PathBuf::from(directory),
                top_offsets_per_region: parse_length(top_offsets_per_region)?,
            })
        }
        [command, baseline_directory, target_directory]
            if command == "compare-yuzu-focused-region-byte-series" =>
        {
            Ok(Command::CompareYuzuFocusedRegionByteSeries {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
            })
        }
        [command, left_path, right_path] if command == "compare-yuzu-focused-region-bytes" => {
            Ok(Command::CompareYuzuFocusedRegionBytes {
                left_path: PathBuf::from(left_path),
                right_path: PathBuf::from(right_path),
            })
        }
        [command, output_root, count, interval_ms, pause_ms, timeout_ms]
            if command == "await-yuzu-memory-experiment" =>
        {
            Ok(Command::AwaitYuzuMemoryExperiment {
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: None,
            })
        }
        [command, output_root, count, interval_ms, pause_ms, timeout_ms, mod_name]
            if command == "await-yuzu-memory-experiment" =>
        {
            Ok(Command::AwaitYuzuMemoryExperiment {
                output_root: PathBuf::from(output_root),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                pause_ms: parse_interval_ms(pause_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, report_path] if command == "analyze-yuzu-memory-experiment" => {
            Ok(Command::AnalyzeYuzuMemoryExperiment {
                report_path: PathBuf::from(report_path),
            })
        }
        [command, output_directory, count, interval_ms, timeout_ms]
            if command == "await-yuzu-memory-series" =>
        {
            Ok(Command::AwaitYuzuMemorySeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: None,
            })
        }
        [command, output_directory, count, interval_ms, timeout_ms, mod_name]
            if command == "await-yuzu-memory-series" =>
        {
            Ok(Command::AwaitYuzuMemorySeries {
                output_directory: PathBuf::from(output_directory),
                count: parse_length(count)?,
                interval_ms: parse_interval_ms(interval_ms)?,
                timeout_ms: parse_interval_ms(timeout_ms)?,
                mod_name: Some(mod_name.clone()),
            })
        }
        [command, left_path, right_path] if command == "compare-yuzu-memory-snapshots" => {
            Ok(Command::CompareYuzuMemorySnapshots {
                left_path: PathBuf::from(left_path),
                right_path: PathBuf::from(right_path),
            })
        }
        [command, directory] if command == "summarize-yuzu-memory-snapshots" => {
            Ok(Command::SummarizeYuzuMemorySnapshots {
                directory: PathBuf::from(directory),
            })
        }
        [command, baseline_directory, target_directory]
            if command == "compare-yuzu-memory-snapshot-sets" =>
        {
            Ok(Command::CompareYuzuMemorySnapshotSets {
                baseline_directory: PathBuf::from(baseline_directory),
                target_directory: PathBuf::from(target_directory),
            })
        }
        [command, pid] if command == "show-process-modules" => Ok(Command::ShowProcessModules {
            pid: parse_pid(pid)?,
        }),
        [command, pid] if command == "show-process-memory-map" => Ok(Command::ShowProcessMemoryMap {
            pid: parse_pid(pid)?,
        }),
        [command, pid, address, length] if command == "read-process-memory" => {
            Ok(Command::ReadProcessMemory {
                pid: parse_pid(pid)?,
                address: parse_address(address)?,
                length: parse_length(length)?,
            })
        }
        [command, pid, address, length, pattern @ ..] if command == "scan-process-memory" => {
            let pattern = join_pattern_args(pattern)?;
            Ok(Command::ScanProcessMemory {
                pid: parse_pid(pid)?,
                address: parse_address(address)?,
                length: parse_length(length)?,
                pattern,
            })
        }
        [command, pid, pattern @ ..] if command == "scan-process-regions" => {
            let pattern = join_pattern_args(pattern)?;
            Ok(Command::ScanProcessRegions {
                pid: parse_pid(pid)?,
                pattern,
            })
        }
        [command, pid, pattern @ ..] if command == "scan-process-modules" => {
            let pattern = join_pattern_args(pattern)?;
            Ok(Command::ScanProcessModules {
                pid: parse_pid(pid)?,
                pattern,
            })
        }
        [command, pid, module_name, offset, length] if command == "read-process-module" => {
            Ok(Command::ReadProcessModule {
                pid: parse_pid(pid)?,
                module_name: module_name.clone(),
                offset: parse_address(offset)?,
                length: parse_length(length)?,
            })
        }
        [command, pid, module_name, pattern @ ..] if command == "scan-process-module" => {
            let pattern = join_pattern_args(pattern)?;
            Ok(Command::ScanProcessModule {
                pid: parse_pid(pid)?,
                module_name: module_name.clone(),
                pattern,
            })
        }
        [command, config_path, enabled] if command == "set-observation-traces" => {
            Ok(Command::SetObservationTraces {
                config_path: PathBuf::from(config_path),
                enabled: parse_bool_flag(enabled)?,
            })
        }
        [command, config_path] if command == "show-config" => Ok(Command::ShowConfig {
            config_path: PathBuf::from(config_path),
        }),
        [command, config_path, mode] if command == "set-runtime-candidate-source-mode" => {
            Ok(Command::SetRuntimeCandidateSourceMode {
                config_path: PathBuf::from(config_path),
                mode: mode.clone(),
            })
        }
        [command, config_path, persona_name] if command == "set-active-persona" => {
            Ok(Command::SetActivePersona {
                config_path: PathBuf::from(config_path),
                persona_name: persona_name.clone(),
            })
        }
        [command, config_path] if command == "clear-active-persona" => {
            Ok(Command::ClearActivePersona {
                config_path: PathBuf::from(config_path),
            })
        }
        [command, capture_path] if command == "recommend-capture" => Ok(Command::RecommendCapture {
            capture_path: PathBuf::from(capture_path),
        }),
        [command, profile_path] if command == "recommend-profile" => Ok(Command::RecommendProfile {
            profile_path: PathBuf::from(profile_path),
        }),
        [command, capture_path, persona_name] if command == "fit-persona" => Ok(Command::FitPersona {
            capture_path: PathBuf::from(capture_path),
            persona_name: persona_name.clone(),
            output_path: None,
        }),
        [command, capture_path, persona_name, output_path] if command == "fit-persona" => {
            Ok(Command::FitPersona {
                capture_path: PathBuf::from(capture_path),
                persona_name: persona_name.clone(),
                output_path: Some(PathBuf::from(output_path)),
            })
        }
        [command, profile_path, candidates_path, frame_index] if command == "simulate-policy" => {
            Ok(Command::SimulatePolicy {
                profile_path: PathBuf::from(profile_path),
                candidates_path: PathBuf::from(candidates_path),
                frame_index: parse_frame_index(frame_index)?,
                persona_path: None,
            })
        }
        [command, profile_path, candidates_path, frame_index, persona_path]
            if command == "simulate-policy" =>
        {
            Ok(Command::SimulatePolicy {
                profile_path: PathBuf::from(profile_path),
                candidates_path: PathBuf::from(candidates_path),
                frame_index: parse_frame_index(frame_index)?,
                persona_path: Some(PathBuf::from(persona_path)),
            })
        }
        [command, config_path, profile_path, candidates_path, frame_index]
            if command == "simulate-active-policy" =>
        {
            Ok(Command::SimulateActivePolicy {
                config_path: PathBuf::from(config_path),
                profile_path: PathBuf::from(profile_path),
                candidates_path: PathBuf::from(candidates_path),
                frame_index: parse_frame_index(frame_index)?,
            })
        }
        [command, config_path, profile_path, candidates_path]
            if command == "simulate-active-candidate-pool" =>
        {
            Ok(Command::SimulateActiveCandidatePool {
                config_path: PathBuf::from(config_path),
                profile_path: PathBuf::from(profile_path),
                candidates_path: PathBuf::from(candidates_path),
            })
        }
        [command, config_path, profile_path, frame_index]
            if command == "simulate-active-generated-policy" =>
        {
            Ok(Command::SimulateActiveGeneratedPolicy {
                config_path: PathBuf::from(config_path),
                profile_path: PathBuf::from(profile_path),
                frame_index: parse_frame_index(frame_index)?,
            })
        }
        [command, config_path, profile_path, frame_index, facing]
            if command == "simulate-active-generated-control-state" =>
        {
            Ok(Command::SimulateActiveGeneratedControlState {
                config_path: PathBuf::from(config_path),
                profile_path: PathBuf::from(profile_path),
                frame_index: parse_frame_index(frame_index)?,
                facing: facing.clone(),
            })
        }
        [command, config_path, profile_path, frame_index, facing]
            if command == "simulate-active-generated-control-sequence" =>
        {
            Ok(Command::SimulateActiveGeneratedControlSequence {
                config_path: PathBuf::from(config_path),
                profile_path: PathBuf::from(profile_path),
                frame_index: parse_frame_index(frame_index)?,
                facing: facing.clone(),
            })
        }
        [command, data_root] if command == "show-latest-adaptive-match" => {
            Ok(Command::ShowLatestAdaptiveMatch {
                data_root: PathBuf::from(data_root),
            })
        }
        [command, data_root] if command == "list-profiles" => Ok(Command::ListProfiles {
            data_root: PathBuf::from(data_root),
        }),
        [command, data_root, opponent_key] if command == "clear-profile" => {
            Ok(Command::ClearProfile {
                data_root: PathBuf::from(data_root),
                opponent_key: opponent_key.clone(),
            })
        }
        [command, data_root] if command == "list-personas" => Ok(Command::ListPersonas {
            data_root: PathBuf::from(data_root),
        }),
        [command, data_root, persona_name] if command == "clear-persona" => {
            Ok(Command::ClearPersona {
                data_root: PathBuf::from(data_root),
                persona_name: persona_name.clone(),
            })
        }
        [command] if command == "show-yuzu-paths" => Ok(Command::ShowYuzuPaths { mod_name: None }),
        [command, mod_name] if command == "show-yuzu-paths" => Ok(Command::ShowYuzuPaths {
            mod_name: Some(mod_name.clone()),
        }),
        [command] if command == "init-yuzu" => Ok(Command::InitYuzu { mod_name: None }),
        [command, mod_name] if command == "init-yuzu" => Ok(Command::InitYuzu {
            mod_name: Some(mod_name.clone()),
        }),
        [command, plugin_path] if command == "deploy-yuzu" => Ok(Command::DeployYuzu {
            plugin_path: PathBuf::from(plugin_path),
            mod_name: None,
        }),
        [command, plugin_path, mod_name] if command == "deploy-yuzu" => Ok(Command::DeployYuzu {
            plugin_path: PathBuf::from(plugin_path),
            mod_name: Some(mod_name.clone()),
        }),
        _ => Err(usage()),
    }
}

fn usage() -> String {
    [
        "Usage:",
        "  telemetry_cli summarize <capture.jsonl>",
        "  telemetry_cli rebuild-profile <capture.jsonl> [output.json]",
        "  telemetry_cli init-config <config.json>",
        "  telemetry_cli replay-observations <config.json> <observations.jsonl>",
        "  telemetry_cli show-emulator-processes",
        "  telemetry_cli show-yuzu-session [mod-name]",
        "  telemetry_cli show-yuzu-active-state-signal-manifest [mod-name]",
        "  telemetry_cli show-yuzu-discovery-status",
        "  telemetry_cli summarize-yuzu-discovery-runs [root-dir]",
        "  telemetry_cli show-latest-yuzu-discovery-run [root-dir]",
        "  telemetry_cli capture-yuzu-discovery-next-step [mod-name]",
        "  telemetry_cli scan-yuzu-signatures [mod-name]",
        "  telemetry_cli scan-yuzu-memory [mod-name]",
        "  telemetry_cli snapshot-yuzu-memory <output.json> [mod-name]",
        "  telemetry_cli capture-yuzu-memory-series <output-dir> <count> <interval-ms> [mod-name]",
        "  telemetry_cli capture-yuzu-memory-transition <baseline-dir> <target-dir> <count> <interval-ms> <pause-ms> [mod-name]",
        "  telemetry_cli await-yuzu-memory-transition <baseline-dir> <target-dir> <count> <interval-ms> <pause-ms> <timeout-ms> [mod-name]",
        "  telemetry_cli capture-yuzu-memory-experiment <output-root> <count> <interval-ms> <pause-ms> [mod-name]",
        "  telemetry_cli capture-yuzu-memory-focused-experiment <report.json> <output-root> <region-limit> <count> <interval-ms> <pause-ms> [mod-name]",
        "  telemetry_cli recommend-yuzu-focused-regions <report.json> [region-limit]",
        "  telemetry_cli snapshot-yuzu-focused-region-bytes <report.json> <output.json> <region-limit> [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-series <report.json> <output-dir> <region-limit> <count> <interval-ms> [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-experiment <report.json> <output-root> <region-limit> <count> <interval-ms> <pause-ms> [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-experiment-with-label <report.json> <label> <output-root> <region-limit> <count> <interval-ms> <pause-ms> [mod-name]",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probes <report.json> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-values <report.json> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-experiment <report.json> <output-root> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-values-for-labels <root-dir> <baseline-label> <target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-experiment-for-labels <root-dir> <baseline-label> <target-label> <output-root> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probes-for-labels <root-dir> <baseline-label> <target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-values <left.json> <right.json>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-experiment-label-pairs <root-dir>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-live-watchlist <root-dir> <baseline-label> <target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-live-watchlist-values <root-dir> <baseline-label> <target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-live-watchlist-series <root-dir> <baseline-label> <target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-live-series <directory>",
        "  telemetry_cli analyze-yuzu-focused-region-byte-probe-live-series-scalars <directory> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses <report.json> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses <root-dir> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs <root-dir> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist <root-dir> <baseline-label> <target-label> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values <root-dir> <baseline-label> <target-label> <output.json> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series <root-dir> <baseline-label> <target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-live-series <directory>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-live-series <left-directory> <right-directory>",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment <root-dir> <baseline-label> <target-label> <output-root> <count> <interval-ms> <pause-ms> [top-regions] [top-offsets-per-region] [top-interpretations-per-offset] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series <directory>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series <left-directory> <right-directory>",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output-root> <count> <interval-ms> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series <directory>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series <left-directory> <right-directory>",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output-root> <count> <interval-ms> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs <root-dir> <left-left-left-baseline-label> <left-left-left-target-label> <left-left-right-baseline-label> <left-left-right-target-label> <left-right-left-baseline-label> <left-right-left-target-label> <left-right-right-baseline-label> <left-right-right-target-label> <right-left-left-baseline-label> <right-left-left-target-label> <right-left-right-baseline-label> <right-left-right-target-label> <right-right-left-baseline-label> <right-right-left-target-label> <right-right-right-baseline-label> <right-right-right-target-label>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators <root-dir> <left-left-left-baseline-label> <left-left-left-target-label> <left-left-right-baseline-label> <left-left-right-target-label> <left-right-left-baseline-label> <left-right-left-target-label> <left-right-right-baseline-label> <left-right-right-target-label> <right-left-left-baseline-label> <right-left-left-target-label> <right-left-right-baseline-label> <right-left-right-target-label> <right-right-left-baseline-label> <right-right-left-target-label> <right-right-right-baseline-label> <right-right-right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-candidates <root-dir> <baseline-label> <target-label> <series-dir> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-candidate-experiment <root-dir> <baseline-label> <target-label> <output-root> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-label-pairs <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label>",
        "  telemetry_cli synthesize-yuzu-focused-region-byte-probe-state-model <root-dir> <baseline-label> <training-label> <match-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values <report.json> <output.json> [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-model-watchlist-series <report.json> <output-dir> <count> <interval-ms> [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-model-watchlist-series <directory>",
        "  telemetry_cli analyze-yuzu-focused-region-byte-probe-state-model <report.json> [series-directory]",
        "  telemetry_cli install-yuzu-focused-region-byte-probe-state-model-manifest <decision-report.json> <manifest-name> [mod-name]",
        "  telemetry_cli snapshot-yuzu-active-state-signal-manifest-values <output.json> [mod-name]",
        "  telemetry_cli capture-yuzu-active-state-signal-manifest-series <output-dir> <count> <interval-ms> [mod-name]",
        "  telemetry_cli summarize-yuzu-active-state-signal-manifest-series <directory>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series <directory>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series <left-directory> <right-directory>",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment <root-dir> <left-baseline-label> <left-target-label> <right-baseline-label> <right-target-label> <output-root> <count> <interval-ms> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminators <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output.json> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output-dir> <count> <interval-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series <directory>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series <left-directory> <right-directory>",
        "  telemetry_cli capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment <root-dir> <left-left-baseline-label> <left-left-target-label> <left-right-baseline-label> <left-right-target-label> <right-left-baseline-label> <right-left-target-label> <right-right-baseline-label> <right-right-target-label> <output-root> <count> <interval-ms> <pause-ms> [top-regions] [top-offsets-per-region] [mod-name]",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs <root-dir> <left-left-left-baseline-label> <left-left-left-target-label> <left-left-right-baseline-label> <left-left-right-target-label> <left-right-left-baseline-label> <left-right-left-target-label> <left-right-right-baseline-label> <left-right-right-target-label> <right-left-left-baseline-label> <right-left-left-target-label> <right-left-right-baseline-label> <right-left-right-target-label> <right-right-left-baseline-label> <right-right-left-target-label> <right-right-right-baseline-label> <right-right-right-target-label>",
        "  telemetry_cli recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators <root-dir> <left-left-left-baseline-label> <left-left-left-target-label> <left-left-right-baseline-label> <left-left-right-target-label> <left-right-left-baseline-label> <left-right-left-target-label> <left-right-right-baseline-label> <left-right-right-target-label> <right-left-left-baseline-label> <right-left-left-target-label> <right-left-right-baseline-label> <right-left-right-target-label> <right-right-left-baseline-label> <right-right-left-target-label> <right-right-right-baseline-label> <right-right-right-target-label> [top-regions] [top-offsets-per-region]",
        "  telemetry_cli set-yuzu-focused-region-byte-experiment-label <report.json> <label>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-experiments <root-dir>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-experiment-labels <root-dir>",
        "  telemetry_cli compare-yuzu-focused-region-byte-experiment-labels <root-dir> <baseline-label> <target-label>",
        "  telemetry_cli compare-yuzu-focused-region-byte-experiments <baseline-report.json> <target-report.json>",
        "  telemetry_cli summarize-yuzu-focused-region-byte-series <directory>",
        "  telemetry_cli analyze-yuzu-focused-region-byte-series <directory> [top-offsets-per-region]",
        "  telemetry_cli compare-yuzu-focused-region-byte-series <baseline-dir> <target-dir>",
        "  telemetry_cli compare-yuzu-focused-region-bytes <left.json> <right.json>",
        "  telemetry_cli await-yuzu-memory-experiment <output-root> <count> <interval-ms> <pause-ms> <timeout-ms> [mod-name]",
        "  telemetry_cli analyze-yuzu-memory-experiment <report.json>",
        "  telemetry_cli await-yuzu-memory-series <output-dir> <count> <interval-ms> <timeout-ms> [mod-name]",
        "  telemetry_cli compare-yuzu-memory-snapshots <left.json> <right.json>",
        "  telemetry_cli summarize-yuzu-memory-snapshots <directory>",
        "  telemetry_cli compare-yuzu-memory-snapshot-sets <baseline-dir> <target-dir>",
        "  telemetry_cli show-process-modules <pid>",
        "  telemetry_cli show-process-memory-map <pid>",
        "  telemetry_cli read-process-memory <pid> <address> <length>",
        "  telemetry_cli scan-process-memory <pid> <address> <length> <pattern>",
        "  telemetry_cli scan-process-regions <pid> <pattern>",
        "  telemetry_cli scan-process-modules <pid> <pattern>",
        "  telemetry_cli read-process-module <pid> <module-name> <offset> <length>",
        "  telemetry_cli scan-process-module <pid> <module-name> <pattern>",
        "  telemetry_cli set-observation-traces <config.json> <true|false>",
        "  telemetry_cli show-config <config.json>",
        "  telemetry_cli set-runtime-candidate-source-mode <config.json> <auto|provided_candidates|manifest_generated>",
        "  telemetry_cli set-active-persona <config.json> <persona-name>",
        "  telemetry_cli clear-active-persona <config.json>",
        "  telemetry_cli recommend-capture <capture.jsonl>",
        "  telemetry_cli recommend-profile <profile.json>",
        "  telemetry_cli fit-persona <capture.jsonl> <persona-name> [output.json]",
        "  telemetry_cli simulate-policy <profile.json> <candidates.json> <frame-index> [persona.json]",
        "  telemetry_cli simulate-active-policy <config.json> <profile.json> <candidates.json> <frame-index>",
        "  telemetry_cli simulate-active-candidate-pool <config.json> <profile.json> <candidates.json>",
        "  telemetry_cli simulate-active-generated-policy <config.json> <profile.json> <frame-index>",
        "  telemetry_cli simulate-active-generated-control-state <config.json> <profile.json> <frame-index> <left|right>",
        "  telemetry_cli simulate-active-generated-control-sequence <config.json> <profile.json> <frame-index> <left|right>",
        "  telemetry_cli show-latest-adaptive-match <data-root>",
        "  telemetry_cli list-profiles <data-root>",
        "  telemetry_cli clear-profile <data-root> <opponent-key>",
        "  telemetry_cli list-personas <data-root>",
        "  telemetry_cli clear-persona <data-root> <persona-name>",
        "  telemetry_cli show-yuzu-paths [mod-name]",
        "  telemetry_cli init-yuzu [mod-name]",
        "  telemetry_cli deploy-yuzu <plugin.nro> [mod-name]",
    ]
    .join("\n")
}

fn parse_frame_index(value: &str) -> Result<u64, String> {
    value
        .parse::<u64>()
        .map_err(|error| format!("invalid frame index '{value}': {error}"))
}

pub(crate) fn parse_facing_direction(value: &str) -> Result<adaptive_core::telemetry::FacingDirection, String> {
    match value {
        "left" => Ok(adaptive_core::telemetry::FacingDirection::Left),
        "right" => Ok(adaptive_core::telemetry::FacingDirection::Right),
        _ => Err(format!(
            "invalid facing direction '{value}'; expected left or right"
        )),
    }
}

fn parse_pid(value: &str) -> Result<u32, String> {
    value
        .parse::<u32>()
        .map_err(|error| format!("invalid pid '{value}': {error}"))
}

pub(crate) fn parse_address(value: &str) -> Result<u64, String> {
    if let Some(hex) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16)
            .map_err(|error| format!("invalid address '{value}': {error}"))
    } else {
        value
            .parse::<u64>()
            .map_err(|error| format!("invalid address '{value}': {error}"))
    }
}

fn parse_length(value: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .map_err(|error| format!("invalid length '{value}': {error}"))
}

fn parse_interval_ms(value: &str) -> Result<u64, String> {
    value
        .parse::<u64>()
        .map_err(|error| format!("invalid interval ms '{value}': {error}"))
}

fn join_pattern_args(args: &[String]) -> Result<String, String> {
    if args.is_empty() {
        return Err("missing byte pattern".to_string());
    }

    Ok(args.join(" "))
}

pub(crate) fn parse_bool_flag(value: &str) -> Result<bool, String> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "on" | "enable" | "enabled" | "yes" | "1" => Ok(true),
        "false" | "off" | "disable" | "disabled" | "no" | "0" => Ok(false),
        _ => Err(format!(
            "invalid boolean flag '{value}'; expected true/false"
        )),
    }
}


