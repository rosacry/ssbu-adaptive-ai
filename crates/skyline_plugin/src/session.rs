use std::{collections::BTreeMap, path::PathBuf};

use adaptive_core::{
    adaptation::ActionBiasKind,
    persona::{JsonPersonaStore, PersonaProfile, PersonaStore, PersonaStoreError},
    policy::{
        DecisionCandidate, PolicyDecision, RuntimePolicy, ShapedCandidatePool, StateSignalGate,
        StateSignalProfile,
    },
    profile::{JsonProfileStore, OpponentProfile, ProfileStoreError, matchup_key},
    realism::SchedulingOutcome,
    runtime::{MatchRuntimeSummary, RuntimeError, RuntimeOptions},
    state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalStoreError},
    telemetry::{AiDecision, CombatantId, FacingDirection, InputSample, MatchMetadata},
};
use serde::Serialize;
use thiserror::Error;
use time::{Duration, OffsetDateTime};

use crate::{
    RawEventTick, RawFrameTick, RawSemanticEvent, SkylineSessionRuntime,
    control::{
        RuntimeAppliedControlState, RuntimeAppliedHookFrameOutput, RuntimeAppliedInputSample,
        RuntimeControlDispatch, RuntimeControlIntent, RuntimeControlState,
        RuntimeHookApplicationState, RuntimeHookFrameOutput, RuntimeHookInputDecision, RuntimeHookInputFieldPatch,
        RuntimeHookInputOverridePacket,
        RuntimeFrameInputOverride, RuntimeFrameInputPhase, RuntimeInputRecipe,
        RuntimeResolvedInputPlan, RuntimeHookInputBuffer,
        apply_runtime_frame_input_override, apply_runtime_hook_frame_output_to_target,
        apply_runtime_hook_frame_output_to_target_with_state,
        runtime_applied_control_state_from_parts,
        runtime_control_dispatch_from_intent, runtime_control_intent_from_command,
        runtime_hook_frame_output_from_parts,
        runtime_hook_input_decision_from_parts,
        runtime_hook_input_field_patch_from_override_packet,
        runtime_hook_input_override_packet_from_decision,
        runtime_frame_input_override_from_resolved_plan,
        runtime_frame_input_override_from_resolved_plan_ref,
        runtime_input_recipe_from_dispatch, runtime_resolved_input_plan_from_recipe,
    },
    config::{PluginConfig, RuntimeCandidateSourceMode},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LiveUpdateActionControlStateDiagnosticStage {
    SuggestionOnly,
    ActiveCommandOnly,
    ControlIntentOnly,
    ControlDispatchComputedOnly,
    ControlDispatchTracedOnly,
    ControlDispatchOnly,
    InputRecipeOnly,
    ResolvedInputPlanOnly,
    FrameInputOverridePhasePresenceOnly,
    FrameInputOverridePhaseOnly,
    FrameInputOverrideComputedOnly,
    FrameInputOverrideTracedOnly,
    FrameInputOverrideOnly,
    Full,
}

#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE: LiveUpdateActionControlStateDiagnosticStage =
    LiveUpdateActionControlStateDiagnosticStage::SuggestionOnly;
#[cfg(not(target_arch = "aarch64"))]
const LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE: LiveUpdateActionControlStateDiagnosticStage =
    LiveUpdateActionControlStateDiagnosticStage::Full;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("runtime error: {0}")]
    Runtime(#[from] RuntimeError),
    #[error("profile store error: {0}")]
    ProfileStore(#[from] ProfileStoreError),
    #[error("persona error: {0}")]
    Persona(#[from] PersonaStoreError),
    #[error("state-signal manifest error: {0}")]
    StateSignals(#[from] StateSignalStoreError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeSuggestionState {
    None,
    Pending,
    Active,
    Expired,
    DeferredByCommitment,
    DroppedLowConfidence,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeActionSuggestion {
    pub queried_frame: u64,
    pub source_mode: RuntimeCandidateSourceMode,
    pub state: RuntimeSuggestionState,
    pub action_id: Option<String>,
    pub available_at_frame: Option<u64>,
    pub committed_until_frame: Option<u64>,
    pub confidence: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeActionCommand {
    pub queried_frame: u64,
    pub source_mode: RuntimeCandidateSourceMode,
    pub action_id: String,
    pub available_at_frame: u64,
    pub committed_until_frame: u64,
    pub confidence: f32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RuntimeActionCommandToken {
    available_at_frame: u64,
    committed_until_frame: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreparedSessionAssets {
    persona: Option<PersonaProfile>,
    state_signal_manifest: Option<StateSignalManifest>,
    profiles_by_key: BTreeMap<String, OpponentProfile>,
}

impl PreparedSessionAssets {
    pub fn from_config(config: &PluginConfig) -> Result<Self, SessionError> {
        Ok(Self {
            persona: load_active_persona(config)?,
            state_signal_manifest: load_active_state_signal_manifest(config)?,
            profiles_by_key: load_prepared_profiles(config)?,
        })
    }

    pub fn persona(&self) -> Option<&PersonaProfile> {
        self.persona.as_ref()
    }

    pub fn state_signal_manifest(&self) -> Option<&StateSignalManifest> {
        self.state_signal_manifest.as_ref()
    }

    pub fn profile_for_key(&self, opponent_key: &str) -> Option<&OpponentProfile> {
        self.profiles_by_key.get(opponent_key)
    }
}

pub struct AdaptiveSession {
    telemetry: SkylineSessionRuntime,
    policy: RuntimePolicy,
    profile_snapshot: OpponentProfile,
    persona: Option<PersonaProfile>,
    state_signal_manifest: Option<StateSignalManifest>,
    matchup_key: Option<String>,
    runtime_candidate_source_mode: RuntimeCandidateSourceMode,
    skip_decision_telemetry: bool,
    last_runtime_decision: Option<PolicyDecision>,
    dispatched_runtime_command: Option<RuntimeActionCommandToken>,
    active_runtime_command: Option<RuntimeActionCommand>,
}

impl AdaptiveSession {
    pub fn start(
        repo_root: impl Into<PathBuf>,
        metadata: MatchMetadata,
        config: &PluginConfig,
    ) -> Result<Self, SessionError> {
        Self::start_with_preloaded_assets(repo_root, metadata, config, None)
    }

    pub fn start_with_preloaded_assets(
        repo_root: impl Into<PathBuf>,
        metadata: MatchMetadata,
        config: &PluginConfig,
        prepared_assets: Option<&PreparedSessionAssets>,
    ) -> Result<Self, SessionError> {
        let runtime_options = runtime_options_for_session(config);
        let prepared_assets = match prepared_assets {
            Some(prepared_assets) => prepared_assets.clone(),
            None => PreparedSessionAssets::from_config(config)?,
        };
        let preloaded_profile = prepared_assets.profile_for_key(&metadata.opponent_key).cloned();

        crate::skyline_stub::append_live_update_action_trace("session: start begin");
        crate::skyline_stub::append_live_update_action_trace("session: before SkylineSessionRuntime::start");
        let telemetry = SkylineSessionRuntime::start_with_profile(
            repo_root,
            metadata,
            runtime_options,
            preloaded_profile,
        )?;
        crate::skyline_stub::append_live_update_action_trace("session: after SkylineSessionRuntime::start");
        let profile_snapshot = telemetry.profile().clone();
        let persona = prepared_assets.persona;
        let state_signal_manifest = prepared_assets.state_signal_manifest;
        let runtime_candidate_source_mode = config.effective_runtime_candidate_source_mode();
        let matchup_key = telemetry
            .metadata()
            .ai_character
            .as_deref()
            .zip(telemetry.metadata().opponent_character.as_deref())
            .map(|(ai_character, opponent_character)| matchup_key(ai_character, opponent_character));
        let policy = RuntimePolicy::new(config.realism.clone(), seed_from_metadata(telemetry.metadata()));
        crate::skyline_stub::append_live_update_action_trace("session: start complete");

        Ok(Self {
            telemetry,
            policy,
            profile_snapshot,
            persona,
            state_signal_manifest,
            matchup_key,
            runtime_candidate_source_mode,
            skip_decision_telemetry: config.diagnostic.skip_decision_telemetry,
            last_runtime_decision: None,
            dispatched_runtime_command: None,
            active_runtime_command: None,
        })
    }

    pub fn profile(&self) -> &OpponentProfile {
        &self.profile_snapshot
    }

    pub fn persona(&self) -> Option<&PersonaProfile> {
        self.persona.as_ref()
    }

    pub fn state_signal_manifest(&self) -> Option<&StateSignalManifest> {
        self.state_signal_manifest.as_ref()
    }

    pub fn runtime_candidate_source_mode(&self) -> RuntimeCandidateSourceMode {
        self.runtime_candidate_source_mode
    }

    pub fn last_runtime_decision(&self) -> Option<&PolicyDecision> {
        self.last_runtime_decision.as_ref()
    }

    pub fn runtime_action_suggestion(&self, frame_index: u64) -> RuntimeActionSuggestion {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: runtime_action_suggestion start",
        );
        let Some(decision) = self.last_runtime_decision.as_ref() else {
            let suggestion = RuntimeActionSuggestion {
                queried_frame: frame_index,
                source_mode: self.runtime_candidate_source_mode,
                state: RuntimeSuggestionState::None,
                action_id: None,
                available_at_frame: None,
                committed_until_frame: None,
                confidence: None,
            };
            trace_runtime_action_suggestion(
                frame_index,
                "session: runtime_action_suggestion return",
                &suggestion,
            );
            return suggestion;
        };

        let suggestion = match &decision.scheduling {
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
                    source_mode: self.runtime_candidate_source_mode,
                    state,
                    action_id: Some(scheduled.action_id.clone()),
                    available_at_frame: Some(scheduled.available_at_frame),
                    committed_until_frame: Some(scheduled.committed_until_frame),
                    confidence: Some(scheduled.confidence),
                }
            }
            SchedulingOutcome::DeferredByCommitment { committed_until_frame } => RuntimeActionSuggestion {
                queried_frame: frame_index,
                source_mode: self.runtime_candidate_source_mode,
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
                source_mode: self.runtime_candidate_source_mode,
                state: RuntimeSuggestionState::DroppedLowConfidence,
                action_id: decision.chosen_action_id.clone(),
                available_at_frame: None,
                committed_until_frame: None,
                confidence: decision
                    .evaluation
                    .as_ref()
                    .map(|evaluation| evaluation.adjusted_priority.clamp(0.0, 1.0)),
            },
        };
        trace_runtime_action_suggestion(
            frame_index,
            "session: runtime_action_suggestion return",
            &suggestion,
        );
        suggestion
    }

    pub fn current_runtime_action_command(
        &self,
        frame_index: u64,
    ) -> Option<RuntimeActionCommand> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: current_runtime_action_command start",
        );
        if let Some(command) = self
            .active_runtime_command
            .as_ref()
            .filter(|command| {
                frame_index >= command.available_at_frame
                    && frame_index < command.committed_until_frame
            })
        {
            let command = RuntimeActionCommand {
                queried_frame: frame_index,
                source_mode: command.source_mode,
                action_id: command.action_id.clone(),
                available_at_frame: command.available_at_frame,
                committed_until_frame: command.committed_until_frame,
                confidence: command.confidence,
            };
            trace_runtime_action_command(
                frame_index,
                "session: current_runtime_action_command return active_runtime_command",
                Some(&command),
            );
            return Some(command);
        }

        let Some(decision) = self.last_runtime_decision.as_ref() else {
            trace_runtime_action_command(
                frame_index,
                "session: current_runtime_action_command return no_last_runtime_decision",
                None,
            );
            return None;
        };
        let SchedulingOutcome::Scheduled(scheduled) = &decision.scheduling else {
            trace_runtime_action_command(
                frame_index,
                "session: current_runtime_action_command return scheduling_not_scheduled",
                None,
            );
            return None;
        };
        if frame_index < scheduled.available_at_frame || frame_index >= scheduled.committed_until_frame {
            trace_runtime_action_command(
                frame_index,
                "session: current_runtime_action_command return outside_window",
                None,
            );
            return None;
        }

        let command = RuntimeActionCommand {
            queried_frame: frame_index,
            source_mode: self.runtime_candidate_source_mode,
            action_id: scheduled.action_id.clone(),
            available_at_frame: scheduled.available_at_frame,
            committed_until_frame: scheduled.committed_until_frame,
            confidence: scheduled.confidence,
        };
        trace_runtime_action_command(
            frame_index,
            "session: current_runtime_action_command return scheduled",
            Some(&command),
        );
        Some(command)
    }

    pub fn claim_runtime_action_command(
        &mut self,
        frame_index: u64,
    ) -> Option<RuntimeActionCommand> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: claim_runtime_action_command before current_runtime_action_command",
        );
        let command = self.current_runtime_action_command(frame_index)?;
        let token = RuntimeActionCommandToken {
            available_at_frame: command.available_at_frame,
            committed_until_frame: command.committed_until_frame,
        };
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: claim_runtime_action_command token available={} committed_until={} already_dispatched={}",
                token.available_at_frame,
                token.committed_until_frame,
                self.dispatched_runtime_command.as_ref() == Some(&token)
            ),
        );
        if self.dispatched_runtime_command.as_ref() == Some(&token) {
            trace_runtime_action_command(
                frame_index,
                "session: claim_runtime_action_command return already_dispatched",
                None,
            );
            return None;
        }

        self.dispatched_runtime_command = Some(token);
        self.active_runtime_command = Some(command.clone());
        trace_runtime_action_command(
            frame_index,
            "session: claim_runtime_action_command return claimed",
            Some(&command),
        );
        Some(command)
    }

    pub fn current_runtime_control_intent(
        &self,
        frame_index: u64,
    ) -> Option<RuntimeControlIntent> {
        self.current_runtime_action_command(frame_index)
            .map(runtime_control_intent_from_command)
    }

    pub fn current_runtime_control_dispatch(
        &self,
        frame_index: u64,
    ) -> Option<RuntimeControlDispatch> {
        self.current_runtime_control_intent(frame_index)
            .map(|intent| runtime_control_dispatch_from_intent(intent, frame_index))
    }

    pub fn current_runtime_input_recipe(
        &self,
        frame_index: u64,
    ) -> Option<RuntimeInputRecipe> {
        self.current_runtime_control_dispatch(frame_index)
            .map(runtime_input_recipe_from_dispatch)
    }

    pub fn current_runtime_resolved_input_plan(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Option<RuntimeResolvedInputPlan> {
        self.current_runtime_input_recipe(frame_index)
            .map(|recipe| runtime_resolved_input_plan_from_recipe(recipe, facing))
    }

    pub fn current_runtime_frame_input_override(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Option<RuntimeFrameInputOverride> {
        let command = self.current_runtime_action_command(frame_index)?;
        let plan = self.current_runtime_resolved_input_plan(frame_index, facing)?;
        let phase = if runtime_command_token_matches_command(
            self.dispatched_runtime_command.as_ref(),
            &command,
        ) {
            RuntimeFrameInputPhase::Sustain
        } else {
            RuntimeFrameInputPhase::Activation
        };

        Some(runtime_frame_input_override_from_resolved_plan(plan, phase))
    }

    pub fn current_runtime_applied_input_sample(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> Option<RuntimeAppliedInputSample> {
        self.current_runtime_frame_input_override(frame_index, facing)
            .map(|frame_input_override| {
                apply_runtime_frame_input_override(base_input, frame_input_override)
            })
    }

    pub fn current_runtime_applied_control_state(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> Option<RuntimeAppliedControlState> {
        let control_state = self.current_runtime_control_state(frame_index, facing);
        let applied_input_sample = self
            .runtime_frame_input_override_from_control_state(&control_state)
            .map(|frame_input_override| {
                apply_runtime_frame_input_override(base_input, frame_input_override)
            })?;

        Some(runtime_applied_control_state_from_parts(
            control_state,
            applied_input_sample,
        ))
    }

    pub fn current_runtime_hook_input_decision(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputDecision {
        let applied_control_state =
            self.current_runtime_applied_control_state(frame_index, facing, base_input.clone());
        runtime_hook_input_decision_from_parts(frame_index, facing, base_input, applied_control_state)
    }

    pub fn current_runtime_hook_input_override_packet(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputOverridePacket {
        runtime_hook_input_override_packet_from_decision(
            self.current_runtime_hook_input_decision(frame_index, facing, base_input),
        )
    }

    pub fn current_runtime_hook_input_field_patch(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputFieldPatch {
        runtime_hook_input_field_patch_from_override_packet(
            self.current_runtime_hook_input_override_packet(frame_index, facing, base_input),
        )
    }

    pub fn current_runtime_hook_frame_output(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookFrameOutput {
        let hook_input_decision =
            self.current_runtime_hook_input_decision(frame_index, facing, base_input);
        let control_state = hook_input_decision
            .applied_control_state
            .as_ref()
            .map(|state| state.control_state.clone());

        runtime_hook_frame_output_from_parts(control_state, hook_input_decision)
    }

    pub fn apply_current_runtime_hook_frame_output<T>(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> RuntimeAppliedHookFrameOutput
    where
        T: RuntimeHookInputBuffer,
    {
        let base_input = target.snapshot_input();
        let output = self.current_runtime_hook_frame_output(frame_index, facing, base_input);
        apply_runtime_hook_frame_output_to_target(target, output)
    }

    pub fn current_runtime_hook_application_state<T>(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> RuntimeHookApplicationState
    where
        T: RuntimeHookInputBuffer,
    {
        let base_input = target.snapshot_input();
        let output = self.current_runtime_hook_frame_output(frame_index, facing, base_input);
        apply_runtime_hook_frame_output_to_target_with_state(target, output)
    }

    fn runtime_frame_input_override_from_control_state(
        &self,
        control_state: &RuntimeControlState,
    ) -> Option<RuntimeFrameInputOverride> {
        control_state.frame_input_override.clone().or_else(|| {
            let active_command = control_state.active_command.as_ref()?;
            let plan = control_state.resolved_input_plan.as_ref()?;
            let phase = if control_state.claimed_command.is_some() {
                RuntimeFrameInputPhase::Activation
            } else if runtime_command_token_matches_command(
                self.dispatched_runtime_command.as_ref(),
                active_command,
            ) {
                RuntimeFrameInputPhase::Sustain
            } else {
                RuntimeFrameInputPhase::Activation
            };

            Some(runtime_frame_input_override_from_resolved_plan_ref(
                plan,
                phase,
            ))
        })
    }

    pub fn current_runtime_control_state(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> RuntimeControlState {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("session: current_runtime_control_state start facing={facing:?}"),
        );
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: current_runtime_control_state before runtime_action_suggestion",
        );
        let suggestion = self.runtime_action_suggestion(frame_index);
        trace_runtime_action_suggestion(
            frame_index,
            "session: current_runtime_control_state after runtime_action_suggestion",
            &suggestion,
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: current_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::SuggestionOnly,
            &suggestion,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: current_runtime_control_state before current_runtime_action_command",
        );
        let active_command = self.current_runtime_action_command(frame_index);
        trace_runtime_action_command(
            frame_index,
            "session: current_runtime_control_state after current_runtime_action_command",
            active_command.as_ref(),
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: current_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ActiveCommandOnly,
            &suggestion,
            None,
            active_command.as_ref(),
            None,
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: current_runtime_control_state before runtime_control_intent_from_command has_active_command={}",
                active_command.is_some()
            ),
        );
        let control_intent = active_command
            .clone()
            .map(runtime_control_intent_from_command);
        trace_runtime_control_intent(
            frame_index,
            "session: current_runtime_control_state after runtime_control_intent_from_command",
            control_intent.as_ref(),
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: current_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ControlIntentOnly,
            &suggestion,
            None,
            active_command.as_ref(),
            control_intent.as_ref(),
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: current_runtime_control_state before runtime_control_dispatch_from_intent has_control_intent={}",
                control_intent.is_some()
            ),
        );
        let control_dispatch = control_intent
            .clone()
            .map(|intent| runtime_control_dispatch_from_intent(intent, frame_index));
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ControlDispatchComputedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after control_dispatch computation",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                None,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        trace_runtime_control_dispatch(
            frame_index,
            "session: current_runtime_control_state after runtime_control_dispatch_from_intent",
            control_dispatch.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ControlDispatchTracedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after control_dispatch trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                None,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: current_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ControlDispatchOnly,
            &suggestion,
            None,
            active_command.as_ref(),
            control_intent.as_ref(),
            control_dispatch.as_ref(),
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: current_runtime_control_state before runtime_input_recipe_from_dispatch has_control_dispatch={}",
                control_dispatch.is_some()
            ),
        );
        let input_recipe = control_dispatch
            .clone()
            .map(runtime_input_recipe_from_dispatch);
        trace_runtime_input_recipe(
            frame_index,
            "session: current_runtime_control_state after runtime_input_recipe_from_dispatch",
            input_recipe.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::InputRecipeOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after input_recipe trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: current_runtime_control_state before runtime_resolved_input_plan_from_recipe has_input_recipe={}",
                input_recipe.is_some()
            ),
        );
        let resolved_input_plan = input_recipe
            .clone()
            .map(|recipe| runtime_resolved_input_plan_from_recipe(recipe, facing));
        trace_runtime_resolved_input_plan(
            frame_index,
            "session: current_runtime_control_state after runtime_resolved_input_plan_from_recipe",
            resolved_input_plan.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ResolvedInputPlanOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after resolved_input_plan trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
            format!(
                "session: current_runtime_control_state before frame_input_override resolution has_resolved_input_plan={}",
                resolved_input_plan.is_some()
            )
        });
        let frame_input_override_phase_present = active_command.is_some();
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhasePresenceOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
                format!(
                    "session: current_runtime_control_state diagnostic return after frame_input_override phase presence phase_present={frame_input_override_phase_present}",
                )
            });
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        let frame_input_override_phase = active_command.as_ref().map(|command| {
            if runtime_command_token_matches_command(self.dispatched_runtime_command.as_ref(), command) {
                RuntimeFrameInputPhase::Sustain
            } else {
                RuntimeFrameInputPhase::Activation
            }
        });
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhaseOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
                format!(
                    "session: current_runtime_control_state diagnostic return after frame_input_override phase resolution phase_present={}",
                    frame_input_override_phase.is_some()
                )
            });
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(target_arch = "aarch64")]
        {
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        let frame_input_override = resolved_input_plan
            .as_ref()
            .zip(frame_input_override_phase)
            .map(|(plan, phase)| runtime_frame_input_override_from_resolved_plan_ref(plan, phase));
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideComputedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after frame_input_override computation",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        trace_runtime_frame_input_override(
            frame_index,
            "session: current_runtime_control_state after frame_input_override resolution",
            frame_input_override.as_ref(),
        );
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideTracedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after frame_input_override trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: current_runtime_control_state diagnostic return after frame_input_override trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                None,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: current_runtime_control_state return",
                &state,
            );
            state
        }
    }

    pub fn claim_runtime_control_intent(
        &mut self,
        frame_index: u64,
    ) -> Option<RuntimeControlIntent> {
        self.claim_runtime_action_command(frame_index)
            .map(runtime_control_intent_from_command)
    }

    pub fn claim_runtime_control_dispatch(
        &mut self,
        frame_index: u64,
    ) -> Option<RuntimeControlDispatch> {
        self.claim_runtime_control_intent(frame_index)
            .map(|intent| runtime_control_dispatch_from_intent(intent, frame_index))
    }

    pub fn claim_runtime_input_recipe(
        &mut self,
        frame_index: u64,
    ) -> Option<RuntimeInputRecipe> {
        self.claim_runtime_control_dispatch(frame_index)
            .map(runtime_input_recipe_from_dispatch)
    }

    pub fn claim_runtime_resolved_input_plan(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Option<RuntimeResolvedInputPlan> {
        self.claim_runtime_input_recipe(frame_index)
            .map(|recipe| runtime_resolved_input_plan_from_recipe(recipe, facing))
    }

    pub fn claim_runtime_frame_input_override(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Option<RuntimeFrameInputOverride> {
        let claimed_command = self.claim_runtime_action_command(frame_index);
        let active_command = self.current_runtime_action_command(frame_index)?;
        let plan = self.current_runtime_resolved_input_plan(frame_index, facing)?;
        let phase = if claimed_command.is_some() {
            RuntimeFrameInputPhase::Activation
        } else if runtime_command_token_matches_command(
            self.dispatched_runtime_command.as_ref(),
            &active_command,
        ) {
            RuntimeFrameInputPhase::Sustain
        } else {
            RuntimeFrameInputPhase::Activation
        };

        Some(runtime_frame_input_override_from_resolved_plan(plan, phase))
    }

    pub fn claim_runtime_applied_input_sample(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> Option<RuntimeAppliedInputSample> {
        self.claim_runtime_frame_input_override(frame_index, facing)
            .map(|frame_input_override| {
                apply_runtime_frame_input_override(base_input, frame_input_override)
            })
    }

    pub fn claim_runtime_applied_control_state(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> Option<RuntimeAppliedControlState> {
        let control_state = self.claim_runtime_control_state(frame_index, facing);
        let applied_input_sample = self
            .runtime_frame_input_override_from_control_state(&control_state)
            .map(|frame_input_override| {
                apply_runtime_frame_input_override(base_input, frame_input_override)
            })?;

        Some(runtime_applied_control_state_from_parts(
            control_state,
            applied_input_sample,
        ))
    }

    pub fn claim_runtime_hook_input_decision(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputDecision {
        let applied_control_state =
            self.claim_runtime_applied_control_state(frame_index, facing, base_input.clone());
        runtime_hook_input_decision_from_parts(frame_index, facing, base_input, applied_control_state)
    }

    pub fn claim_runtime_hook_input_override_packet(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputOverridePacket {
        runtime_hook_input_override_packet_from_decision(
            self.claim_runtime_hook_input_decision(frame_index, facing, base_input),
        )
    }

    pub fn claim_runtime_hook_input_field_patch(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookInputFieldPatch {
        runtime_hook_input_field_patch_from_override_packet(
            self.claim_runtime_hook_input_override_packet(frame_index, facing, base_input),
        )
    }

    pub fn claim_runtime_hook_frame_output(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: InputSample,
    ) -> RuntimeHookFrameOutput {
        let hook_input_decision =
            self.claim_runtime_hook_input_decision(frame_index, facing, base_input);
        let control_state = hook_input_decision
            .applied_control_state
            .as_ref()
            .map(|state| state.control_state.clone());

        runtime_hook_frame_output_from_parts(control_state, hook_input_decision)
    }

    pub fn apply_claim_runtime_hook_frame_output<T>(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> RuntimeAppliedHookFrameOutput
    where
        T: RuntimeHookInputBuffer,
    {
        let base_input = target.snapshot_input();
        let output = self.claim_runtime_hook_frame_output(frame_index, facing, base_input);
        apply_runtime_hook_frame_output_to_target(target, output)
    }

    pub fn claim_runtime_hook_application_state<T>(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> RuntimeHookApplicationState
    where
        T: RuntimeHookInputBuffer,
    {
        let base_input = target.snapshot_input();
        let output = self.claim_runtime_hook_frame_output(frame_index, facing, base_input);
        apply_runtime_hook_frame_output_to_target_with_state(target, output)
    }

    pub fn claim_runtime_control_state(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> RuntimeControlState {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("session: claim_runtime_control_state start facing={facing:?}"),
        );
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: claim_runtime_control_state before runtime_action_suggestion",
        );
        let suggestion = self.runtime_action_suggestion(frame_index);
        trace_runtime_action_suggestion(
            frame_index,
            "session: claim_runtime_control_state after runtime_action_suggestion",
            &suggestion,
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: claim_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::SuggestionOnly,
            &suggestion,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: claim_runtime_control_state before claim_runtime_action_command",
        );
        let claimed_command = self.claim_runtime_action_command(frame_index);
        trace_runtime_action_command(
            frame_index,
            "session: claim_runtime_control_state after claim_runtime_action_command",
            claimed_command.as_ref(),
        );
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: claim_runtime_control_state before current_runtime_action_command",
        );
        let active_command = self.current_runtime_action_command(frame_index);
        trace_runtime_action_command(
            frame_index,
            "session: claim_runtime_control_state after current_runtime_action_command",
            active_command.as_ref(),
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: claim_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ActiveCommandOnly,
            &suggestion,
            claimed_command.as_ref(),
            active_command.as_ref(),
            None,
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: claim_runtime_control_state before runtime_control_intent_from_command has_active_command={}",
                active_command.is_some()
            ),
        );
        let control_intent = active_command
            .clone()
            .map(runtime_control_intent_from_command);
        trace_runtime_control_intent(
            frame_index,
            "session: claim_runtime_control_state after runtime_control_intent_from_command",
            control_intent.as_ref(),
        );
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: claim_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ControlIntentOnly,
            &suggestion,
            claimed_command.as_ref(),
            active_command.as_ref(),
            control_intent.as_ref(),
            None,
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: claim_runtime_control_state before runtime_control_dispatch_from_intent has_control_intent={}",
                control_intent.is_some()
            ),
        );
        let control_dispatch = control_intent
            .clone()
            .map(|intent| runtime_control_dispatch_from_intent(intent, frame_index));
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ControlDispatchComputedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after control_dispatch computation",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                None,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        trace_runtime_control_dispatch(
            frame_index,
            "session: claim_runtime_control_state after runtime_control_dispatch_from_intent",
            control_dispatch.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ControlDispatchTracedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after control_dispatch trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                None,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        if let Some(state) = maybe_return_diagnostic_runtime_control_state(
            frame_index,
            "session: claim_runtime_control_state",
            LiveUpdateActionControlStateDiagnosticStage::ControlDispatchOnly,
            &suggestion,
            claimed_command.as_ref(),
            active_command.as_ref(),
            control_intent.as_ref(),
            control_dispatch.as_ref(),
            None,
            None,
            None,
        ) {
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: claim_runtime_control_state before runtime_input_recipe_from_dispatch has_control_dispatch={}",
                control_dispatch.is_some()
            ),
        );
        let input_recipe = control_dispatch
            .clone()
            .map(runtime_input_recipe_from_dispatch);
        trace_runtime_input_recipe(
            frame_index,
            "session: claim_runtime_control_state after runtime_input_recipe_from_dispatch",
            input_recipe.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::InputRecipeOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after input_recipe trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                None,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "session: claim_runtime_control_state before runtime_resolved_input_plan_from_recipe has_input_recipe={}",
                input_recipe.is_some()
            ),
        );
        let resolved_input_plan = input_recipe
            .clone()
            .map(|recipe| runtime_resolved_input_plan_from_recipe(recipe, facing));
        trace_runtime_resolved_input_plan(
            frame_index,
            "session: claim_runtime_control_state after runtime_resolved_input_plan_from_recipe",
            resolved_input_plan.as_ref(),
        );
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::ResolvedInputPlanOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after resolved_input_plan trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
            format!(
                "session: claim_runtime_control_state before frame_input_override resolution has_resolved_input_plan={}",
                resolved_input_plan.is_some()
            )
        });
        let frame_input_override_phase_present = active_command.is_some();
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhasePresenceOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
                format!(
                    "session: claim_runtime_control_state diagnostic return after frame_input_override phase presence phase_present={frame_input_override_phase_present}",
                )
            });
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        let frame_input_override_phase = active_command.as_ref().map(|command| {
            if claimed_command.is_some() {
                RuntimeFrameInputPhase::Activation
            } else if runtime_command_token_matches_command(
                self.dispatched_runtime_command.as_ref(),
                command,
            ) {
                RuntimeFrameInputPhase::Sustain
            } else {
                RuntimeFrameInputPhase::Activation
            }
        });
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhaseOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace_lazy(frame_index, || {
                format!(
                    "session: claim_runtime_control_state diagnostic return after frame_input_override phase resolution phase_present={}",
                    frame_input_override_phase.is_some()
                )
            });
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(target_arch = "aarch64")]
        {
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                None,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        let frame_input_override = resolved_input_plan
            .as_ref()
            .zip(frame_input_override_phase)
            .map(|(plan, phase)| runtime_frame_input_override_from_resolved_plan_ref(plan, phase));
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideComputedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after frame_input_override computation",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        trace_runtime_frame_input_override(
            frame_index,
            "session: claim_runtime_control_state after frame_input_override resolution",
            frame_input_override.as_ref(),
        );
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideTracedOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after frame_input_override trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE
            == LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideOnly
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "session: claim_runtime_control_state diagnostic return after frame_input_override trace",
            );
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            return state;
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            let state = build_runtime_control_state(
                frame_index,
                suggestion,
                claimed_command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
            );
            trace_runtime_control_state_summary(
                frame_index,
                "session: claim_runtime_control_state return",
                &state,
            );
            state
        }
    }

    pub fn capture_frame(
        &mut self,
        tick: RawFrameTick,
        observed_at: OffsetDateTime,
    ) -> Result<usize, SessionError> {
        let frame_index = tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: before telemetry.capture_frame",
        );
        let updates = self.telemetry.capture_frame(tick, observed_at)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            &format!("session: after telemetry.capture_frame updates={updates}"),
        );
        self.sync_profile();
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: after sync_profile",
        );
        Ok(updates)
    }

    pub fn capture_event(&mut self, tick: RawEventTick) -> Result<bool, SessionError> {
        let learned = self.telemetry.capture_event(tick)?;
        self.sync_profile();
        Ok(learned)
    }

    pub fn select_action(
        &mut self,
        frame_index: u64,
        candidates: &[DecisionCandidate],
    ) -> Result<PolicyDecision, SessionError> {
        let decision = self.policy.select_action(
            frame_index,
            candidates,
            &self.profile_snapshot,
            self.persona.as_ref(),
            self.state_signal_manifest.as_ref(),
            self.matchup_key.as_deref(),
        );
        if !self.skip_decision_telemetry {
            self.record_selected_decision(&decision)?;
        }
        self.last_runtime_decision = Some(decision.clone());
        Ok(decision)
    }

    pub fn shape_action_candidates(
        &self,
        candidates: &[DecisionCandidate],
    ) -> ShapedCandidatePool {
        self.policy.shape_candidates(
            candidates,
            &self.profile_snapshot,
            self.persona.as_ref(),
            self.state_signal_manifest.as_ref(),
            self.matchup_key.as_deref(),
        )
    }

    pub fn build_runtime_candidate_pool(
        &self,
        provided_candidates: &[DecisionCandidate],
    ) -> ShapedCandidatePool {
        match self.runtime_candidate_source_mode {
            RuntimeCandidateSourceMode::ManifestGenerated => {
                self.build_manifest_guided_candidate_pool()
            }
            RuntimeCandidateSourceMode::Auto | RuntimeCandidateSourceMode::ProvidedCandidates => {
                self.shape_action_candidates(provided_candidates)
            }
        }
    }

    pub fn build_manifest_guided_candidate_pool(&self) -> ShapedCandidatePool {
        self.policy.build_manifest_guided_candidate_pool(
            &self.profile_snapshot,
            self.persona.as_ref(),
            self.state_signal_manifest.as_ref(),
            self.matchup_key.as_deref(),
        )
    }

    pub fn select_manifest_guided_action(
        &mut self,
        frame_index: u64,
    ) -> Result<PolicyDecision, SessionError> {
        let decision = self.policy.select_manifest_guided_action(
            frame_index,
            &self.profile_snapshot,
            self.persona.as_ref(),
            self.state_signal_manifest.as_ref(),
            self.matchup_key.as_deref(),
        );
        if !self.skip_decision_telemetry {
            self.record_selected_decision(&decision)?;
        }
        self.last_runtime_decision = Some(decision.clone());
        Ok(decision)
    }

    pub fn select_runtime_action(
        &mut self,
        frame_index: u64,
        provided_candidates: &[DecisionCandidate],
    ) -> Result<PolicyDecision, SessionError> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: before select_runtime_action",
        );
        let decision = match self.runtime_candidate_source_mode {
            RuntimeCandidateSourceMode::ManifestGenerated => {
                self.select_manifest_guided_action(frame_index)
            }
            RuntimeCandidateSourceMode::Auto | RuntimeCandidateSourceMode::ProvidedCandidates => {
                self.select_action(frame_index, provided_candidates)
            }
        }?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "session: after select_runtime_action",
        );
        Ok(decision)
    }

    pub fn finalize(self) -> Result<MatchRuntimeSummary, SessionError> {
        Ok(self.telemetry.finalize()?)
    }

    fn sync_profile(&mut self) {
        self.profile_snapshot = self.telemetry.profile().clone();
    }

    fn record_selected_decision(&mut self, decision: &PolicyDecision) -> Result<(), SessionError> {
        let Some((scheduled_frame, ai_decision)) =
            ai_decision_from_policy(decision, self.state_signal_manifest.as_ref())
        else {
            return Ok(());
        };

        let _logged = self.telemetry.capture_event(RawEventTick {
            frame_index: scheduled_frame,
            observed_at: observed_at_for_frame(self.telemetry.metadata(), scheduled_frame),
            subject: CombatantId::AdaptiveAi,
            event: RawSemanticEvent::Decision(ai_decision),
        })?;

        Ok(())
    }
}

