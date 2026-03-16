use std::{fs, path::PathBuf};

use adaptive_core::{
    adaptation::AdaptationPlanner,
    analysis::{rebuild_profile_from_capture_file, summarize_capture_file},
    persona::{JsonPersonaStore, PersonaProfile, PersonaStore, fit_persona_from_capture_file},
    policy::{DecisionCandidate, RuntimePolicy},
    profile::{DecayConfig, JsonProfileStore, OpponentProfile, ProfileStore},
    realism::{RealismConfig, SchedulingOutcome},
    state_signals::{JsonStateSignalStore, StateSignalManifest},
    telemetry::{FacingDirection, InputSample, StickPosition},
};
use skyline_plugin::{
    RuntimeActionSuggestion, RuntimeActionCommand, RuntimeSuggestionState,
    control::{
        RuntimeControlState, RuntimeFrameInputPhase,
        apply_runtime_frame_input_override, runtime_applied_control_state_from_parts,
        apply_runtime_hook_frame_output_to_target,
        runtime_hook_application_state_from_applied_frame_output,
        runtime_control_dispatch_from_intent,
        runtime_hook_frame_output_from_parts,
        runtime_hook_input_decision_from_parts,
        runtime_hook_input_override_packet_from_decision,
        runtime_frame_input_override_from_resolved_plan,
        runtime_control_intent_from_command, runtime_input_recipe_from_dispatch,
        runtime_resolved_input_plan_from_recipe,
    },
    config::{JsonConfigStore, PluginConfig, RuntimeCandidateSourceMode},
    observer::{ObservationPipeline, replay_observation_file},
};

use crate::{
    adaptive_learning::build_latest_adaptive_match_report,
    cli::{Command, parse_facing_direction},
};

#[derive(serde::Serialize)]
struct StoredProfileEntry {
    path: PathBuf,
    profile: OpponentProfile,
}

#[derive(serde::Serialize)]
struct StoredPersonaEntry {
    path: PathBuf,
    persona: PersonaProfile,
}

#[derive(serde::Serialize)]
struct ActiveStateSignalManifestSummary {
    integration_ready_region_count: usize,
    live_watch_region_count: usize,
}

