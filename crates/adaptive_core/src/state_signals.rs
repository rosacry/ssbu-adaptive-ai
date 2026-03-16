use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct StateSignalOffset {
    pub offset: usize,
    pub offset_hex: String,
    pub address: u64,
    pub address_hex: String,
    pub classifications: Vec<String>,
    pub model_score: f64,
    pub decision: String,
    pub live_changed_transition_count: Option<usize>,
    pub live_total_differing_byte_count: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct StateSignalRegion {
    pub role: String,
    pub base_address: u64,
    pub base_address_hex: String,
    pub end_address: u64,
    pub end_address_hex: String,
    pub signatures: Vec<String>,
    pub selection_reason: String,
    pub classifications: Vec<String>,
    pub model_score: f64,
    pub decision: String,
    pub reason: String,
    pub live_changed_transition_count: Option<usize>,
    pub live_total_differing_byte_count: Option<usize>,
    pub top_offsets: Vec<StateSignalOffset>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct StateSignalManifest {
    pub manifest_version: u32,
    pub manifest_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub generated_at: OffsetDateTime,
    pub source_decision_report_path: Option<PathBuf>,
    pub baseline_label: String,
    pub training_label: String,
    pub match_label: String,
    pub next_action: String,
    pub next_action_rationale: String,
    pub integration_ready_regions: Vec<StateSignalRegion>,
    pub live_watch_regions: Vec<StateSignalRegion>,
}

impl StateSignalManifest {
    pub const VERSION: u32 = 1;
}

#[derive(Debug, Error)]
pub enum StateSignalStoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

#[derive(Clone, Debug)]
pub struct JsonStateSignalStore {
    root: PathBuf,
}

impl JsonStateSignalStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest_path(&self, manifest_name: &str) -> PathBuf {
        self.root
            .join(format!("{}.json", sanitize_manifest_name(manifest_name)))
    }

    pub fn load(
        &self,
        manifest_name: &str,
    ) -> Result<Option<StateSignalManifest>, StateSignalStoreError> {
        let path = self.manifest_path(manifest_name);
        if !path.exists() {
            return Ok(None);
        }

        let bytes = fs::read(path)?;
        Ok(Some(serde_json::from_slice(&bytes)?))
    }

    pub fn save(
        &self,
        manifest: &StateSignalManifest,
    ) -> Result<PathBuf, StateSignalStoreError> {
        fs::create_dir_all(&self.root)?;
        let path = self.manifest_path(&manifest.manifest_name);
        let bytes = serde_json::to_vec_pretty(manifest)?;
        fs::write(&path, bytes)?;
        Ok(path)
    }
}

fn sanitize_manifest_name(value: &str) -> String {
    let cleaned = value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>();

    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "state_signal".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    #[test]
    fn json_state_signal_store_round_trips_manifest() {
        let temp = tempfile::tempdir().expect("temp dir");
        let store = JsonStateSignalStore::new(temp.path().join("state-signals"));
        let manifest = StateSignalManifest {
            manifest_version: StateSignalManifest::VERSION,
            manifest_name: "match_live_v1".to_string(),
            generated_at: datetime!(2026-03-07 00:00 UTC),
            source_decision_report_path: Some(PathBuf::from("decision.json")),
            baseline_label: "menu_idle_smoke".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            next_action: "begin_runtime_integration".to_string(),
            next_action_rationale: "ready".to_string(),
            integration_ready_regions: vec![StateSignalRegion {
                role: "match_bias".to_string(),
                base_address: 0x1000,
                base_address_hex: "0x1000".to_string(),
                end_address: 0x2000,
                end_address_hex: "0x2000".to_string(),
                signatures: vec!["sig".to_string()],
                selection_reason: "new".to_string(),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.9,
                decision: "integrate_now".to_string(),
                reason: "ready".to_string(),
                live_changed_transition_count: Some(4),
                live_total_differing_byte_count: Some(12),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x20,
                    offset_hex: "0x20".to_string(),
                    address: 0x1020,
                    address_hex: "0x1020".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.9,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(4),
                    live_total_differing_byte_count: Some(12),
                }],
            }],
            live_watch_regions: Vec::new(),
        };

        let path = store.save(&manifest).expect("save manifest");
        let loaded = store
            .load("match_live_v1")
            .expect("load manifest")
            .expect("manifest exists");

        assert_eq!(loaded, manifest);
        assert_eq!(path.file_name().and_then(|name| name.to_str()), Some("match_live_v1.json"));
    }

    #[test]
    fn manifest_name_is_sanitized() {
        let store = JsonStateSignalStore::new("state-signals");
        assert_eq!(
            store.manifest_path("Match Live V1").file_name().and_then(|name| name.to_str()),
            Some("match_live_v1.json")
        );
    }
}