fn load_active_persona(config: &PluginConfig) -> Result<Option<PersonaProfile>, PersonaStoreError> {
    let Some(persona_name) = config.active_persona.as_deref() else {
        return Ok(None);
    };

    let store = JsonPersonaStore::new(config.personas_root());
    store.load(persona_name)
}

fn load_active_state_signal_manifest(
    config: &PluginConfig,
) -> Result<Option<StateSignalManifest>, StateSignalStoreError> {
    let Some(manifest_name) = config.active_state_signal_manifest.as_deref() else {
        return Ok(None);
    };

    let store = JsonStateSignalStore::new(config.state_signals_root());
    store.load(manifest_name)
}

fn load_prepared_profiles(
    config: &PluginConfig,
) -> Result<BTreeMap<String, OpponentProfile>, ProfileStoreError> {
    Ok(JsonProfileStore::new(config.profiles_root())
        .load_all()?
        .into_iter()
        .map(|profile| (profile.opponent_key.clone(), profile))
        .collect())
}

fn runtime_options_for_session(config: &PluginConfig) -> RuntimeOptions {
    #[cfg(target_arch = "aarch64")]
    {
        // Keep the live hook path off the filesystem until finalize on Switch.
        let _ = config;
        RuntimeOptions::new(false, true)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        RuntimeOptions::new(config.write_frame_telemetry, false)
    }
}

