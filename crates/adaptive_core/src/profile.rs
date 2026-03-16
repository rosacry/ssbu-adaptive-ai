use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use time::OffsetDateTime;

use crate::{
    habits::{HabitKind, RollDirection},
    telemetry::{CombatantId, MatchMetadata, TelemetryEvent, TelemetryEventKind},
};

pub const PROFILE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecayConfig {
    pub half_life_days: f32,
    pub confidence_scale: f32,
}

impl Default for DecayConfig {
    fn default() -> Self {
        Self {
            half_life_days: 14.0,
            confidence_scale: 12.0,
        }
    }
}

impl DecayConfig {
    fn half_life_seconds(self) -> f32 {
        self.half_life_days.max(0.25) * 86_400.0
    }

    fn confidence_denominator(self) -> f32 {
        self.confidence_scale.max(0.25)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HabitStatistic {
    pub occurrences: f32,
    pub opportunities: f32,
    pub value: f32,
    pub confidence: f32,
    #[serde(with = "time::serde::rfc3339")]
    pub last_observed_at: OffsetDateTime,
}

impl HabitStatistic {
    pub fn new(observed_at: OffsetDateTime) -> Self {
        Self {
            occurrences: 0.0,
            opportunities: 0.0,
            value: 0.0,
            confidence: 0.0,
            last_observed_at: observed_at,
        }
    }

    pub fn observe(&mut self, occurred: bool, observed_at: OffsetDateTime, config: DecayConfig) {
        self.apply_decay(observed_at, config);
        self.opportunities += 1.0;

        if occurred {
            self.occurrences += 1.0;
        }

        self.last_observed_at = observed_at;
        self.recompute(config);
    }

    fn apply_decay(&mut self, observed_at: OffsetDateTime, config: DecayConfig) {
        if observed_at <= self.last_observed_at {
            return;
        }

        let elapsed_seconds =
            (observed_at - self.last_observed_at).whole_seconds().max(0) as f32;
        let decay_factor = 0.5_f32.powf(elapsed_seconds / config.half_life_seconds());

        self.occurrences *= decay_factor;
        self.opportunities *= decay_factor;
        self.last_observed_at = observed_at;
    }

    fn recompute(&mut self, config: DecayConfig) {
        if self.opportunities > f32::EPSILON {
            self.value = self.occurrences / self.opportunities;
            self.confidence =
                1.0 - (-self.opportunities / config.confidence_denominator()).exp();
        } else {
            self.value = 0.0;
            self.confidence = 0.0;
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MatchupProfile {
    pub ai_character: String,
    pub opponent_character: String,
    pub traits: BTreeMap<HabitKind, HabitStatistic>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct OpponentProfile {
    pub profile_version: u32,
    pub opponent_key: String,
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    pub global_traits: BTreeMap<HabitKind, HabitStatistic>,
    pub matchup_overrides: BTreeMap<String, MatchupProfile>,
}

impl OpponentProfile {
    pub fn new(opponent_key: impl Into<String>, observed_at: OffsetDateTime) -> Self {
        Self {
            profile_version: PROFILE_VERSION,
            opponent_key: opponent_key.into(),
            updated_at: observed_at,
            global_traits: BTreeMap::new(),
            matchup_overrides: BTreeMap::new(),
        }
    }

    pub fn global_trait(&self, habit: HabitKind) -> Option<&HabitStatistic> {
        self.global_traits.get(&habit)
    }

    pub fn matchup_trait(&self, matchup_key: &str, habit: HabitKind) -> Option<&HabitStatistic> {
        self.matchup_overrides
            .get(matchup_key)
            .and_then(|matchup| matchup.traits.get(&habit))
    }

    pub fn observe_global(
        &mut self,
        habit: HabitKind,
        occurred: bool,
        observed_at: OffsetDateTime,
        config: DecayConfig,
    ) {
        let statistic = self
            .global_traits
            .entry(habit)
            .or_insert_with(|| HabitStatistic::new(observed_at));

        statistic.observe(occurred, observed_at, config);
        self.updated_at = observed_at;
    }

    pub fn observe_matchup(
        &mut self,
        matchup_key: &str,
        ai_character: &str,
        opponent_character: &str,
        habit: HabitKind,
        occurred: bool,
        observed_at: OffsetDateTime,
        config: DecayConfig,
    ) {
        let matchup = self
            .matchup_overrides
            .entry(matchup_key.to_string())
            .or_insert_with(|| MatchupProfile {
                ai_character: ai_character.to_string(),
                opponent_character: opponent_character.to_string(),
                traits: BTreeMap::new(),
            });

        let statistic = matchup
            .traits
            .entry(habit)
            .or_insert_with(|| HabitStatistic::new(observed_at));

        statistic.observe(occurred, observed_at, config);
        self.updated_at = observed_at;
    }
}

#[derive(Debug, Error)]
pub enum ProfileStoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub trait ProfileStore {
    fn load(&self, opponent_key: &str) -> Result<Option<OpponentProfile>, ProfileStoreError>;
    fn save(&self, profile: &OpponentProfile) -> Result<PathBuf, ProfileStoreError>;
    fn list(&self) -> Result<Vec<PathBuf>, ProfileStoreError>;
    fn clear(&self, opponent_key: &str) -> Result<(), ProfileStoreError>;
}

#[derive(Clone, Debug)]
pub struct JsonProfileStore {
    root: PathBuf,
}

impl JsonProfileStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn profile_path(&self, opponent_key: &str) -> PathBuf {
        self.root
            .join(format!("{}.json", sanitize_identifier(opponent_key)))
    }

    pub fn load_all(&self) -> Result<Vec<OpponentProfile>, ProfileStoreError> {
        let mut profiles = Vec::new();
        for path in self.list()? {
            let data = fs::read(path)?;
            profiles.push(serde_json::from_slice(&data)?);
        }
        Ok(profiles)
    }
}

impl ProfileStore for JsonProfileStore {
    fn load(&self, opponent_key: &str) -> Result<Option<OpponentProfile>, ProfileStoreError> {
        let path = self.profile_path(opponent_key);

        if !path.exists() {
            return Ok(None);
        }

        let data = fs::read(&path)?;
        let profile = serde_json::from_slice(&data)?;
        Ok(Some(profile))
    }

    fn save(&self, profile: &OpponentProfile) -> Result<PathBuf, ProfileStoreError> {
        fs::create_dir_all(&self.root)?;

        let path = self.profile_path(&profile.opponent_key);
        let temp_path = path.with_extension("json.tmp");
        let backup_path = path.with_extension("json.bak");
        let bytes = serde_json::to_vec_pretty(profile)?;

        fs::write(&temp_path, bytes)?;

        if backup_path.exists() {
            fs::remove_file(&backup_path)?;
        }

        if path.exists() {
            fs::rename(&path, &backup_path)?;
        }

        if let Err(error) = fs::rename(&temp_path, &path) {
            if backup_path.exists() && !path.exists() {
                let _ = fs::rename(&backup_path, &path);
            }

            let _ = fs::remove_file(&temp_path);
            return Err(ProfileStoreError::Io(error));
        }

        if backup_path.exists() {
            fs::remove_file(&backup_path)?;
        }

        Ok(path)
    }

    fn list(&self) -> Result<Vec<PathBuf>, ProfileStoreError> {
        if !self.root.exists() {
            return Ok(Vec::new());
        }

        let mut profiles = fs::read_dir(&self.root)?
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
            .collect::<Vec<_>>();
        profiles.sort();
        Ok(profiles)
    }

    fn clear(&self, opponent_key: &str) -> Result<(), ProfileStoreError> {
        let path = self.profile_path(opponent_key);

        if path.exists() {
            fs::remove_file(path)?;
        }

        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct OnlineHabitLearner {
    pub decay_config: DecayConfig,
}

impl OnlineHabitLearner {
    pub fn new(decay_config: DecayConfig) -> Self {
        Self { decay_config }
    }

    pub fn ingest_event(
        &self,
        profile: &mut OpponentProfile,
        metadata: &MatchMetadata,
        event: &TelemetryEvent,
    ) -> bool {
        if event.subject != CombatantId::Opponent {
            return false;
        }

        match &event.kind {
            TelemetryEventKind::HabitSample(sample) => {
                self.observe(profile, metadata, sample.habit, sample.occurred, event.observed_at);
                true
            }
            TelemetryEventKind::RollDirection(sample) => {
                self.observe(
                    profile,
                    metadata,
                    HabitKind::RollInRate,
                    sample.direction == RollDirection::Inward,
                    event.observed_at,
                );
                self.observe(
                    profile,
                    metadata,
                    HabitKind::RollOutRate,
                    sample.direction == RollDirection::Outward,
                    event.observed_at,
                );
                true
            }
            TelemetryEventKind::LedgeOption(sample) => {
                for habit in HabitKind::LEDGE_OPTIONS {
                    self.observe(
                        profile,
                        metadata,
                        habit,
                        sample.option.tracked_habit() == Some(habit),
                        event.observed_at,
                    );
                }
                true
            }
            TelemetryEventKind::Decision(_) => false,
        }
    }

    pub fn ingest_events<'a, I>(
        &self,
        profile: &mut OpponentProfile,
        metadata: &MatchMetadata,
        events: I,
    ) -> usize
    where
        I: IntoIterator<Item = &'a TelemetryEvent>,
    {
        let mut updated = 0;

        for event in events {
            if self.ingest_event(profile, metadata, event) {
                updated += 1;
            }
        }

        updated
    }

    fn observe(
        &self,
        profile: &mut OpponentProfile,
        metadata: &MatchMetadata,
        habit: HabitKind,
        occurred: bool,
        observed_at: OffsetDateTime,
    ) {
        profile.observe_global(habit, occurred, observed_at, self.decay_config);

        if let (Some(ai_character), Some(opponent_character)) = (
            metadata.ai_character.as_deref(),
            metadata.opponent_character.as_deref(),
        ) {
            let matchup = matchup_key(ai_character, opponent_character);

            profile.observe_matchup(
                &matchup,
                ai_character,
                opponent_character,
                habit,
                occurred,
                observed_at,
                self.decay_config,
            );
        }
    }
}

pub fn matchup_key(ai_character: &str, opponent_character: &str) -> String {
    format!(
        "{}_vs_{}",
        sanitize_identifier(ai_character),
        sanitize_identifier(opponent_character)
    )
}

fn sanitize_identifier(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_string()
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;
    use time::macros::datetime;

    use super::*;
    use crate::{
        habits::{HabitKind, LedgeOption},
        telemetry::{
            HabitSample, LedgeOptionSample, MatchMetadata, RollDirectionSample, TelemetryEvent,
            TelemetryEventKind,
        },
    };

    #[test]
    fn habit_learner_updates_global_and_matchup_profiles() {
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let events = vec![
            TelemetryEvent {
                frame_index: 120,
                observed_at: datetime!(2026-03-06 00:00:02 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::HabitSample(HabitSample {
                    habit: HabitKind::NeutralJumpRate,
                    occurred: true,
                }),
            },
            TelemetryEvent {
                frame_index: 250,
                observed_at: datetime!(2026-03-06 00:00:04 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::LedgeOption(LedgeOptionSample {
                    option: LedgeOption::Jump,
                }),
            },
            TelemetryEvent {
                frame_index: 310,
                observed_at: datetime!(2026-03-06 00:00:05 UTC),
                subject: CombatantId::Opponent,
                kind: TelemetryEventKind::RollDirection(RollDirectionSample {
                    direction: RollDirection::Inward,
                }),
            },
        ];

        let learner = OnlineHabitLearner::default();
        let mut profile = OpponentProfile::new("player1_default", metadata.started_at);

        assert_eq!(learner.ingest_events(&mut profile, &metadata, &events), 3);

        let matchup = matchup_key("Captain Falcon", "Mario");
        let neutral_jump = profile
            .global_trait(HabitKind::NeutralJumpRate)
            .expect("global neutral jump");
        let ledge_jump = profile
            .matchup_trait(&matchup, HabitKind::LedgeJumpRate)
            .expect("matchup ledge jump");
        let roll_out = profile
            .global_trait(HabitKind::RollOutRate)
            .expect("global roll out");

        assert!((neutral_jump.value - 1.0).abs() < 0.001);
        assert!((ledge_jump.value - 1.0).abs() < 0.001);
        assert!(roll_out.value < 0.001);
    }

    #[test]
    fn statistic_decay_reduces_old_weight_before_new_observation() {
        let config = DecayConfig {
            half_life_days: 7.0,
            confidence_scale: 4.0,
        };
        let start = datetime!(2026-03-01 00:00 UTC);
        let mut stat = HabitStatistic::new(start);

        stat.observe(true, start, config);
        let first_occurrence_weight = stat.occurrences;

        stat.observe(false, datetime!(2026-03-15 00:00 UTC), config);

        assert!(stat.occurrences < first_occurrence_weight);
        assert!(stat.opportunities < 2.0);
        assert!(stat.value < 0.5);
    }

    #[test]
    fn json_profile_store_round_trips_profiles() {
        let temp = tempdir().expect("temp dir");
        let store = JsonProfileStore::new(temp.path().join("profiles"));
        let mut profile =
            OpponentProfile::new("Player 1/Default", datetime!(2026-03-06 00:00 UTC));

        profile.observe_global(
            HabitKind::LandingShieldRate,
            true,
            datetime!(2026-03-06 00:00 UTC),
            DecayConfig::default(),
        );

        let path = store.save(&profile).expect("save profile");
        let loaded = store
            .load("Player 1/Default")
            .expect("load profile")
            .expect("profile exists");
        let listed = store.list().expect("list profiles");

        assert!(path.ends_with("player_1_default.json"));
        assert_eq!(loaded.opponent_key, "Player 1/Default");
        assert_eq!(listed, vec![path]);
        assert!(loaded
            .global_trait(HabitKind::LandingShieldRate)
            .is_some());
    }
}