pub(crate) fn handle_command(command: &Command) -> Result<bool, String> {
    match command {
        Command::Summarize { capture_path } => {
            let summary = summarize_capture_file(capture_path)
                .map_err(|error| format!("failed to summarize capture: {error}"))?;
            let json = serde_json::to_string_pretty(&summary)
                .map_err(|error| format!("failed to render summary: {error}"))?;
            println!("{json}");
        }
        Command::RebuildProfile {
            capture_path,
            output_path,
        } => {
            let profile = rebuild_profile_from_capture_file(capture_path, DecayConfig::default())
                .map_err(|error| format!("failed to rebuild profile: {error}"))?;
            let json = serde_json::to_vec_pretty(&profile)
                .map_err(|error| format!("failed to serialize profile: {error}"))?;

            if let Some(output_path) = output_path {
                if let Some(parent) = output_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|error| format!("failed to create output directory: {error}"))?;
                }
                fs::write(output_path, json)
                    .map_err(|error| format!("failed to write profile: {error}"))?;
                println!("{}", output_path.display());
            } else {
                println!(
                    "{}",
                    String::from_utf8(json)
                        .map_err(|error| format!("failed to render profile as utf8: {error}"))?
                );
            }
        }
        Command::InitConfig { output_path } => {
            let store = JsonConfigStore::new(output_path);
            let config = PluginConfig::default();
            store
                .save(&config)
                .map_err(|error| format!("failed to write config: {error}"))?;
            println!("{}", output_path.display());
        }
        Command::ReplayObservations {
            config_path,
            observations_path,
        } => {
            let store = JsonConfigStore::new(config_path);
            let config = store
                .load_or_create_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let data_root = config.data_root.clone();
            let mut pipeline = ObservationPipeline::from_config(config);
            let summary = replay_observation_file(&mut pipeline, observations_path)
                .map_err(|error| format!("failed to replay observations: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "observations_path": observations_path,
                "data_root": data_root,
                "summary": summary,
            }))
            .map_err(|error| format!("failed to render replay summary: {error}"))?;
            println!("{rendered}");
        }
        Command::SetObservationTraces {
            config_path,
            enabled,
        } => {
            let store = JsonConfigStore::new(config_path);
            let mut config = store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            config.write_observation_traces = *enabled;
            store
                .save(&config)
                .map_err(|error| format!("failed to save config: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "write_observation_traces": config.write_observation_traces,
                "observations_root": config.observations_root(),
            }))
            .map_err(|error| format!("failed to render trace toggle summary: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowConfig { config_path } => {
            let store = JsonConfigStore::new(config_path);
            let config = store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "data_root": config.data_root,
                "captures_root": config.captures_root(),
                "observations_root": config.observations_root(),
                "state_signals_root": config.state_signals_root(),
                "profiles_root": config.profiles_root(),
                "personas_root": config.personas_root(),
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": config.effective_runtime_candidate_source_mode(),
                "auto_capture_enabled": config.auto_capture_enabled,
                "write_frame_telemetry": config.write_frame_telemetry,
                "write_observation_traces": config.write_observation_traces,
                "profile_key_mode": config.profile_key_mode,
                "realism": config.realism,
            }))
            .map_err(|error| format!("failed to render config: {error}"))?;
            println!("{rendered}");
        }
        Command::SetRuntimeCandidateSourceMode { config_path, mode } => {
            let parsed_mode = match mode.as_str() {
                "auto" => RuntimeCandidateSourceMode::Auto,
                "provided_candidates" => RuntimeCandidateSourceMode::ProvidedCandidates,
                "manifest_generated" => RuntimeCandidateSourceMode::ManifestGenerated,
                _ => {
                    return Err(format!(
                        "invalid runtime candidate source mode '{mode}'; expected auto, provided_candidates, or manifest_generated"
                    ));
                }
            };
            let store = JsonConfigStore::new(config_path);
            let mut config = store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            config.runtime_candidate_source_mode = parsed_mode;
            store
                .save(&config)
                .map_err(|error| format!("failed to save config: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": config.effective_runtime_candidate_source_mode(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
            }))
            .map_err(|error| format!("failed to render config update: {error}"))?;
            println!("{rendered}");
        }
        Command::SetActivePersona {
            config_path,
            persona_name,
        } => {
            let store = JsonConfigStore::new(config_path);
            let mut config = store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let persona_store = JsonPersonaStore::new(config.personas_root());
            let persona = persona_store
                .load(persona_name)
                .map_err(|error| format!("failed to load persona: {error}"))?
                .ok_or_else(|| {
                    format!(
                        "persona not found in {}: {persona_name}",
                        persona_store.root().display()
                    )
                })?;

            config.active_persona = Some(persona.persona_name.clone());
            store
                .save(&config)
                .map_err(|error| format!("failed to save config: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
            }))
            .map_err(|error| format!("failed to render config update: {error}"))?;
            println!("{rendered}");
        }
        Command::ClearActivePersona { config_path } => {
            let store = JsonConfigStore::new(config_path);
            let mut config = store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            config.active_persona = None;
            store
                .save(&config)
                .map_err(|error| format!("failed to save config: {error}"))?;

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
            }))
            .map_err(|error| format!("failed to render config update: {error}"))?;
            println!("{rendered}");
        }
        Command::RecommendCapture { capture_path } => {
            let profile = rebuild_profile_from_capture_file(capture_path, DecayConfig::default())
                .map_err(|error| format!("failed to rebuild profile: {error}"))?;
            let plan = AdaptationPlanner::default().plan(&profile, None);
            let json = serde_json::to_string_pretty(&plan)
                .map_err(|error| format!("failed to render adaptation plan: {error}"))?;
            println!("{json}");
        }
        Command::RecommendProfile { profile_path } => {
            let bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let plan = AdaptationPlanner::default().plan(&profile, None);
            let json = serde_json::to_string_pretty(&plan)
                .map_err(|error| format!("failed to render adaptation plan: {error}"))?;
            println!("{json}");
        }
        Command::FitPersona {
            capture_path,
            persona_name,
            output_path,
        } => {
            let persona = fit_persona_from_capture_file(capture_path, persona_name)
                .map_err(|error| format!("failed to fit persona: {error}"))?;
            let json = serde_json::to_vec_pretty(&persona)
                .map_err(|error| format!("failed to serialize persona: {error}"))?;

            if let Some(output_path) = output_path {
                if let Some(parent) = output_path.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|error| format!("failed to create output directory: {error}"))?;
                }
                fs::write(output_path, json)
                    .map_err(|error| format!("failed to write persona: {error}"))?;
                println!("{}", output_path.display());
            } else {
                println!(
                    "{}",
                    String::from_utf8(json)
                        .map_err(|error| format!("failed to render persona as utf8: {error}"))?
                );
            }
        }
        Command::SimulatePolicy {
            profile_path,
            candidates_path,
            frame_index,
            persona_path,
        } => {
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let candidates_bytes = fs::read(candidates_path)
                .map_err(|error| format!("failed to read candidates: {error}"))?;
            let candidates: Vec<DecisionCandidate> = serde_json::from_slice(&candidates_bytes)
                .map_err(|error| format!("failed to parse candidates: {error}"))?;
            let persona = if let Some(persona_path) = persona_path {
                let bytes = fs::read(persona_path)
                    .map_err(|error| format!("failed to read persona: {error}"))?;
                Some(
                    serde_json::from_slice(&bytes)
                        .map_err(|error| format!("failed to parse persona: {error}"))?,
                )
            } else {
                None
            };

            let mut policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let decision = policy.select_action(
                *frame_index,
                &candidates,
                &profile,
                persona.as_ref(),
                None,
                None,
            );
            let json = serde_json::to_string_pretty(&decision)
                .map_err(|error| format!("failed to render policy decision: {error}"))?;
            println!("{json}");
        }
        Command::SimulateActivePolicy {
            config_path,
            profile_path,
            candidates_path,
            frame_index,
        } => {
            let config_store = JsonConfigStore::new(config_path);
            let config = config_store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let candidates_bytes = fs::read(candidates_path)
                .map_err(|error| format!("failed to read candidates: {error}"))?;
            let candidates: Vec<DecisionCandidate> = serde_json::from_slice(&candidates_bytes)
                .map_err(|error| format!("failed to parse candidates: {error}"))?;
            let persona = load_active_persona_from_config(&config)
                .map_err(|error| format!("failed to load active persona: {error}"))?;
            let state_signal_manifest = load_active_state_signal_manifest_from_config(&config)
                .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?;

            let manifest_summary = state_signal_manifest
                .as_ref()
                .map(|manifest| ActiveStateSignalManifestSummary {
                    integration_ready_region_count: manifest.integration_ready_regions.len(),
                    live_watch_region_count: manifest.live_watch_regions.len(),
                });
            let behavior_guidance =
                RuntimePolicy::derive_state_signal_behavior_guidance(state_signal_manifest.as_ref());
            let effective_runtime_candidate_source_mode =
                config.effective_runtime_candidate_source_mode();

            let mut policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let decision = match effective_runtime_candidate_source_mode {
                RuntimeCandidateSourceMode::ManifestGenerated => policy.select_manifest_guided_action(
                    *frame_index,
                    &profile,
                    persona.as_ref(),
                    state_signal_manifest.as_ref(),
                    None,
                ),
                RuntimeCandidateSourceMode::Auto | RuntimeCandidateSourceMode::ProvidedCandidates => {
                    policy.select_action(
                        *frame_index,
                        &candidates,
                        &profile,
                        persona.as_ref(),
                        state_signal_manifest.as_ref(),
                        None,
                    )
                }
            };
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": effective_runtime_candidate_source_mode,
                "provided_candidate_count": candidates.len(),
                "state_signal_manifest_summary": manifest_summary,
                "state_signal_behavior_guidance": behavior_guidance,
                "decision": decision,
            }))
            .map_err(|error| format!("failed to render active policy decision: {error}"))?;
            println!("{rendered}");
        }
        Command::SimulateActiveCandidatePool {
            config_path,
            profile_path,
            candidates_path,
        } => {
            let config_store = JsonConfigStore::new(config_path);
            let config = config_store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let candidates_bytes = fs::read(candidates_path)
                .map_err(|error| format!("failed to read candidates: {error}"))?;
            let candidates: Vec<DecisionCandidate> = serde_json::from_slice(&candidates_bytes)
                .map_err(|error| format!("failed to parse candidates: {error}"))?;
            let persona = load_active_persona_from_config(&config)
                .map_err(|error| format!("failed to load active persona: {error}"))?;
            let state_signal_manifest = load_active_state_signal_manifest_from_config(&config)
                .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?;

            let manifest_summary = state_signal_manifest
                .as_ref()
                .map(|manifest| ActiveStateSignalManifestSummary {
                    integration_ready_region_count: manifest.integration_ready_regions.len(),
                    live_watch_region_count: manifest.live_watch_regions.len(),
                });
            let behavior_guidance =
                RuntimePolicy::derive_state_signal_behavior_guidance(state_signal_manifest.as_ref());
            let effective_runtime_candidate_source_mode =
                config.effective_runtime_candidate_source_mode();

            let policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let shaped = match effective_runtime_candidate_source_mode {
                RuntimeCandidateSourceMode::ManifestGenerated => policy
                    .build_manifest_guided_candidate_pool(
                        &profile,
                        persona.as_ref(),
                        state_signal_manifest.as_ref(),
                        None,
                    ),
                RuntimeCandidateSourceMode::Auto | RuntimeCandidateSourceMode::ProvidedCandidates => {
                    policy.shape_candidates(
                        &candidates,
                        &profile,
                        persona.as_ref(),
                        state_signal_manifest.as_ref(),
                        None,
                    )
                }
            };
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": effective_runtime_candidate_source_mode,
                "provided_candidate_count": candidates.len(),
                "state_signal_manifest_summary": manifest_summary,
                "state_signal_behavior_guidance": behavior_guidance,
                "candidate_pool": shaped,
            }))
            .map_err(|error| format!("failed to render active candidate pool: {error}"))?;
            println!("{rendered}");
        }
        Command::SimulateActiveGeneratedPolicy {
            config_path,
            profile_path,
            frame_index,
        } => {
            let config_store = JsonConfigStore::new(config_path);
            let config = config_store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let persona = load_active_persona_from_config(&config)
                .map_err(|error| format!("failed to load active persona: {error}"))?;
            let state_signal_manifest = load_active_state_signal_manifest_from_config(&config)
                .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?;

            let manifest_summary = state_signal_manifest
                .as_ref()
                .map(|manifest| ActiveStateSignalManifestSummary {
                    integration_ready_region_count: manifest.integration_ready_regions.len(),
                    live_watch_region_count: manifest.live_watch_regions.len(),
                });
            let behavior_guidance =
                RuntimePolicy::derive_state_signal_behavior_guidance(state_signal_manifest.as_ref());

            let mut policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let generated_candidate_pool = policy.build_manifest_guided_candidate_pool(
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let decision = policy.select_manifest_guided_action(
                *frame_index,
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": config.effective_runtime_candidate_source_mode(),
                "state_signal_manifest_summary": manifest_summary,
                "state_signal_behavior_guidance": behavior_guidance,
                "generated_candidate_pool": generated_candidate_pool,
                "decision": decision,
            }))
            .map_err(|error| format!("failed to render active generated policy decision: {error}"))?;
            println!("{rendered}");
        }
        Command::SimulateActiveGeneratedControlState {
            config_path,
            profile_path,
            frame_index,
            facing,
        } => {
            let config_store = JsonConfigStore::new(config_path);
            let config = config_store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let persona = load_active_persona_from_config(&config)
                .map_err(|error| format!("failed to load active persona: {error}"))?;
            let state_signal_manifest = load_active_state_signal_manifest_from_config(&config)
                .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?;
            let facing = parse_facing_direction(facing)?;

            let manifest_summary = state_signal_manifest
                .as_ref()
                .map(|manifest| ActiveStateSignalManifestSummary {
                    integration_ready_region_count: manifest.integration_ready_regions.len(),
                    live_watch_region_count: manifest.live_watch_regions.len(),
                });
            let behavior_guidance =
                RuntimePolicy::derive_state_signal_behavior_guidance(state_signal_manifest.as_ref());

            let mut policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let generated_candidate_pool = policy.build_manifest_guided_candidate_pool(
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let decision = policy.select_manifest_guided_action(
                *frame_index,
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let control_state = runtime_control_state_from_decision(
                &decision,
                config.effective_runtime_candidate_source_mode(),
                *frame_index,
                facing,
            );

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": config.effective_runtime_candidate_source_mode(),
                "facing": facing,
                "state_signal_manifest_summary": manifest_summary,
                "state_signal_behavior_guidance": behavior_guidance,
                "generated_candidate_pool": generated_candidate_pool,
                "decision": decision,
                "control_state": control_state,
            }))
            .map_err(|error| format!("failed to render active generated control state: {error}"))?;
            println!("{rendered}");
        }
        Command::SimulateActiveGeneratedControlSequence {
            config_path,
            profile_path,
            frame_index,
            facing,
        } => {
            let config_store = JsonConfigStore::new(config_path);
            let config = config_store
                .load_or_default()
                .map_err(|error| format!("failed to load config: {error}"))?;
            let profile_bytes = fs::read(profile_path)
                .map_err(|error| format!("failed to read profile: {error}"))?;
            let profile: OpponentProfile = serde_json::from_slice(&profile_bytes)
                .map_err(|error| format!("failed to parse profile: {error}"))?;
            let persona = load_active_persona_from_config(&config)
                .map_err(|error| format!("failed to load active persona: {error}"))?;
            let state_signal_manifest = load_active_state_signal_manifest_from_config(&config)
                .map_err(|error| format!("failed to load active state-signal manifest: {error}"))?;
            let facing = parse_facing_direction(facing)?;

            let manifest_summary = state_signal_manifest
                .as_ref()
                .map(|manifest| ActiveStateSignalManifestSummary {
                    integration_ready_region_count: manifest.integration_ready_regions.len(),
                    live_watch_region_count: manifest.live_watch_regions.len(),
                });
            let behavior_guidance =
                RuntimePolicy::derive_state_signal_behavior_guidance(state_signal_manifest.as_ref());

            let mut policy = RuntimePolicy::new(RealismConfig::default(), 1);
            let generated_candidate_pool = policy.build_manifest_guided_candidate_pool(
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let decision = policy.select_manifest_guided_action(
                *frame_index,
                &profile,
                persona.as_ref(),
                state_signal_manifest.as_ref(),
                None,
            );
            let effective_mode = config.effective_runtime_candidate_source_mode();
            let preview_state =
                runtime_control_state_from_decision(&decision, effective_mode, *frame_index, facing);
            let activation_frame = match &decision.scheduling {
                SchedulingOutcome::Scheduled(scheduled) => Some(scheduled.available_at_frame),
                SchedulingOutcome::DeferredByCommitment { .. }
                | SchedulingOutcome::DroppedLowConfidence { .. } => None,
            };
            let activation_state = activation_frame.map(|activation_frame| {
                runtime_control_state_from_decision(&decision, effective_mode, activation_frame, facing)
            });
            let sustain_state = match &decision.scheduling {
                SchedulingOutcome::Scheduled(scheduled)
                    if scheduled.committed_until_frame > scheduled.available_at_frame + 1 =>
                {
                    Some(runtime_control_state_from_decision(
                        &decision,
                        effective_mode,
                        scheduled.available_at_frame + 1,
                        facing,
                    ))
                }
                _ => None,
            };
            let neutral_base_input = neutral_base_input();
            let preview_applied_input = preview_state
                .frame_input_override
                .clone()
                .map(|frame_input_override| {
                    apply_runtime_frame_input_override(neutral_base_input.clone(), frame_input_override)
                });
            let preview_applied_control_state = preview_applied_input.clone().map(|applied_input| {
                runtime_applied_control_state_from_parts(preview_state.clone(), applied_input)
            });
            let preview_hook_input_decision = runtime_hook_input_decision_from_parts(
                *frame_index,
                facing,
                neutral_base_input.clone(),
                preview_applied_control_state.clone(),
            );
            let preview_hook_input_override_packet =
                runtime_hook_input_override_packet_from_decision(
                    preview_hook_input_decision.clone(),
                );
            let preview_hook_frame_output = runtime_hook_frame_output_from_parts(
                preview_applied_control_state
                    .as_ref()
                    .map(|state| state.control_state.clone()),
                preview_hook_input_decision.clone(),
            );
            let preview_hook_input_field_patch =
                preview_hook_frame_output.hook_input_field_patch.clone();
            let mut preview_target_input = neutral_base_input.clone();
            let preview_applied_hook_frame_output =
                apply_runtime_hook_frame_output_to_target(
                    &mut preview_target_input,
                    preview_hook_frame_output.clone(),
                );
            let preview_hook_application_state =
                runtime_hook_application_state_from_applied_frame_output(
                    preview_applied_hook_frame_output.clone(),
                );
            let activation_applied_input = activation_state.as_ref().and_then(|state| {
                state
                    .frame_input_override
                    .clone()
                    .map(|frame_input_override| {
                        apply_runtime_frame_input_override(
                            neutral_base_input.clone(),
                            frame_input_override,
                        )
                    })
            });
            let activation_applied_control_state = activation_state
                .clone()
                .zip(activation_applied_input.clone())
                .map(|(state, applied_input)| {
                    runtime_applied_control_state_from_parts(state, applied_input)
                });
            let activation_hook_input_decision = activation_frame.map(|activation_frame| {
                runtime_hook_input_decision_from_parts(
                    activation_frame,
                    facing,
                    neutral_base_input.clone(),
                    activation_applied_control_state.clone(),
                )
            });
            let activation_hook_input_override_packet = activation_hook_input_decision
                .clone()
                .map(runtime_hook_input_override_packet_from_decision);
            let activation_hook_frame_output = activation_hook_input_decision.clone().map(
                |decision| {
                    runtime_hook_frame_output_from_parts(
                        activation_applied_control_state
                            .as_ref()
                            .map(|state| state.control_state.clone()),
                        decision,
                    )
                },
            );
            let activation_hook_input_field_patch = activation_hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_field_patch.clone());
            let activation_applied_hook_frame_output = activation_hook_frame_output
                .clone()
                .map(|output| {
                    let mut target_input = neutral_base_input.clone();
                    apply_runtime_hook_frame_output_to_target(&mut target_input, output)
                });
            let activation_hook_application_state = activation_applied_hook_frame_output
                .clone()
                .map(runtime_hook_application_state_from_applied_frame_output);
            let sustain_applied_input = sustain_state.as_ref().and_then(|state| {
                state
                    .frame_input_override
                    .clone()
                    .map(|frame_input_override| {
                        apply_runtime_frame_input_override(
                            neutral_base_input.clone(),
                            frame_input_override,
                        )
                    })
            });
            let sustain_applied_control_state = sustain_state
                .clone()
                .zip(sustain_applied_input.clone())
                .map(|(state, applied_input)| {
                    runtime_applied_control_state_from_parts(state, applied_input)
                });
            let sustain_hook_input_decision = sustain_state.as_ref().map(|state| {
                runtime_hook_input_decision_from_parts(
                    state.queried_frame,
                    facing,
                    neutral_base_input.clone(),
                    sustain_applied_control_state.clone(),
                )
            });
            let sustain_hook_input_override_packet = sustain_hook_input_decision
                .clone()
                .map(runtime_hook_input_override_packet_from_decision);
            let sustain_hook_frame_output = sustain_hook_input_decision.clone().map(|decision| {
                runtime_hook_frame_output_from_parts(
                    sustain_applied_control_state
                        .as_ref()
                        .map(|state| state.control_state.clone()),
                    decision,
                )
            });
            let sustain_hook_input_field_patch = sustain_hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_field_patch.clone());
            let sustain_applied_hook_frame_output = sustain_hook_frame_output
                .clone()
                .map(|output| {
                    let mut target_input = neutral_base_input.clone();
                    apply_runtime_hook_frame_output_to_target(&mut target_input, output)
                });
            let sustain_hook_application_state = sustain_applied_hook_frame_output
                .clone()
                .map(runtime_hook_application_state_from_applied_frame_output);

            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "config_path": config_path,
                "active_persona": config.active_persona,
                "active_persona_path": config.resolve_active_persona_path(),
                "active_state_signal_manifest": config.active_state_signal_manifest,
                "active_state_signal_manifest_path": config.resolve_active_state_signal_manifest_path(),
                "runtime_candidate_source_mode": config.runtime_candidate_source_mode,
                "effective_runtime_candidate_source_mode": effective_mode,
                "facing": facing,
                "state_signal_manifest_summary": manifest_summary,
                "state_signal_behavior_guidance": behavior_guidance,
                "generated_candidate_pool": generated_candidate_pool,
                "decision": decision,
                "neutral_base_input": neutral_base_input,
                "preview_state": preview_state,
                "preview_applied_input": preview_applied_input,
                "preview_applied_control_state": preview_applied_control_state,
                "preview_hook_input_decision": preview_hook_input_decision,
                "preview_hook_input_override_packet": preview_hook_input_override_packet,
                "preview_hook_input_field_patch": preview_hook_input_field_patch,
                "preview_hook_frame_output": preview_hook_frame_output,
                "preview_applied_hook_frame_output": preview_applied_hook_frame_output,
                "preview_hook_application_state": preview_hook_application_state,
                "activation_state": activation_state,
                "activation_applied_input": activation_applied_input,
                "activation_applied_control_state": activation_applied_control_state,
                "activation_hook_input_decision": activation_hook_input_decision,
                "activation_hook_input_override_packet": activation_hook_input_override_packet,
                "activation_hook_input_field_patch": activation_hook_input_field_patch,
                "activation_hook_frame_output": activation_hook_frame_output,
                "activation_applied_hook_frame_output": activation_applied_hook_frame_output,
                "activation_hook_application_state": activation_hook_application_state,
                "sustain_state": sustain_state,
                "sustain_applied_input": sustain_applied_input,
                "sustain_applied_control_state": sustain_applied_control_state,
                "sustain_hook_input_decision": sustain_hook_input_decision,
                "sustain_hook_input_override_packet": sustain_hook_input_override_packet,
                "sustain_hook_input_field_patch": sustain_hook_input_field_patch,
                "sustain_hook_frame_output": sustain_hook_frame_output,
                "sustain_applied_hook_frame_output": sustain_applied_hook_frame_output,
                "sustain_hook_application_state": sustain_hook_application_state,
            }))
            .map_err(|error| format!("failed to render active generated control sequence: {error}"))?;
            println!("{rendered}");
        }
        Command::ShowLatestAdaptiveMatch { data_root } => {
            let report = build_latest_adaptive_match_report(data_root)?;
            let rendered = serde_json::to_string_pretty(&report)
                .map_err(|error| format!("failed to render latest adaptive match report: {error}"))?;
            println!("{rendered}");
        }
        Command::ListProfiles { data_root } => {
            let store = JsonProfileStore::new(data_root.join("profiles"));
            let entries = store
                .list()
                .map_err(|error| format!("failed to list profiles: {error}"))?
                .into_iter()
                .map(|path| {
                    let bytes = fs::read(&path).map_err(|error| {
                        format!("failed to read profile {}: {error}", path.display())
                    })?;
                    let profile = serde_json::from_slice(&bytes).map_err(|error| {
                        format!("failed to parse profile {}: {error}", path.display())
                    })?;
                    Ok(StoredProfileEntry { path, profile })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let rendered = serde_json::to_string_pretty(&entries)
                .map_err(|error| format!("failed to render profile list: {error}"))?;
            println!("{rendered}");
        }
        Command::ClearProfile {
            data_root,
            opponent_key,
        } => {
            let store = JsonProfileStore::new(data_root.join("profiles"));
            let profile_path = store.profile_path(opponent_key);
            let removed = profile_path.exists();
            store
                .clear(opponent_key)
                .map_err(|error| format!("failed to clear profile: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "opponent_key": opponent_key,
                "profile_path": profile_path,
                "removed": removed,
            }))
            .map_err(|error| format!("failed to render profile clear summary: {error}"))?;
            println!("{rendered}");
        }
        Command::ListPersonas { data_root } => {
            let store = JsonPersonaStore::new(data_root.join("personas"));
            let entries = store
                .list()
                .map_err(|error| format!("failed to list personas: {error}"))?
                .into_iter()
                .map(|path| {
                    let bytes = fs::read(&path).map_err(|error| {
                        format!("failed to read persona {}: {error}", path.display())
                    })?;
                    let persona = serde_json::from_slice(&bytes).map_err(|error| {
                        format!("failed to parse persona {}: {error}", path.display())
                    })?;
                    Ok(StoredPersonaEntry { path, persona })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let rendered = serde_json::to_string_pretty(&entries)
                .map_err(|error| format!("failed to render persona list: {error}"))?;
            println!("{rendered}");
        }
        Command::ClearPersona {
            data_root,
            persona_name,
        } => {
            let store = JsonPersonaStore::new(data_root.join("personas"));
            let persona_path = store.persona_path(persona_name);
            let removed = persona_path.exists();
            store
                .clear(persona_name)
                .map_err(|error| format!("failed to clear persona: {error}"))?;
            let rendered = serde_json::to_string_pretty(&serde_json::json!({
                "persona_name": persona_name,
                "persona_path": persona_path,
                "removed": removed,
            }))
            .map_err(|error| format!("failed to render persona clear summary: {error}"))?;
            println!("{rendered}");
        }
        _ => return Ok(false),
    }

    Ok(true)
}

fn runtime_action_suggestion_from_decision(
    decision: &adaptive_core::policy::PolicyDecision,
    source_mode: RuntimeCandidateSourceMode,
    frame_index: u64,
) -> RuntimeActionSuggestion {
    match &decision.scheduling {
        SchedulingOutcome::Scheduled(scheduled) => {
            let state = if frame_index < scheduled.available_at_frame {
                RuntimeSuggestionState::Pending
            } else if frame_index < scheduled.committed_until_frame {
                RuntimeSuggestionState::Active
            } else {
                RuntimeSuggestionState::Expired
            };

            RuntimeActionSuggestion {
                queried_frame: frame_index,
                source_mode,
                state,
                action_id: Some(scheduled.action_id.clone()),
                available_at_frame: Some(scheduled.available_at_frame),
                committed_until_frame: Some(scheduled.committed_until_frame),
                confidence: Some(scheduled.confidence),
            }
        }
        SchedulingOutcome::DeferredByCommitment { committed_until_frame } => RuntimeActionSuggestion {
            queried_frame: frame_index,
            source_mode,
            state: RuntimeSuggestionState::DeferredByCommitment,
            action_id: decision.chosen_action_id.clone(),
            available_at_frame: None,
            committed_until_frame: Some(*committed_until_frame),
            confidence: decision
                .evaluation
                .as_ref()
                .map(|evaluation| evaluation.adjusted_priority.clamp(0.0, 1.0)),
        },
        SchedulingOutcome::DroppedLowConfidence { .. } => RuntimeActionSuggestion {
            queried_frame: frame_index,
            source_mode,
            state: RuntimeSuggestionState::DroppedLowConfidence,
            action_id: decision.chosen_action_id.clone(),
            available_at_frame: None,
            committed_until_frame: None,
            confidence: decision
                .evaluation
                .as_ref()
                .map(|evaluation| evaluation.adjusted_priority.clamp(0.0, 1.0)),
        },
    }
}

fn runtime_active_command_from_decision(
    decision: &adaptive_core::policy::PolicyDecision,
    source_mode: RuntimeCandidateSourceMode,
    frame_index: u64,
) -> Option<RuntimeActionCommand> {
    let SchedulingOutcome::Scheduled(scheduled) = &decision.scheduling else {
        return None;
    };
    if frame_index < scheduled.available_at_frame || frame_index >= scheduled.committed_until_frame {
        return None;
    }

    Some(RuntimeActionCommand {
        queried_frame: frame_index,
        source_mode,
        action_id: scheduled.action_id.clone(),
        available_at_frame: scheduled.available_at_frame,
        committed_until_frame: scheduled.committed_until_frame,
        confidence: scheduled.confidence,
    })
}

fn runtime_control_state_from_decision(
    decision: &adaptive_core::policy::PolicyDecision,
    source_mode: RuntimeCandidateSourceMode,
    frame_index: u64,
    facing: FacingDirection,
) -> RuntimeControlState {
    let suggestion = runtime_action_suggestion_from_decision(decision, source_mode, frame_index);
    let active_command = runtime_active_command_from_decision(decision, source_mode, frame_index);
    let control_intent = active_command
        .clone()
        .map(runtime_control_intent_from_command);
    let control_dispatch = control_intent
        .clone()
        .map(|intent| runtime_control_dispatch_from_intent(intent, frame_index));
    let input_recipe = control_dispatch
        .clone()
        .map(runtime_input_recipe_from_dispatch);
    let resolved_input_plan = input_recipe
        .clone()
        .map(|recipe| runtime_resolved_input_plan_from_recipe(recipe, facing));
    let frame_input_override = resolved_input_plan.clone().and_then(|plan| {
        active_command.as_ref().map(|command| {
            let phase = if frame_index == command.available_at_frame {
                RuntimeFrameInputPhase::Activation
            } else {
                RuntimeFrameInputPhase::Sustain
            };
            runtime_frame_input_override_from_resolved_plan(plan, phase)
        })
    });

    RuntimeControlState {
        queried_frame: frame_index,
        suggestion,
        claimed_command: None,
        active_command,
        control_intent,
        control_dispatch,
        input_recipe,
        resolved_input_plan,
        frame_input_override,
    }
}

fn neutral_base_input() -> InputSample {
    InputSample {
        left_stick: StickPosition { x: 0.0, y: 0.0 },
        c_stick: None,
        held_buttons: Vec::new(),
        pressed_buttons: Vec::new(),
    }
}

fn load_active_persona_from_config(config: &PluginConfig) -> Result<Option<PersonaProfile>, String> {
    let Some(persona_name) = config.active_persona.as_deref() else {
        return Ok(None);
    };

    let store = JsonPersonaStore::new(config.personas_root());
    store
        .load(persona_name)
        .map_err(|error| error.to_string())
}

fn load_active_state_signal_manifest_from_config(
    config: &PluginConfig,
) -> Result<Option<StateSignalManifest>, String> {
    let Some(manifest_name) = config.active_state_signal_manifest.as_deref() else {
        return Ok(None);
    };

    let store = JsonStateSignalStore::new(config.state_signals_root());
    store
        .load(manifest_name)
        .map_err(|error| error.to_string())
}