fn seed_from_metadata(metadata: &MatchMetadata) -> u64 {
    let mut seed = metadata.started_at.unix_timestamp_nanos() as u64;

    for byte in metadata.match_id.as_bytes() {
        seed = seed.rotate_left(5) ^ u64::from(*byte);
    }

    for byte in metadata.opponent_key.as_bytes() {
        seed = seed.rotate_left(7) ^ u64::from(*byte);
    }

    seed
}

fn trace_runtime_action_suggestion(
    frame_index: u64,
    label: &str,
    suggestion: &RuntimeActionSuggestion,
) {
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "{label} state={:?} action={} available={} committed={} confidence={}",
            suggestion.state,
            suggestion.action_id.as_deref().unwrap_or("<none>"),
            suggestion
                .available_at_frame
                .map(|value| value.to_string())
                .unwrap_or_else(|| "<none>".to_string()),
            suggestion
                .committed_until_frame
                .map(|value| value.to_string())
                .unwrap_or_else(|| "<none>".to_string()),
            suggestion
                .confidence
                .map(|value| format!("{value:.3}"))
                .unwrap_or_else(|| "<none>".to_string()),
        ),
    );
}

fn trace_runtime_action_command(
    frame_index: u64,
    label: &str,
    command: Option<&RuntimeActionCommand>,
) {
    match command {
        Some(command) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} action={} available={} committed={} confidence={:.3}",
                command.action_id,
                command.available_at_frame,
                command.committed_until_frame,
                command.confidence,
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn trace_runtime_control_intent(
    frame_index: u64,
    label: &str,
    intent: Option<&RuntimeControlIntent>,
) {
    match intent {
        Some(intent) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} action={} primitive={:?} movement={:?} notes={}",
                intent.command.action_id,
                intent.primitive,
                intent.movement,
                intent.notes.len(),
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn trace_runtime_control_dispatch(
    frame_index: u64,
    label: &str,
    dispatch: Option<&RuntimeControlDispatch>,
) {
    match dispatch {
        Some(dispatch) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} action={} primitive={:?} remaining_active_frames={} notes={}",
                dispatch.action_id,
                dispatch.primitive,
                dispatch.remaining_active_frames,
                dispatch.notes.len(),
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn trace_runtime_input_recipe(
    frame_index: u64,
    label: &str,
    recipe: Option<&RuntimeInputRecipe>,
) {
    match recipe {
        Some(recipe) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} stick_mode={:?} c_stick_mode={:?} held_buttons={} pressed_buttons={}",
                recipe.stick_mode,
                recipe.c_stick_mode,
                recipe.held_buttons.len(),
                recipe.pressed_buttons.len(),
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn trace_runtime_resolved_input_plan(
    frame_index: u64,
    label: &str,
    plan: Option<&RuntimeResolvedInputPlan>,
) {
    match plan {
        Some(plan) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} facing={:?} left_stick=({:.2},{:.2}) c_stick_present={} held_buttons={} pressed_buttons={}",
                plan.facing,
                plan.input.left_stick.x,
                plan.input.left_stick.y,
                plan.input.c_stick.is_some(),
                plan.input.held_buttons.len(),
                plan.input.pressed_buttons.len(),
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn trace_runtime_frame_input_override(
    frame_index: u64,
    label: &str,
    frame_input_override: Option<&RuntimeFrameInputOverride>,
) {
    match frame_input_override {
        Some(frame_input_override) => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "{label} action={} phase={:?} held_buttons={} pressed_buttons={}",
                frame_input_override.action_id,
                frame_input_override.phase,
                frame_input_override.input.held_buttons.len(),
                frame_input_override.input.pressed_buttons.len(),
            ),
        ),
        None => crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!("{label} none"),
        ),
    }
}

fn live_update_action_control_state_diagnostic_stage_label(
    stage: LiveUpdateActionControlStateDiagnosticStage,
) -> &'static str {
    match stage {
        LiveUpdateActionControlStateDiagnosticStage::SuggestionOnly => "suggestion_only",
        LiveUpdateActionControlStateDiagnosticStage::ActiveCommandOnly => "active_command_only",
        LiveUpdateActionControlStateDiagnosticStage::ControlIntentOnly => "control_intent_only",
        LiveUpdateActionControlStateDiagnosticStage::ControlDispatchComputedOnly => {
            "control_dispatch_computed_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::ControlDispatchTracedOnly => {
            "control_dispatch_traced_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::ControlDispatchOnly => "control_dispatch_only",
        LiveUpdateActionControlStateDiagnosticStage::InputRecipeOnly => "input_recipe_only",
        LiveUpdateActionControlStateDiagnosticStage::ResolvedInputPlanOnly => {
            "resolved_input_plan_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhasePresenceOnly => {
            "frame_input_override_phase_presence_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::FrameInputOverridePhaseOnly => {
            "frame_input_override_phase_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideComputedOnly => {
            "frame_input_override_computed_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideTracedOnly => {
            "frame_input_override_traced_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::FrameInputOverrideOnly => {
            "frame_input_override_only"
        }
        LiveUpdateActionControlStateDiagnosticStage::Full => "full",
    }
}

fn build_runtime_control_state(
    frame_index: u64,
    suggestion: RuntimeActionSuggestion,
    claimed_command: Option<RuntimeActionCommand>,
    active_command: Option<RuntimeActionCommand>,
    control_intent: Option<RuntimeControlIntent>,
    control_dispatch: Option<RuntimeControlDispatch>,
    input_recipe: Option<RuntimeInputRecipe>,
    resolved_input_plan: Option<RuntimeResolvedInputPlan>,
    frame_input_override: Option<RuntimeFrameInputOverride>,
) -> RuntimeControlState {
    RuntimeControlState {
        queried_frame: frame_index,
        suggestion,
        claimed_command,
        active_command,
        control_intent,
        control_dispatch,
        input_recipe,
        resolved_input_plan,
        frame_input_override,
    }
}

fn runtime_command_token_matches_command(
    token: Option<&RuntimeActionCommandToken>,
    command: &RuntimeActionCommand,
) -> bool {
    token.is_some_and(|token| {
        token.available_at_frame == command.available_at_frame
            && token.committed_until_frame == command.committed_until_frame
    })
}

fn maybe_return_diagnostic_runtime_control_state(
    frame_index: u64,
    label: &str,
    completed_stage: LiveUpdateActionControlStateDiagnosticStage,
    suggestion: &RuntimeActionSuggestion,
    claimed_command: Option<&RuntimeActionCommand>,
    active_command: Option<&RuntimeActionCommand>,
    control_intent: Option<&RuntimeControlIntent>,
    control_dispatch: Option<&RuntimeControlDispatch>,
    input_recipe: Option<&RuntimeInputRecipe>,
    resolved_input_plan: Option<&RuntimeResolvedInputPlan>,
    frame_input_override: Option<&RuntimeFrameInputOverride>,
) -> Option<RuntimeControlState> {
    if LIVE_UPDATE_ACTION_DIAGNOSTIC_CONTROL_STATE_STAGE != completed_stage {
        return None;
    }

    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "{label} diagnostic return stage={}",
            live_update_action_control_state_diagnostic_stage_label(completed_stage)
        ),
    );
    let state = build_runtime_control_state(
        frame_index,
        suggestion.clone(),
        claimed_command.cloned(),
        active_command.cloned(),
        control_intent.cloned(),
        control_dispatch.cloned(),
        input_recipe.cloned(),
        resolved_input_plan.cloned(),
        frame_input_override.cloned(),
    );
    let return_label = format!("{label} return");
    trace_runtime_control_state_summary(frame_index, &return_label, &state);
    Some(state)
}

