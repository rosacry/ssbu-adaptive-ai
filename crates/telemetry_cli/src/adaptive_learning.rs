use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use adaptive_core::{
    adaptation::{AdaptationPlan, AdaptationPlanner},
    analysis::{CaptureSummary, rebuild_profile_from_capture_file, summarize_capture_file},
    habits::HabitKind,
    profile::{HabitStatistic, JsonProfileStore, OpponentProfile, ProfileStore, matchup_key},
    telemetry::MatchMetadata,
};
use time::OffsetDateTime;

const TOP_TRAIT_LIMIT: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ActiveLearningProfileSource {
    StoredProfile,
    LatestCaptureProfile,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct RankedHabitInsight {
    pub(crate) habit: HabitKind,
    pub(crate) score: f32,
    pub(crate) value: f32,
    pub(crate) confidence: f32,
    pub(crate) occurrences: f32,
    pub(crate) opportunities: f32,
    #[serde(with = "time::serde::rfc3339")]
    pub(crate) last_observed_at: OffsetDateTime,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct ProfileLearningSummary {
    pub(crate) opponent_key: String,
    #[serde(with = "time::serde::rfc3339")]
    pub(crate) updated_at: OffsetDateTime,
    pub(crate) global_trait_count: usize,
    pub(crate) matchup_override_count: usize,
    pub(crate) selected_matchup_key: Option<String>,
    pub(crate) selected_matchup_trait_count: usize,
    pub(crate) top_global_traits: Vec<RankedHabitInsight>,
    pub(crate) top_matchup_traits: Vec<RankedHabitInsight>,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(crate) struct LatestAdaptiveMatchReport {
    pub(crate) data_root: PathBuf,
    pub(crate) captures_root: PathBuf,
    pub(crate) profiles_root: PathBuf,
    pub(crate) skipped_invalid_capture_paths: Vec<PathBuf>,
    pub(crate) latest_capture_path: PathBuf,
    pub(crate) latest_matchup_key: Option<String>,
    pub(crate) capture_summary: CaptureSummary,
    pub(crate) latest_capture_profile: ProfileLearningSummary,
    pub(crate) stored_profile_path: PathBuf,
    pub(crate) stored_profile: Option<ProfileLearningSummary>,
    pub(crate) active_learning_profile_source: ActiveLearningProfileSource,
    pub(crate) adaptation_plan: AdaptationPlan,
}

pub(crate) fn build_latest_adaptive_match_report(
    data_root: &Path,
) -> Result<LatestAdaptiveMatchReport, String> {
    let captures_root = data_root.join("captures");
    let profiles_root = data_root.join("profiles");
    let capture_paths = list_capture_paths_by_recency(&captures_root)?;
    if capture_paths.is_empty() {
        return Err(format!(
            "no adaptive match captures found under {}",
            captures_root.display()
        ));
    }

    let mut skipped_invalid_capture_paths = Vec::new();
    let mut selected_capture = None;

    for capture_path in capture_paths {
        let capture_summary = match summarize_capture_file(&capture_path) {
            Ok(summary) => summary,
            Err(_) => {
                skipped_invalid_capture_paths.push(capture_path);
                continue;
            }
        };
        let latest_capture_profile = match rebuild_profile_from_capture_file(
            &capture_path,
            adaptive_core::profile::DecayConfig::default(),
        ) {
            Ok(profile) => profile,
            Err(_) => {
                skipped_invalid_capture_paths.push(capture_path);
                continue;
            }
        };

        selected_capture = Some((capture_path, capture_summary, latest_capture_profile));
        break;
    }

    let (latest_capture_path, capture_summary, latest_capture_profile) =
        selected_capture.ok_or_else(|| {
            format!(
                "no valid adaptive match captures found under {}; newest captures were incomplete or unreadable",
                captures_root.display()
            )
        })?;
    let latest_matchup_key = derive_matchup_key(&capture_summary.metadata);
    let latest_capture_profile_summary =
        summarize_profile_learning(&latest_capture_profile, latest_matchup_key.as_deref());

    let profile_store = JsonProfileStore::new(profiles_root.clone());
    let stored_profile_path = profile_store.profile_path(&capture_summary.metadata.opponent_key);
    let stored_profile = profile_store
        .load(&capture_summary.metadata.opponent_key)
        .map_err(|error| {
            format!(
                "failed to load stored profile {}: {error}",
                stored_profile_path.display()
            )
        })?;
    let stored_profile_summary = stored_profile
        .as_ref()
        .map(|profile| summarize_profile_learning(profile, latest_matchup_key.as_deref()));

    let (active_learning_profile_source, adaptation_profile) = if let Some(profile) = stored_profile.as_ref()
    {
        (ActiveLearningProfileSource::StoredProfile, profile)
    } else {
        (
            ActiveLearningProfileSource::LatestCaptureProfile,
            &latest_capture_profile,
        )
    };

    let adaptation_plan =
        AdaptationPlanner::default().plan(adaptation_profile, latest_matchup_key.as_deref());

    Ok(LatestAdaptiveMatchReport {
        data_root: data_root.to_path_buf(),
        captures_root,
        profiles_root,
        skipped_invalid_capture_paths,
        latest_capture_path,
        latest_matchup_key,
        capture_summary,
        latest_capture_profile: latest_capture_profile_summary,
        stored_profile_path,
        stored_profile: stored_profile_summary,
        active_learning_profile_source,
        adaptation_plan,
    })
}

fn list_capture_paths_by_recency(captures_root: &Path) -> Result<Vec<PathBuf>, String> {
    if !captures_root.exists() {
        return Ok(Vec::new());
    }

    let mut stack = vec![captures_root.to_path_buf()];
    let mut captures = Vec::<(SystemTime, PathBuf)>::new();

    while let Some(directory) = stack.pop() {
        let entries = fs::read_dir(&directory)
            .map_err(|error| format!("failed to read capture directory {}: {error}", directory.display()))?;

        for entry in entries {
            let entry = entry.map_err(|error| {
                format!(
                    "failed to enumerate capture directory {}: {error}",
                    directory.display()
                )
            })?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|ext| ext.to_str()) != Some("jsonl") {
                continue;
            }

            let modified = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            captures.push((modified, path));
        }
    }

    captures.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| right.1.cmp(&left.1))
    });
    Ok(captures.into_iter().map(|(_, path)| path).collect())
}

