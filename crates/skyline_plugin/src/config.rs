use std::{
    fs,
    path::{Path, PathBuf},
};

use adaptive_core::{
    identity::{OpponentIdentity, ProfileKeyMode},
    realism::RealismConfig,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeCandidateSourceMode {
    Auto,
    ProvidedCandidates,
    ManifestGenerated,
}

impl Default for RuntimeCandidateSourceMode {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticMatchObservationMode {
    TouchGlobalHookBridgeOnly,
    CaptureOnly,
    RuntimeSummary,
    Full,
}

impl Default for DiagnosticMatchObservationMode {
    fn default() -> Self {
        Self::Full
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticBridgeIngestMode {
    ReturnImmediately,
    AfterTraceRecorderPassthrough,
    AfterAiProjectionPassthrough,
    Full,
}

impl Default for DiagnosticBridgeIngestMode {
    fn default() -> Self {
        Self::Full
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticUpdateActionMode {
    Disabled,
    SkipCallbacks,
    OwnedInvokeNoWriteback,
    OwnedInvokeWithWriteback,
}

impl Default for DiagnosticUpdateActionMode {
    fn default() -> Self {
        Self::OwnedInvokeNoWriteback
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DiagnosticConfig {
    // coordinator flags
    #[serde(default)]
    pub skip_start_match: bool,
    #[serde(default)]
    pub skip_capture_frame: bool,
    #[serde(default)]
    pub skip_post_capture_runtime_flow: bool,
    #[serde(default)]
    pub skip_runtime_decision_selection: bool,

    // hook_bridge flags
    #[serde(default)]
    pub skip_pipeline_after_session_start: bool,
    #[serde(default)]
    pub skip_post_pipeline_runtime_queries: bool,
    #[serde(default)]
    pub skip_post_pipeline_control_queries: bool,
    #[serde(default)]
    pub skip_control_state_query: bool,
    #[serde(default)]
    pub force_control_state_only: bool,
    #[serde(default)]
    pub skip_apply_to_target: bool,

    // session flag
    #[serde(default)]
    pub skip_decision_telemetry: bool,

    // skyline_stub flags
    #[serde(default)]
    pub skip_select_action_callbacks: bool,
    #[serde(default)]
    pub skip_update_interrupt_callbacks: bool,
    #[serde(default)]
    pub skip_owned_context_snapshot: bool,
    #[serde(default)]
    pub skip_owned_context_invoke: bool,

    // mode selectors
    #[serde(default)]
    pub match_observation_mode: DiagnosticMatchObservationMode,
    #[serde(default)]
    pub bridge_ingest_mode: DiagnosticBridgeIngestMode,
    #[serde(default)]
    pub update_action_mode: DiagnosticUpdateActionMode,
}

impl Default for DiagnosticConfig {
    fn default() -> Self {
        Self {
            skip_start_match: false,
            skip_capture_frame: false,
            skip_post_capture_runtime_flow: false,
            skip_runtime_decision_selection: false,
            skip_pipeline_after_session_start: false,
            skip_post_pipeline_runtime_queries: false,
            skip_post_pipeline_control_queries: false,
            skip_control_state_query: false,
            force_control_state_only: false,
            skip_apply_to_target: false,
            skip_decision_telemetry: false,
            skip_select_action_callbacks: false,
            skip_update_interrupt_callbacks: false,
            skip_owned_context_snapshot: false,
            skip_owned_context_invoke: false,
            match_observation_mode: DiagnosticMatchObservationMode::Full,
            bridge_ingest_mode: DiagnosticBridgeIngestMode::Full,
            update_action_mode: DiagnosticUpdateActionMode::OwnedInvokeNoWriteback,
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PluginConfig {
    pub data_root: PathBuf,
    pub auto_capture_enabled: bool,
    pub write_frame_telemetry: bool,
    #[serde(default)]
    pub write_observation_traces: bool,
    pub profile_key_mode: ProfileKeyMode,
    pub active_persona: Option<String>,
    #[serde(default)]
    pub active_state_signal_manifest: Option<String>,
    #[serde(default)]
    pub runtime_candidate_source_mode: RuntimeCandidateSourceMode,
    pub realism: RealismConfig,
    #[serde(default)]
    pub diagnostic: DiagnosticConfig,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            data_root: PathBuf::from("sd:/ultimate/ssbu-adaptive-ai"),
            auto_capture_enabled: true,
            write_frame_telemetry: true,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: RuntimeCandidateSourceMode::Auto,
            realism: RealismConfig::default(),
            diagnostic: DiagnosticConfig::default(),
        }
    }
}

impl PluginConfig {
    pub fn captures_root(&self) -> PathBuf {
        self.data_root.join("captures")
    }

    pub fn observations_root(&self) -> PathBuf {
        self.data_root.join("observations")
    }

    pub fn resolve_opponent_key(&self, identity: &OpponentIdentity) -> String {
        identity.profile_key(self.profile_key_mode)
    }

    pub fn personas_root(&self) -> PathBuf {
        self.data_root.join("personas")
    }

    pub fn state_signals_root(&self) -> PathBuf {
        self.data_root.join("state-signals")
    }

    pub fn profiles_root(&self) -> PathBuf {
        self.data_root.join("profiles")
    }

    pub fn resolve_active_persona_path(&self) -> Option<PathBuf> {
        self.active_persona
            .as_ref()
            .map(|name| self.personas_root().join(format!("{name}.json")))
    }

    pub fn resolve_active_state_signal_manifest_path(&self) -> Option<PathBuf> {
        self.active_state_signal_manifest
            .as_ref()
            .map(|name| self.state_signals_root().join(format!("{name}.json")))
    }

    pub fn effective_runtime_candidate_source_mode(&self) -> RuntimeCandidateSourceMode {
        match self.runtime_candidate_source_mode {
            RuntimeCandidateSourceMode::Auto => {
                if self.active_state_signal_manifest.is_some() {
                    RuntimeCandidateSourceMode::ManifestGenerated
                } else {
                    RuntimeCandidateSourceMode::ProvidedCandidates
                }
            }
            mode => mode,
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Clone, Debug)]
pub struct JsonConfigStore {
    path: PathBuf,
}

impl JsonConfigStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load_or_default(&self) -> Result<PluginConfig, ConfigError> {
        if !self.path.exists() {
            return Ok(PluginConfig::default());
        }

        let bytes = fs::read(&self.path)?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    pub fn load_or_create_default(&self) -> Result<PluginConfig, ConfigError> {
        if self.path.exists() {
            return self.load_or_default();
        }

        let config = PluginConfig::default();
        self.save(&config)?;
        Ok(config)
    }

    pub fn save(&self, config: &PluginConfig) -> Result<(), ConfigError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }

        let bytes = serde_json::to_vec_pretty(config)?;
        fs::write(&self.path, bytes)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use adaptive_core::identity::{OpponentIdentity, PlayerSlot, ProfileKeyMode};

    use super::*;

    #[test]
    fn config_resolves_profile_keys_from_identity_mode() {
        let config = PluginConfig {
            profile_key_mode: ProfileKeyMode::SlotAndCharacter,
            ..PluginConfig::default()
        };
        let identity = OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("10ros".to_string()),
            character: Some("Mario".to_string()),
        };

        assert_eq!(config.resolve_opponent_key(&identity), "p2_mario");
    }

    #[test]
    fn config_store_round_trips_json() {
        let temp = tempfile::tempdir().expect("temp dir");
        let store = JsonConfigStore::new(temp.path().join("config").join("plugin.json"));
        let config = PluginConfig {
            data_root: PathBuf::from("sd:/ultimate/test-root"),
            auto_capture_enabled: false,
            write_frame_telemetry: true,
            write_observation_traces: true,
            profile_key_mode: ProfileKeyMode::TagOnly,
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: Some("match_live_v1".to_string()),
            runtime_candidate_source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
            realism: RealismConfig::default(),
            ..PluginConfig::default()
        };

        store.save(&config).expect("save config");
        let loaded = store.load_or_default().expect("load config");

        assert_eq!(loaded, config);
        assert_eq!(store.path().file_name().and_then(|name| name.to_str()), Some("plugin.json"));
    }

    #[test]
    fn config_store_can_create_default_file() {
        let temp = tempfile::tempdir().expect("temp dir");
        let store = JsonConfigStore::new(temp.path().join("config").join("plugin.json"));

        let config = store.load_or_create_default().expect("create default");

        assert_eq!(config, PluginConfig::default());
        assert!(store.path().exists());
    }

    #[test]
    fn config_can_resolve_active_persona_path() {
        let config = PluginConfig {
            data_root: PathBuf::from("sd:/ultimate/ssbu-adaptive-ai"),
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: Some("match_live_v1".to_string()),
            ..PluginConfig::default()
        };

        assert_eq!(
            config.resolve_active_persona_path(),
            Some(PathBuf::from(
                "sd:/ultimate/ssbu-adaptive-ai/personas/aggressive_falcon.json"
            ))
        );
        assert_eq!(
            config.captures_root(),
            PathBuf::from("sd:/ultimate/ssbu-adaptive-ai/captures")
        );
        assert_eq!(
            config.observations_root(),
            PathBuf::from("sd:/ultimate/ssbu-adaptive-ai/observations")
        );
        assert_eq!(
            config.profiles_root(),
            PathBuf::from("sd:/ultimate/ssbu-adaptive-ai/profiles")
        );
        assert_eq!(
            config.state_signals_root(),
            PathBuf::from("sd:/ultimate/ssbu-adaptive-ai/state-signals")
        );
        assert_eq!(
            config.resolve_active_state_signal_manifest_path(),
            Some(PathBuf::from(
                "sd:/ultimate/ssbu-adaptive-ai/state-signals/match_live_v1.json"
            ))
        );
        assert_eq!(
            config.effective_runtime_candidate_source_mode(),
            RuntimeCandidateSourceMode::ManifestGenerated
        );
    }

    #[test]
    fn config_auto_candidate_source_mode_falls_back_to_provided_candidates_without_manifest() {
        let config = PluginConfig::default();

        assert_eq!(
            config.effective_runtime_candidate_source_mode(),
            RuntimeCandidateSourceMode::ProvidedCandidates
        );
    }

    #[test]
    fn explicit_candidate_source_mode_overrides_manifest_auto_detection() {
        let config = PluginConfig {
            active_state_signal_manifest: Some("match_live_v1".to_string()),
            runtime_candidate_source_mode: RuntimeCandidateSourceMode::ProvidedCandidates,
            ..PluginConfig::default()
        };

        assert_eq!(
            config.effective_runtime_candidate_source_mode(),
            RuntimeCandidateSourceMode::ProvidedCandidates
        );
    }
}