fn trace_runtime_control_state_summary(
    frame_index: u64,
    label: &str,
    control_state: &RuntimeControlState,
) {
    crate::skyline_stub::append_live_update_action_frame_trace(
        frame_index,
        format!(
            "{label} claimed_command={} active_command={} control_intent={} control_dispatch={} input_recipe={} resolved_input_plan={} frame_input_override={}",
            control_state.claimed_command.is_some(),
            control_state.active_command.is_some(),
            control_state.control_intent.is_some(),
            control_state.control_dispatch.is_some(),
            control_state.input_recipe.is_some(),
            control_state.resolved_input_plan.is_some(),
            control_state.frame_input_override.is_some(),
        ),
    );
}

fn ai_decision_from_policy(
    decision: &PolicyDecision,
    state_signal_manifest: Option<&StateSignalManifest>,
) -> Option<(u64, AiDecision)> {
    let evaluation = decision.evaluation.as_ref()?;
    let SchedulingOutcome::Scheduled(scheduled) = &decision.scheduling else {
        return None;
    };

    let mut tags = vec!["policy_selected".to_string()];
    tags.extend(
        evaluation
            .matched_biases
            .iter()
            .map(|bias| format!("bias:{}", action_bias_tag(bias.kind))),
    );

    if evaluation.persona_bonus.abs() > f32::EPSILON {
        tags.push("persona_aligned".to_string());
    }

    if evaluation.state_signal_bonus.abs() > f32::EPSILON
        || evaluation.state_signal_penalty.abs() > f32::EPSILON
    {
        tags.push("state_signal_assisted".to_string());
        if let Some(manifest) = state_signal_manifest {
            tags.push(format!("state_manifest:{}", manifest.manifest_name));
        }
        if let Some(profile) = &evaluation.state_signal_profile {
            tags.push(format!(
                "state_signal_profile:{}",
                state_signal_profile_tag(profile)
            ));
        }
        tags.push(format!(
            "state_signal_gate:{}",
            state_signal_gate_tag(&evaluation.state_signal_gate)
        ));
        if evaluation.state_signal_archetype_match {
            tags.push("state_signal_archetype_match:preferred".to_string());
        }
        for archetype in evaluation.state_signal_archetypes.iter().take(2) {
            tags.push(format!(
                "state_signal_archetype:{}",
                sanitize_state_signal_tag(archetype)
            ));
        }
        for role in unique_state_signal_roles(evaluation).into_iter().take(2) {
            tags.push(format!("state_signal_role:{}", sanitize_state_signal_tag(&role)));
        }
        for decision in unique_state_signal_decisions(evaluation).into_iter().take(2) {
            tags.push(format!(
                "state_signal_decision:{}",
                sanitize_state_signal_tag(&decision)
            ));
        }
        if let Some(guidance) = &decision.state_signal_guidance {
            if let Some(candidate_pool) = &guidance.candidate_pool {
                tags.push(format!(
                    "state_signal_pool:{}",
                    sanitize_state_signal_tag(&candidate_pool.mode)
                ));
                tags.push(format!(
                    "state_signal_pool_source:{}",
                    sanitize_state_signal_tag(&candidate_pool.source)
                ));
                if !candidate_pool.pruned_candidates.is_empty() {
                    tags.push("state_signal_pool:pruned".to_string());
                }
            }
        }
    }

    Some((
        scheduled.available_at_frame,
        AiDecision {
            action_id: scheduled.action_id.clone(),
            confidence: scheduled.confidence,
            commitment_frames: scheduled
                .committed_until_frame
                .saturating_sub(scheduled.available_at_frame)
                .try_into()
                .unwrap_or(u16::MAX),
            tags,
        },
    ))
}