fn derive_matchup_key(metadata: &MatchMetadata) -> Option<String> {
    metadata
        .ai_character
        .as_deref()
        .zip(metadata.opponent_character.as_deref())
        .map(|(ai_character, opponent_character)| matchup_key(ai_character, opponent_character))
}

fn summarize_profile_learning(
    profile: &OpponentProfile,
    selected_matchup_key: Option<&str>,
) -> ProfileLearningSummary {
    let selected_matchup = selected_matchup_key.and_then(|key| profile.matchup_overrides.get(key));

    ProfileLearningSummary {
        opponent_key: profile.opponent_key.clone(),
        updated_at: profile.updated_at,
        global_trait_count: profile.global_traits.len(),
        matchup_override_count: profile.matchup_overrides.len(),
        selected_matchup_key: selected_matchup_key.map(str::to_owned),
        selected_matchup_trait_count: selected_matchup.map_or(0, |matchup| matchup.traits.len()),
        top_global_traits: rank_habit_insights(
            profile
                .global_traits
                .iter()
                .map(|(habit, statistic)| (*habit, statistic)),
        ),
        top_matchup_traits: rank_habit_insights(
            selected_matchup
                .into_iter()
                .flat_map(|matchup| matchup.traits.iter())
                .map(|(habit, statistic)| (*habit, statistic)),
        ),
    }
}

fn rank_habit_insights<'a>(
    entries: impl IntoIterator<Item = (HabitKind, &'a HabitStatistic)>,
) -> Vec<RankedHabitInsight> {
    let mut insights = entries
        .into_iter()
        .map(|(habit, statistic)| RankedHabitInsight {
            habit,
            score: statistic.value * statistic.confidence,
            value: statistic.value,
            confidence: statistic.confidence,
            occurrences: statistic.occurrences,
            opportunities: statistic.opportunities,
            last_observed_at: statistic.last_observed_at,
        })
        .collect::<Vec<_>>();

    insights.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                right
                    .confidence
                    .partial_cmp(&left.confidence)
                    .unwrap_or(Ordering::Equal)
            })
            .then_with(|| right.value.partial_cmp(&left.value).unwrap_or(Ordering::Equal))
            .then_with(|| left.habit.cmp(&right.habit))
    });
    insights.truncate(TOP_TRAIT_LIMIT);
    insights
}