fn state_signal_profile_tag(profile: &StateSignalProfile) -> &'static str {
    match profile {
        StateSignalProfile::ReactiveCounterplay => "reactive_counterplay",
        StateSignalProfile::MixedGameplay => "mixed_gameplay",
        StateSignalProfile::WatchLivePressure => "watch_live_pressure",
    }
}

fn state_signal_gate_tag(gate: &StateSignalGate) -> &'static str {
    match gate {
        StateSignalGate::Pass => "pass",
        StateSignalGate::SoftPenalty => "soft_penalty",
        StateSignalGate::Rejected => "rejected",
    }
}

fn action_bias_tag(kind: ActionBiasKind) -> &'static str {
    match kind {
        ActionBiasKind::AntiAirCoverage => "anti_air_coverage",
        ActionBiasKind::TomahawkGrab => "tomahawk_grab",
        ActionBiasKind::AirdodgeTrap => "airdodge_trap",
        ActionBiasKind::RollInCatch => "roll_in_catch",
        ActionBiasKind::RollOutChase => "roll_out_chase",
        ActionBiasKind::LedgeNeutralGetupCoverage => "ledge_neutral_getup_coverage",
        ActionBiasKind::LedgeJumpCoverage => "ledge_jump_coverage",
        ActionBiasKind::LedgeAttackBait => "ledge_attack_bait",
    }
}

fn unique_state_signal_roles(
    evaluation: &adaptive_core::policy::CandidateEvaluation,
) -> Vec<String> {
    let mut roles = Vec::new();
    for contribution in &evaluation.state_signal_contributions {
        if !roles.iter().any(|role| role == &contribution.role) {
            roles.push(contribution.role.clone());
        }
    }
    roles
}

fn unique_state_signal_decisions(
    evaluation: &adaptive_core::policy::CandidateEvaluation,
) -> Vec<String> {
    let mut decisions = Vec::new();
    for contribution in &evaluation.state_signal_contributions {
        if !decisions
            .iter()
            .any(|decision| decision == &contribution.decision)
        {
            decisions.push(contribution.decision.clone());
        }
    }
    decisions
}

fn sanitize_state_signal_tag(value: &str) -> String {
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
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

fn observed_at_for_frame(metadata: &MatchMetadata, frame_index: u64) -> OffsetDateTime {
    let millis = frame_index.saturating_mul(1000) / 60;
    let millis = i64::try_from(millis).unwrap_or(i64::MAX);
    metadata.started_at + Duration::milliseconds(millis)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use adaptive_core::{
        adaptation::ActionBiasKind,
        persona::{JsonPersonaStore, PersonaProfile},
        policy::{DecisionCandidate, PersonaAffinity},
        profile::{DecayConfig, ProfileStore},
        realism::CueComplexity,
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{CombatantId, FacingDirection, Situation, StageRegion},
    };
    use time::macros::datetime;

    use super::*;
    use crate::RawFighterState;

    #[test]
    fn adaptive_session_loads_active_persona_and_uses_it_for_policy() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config = PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: adaptive_core::identity::ProfileKeyMode::TagAndCharacter,
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        };
        let persona_store = JsonPersonaStore::new(config.personas_root());
        persona_store
            .save(&PersonaProfile {
                persona_version: 1,
                persona_name: "aggressive_falcon".to_string(),
                updated_at: datetime!(2026-03-06 00:00 UTC),
                source_match_id: "match-001".to_string(),
                source_opponent_key: "player1_default".to_string(),
                aggression: 0.95,
                groundedness: 0.5,
                burstiness: 0.9,
                defensive_patience: 0.1,
                offstage_risk: 0.5,
                ledge_trap_focus: 0.3,
                movement_tempo: 0.8,
                confidence: 0.95,
            })
            .expect("save persona");
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session =
            AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let first_updates = session
            .capture_frame(
                crate::RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
                datetime!(2026-03-06 00:00:00.016 UTC),
            )
            .expect("capture frame");
        let decision = session.select_action(
            120,
            &[
                DecisionCandidate {
                    action_id: "hold_shield".to_string(),
                    base_priority: 0.62,
                    cue_complexity: CueComplexity::Ambiguous,
                    desired_commitment_frames: 16,
                    spacing_precision: 0.9,
                    bias_affinities: vec![],
                    persona_affinities: vec![PersonaAffinity {
                        trait_kind: adaptive_core::persona::PersonaTraitKind::DefensivePatience,
                        alignment: 1.0,
                    }],
                },
                DecisionCandidate {
                    action_id: "dash_grab".to_string(),
                    base_priority: 0.58,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 12,
                    spacing_precision: 0.6,
                    bias_affinities: vec![ActionBiasKind::AntiAirCoverage],
                    persona_affinities: vec![
                        PersonaAffinity {
                            trait_kind: adaptive_core::persona::PersonaTraitKind::Aggression,
                            alignment: 1.0,
                        },
                        PersonaAffinity {
                            trait_kind: adaptive_core::persona::PersonaTraitKind::Burstiness,
                            alignment: 1.0,
                        },
                    ],
                },
            ],
        )
        .expect("select action");

        assert_eq!(first_updates, 0);
        assert_eq!(session.persona().map(|persona| persona.persona_name.as_str()), Some("aggressive_falcon"));
        assert_eq!(decision.chosen_action_id.as_deref(), Some("dash_grab"));

        let summary = session.finalize().expect("finalize");
        let capture = fs::read_to_string(summary.capture_path).expect("capture");

        assert!(capture.contains("\"event_kind\":\"decision\""));
        assert!(capture.contains("\"dash_grab\""));
        assert!(capture.contains("\"persona_aligned\""));
    }

    #[test]
    fn prepared_session_assets_allow_start_without_runtime_asset_files() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config = PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: adaptive_core::identity::ProfileKeyMode::TagAndCharacter,
            active_persona: Some("aggressive_falcon".to_string()),
            active_state_signal_manifest: Some("match_live_v1".to_string()),
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        };
        JsonPersonaStore::new(config.personas_root())
            .save(&PersonaProfile {
                persona_version: 1,
                persona_name: "aggressive_falcon".to_string(),
                updated_at: datetime!(2026-03-06 00:00 UTC),
                source_match_id: "match-001".to_string(),
                source_opponent_key: "player1_default".to_string(),
                aggression: 0.95,
                groundedness: 0.5,
                burstiness: 0.9,
                defensive_patience: 0.1,
                offstage_risk: 0.5,
                ledge_trap_focus: 0.3,
                movement_tempo: 0.8,
                confidence: 0.95,
            })
            .expect("save persona");
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&StateSignalManifest {
                manifest_version: StateSignalManifest::VERSION,
                manifest_name: "match_live_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
                baseline_label: "menu_idle".to_string(),
                training_label: "training_idle".to_string(),
                match_label: "match_live".to_string(),
                next_action: "integrate".to_string(),
                next_action_rationale: "ready".to_string(),
                integration_ready_regions: vec![StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "ready".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(18),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(8),
                        live_total_differing_byte_count: Some(18),
                    }],
                }],
                live_watch_regions: Vec::new(),
            })
            .expect("save manifest");
        let mut cached_profile =
            OpponentProfile::new("player1_default", datetime!(2026-03-05 00:00 UTC));
        cached_profile.observe_global(
            adaptive_core::habits::HabitKind::NeutralJumpRate,
            true,
            datetime!(2026-03-06 00:00 UTC),
            DecayConfig::default(),
        );
        JsonProfileStore::new(config.profiles_root())
            .save(&cached_profile)
            .expect("save profile");

        let prepared_assets =
            PreparedSessionAssets::from_config(&config).expect("prepare session assets");
        assert!(prepared_assets.persona().is_some());
        assert!(prepared_assets.state_signal_manifest().is_some());
        assert!(prepared_assets.profile_for_key("player1_default").is_some());

        fs::remove_dir_all(config.personas_root()).expect("remove personas root");
        fs::remove_dir_all(config.state_signals_root()).expect("remove state signals root");
        fs::remove_dir_all(config.profiles_root()).expect("remove profiles root");

        let metadata = MatchMetadata {
            session_id: "session-assets".to_string(),
            match_id: "match-assets".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let session = AdaptiveSession::start_with_preloaded_assets(
            temp.path(),
            metadata,
            &config,
            Some(&prepared_assets),
        )
        .expect("start with prepared assets");

        assert_eq!(
            session.persona().map(|persona| persona.persona_name.as_str()),
            Some("aggressive_falcon")
        );
        assert_eq!(
            session
                .state_signal_manifest()
                .map(|manifest| manifest.manifest_name.as_str()),
            Some("match_live_v1")
        );
        assert!(
            session
                .profile()
                .global_trait(adaptive_core::habits::HabitKind::NeutralJumpRate)
                .is_some()
        );
    }

    #[test]
    fn adaptive_session_loads_active_state_signal_manifest_and_tags_assisted_decisions() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config = PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: adaptive_core::identity::ProfileKeyMode::TagAndCharacter,
            active_persona: None,
            active_state_signal_manifest: Some("match_vs_training_runtime_v1".to_string()),
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        };
        let manifest_store = JsonStateSignalStore::new(config.state_signals_root());
        manifest_store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "ready".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(18),
                    top_offsets: vec![
                        StateSignalOffset {
                            offset: 0x20,
                            offset_hex: "0x20".to_string(),
                            address: 0x1020,
                            address_hex: "0x1020".to_string(),
                            classifications: vec!["live_counter".to_string()],
                            model_score: 0.95,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(8),
                            live_total_differing_byte_count: Some(18),
                        },
                        StateSignalOffset {
                            offset: 0x24,
                            offset_hex: "0x24".to_string(),
                            address: 0x1024,
                            address_hex: "0x1024".to_string(),
                            classifications: vec!["transition_anchor".to_string()],
                            model_score: 0.88,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(6),
                            live_total_differing_byte_count: Some(12),
                        },
                    ],
                }],
                live_watch_regions: vec![StateSignalRegion {
                    role: "watch_live".to_string(),
                    base_address: 0x3000,
                    base_address_hex: "0x3000".to_string(),
                    end_address: 0x3800,
                    end_address_hex: "0x3800".to_string(),
                    signatures: vec!["sig_watch".to_string()],
                    selection_reason: "watch".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.76,
                    decision: "watch_live".to_string(),
                    reason: "keep watching".to_string(),
                    live_changed_transition_count: Some(3),
                    live_total_differing_byte_count: Some(9),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x08,
                        offset_hex: "0x08".to_string(),
                        address: 0x3008,
                        address_hex: "0x3008".to_string(),
                        classifications: vec!["watch_live".to_string()],
                        model_score: 0.76,
                        decision: "watch_live".to_string(),
                        live_changed_transition_count: Some(3),
                        live_total_differing_byte_count: Some(9),
                    }],
                }],
            })
            .expect("save state signal manifest");
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session =
            AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        session
            .capture_frame(
                crate::RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
                datetime!(2026-03-06 00:00:00.016 UTC),
            )
            .expect("capture frame");
        let decision = session
            .select_action(
                160,
                &[
                    DecisionCandidate {
                        action_id: "frame_trap_jab".to_string(),
                        base_priority: 0.61,
                        cue_complexity: CueComplexity::SingleCue,
                        desired_commitment_frames: 10,
                        spacing_precision: 0.95,
                        bias_affinities: vec![],
                        persona_affinities: vec![],
                    },
                    DecisionCandidate {
                        action_id: "dash_back_read".to_string(),
                        base_priority: 0.64,
                        cue_complexity: CueComplexity::BranchHeavy,
                        desired_commitment_frames: 22,
                        spacing_precision: 0.45,
                        bias_affinities: vec![],
                        persona_affinities: vec![],
                    },
                ],
            )
            .expect("select action");

        assert_eq!(
            session
                .state_signal_manifest()
                .map(|manifest| manifest.manifest_name.as_str()),
            Some("match_vs_training_runtime_v1")
        );
        assert_eq!(decision.chosen_action_id.as_deref(), Some("frame_trap_jab"));
        assert!(decision
            .evaluation
            .as_ref()
            .is_some_and(|evaluation| evaluation.state_signal_bonus > 0.0));

        let summary = session.finalize().expect("finalize");
        let capture = fs::read_to_string(summary.capture_path).expect("capture");

        assert!(capture.contains("\"state_signal_assisted\""));
        assert!(capture.contains("\"state_manifest:match_vs_training_runtime_v1\""));
        assert!(capture.contains("\"state_signal_profile:watch_live_pressure\""));
        assert!(capture.contains("\"state_signal_gate:pass\""));
        assert!(capture.contains("\"state_signal_pool:all_candidates\""));
        assert!(capture.contains("\"state_signal_pool_source:provided_candidates\""));
        assert!(capture.contains("\"state_signal_role:match_bias\""));
        assert!(capture.contains("\"state_signal_decision:integrate_now\""));
    }

    #[test]
    fn session_can_expose_manifest_shaped_candidate_pool() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
                baseline_label: "menu_idle_smoke".to_string(),
                training_label: "training_idle".to_string(),
                match_label: "match_live".to_string(),
                next_action: "begin_runtime_integration".to_string(),
                next_action_rationale: "ready".to_string(),
                integration_ready_regions: vec![
                    StateSignalRegion {
                        role: "match_bias".to_string(),
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        signatures: vec!["sig_a".to_string()],
                        selection_reason: "stable".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        reason: "strong live counter".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                        top_offsets: vec![
                            StateSignalOffset {
                                offset: 0x20,
                                offset_hex: "0x20".to_string(),
                                address: 0x1020,
                                address_hex: "0x1020".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.95,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(14),
                                live_total_differing_byte_count: Some(48),
                            },
                            StateSignalOffset {
                                offset: 0x24,
                                offset_hex: "0x24".to_string(),
                                address: 0x1024,
                                address_hex: "0x1024".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.92,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(12),
                                live_total_differing_byte_count: Some(40),
                            },
                            StateSignalOffset {
                                offset: 0x28,
                                offset_hex: "0x28".to_string(),
                                address: 0x1028,
                                address_hex: "0x1028".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.9,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(10),
                                live_total_differing_byte_count: Some(36),
                            },
                            StateSignalOffset {
                                offset: 0x2C,
                                offset_hex: "0x2C".to_string(),
                                address: 0x102C,
                                address_hex: "0x102C".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.88,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(8),
                                live_total_differing_byte_count: Some(32),
                            },
                        ],
                    },
                    StateSignalRegion {
                        role: "match_bias".to_string(),
                        base_address: 0x3000,
                        base_address_hex: "0x3000".to_string(),
                        end_address: 0x4200,
                        end_address_hex: "0x4200".to_string(),
                        signatures: vec!["sig_b".to_string()],
                        selection_reason: "stable".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.87,
                        decision: "integrate_now".to_string(),
                        reason: "strong live counter".to_string(),
                        live_changed_transition_count: Some(12),
                        live_total_differing_byte_count: Some(40),
                        top_offsets: vec![
                            StateSignalOffset {
                                offset: 0x10,
                                offset_hex: "0x10".to_string(),
                                address: 0x3010,
                                address_hex: "0x3010".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.87,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(12),
                                live_total_differing_byte_count: Some(40),
                            },
                            StateSignalOffset {
                                offset: 0x14,
                                offset_hex: "0x14".to_string(),
                                address: 0x3014,
                                address_hex: "0x3014".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.85,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(10),
                                live_total_differing_byte_count: Some(36),
                            },
                            StateSignalOffset {
                                offset: 0x18,
                                offset_hex: "0x18".to_string(),
                                address: 0x3018,
                                address_hex: "0x3018".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.83,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(8),
                                live_total_differing_byte_count: Some(32),
                            },
                            StateSignalOffset {
                                offset: 0x1C,
                                offset_hex: "0x1C".to_string(),
                                address: 0x301C,
                                address_hex: "0x301C".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.81,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(6),
                                live_total_differing_byte_count: Some(28),
                            },
                        ],
                    },
                ],
                live_watch_regions: vec![StateSignalRegion {
                    role: "watch_live".to_string(),
                    base_address: 0x5000,
                    base_address_hex: "0x5000".to_string(),
                    end_address: 0x5800,
                    end_address_hex: "0x5800".to_string(),
                    signatures: vec!["sig_watch".to_string()],
                    selection_reason: "watch".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.74,
                    decision: "watch_live".to_string(),
                    reason: "keep watching".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(32),
                    top_offsets: vec![
                        StateSignalOffset {
                            offset: 0x08,
                            offset_hex: "0x08".to_string(),
                            address: 0x5008,
                            address_hex: "0x5008".to_string(),
                            classifications: vec!["watch_live".to_string()],
                            model_score: 0.74,
                            decision: "watch_live".to_string(),
                            live_changed_transition_count: Some(8),
                            live_total_differing_byte_count: Some(32),
                        },
                        StateSignalOffset {
                            offset: 0x0C,
                            offset_hex: "0x0C".to_string(),
                            address: 0x500C,
                            address_hex: "0x500C".to_string(),
                            classifications: vec!["watch_live".to_string()],
                            model_score: 0.72,
                            decision: "watch_live".to_string(),
                            live_changed_transition_count: Some(6),
                            live_total_differing_byte_count: Some(24),
                        },
                    ],
                }],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let shaped = session.shape_action_candidates(&[
            DecisionCandidate {
                action_id: "hold_stage".to_string(),
                base_priority: 0.9,
                cue_complexity: CueComplexity::Ambiguous,
                desired_commitment_frames: 14,
                spacing_precision: 0.8,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
            DecisionCandidate {
                action_id: "frame_trap_jab".to_string(),
                base_priority: 0.61,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 10,
                spacing_precision: 0.95,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
        ]);

        assert_eq!(shaped.input_candidate_count, 2);
        assert_eq!(shaped.output_candidate_count, 1);
        assert_eq!(shaped.candidates[0].action_id, "frame_trap_jab");
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("provided_candidates")
        );
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.mode.as_str()),
            Some("preferred_archetype_pool")
        );
    }

    #[test]
    fn session_can_build_manifest_guided_candidate_pool() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
                baseline_label: "menu_idle_smoke".to_string(),
                training_label: "training_idle".to_string(),
                match_label: "match_live".to_string(),
                next_action: "begin_runtime_integration".to_string(),
                next_action_rationale: "ready".to_string(),
                integration_ready_regions: vec![
                    StateSignalRegion {
                        role: "match_bias".to_string(),
                        base_address: 0x1000,
                        base_address_hex: "0x1000".to_string(),
                        end_address: 0x2000,
                        end_address_hex: "0x2000".to_string(),
                        signatures: vec!["sig_a".to_string()],
                        selection_reason: "stable".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        reason: "strong live counter".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                        top_offsets: vec![
                            StateSignalOffset {
                                offset: 0x20,
                                offset_hex: "0x20".to_string(),
                                address: 0x1020,
                                address_hex: "0x1020".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.95,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(14),
                                live_total_differing_byte_count: Some(48),
                            },
                            StateSignalOffset {
                                offset: 0x24,
                                offset_hex: "0x24".to_string(),
                                address: 0x1024,
                                address_hex: "0x1024".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.92,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(12),
                                live_total_differing_byte_count: Some(40),
                            },
                            StateSignalOffset {
                                offset: 0x28,
                                offset_hex: "0x28".to_string(),
                                address: 0x1028,
                                address_hex: "0x1028".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.90,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(10),
                                live_total_differing_byte_count: Some(36),
                            },
                            StateSignalOffset {
                                offset: 0x2C,
                                offset_hex: "0x2C".to_string(),
                                address: 0x102C,
                                address_hex: "0x102C".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.88,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(8),
                                live_total_differing_byte_count: Some(32),
                            },
                        ],
                    },
                    StateSignalRegion {
                        role: "match_bias".to_string(),
                        base_address: 0x3000,
                        base_address_hex: "0x3000".to_string(),
                        end_address: 0x4200,
                        end_address_hex: "0x4200".to_string(),
                        signatures: vec!["sig_b".to_string()],
                        selection_reason: "stable".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.87,
                        decision: "integrate_now".to_string(),
                        reason: "strong live counter".to_string(),
                        live_changed_transition_count: Some(12),
                        live_total_differing_byte_count: Some(40),
                        top_offsets: vec![
                            StateSignalOffset {
                                offset: 0x10,
                                offset_hex: "0x10".to_string(),
                                address: 0x3010,
                                address_hex: "0x3010".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.87,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(12),
                                live_total_differing_byte_count: Some(40),
                            },
                            StateSignalOffset {
                                offset: 0x14,
                                offset_hex: "0x14".to_string(),
                                address: 0x3014,
                                address_hex: "0x3014".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.85,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(10),
                                live_total_differing_byte_count: Some(36),
                            },
                            StateSignalOffset {
                                offset: 0x18,
                                offset_hex: "0x18".to_string(),
                                address: 0x3018,
                                address_hex: "0x3018".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.83,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(8),
                                live_total_differing_byte_count: Some(32),
                            },
                            StateSignalOffset {
                                offset: 0x1C,
                                offset_hex: "0x1C".to_string(),
                                address: 0x301C,
                                address_hex: "0x301C".to_string(),
                                classifications: vec!["live_counter".to_string()],
                                model_score: 0.81,
                                decision: "integrate_now".to_string(),
                                live_changed_transition_count: Some(6),
                                live_total_differing_byte_count: Some(28),
                            },
                        ],
                    },
                ],
                live_watch_regions: vec![StateSignalRegion {
                    role: "watch_live".to_string(),
                    base_address: 0x5000,
                    base_address_hex: "0x5000".to_string(),
                    end_address: 0x5800,
                    end_address_hex: "0x5800".to_string(),
                    signatures: vec!["sig_watch".to_string()],
                    selection_reason: "watch".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.74,
                    decision: "watch_live".to_string(),
                    reason: "keep watching".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(32),
                    top_offsets: vec![
                        StateSignalOffset {
                            offset: 0x08,
                            offset_hex: "0x08".to_string(),
                            address: 0x5008,
                            address_hex: "0x5008".to_string(),
                            classifications: vec!["watch_live".to_string()],
                            model_score: 0.74,
                            decision: "watch_live".to_string(),
                            live_changed_transition_count: Some(8),
                            live_total_differing_byte_count: Some(32),
                        },
                        StateSignalOffset {
                            offset: 0x0C,
                            offset_hex: "0x0C".to_string(),
                            address: 0x500C,
                            address_hex: "0x500C".to_string(),
                            classifications: vec!["watch_live".to_string()],
                            model_score: 0.72,
                            decision: "watch_live".to_string(),
                            live_changed_transition_count: Some(6),
                            live_total_differing_byte_count: Some(24),
                        },
                    ],
                }],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");
        let runtime_shaped = session.build_runtime_candidate_pool(&[]);

        let shaped = session.build_manifest_guided_candidate_pool();

        assert_eq!(
            session.runtime_candidate_source_mode(),
            RuntimeCandidateSourceMode::ManifestGenerated
        );
        assert_eq!(runtime_shaped.input_candidate_count, 4);
        assert_eq!(
            runtime_shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("manifest_generated_catalog")
        );
        assert_eq!(shaped.input_candidate_count, 4);
        assert_eq!(shaped.output_candidate_count, 4);
        assert!(shaped
            .candidates
            .iter()
            .all(|candidate| candidate.action_id != "hold_stage"));
        assert!(shaped
            .candidates
            .iter()
            .all(|candidate| candidate.action_id != "prediction_read"));
        assert!(shaped
            .candidates
            .iter()
            .any(|candidate| candidate.action_id == "frame_trap_jab"));
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("manifest_generated_catalog")
        );
    }

    #[test]
    fn session_runtime_candidate_mode_can_force_provided_candidates_even_with_manifest() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        config.runtime_candidate_source_mode = RuntimeCandidateSourceMode::ProvidedCandidates;
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let shaped = session.build_runtime_candidate_pool(&[
            DecisionCandidate {
                action_id: "hold_stage".to_string(),
                base_priority: 0.9,
                cue_complexity: CueComplexity::Ambiguous,
                desired_commitment_frames: 14,
                spacing_precision: 0.8,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
            DecisionCandidate {
                action_id: "frame_trap_jab".to_string(),
                base_priority: 0.61,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 10,
                spacing_precision: 0.95,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
        ]);

        assert_eq!(
            session.runtime_candidate_source_mode(),
            RuntimeCandidateSourceMode::ProvidedCandidates
        );
        assert_eq!(shaped.input_candidate_count, 2);
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("provided_candidates")
        );
    }

    #[test]
    fn runtime_action_suggestion_tracks_pending_active_and_expired_states() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let pending = session.runtime_action_suggestion(120);
        assert_eq!(pending.state, RuntimeSuggestionState::Pending);
        assert_eq!(pending.action_id.as_deref(), Some("frame_trap_jab"));

        let active = session.runtime_action_suggestion(scheduled.available_at_frame);
        assert_eq!(active.state, RuntimeSuggestionState::Active);
        assert_eq!(active.action_id.as_deref(), Some("frame_trap_jab"));

        let expired = session.runtime_action_suggestion(scheduled.committed_until_frame);
        assert_eq!(expired.state, RuntimeSuggestionState::Expired);
        assert_eq!(expired.action_id.as_deref(), Some("frame_trap_jab"));
    }

    #[test]
    fn runtime_action_command_claims_once_when_suggestion_becomes_active() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        assert!(session.claim_runtime_action_command(120).is_none());

        let first_claim = session
            .claim_runtime_action_command(scheduled.available_at_frame)
            .expect("active command");
        assert_eq!(first_claim.action_id, "frame_trap_jab");
        assert_eq!(first_claim.available_at_frame, scheduled.available_at_frame);
        assert_eq!(first_claim.committed_until_frame, scheduled.committed_until_frame);

        assert!(
            session
                .claim_runtime_action_command(scheduled.available_at_frame)
                .is_none()
        );
        assert!(
            session
                .claim_runtime_action_command(scheduled.available_at_frame + 1)
                .is_none()
        );
        assert!(
            session
                .claim_runtime_action_command(scheduled.committed_until_frame)
                .is_none()
        );
    }

    #[test]
    fn runtime_control_intent_maps_active_command_to_typed_profile() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let intent = session
            .claim_runtime_control_intent(scheduled.available_at_frame)
            .expect("typed control intent");
        assert_eq!(
            intent.profile,
            crate::control::RuntimeControlProfile::ReactivePressure
        );
        assert_eq!(
            intent.primitive,
            crate::control::RuntimeControlPrimitive::Jab
        );
        assert_eq!(
            intent.movement,
            crate::control::RuntimeMovementDirective::HoldNeutral
        );
        assert_eq!(intent.command.action_id, "frame_trap_jab");
    }

    #[test]
    fn runtime_control_dispatch_carries_remaining_window_for_active_command() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let dispatch = session
            .claim_runtime_control_dispatch(scheduled.available_at_frame)
            .expect("typed control dispatch");
        assert_eq!(
            dispatch.profile,
            crate::control::RuntimeControlProfile::ReactivePressure
        );
        assert_eq!(dispatch.action_id, "frame_trap_jab");
        assert_eq!(
            dispatch.remaining_active_frames,
            scheduled
                .committed_until_frame
                .saturating_sub(scheduled.available_at_frame)
        );
    }

    #[test]
    fn runtime_input_recipe_maps_dispatch_to_hook_friendly_buttons() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let recipe = session
            .claim_runtime_input_recipe(scheduled.available_at_frame)
            .expect("input recipe");
        assert_eq!(
            recipe.stick_mode,
            crate::control::RuntimeStickMode::Neutral
        );
        assert_eq!(
            recipe.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
        assert_eq!(recipe.dispatch.action_id, "frame_trap_jab");
    }

    #[test]
    fn runtime_resolved_input_plan_uses_ai_facing_for_active_command() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let plan = session
            .claim_runtime_resolved_input_plan(scheduled.available_at_frame, FacingDirection::Left)
            .expect("resolved input plan");
        assert_eq!(plan.facing, FacingDirection::Left);
        assert_eq!(plan.recipe.dispatch.action_id, "frame_trap_jab");
        assert_eq!(plan.input.left_stick.x, 0.0);
        assert_eq!(
            plan.input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn current_runtime_resolved_input_plan_remains_available_after_one_shot_claim() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let claimed = session
            .claim_runtime_action_command(scheduled.available_at_frame)
            .expect("one-shot command");
        assert_eq!(claimed.action_id, "frame_trap_jab");

        let plan = session
            .current_runtime_resolved_input_plan(
                scheduled.available_at_frame + 1,
                FacingDirection::Right,
            )
            .expect("continuous active plan");
        assert_eq!(plan.recipe.dispatch.action_id, "frame_trap_jab");
        assert_eq!(plan.facing, FacingDirection::Right);
        assert_eq!(plan.input.left_stick.x, 0.0);
        assert_eq!(
            plan.input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );

        let frame_override = session
            .current_runtime_frame_input_override(
                scheduled.available_at_frame + 1,
                FacingDirection::Right,
            )
            .expect("continuous frame input override");
        assert_eq!(frame_override.phase, RuntimeFrameInputPhase::Sustain);
        assert!(frame_override.input.pressed_buttons.is_empty());
    }

    #[test]
    fn claim_runtime_control_state_bundles_claimed_and_active_views() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let state = session.claim_runtime_control_state(
            scheduled.available_at_frame,
            FacingDirection::Right,
        );
        assert_eq!(state.suggestion.state, RuntimeSuggestionState::Active);
        assert_eq!(
            state.claimed_command.as_ref().map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            state.active_command.as_ref().map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            state.resolved_input_plan.as_ref().map(|plan| plan.input.left_stick.x),
            Some(0.0)
        );
        assert_eq!(
            state.frame_input_override.as_ref().map(|plan| plan.phase),
            Some(RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            state
                .frame_input_override
                .as_ref()
                .map(|plan| plan.input.pressed_buttons.clone()),
            Some(vec![adaptive_core::telemetry::DigitalButton::Attack])
        );
    }

    #[test]
    fn selecting_new_runtime_decision_does_not_redispatch_active_command() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let first = session
            .select_runtime_action(120, &[])
            .expect("first runtime action");
        let SchedulingOutcome::Scheduled(first_scheduled) = first.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let claimed = session
            .claim_runtime_action_command(first_scheduled.available_at_frame)
            .expect("claim first command");
        assert_eq!(claimed.action_id, "frame_trap_jab");

        session
            .select_runtime_action(first_scheduled.available_at_frame + 1, &[])
            .expect("second runtime action");

        let redispatched = session.claim_runtime_action_command(first_scheduled.available_at_frame + 1);
        assert!(redispatched.is_none());
    }

    #[test]
    fn current_runtime_frame_input_override_is_activation_before_claim() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let frame_override = session
            .current_runtime_frame_input_override(scheduled.available_at_frame, FacingDirection::Right)
            .expect("activation frame override");
        assert_eq!(frame_override.phase, RuntimeFrameInputPhase::Activation);
        assert_eq!(
            frame_override.input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn current_runtime_applied_input_sample_replaces_base_input_on_activation_frame() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let applied = session
            .current_runtime_applied_input_sample(
                scheduled.available_at_frame,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: Some(adaptive_core::telemetry::StickPosition { x: 0.0, y: -1.0 }),
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("applied input sample");

        assert_eq!(applied.phase, RuntimeFrameInputPhase::Activation);
        assert_eq!(applied.base_input.left_stick.x, 0.75);
        assert_eq!(
            applied.base_input.held_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Shield]
        );
        assert_eq!(applied.effective_input.left_stick.x, 0.0);
        assert_eq!(applied.effective_input.c_stick, None);
        assert!(applied.effective_input.held_buttons.is_empty());
        assert_eq!(
            applied.effective_input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn claim_runtime_applied_input_sample_transitions_to_sustain_after_activation() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let activation = session
            .claim_runtime_applied_input_sample(
                scheduled.available_at_frame,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("activation sample");
        assert_eq!(activation.phase, RuntimeFrameInputPhase::Activation);
        assert_eq!(
            activation.effective_input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );

        let sustain = session
            .current_runtime_applied_input_sample(
                scheduled.available_at_frame + 1,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("sustain sample");
        assert_eq!(sustain.phase, RuntimeFrameInputPhase::Sustain);
        assert!(sustain.effective_input.pressed_buttons.is_empty());
    }

    #[test]
    fn current_runtime_applied_control_state_bundles_active_control_and_input() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let applied_control_state = session
            .current_runtime_applied_control_state(
                scheduled.available_at_frame,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("applied control state");

        assert_eq!(
            applied_control_state.control_state.active_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            applied_control_state.applied_input_sample.effective_input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn claim_runtime_applied_control_state_transitions_to_sustain_after_activation() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session = AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let activation = session
            .claim_runtime_applied_control_state(
                scheduled.available_at_frame,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("activation control state");
        assert_eq!(
            activation.applied_input_sample.phase,
            RuntimeFrameInputPhase::Activation
        );

        let sustain = session
            .current_runtime_applied_control_state(
                scheduled.available_at_frame + 1,
                FacingDirection::Right,
                InputSample {
                    left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                    pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
                },
            )
            .expect("sustain control state");
        assert_eq!(
            sustain.applied_input_sample.phase,
            RuntimeFrameInputPhase::Sustain
        );
        assert!(sustain.applied_input_sample.effective_input.pressed_buttons.is_empty());
    }

    #[test]
    fn claim_runtime_hook_frame_output_bundles_activation_state_decision_and_packet() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session =
            AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let output = session.claim_runtime_hook_frame_output(
            scheduled.available_at_frame,
            FacingDirection::Right,
            InputSample {
                left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                c_stick: None,
                held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
            },
        );

        assert_eq!(output.queried_frame, scheduled.available_at_frame);
        assert_eq!(output.facing, FacingDirection::Right);
        assert_eq!(
            output
                .control_state
                .as_ref()
                .and_then(|state| state.claimed_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            output.hook_input_decision.action_id.as_deref(),
            Some("frame_trap_jab")
        );
        assert_eq!(
            output.hook_input_decision.phase,
            Some(RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            output.hook_input_override_packet.input_to_apply.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn current_runtime_hook_frame_output_uses_sustain_after_activation() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session =
            AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let _activation = session.claim_runtime_hook_frame_output(
            scheduled.available_at_frame,
            FacingDirection::Right,
            InputSample {
                left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                c_stick: None,
                held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
            },
        );
        let sustain = session.current_runtime_hook_frame_output(
            scheduled.available_at_frame + 1,
            FacingDirection::Right,
            InputSample {
                left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
                c_stick: None,
                held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
                pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
            },
        );

        assert_eq!(
            sustain
                .control_state
                .as_ref()
                .and_then(|state| state.active_command.as_ref())
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            sustain.hook_input_decision.phase,
            Some(RuntimeFrameInputPhase::Sustain)
        );
        assert_eq!(
            sustain.hook_input_override_packet.phase,
            Some(RuntimeFrameInputPhase::Sustain)
        );
        assert!(sustain
            .hook_input_override_packet
            .input_to_apply
            .pressed_buttons
            .is_empty());
    }

    #[test]
    fn apply_claim_runtime_hook_frame_output_mutates_target_buffer_on_activation() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(config.state_signals_root());
        store
            .save(&StateSignalManifest {
                manifest_version: 1,
                manifest_name: "match_vs_training_runtime_v1".to_string(),
                generated_at: datetime!(2026-03-07 00:00 UTC),
                source_decision_report_path: Some("decision.json".into()),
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
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x20,
                        offset_hex: "0x20".to_string(),
                        address: 0x1020,
                        address_hex: "0x1020".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.95,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(14),
                        live_total_differing_byte_count: Some(48),
                    }],
                }],
                live_watch_regions: vec![],
            })
            .expect("save state signal manifest");

        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };
        let mut session =
            AdaptiveSession::start(temp.path(), metadata, &config).expect("start session");

        let decision = session
            .select_runtime_action(120, &[])
            .expect("select runtime action");
        let SchedulingOutcome::Scheduled(scheduled) = decision.scheduling.clone() else {
            panic!("expected scheduled decision");
        };

        let mut target = InputSample {
            left_stick: adaptive_core::telemetry::StickPosition { x: 0.75, y: 0.0 },
            c_stick: None,
            held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
            pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
        };

        let applied = session.apply_claim_runtime_hook_frame_output(
            scheduled.available_at_frame,
            FacingDirection::Right,
            &mut target,
        );

        assert!(applied.override_applied);
        assert_eq!(
            applied.frame_output.hook_input_decision.action_id.as_deref(),
            Some("frame_trap_jab")
        );
        assert_eq!(
            applied
                .frame_output
                .hook_input_decision
                .phase,
            Some(RuntimeFrameInputPhase::Activation)
        );
        assert_eq!(
            applied.resulting_input.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
        assert_eq!(target, applied.resulting_input);
    }

    fn fighter(
        fighter: CombatantId,
        position_x: f32,
        situation: Situation,
        action: &str,
    ) -> RawFighterState {
        RawFighterState {
            fighter,
            character: None,
            position_x,
            position_y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            percent: 0.0,
            stock_count: 3,
            action: action.to_string(),
            situation,
            hitstun_frames: None,
            shieldstun_frames: None,
            invulnerable: false,
            stage_region: StageRegion::Center,
            facing: FacingDirection::Right,
            input: None,
        }
    }
}
