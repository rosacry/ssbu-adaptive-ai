use std::{
    path::Path,
    sync::{LazyLock, Mutex},
};

use adaptive_core::identity::OpponentIdentity;
use adaptive_core::telemetry::{CombatantId, FacingDirection, InputSample};

use crate::{
    control::{
        RuntimeAppliedControlState, RuntimeAppliedHookFrameOutput, RuntimeAppliedInputSample, RuntimeControlDispatch,
        RuntimeControlIntent, RuntimeControlState, RuntimeFrameInputOverride,
        RuntimeFrameInputPhase, RuntimeHookFrameOutput, RuntimeHookInputDecision,
        RuntimeHookApplicationState, RuntimeHookInputFieldPatch, RuntimeHookInputOverridePacket,
        RuntimeHookInputBuffer, RuntimeInputRecipe, RuntimeResolvedInputPlan, apply_runtime_frame_input_override,
        apply_runtime_hook_frame_output_to_target, apply_runtime_hook_frame_output_to_target_with_state,
        runtime_applied_control_state_from_parts,
        runtime_hook_application_state_from_applied_frame_output,
        runtime_hook_frame_output_from_parts,
        runtime_hook_input_decision_from_parts,
        runtime_hook_input_override_packet_from_decision,
        runtime_frame_input_override_from_resolved_plan,
        runtime_frame_input_override_from_resolved_plan_ref,
    },
    config::{ConfigError, JsonConfigStore, PluginConfig},
    coordinator::{CoordinatorEvent, MatchPhase},
    observer::{
        MatchObservation, ObservationPipeline, ObservationRecord, ObservationTraceRecorder,
        SemanticObservation,
    },
    plugin::PluginError,
    session::{RuntimeActionCommand, RuntimeActionSuggestion},
    RawEventTick, RawFrameTick,
};

static GLOBAL_HOOK_BRIDGE: LazyLock<Mutex<Option<HookBridge>>> =
    LazyLock::new(|| Mutex::new(None));
#[cfg(test)]
pub(crate) static GLOBAL_HOOK_BRIDGE_TEST_MUTEX: LazyLock<Mutex<()>> =
    LazyLock::new(|| Mutex::new(()));

pub trait HookFrameSource {
    fn observed_at(&self) -> time::OffsetDateTime;
    fn phase(&self) -> MatchPhase;
    fn stage(&self) -> Option<String>;
    fn ai_character(&self) -> Option<String>;
    fn opponent_identity(&self) -> OpponentIdentity;
    fn frame_tick(&self) -> RawFrameTick;
}

pub trait HookSemanticSource {
    fn phase(&self) -> MatchPhase;
    fn stage(&self) -> Option<String>;
    fn ai_character(&self) -> Option<String>;
    fn opponent_identity(&self) -> OpponentIdentity;
    fn event_tick(&self) -> RawEventTick;
}

pub struct HookBridge {
    pipeline: ObservationPipeline,
    trace_recorder: Option<ObservationTraceRecorder>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookFrameIngestResult {
    pub events: Vec<CoordinatorEvent>,
    pub runtime_suggestion: Option<RuntimeActionSuggestion>,
    pub runtime_command: Option<RuntimeActionCommand>,
    pub runtime_active_command: Option<RuntimeActionCommand>,
    pub runtime_control_intent: Option<RuntimeControlIntent>,
    pub runtime_control_dispatch: Option<RuntimeControlDispatch>,
    pub runtime_input_recipe: Option<RuntimeInputRecipe>,
    pub runtime_resolved_input_plan: Option<RuntimeResolvedInputPlan>,
    pub runtime_frame_input_override: Option<RuntimeFrameInputOverride>,
    pub runtime_applied_input_sample: Option<RuntimeAppliedInputSample>,
    pub runtime_applied_control_state: Option<RuntimeAppliedControlState>,
    pub runtime_applied_hook_frame_output: Option<RuntimeAppliedHookFrameOutput>,
    pub runtime_hook_application_state: Option<RuntimeHookApplicationState>,
    pub runtime_hook_input_decision: Option<RuntimeHookInputDecision>,
    pub runtime_hook_input_field_patch: Option<RuntimeHookInputFieldPatch>,
    pub runtime_hook_input_override_packet: Option<RuntimeHookInputOverridePacket>,
    pub runtime_hook_frame_output: Option<RuntimeHookFrameOutput>,
    pub runtime_control_state: Option<RuntimeControlState>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookFrameAppliedResult {
    pub ingest_result: HookFrameIngestResult,
    pub applied_runtime_hook_application_state: Option<RuntimeHookApplicationState>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HookFrameCompactRuntimeSummary {
    pub event_count: usize,
    pub runtime_suggestion_present: bool,
    pub runtime_control_state_present: bool,
    pub runtime_hook_application_state_present: bool,
}

fn empty_hook_frame_ingest_result() -> HookFrameIngestResult {
    HookFrameIngestResult {
        events: Vec::new(),
        runtime_suggestion: None,
        runtime_command: None,
        runtime_active_command: None,
        runtime_control_intent: None,
        runtime_control_dispatch: None,
        runtime_input_recipe: None,
        runtime_resolved_input_plan: None,
        runtime_frame_input_override: None,
        runtime_applied_input_sample: None,
        runtime_applied_control_state: None,
        runtime_applied_hook_frame_output: None,
        runtime_hook_application_state: None,
        runtime_hook_input_decision: None,
        runtime_hook_input_field_patch: None,
        runtime_hook_input_override_packet: None,
        runtime_hook_frame_output: None,
        runtime_control_state: None,
    }
}

impl HookBridge {
    pub fn from_config(config: PluginConfig) -> Self {
        Self {
            trace_recorder: config
                .write_observation_traces
                .then(|| ObservationTraceRecorder::new(config.observations_root())),
            pipeline: ObservationPipeline::from_config(config),
        }
    }

    pub fn from_config_path(config_path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let store = JsonConfigStore::new(config_path.as_ref());
        let config = store.load_or_create_default()?;
        Ok(Self::from_config(config))
    }

    pub fn pipeline(&self) -> &ObservationPipeline {
        &self.pipeline
    }

    pub fn active_trace_path(&self) -> Option<&Path> {
        self.trace_recorder
            .as_ref()
            .and_then(ObservationTraceRecorder::active_path)
    }

    pub fn ingest_match_observation_pipeline_only(
        &mut self,
        observation: MatchObservation,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        let phase = observation.phase;
        let frame_index = observation.tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            &format!(
                "hook_bridge: ingest_match_observation_pipeline_only start phase={phase:?}"
            ),
        );
        if self.pipeline.coordinator().plugin().config().diagnostic.skip_pipeline_after_session_start
            && phase == MatchPhase::InGame
            && self.pipeline.coordinator().plugin().has_active_session()
        {
            crate::skyline_stub::note_live_hook_summary_post_session_skip();
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: pipeline_only diagnostic skip after active session",
            );
            return Ok(Vec::new());
        }
        if let Some(recorder) = self.trace_recorder.as_mut() {
            recorder.record(&ObservationRecord::Frame(observation.clone()))?;
        }
        let events = self.pipeline.ingest_match_observation(observation)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            &format!(
                "hook_bridge: ingest_match_observation_pipeline_only complete events={}",
                events.len()
            ),
        );
        Ok(events)
    }

    pub fn ingest_match_observation_capture_only(
        &mut self,
        observation: MatchObservation,
    ) -> Result<usize, PluginError> {
        let frame_index = observation.tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "hook_bridge: ingest_match_observation_capture_only start",
        );
        let event_count = self.ingest_match_observation_pipeline_only(observation)?.len();
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            &format!(
                "hook_bridge: ingest_match_observation_capture_only complete event_count={event_count}"
            ),
        );
        Ok(event_count)
    }

    pub fn ingest_match_observation_runtime_summary_only(
        &mut self,
        observation: MatchObservation,
    ) -> Result<HookFrameCompactRuntimeSummary, PluginError> {
        let frame_index = observation.tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "hook_bridge: ingest_match_observation_runtime_summary_only start",
        );
        let result = self.ingest_match_observation_with_runtime_suggestion(observation)?;
        let summary = HookFrameCompactRuntimeSummary {
            event_count: result.events.len(),
            runtime_suggestion_present: result.runtime_suggestion.is_some(),
            runtime_control_state_present: result.runtime_control_state.is_some(),
            runtime_hook_application_state_present: result.runtime_hook_application_state.is_some(),
        };
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: ingest_match_observation_runtime_summary_only complete event_count={} suggestion_present={} control_state_present={} hook_application_state_present={}",
                summary.event_count,
                summary.runtime_suggestion_present,
                summary.runtime_control_state_present,
                summary.runtime_hook_application_state_present
            ),
        );
        Ok(summary)
    }

    pub fn claim_runtime_hook_application_state_from_existing_session<T>(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> Result<Option<RuntimeHookApplicationState>, PluginError>
    where
        T: RuntimeHookInputBuffer,
    {
        if !self.pipeline.coordinator().plugin().has_active_session() {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: claim_existing_session skipped without active session",
            );
            return Ok(None);
        }

        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: claim_existing_session start facing={facing:?}"
            ),
        );
        let state = self
            .pipeline
            .coordinator_mut()
            .plugin_mut()
            .claim_runtime_hook_application_state(frame_index, facing, target)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: claim_existing_session complete override_applied={}",
                state.frame_output.hook_input_decision.override_applied
            ),
        );
        Ok(Some(state))
    }

    pub fn ingest_match_observation(
        &mut self,
        observation: MatchObservation,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        Ok(self.ingest_match_observation_with_runtime_suggestion(observation)?.events)
    }

    pub fn ingest_match_observation_with_runtime_suggestion(
        &mut self,
        observation: MatchObservation,
    ) -> Result<HookFrameIngestResult, PluginError> {
        let phase = observation.phase;
        let frame_index = observation.tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: ingest_match_observation_with_runtime_suggestion start phase={phase:?}"
            ),
        );
        let diag = self.pipeline.coordinator().plugin().config().diagnostic.clone();
        if diag.bridge_ingest_mode == crate::config::DiagnosticBridgeIngestMode::ReturnImmediately
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: diagnostic return before recorder and projection",
            );
            return Ok(empty_hook_frame_ingest_result());
        }
        if diag.skip_pipeline_after_session_start
            && phase == MatchPhase::InGame
            && self.pipeline.coordinator().plugin().has_active_session()
        {
            crate::skyline_stub::note_live_hook_summary_post_session_skip();
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: diagnostic skip after active session before pipeline ingestion",
            );
            return Ok(empty_hook_frame_ingest_result());
        }
        if let Some(recorder) = self.trace_recorder.as_mut() {
            recorder.record(&ObservationRecord::Frame(observation.clone()))?;
        }
        if diag.bridge_ingest_mode == crate::config::DiagnosticBridgeIngestMode::AfterTraceRecorderPassthrough
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: diagnostic return after recorder",
            );
            return Ok(empty_hook_frame_ingest_result());
        }
        let ai_facing = ai_facing_from_observation(&observation);
        let mut ai_input = ai_input_from_observation(&observation);
        if diag.force_control_state_only {
            ai_input = None;
        }
        if diag.bridge_ingest_mode == crate::config::DiagnosticBridgeIngestMode::AfterAiProjectionPassthrough
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                format!(
                    "hook_bridge: diagnostic return after ai projection facing_present={} input_present={}",
                    ai_facing.is_some(),
                    ai_input.is_some()
                ),
            );
            return Ok(empty_hook_frame_ingest_result());
        }
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "hook_bridge: before pipeline.ingest_match_observation",
        );
        let events = self.pipeline.ingest_match_observation(observation)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: after pipeline.ingest_match_observation events={}",
                events.len()
            ),
        );
        if diag.skip_post_pipeline_runtime_queries {
            let mut result = empty_hook_frame_ingest_result();
            result.events = events;
            return Ok(result);
        }
        // On aarch64 with Lightweight frame ticks the fighters vec is empty, so
        // ai_facing is always None and every post-pipeline runtime query returns
        // None.  Continuing anyway extends the GLOBAL_HOOK_BRIDGE mutex hold time
        // through ~200 lines of dead code, which on the emulated target opens a
        // timing window that correlates with the 7-minute null-pointer crash.
        // Short-circuit here to match the proven-stable CaptureOnly hold duration.
        #[cfg(target_arch = "aarch64")]
        if ai_facing.is_none() {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: short-circuit post-pipeline (no ai_facing)",
            );
            let mut result = empty_hook_frame_ingest_result();
            result.events = events;
            return Ok(result);
        }
        let (runtime_suggestion, runtime_command, runtime_active_command, runtime_control_intent, runtime_control_dispatch, runtime_input_recipe, runtime_resolved_input_plan, runtime_frame_input_override, runtime_applied_input_sample, runtime_applied_control_state, runtime_applied_hook_frame_output, runtime_hook_application_state, runtime_hook_input_decision, runtime_hook_input_field_patch, runtime_hook_input_override_packet, runtime_hook_frame_output, runtime_control_state) = if phase == MatchPhase::InGame
            && self.pipeline.coordinator().plugin().has_active_session()
        {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: before runtime_action_suggestion",
            );
            let suggestion = Some(
                self.pipeline
                    .coordinator()
                    .plugin()
                    .runtime_action_suggestion(frame_index)?,
            );
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: after runtime_action_suggestion",
            );
            let command = runtime_command_from_events(&events, suggestion.as_ref(), frame_index);
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                format!(
                    "hook_bridge: runtime_command_from_events command_present={}",
                    command.is_some()
                ),
            );
            if diag.skip_post_pipeline_control_queries {
                return Ok(HookFrameIngestResult {
                    events,
                    runtime_suggestion: suggestion,
                    runtime_command: command,
                    runtime_active_command: None,
                    runtime_control_intent: None,
                    runtime_control_dispatch: None,
                    runtime_input_recipe: None,
                    runtime_resolved_input_plan: None,
                    runtime_frame_input_override: None,
                    runtime_applied_input_sample: None,
                    runtime_applied_control_state: None,
                    runtime_applied_hook_frame_output: None,
                    runtime_hook_application_state: None,
                    runtime_hook_input_decision: None,
                    runtime_hook_input_field_patch: None,
                    runtime_hook_input_override_packet: None,
                    runtime_hook_frame_output: None,
                    runtime_control_state: None,
                });
            }
            if diag.skip_control_state_query
                && diag.force_control_state_only
                && ai_facing.is_some()
                && ai_input.is_none()
            {
                return Ok(HookFrameIngestResult {
                    events,
                    runtime_suggestion: suggestion,
                    runtime_command: command,
                    runtime_active_command: None,
                    runtime_control_intent: None,
                    runtime_control_dispatch: None,
                    runtime_input_recipe: None,
                    runtime_resolved_input_plan: None,
                    runtime_frame_input_override: None,
                    runtime_applied_input_sample: None,
                    runtime_applied_control_state: None,
                    runtime_applied_hook_frame_output: None,
                    runtime_hook_application_state: None,
                    runtime_hook_input_decision: None,
                    runtime_hook_input_field_patch: None,
                    runtime_hook_input_override_packet: None,
                    runtime_hook_frame_output: None,
                    runtime_control_state: None,
                });
            }
            let (mut control_state, mut hook_frame_output) = match (ai_facing, ai_input.clone()) {
                (Some(facing), Some(base_input)) => {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        format!(
                            "hook_bridge: before runtime_hook_frame_output claim={}",
                            command.is_some()
                        ),
                    );
                    let output = {
                        let plugin = self.pipeline.coordinator_mut().plugin_mut();
                        if command.is_some() {
                            plugin.claim_runtime_hook_frame_output(frame_index, facing, base_input)?
                        } else {
                            plugin.current_runtime_hook_frame_output(frame_index, facing, base_input)?
                        }
                    };
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "hook_bridge: after runtime_hook_frame_output",
                    );
                    (output.control_state.clone(), Some(output))
                }
                (Some(facing), None) => {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        format!(
                            "hook_bridge: before runtime_control_state claim={}",
                            command.is_some()
                        ),
                    );
                    let state = {
                        let plugin = self.pipeline.coordinator_mut().plugin_mut();
                        if command.is_some() {
                            plugin.claim_runtime_control_state(frame_index, facing)?
                        } else {
                            plugin.current_runtime_control_state(frame_index, facing)?
                        }
                    };
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        format!(
                            "hook_bridge: after runtime_control_state claimed_command={} active_command={} resolved_input_plan={} frame_input_override={}",
                            state.claimed_command.is_some(),
                            state.active_command.is_some(),
                            state.resolved_input_plan.is_some(),
                            state.frame_input_override.is_some(),
                        ),
                    );
                    let control_state = if state.claimed_command.is_some() || state.active_command.is_some() {
                        Some(state)
                    } else {
                        None
                    };
                    (control_state, None)
                }
                (None, _) => (None, None),
            };
            let command = control_state
                .as_ref()
                .and_then(|state| state.claimed_command.clone())
                .or(command);
            let active_command = control_state
                .as_ref()
                .and_then(|state| state.active_command.clone())
                .or_else(|| {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "hook_bridge: before current_runtime_action_command fallback",
                    );
                    self.pipeline
                        .coordinator()
                        .plugin()
                        .current_runtime_action_command(frame_index)
                        .ok()
                        .flatten()
                });
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                format!(
                    "hook_bridge: after current_runtime_action_command fallback active_command_present={}",
                    active_command.is_some()
                ),
            );
            let control_intent = control_state
                .as_ref()
                .and_then(|state| state.control_intent.clone());
            let control_dispatch = control_state
                .as_ref()
                .and_then(|state| state.control_dispatch.clone());
            let input_recipe = control_state
                .as_ref()
                .and_then(|state| state.input_recipe.clone());
            let resolved_input_plan = control_state
                .as_ref()
                .and_then(|state| state.resolved_input_plan.clone());
            let mut frame_input_override = hook_frame_output
                .as_ref()
                .and_then(|output| output.control_state.as_ref())
                .and_then(|state| state.frame_input_override.clone())
                .or_else(|| {
                    control_state
                        .as_ref()
                        .and_then(|state| state.frame_input_override.clone())
                });
            let mut applied_control_state = hook_frame_output
                .as_ref()
                .and_then(|output| output.hook_input_decision.applied_control_state.clone());
            let mut applied_input_sample = applied_control_state
                .as_ref()
                .map(|state| state.applied_input_sample.clone());
            let mut hook_input_decision = hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_decision.clone());

            if let Some(command) = command.as_ref() {
                if hook_frame_output.is_some() {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "hook_bridge: before normalize_activation_runtime_hook_frame_output",
                    );
                    normalize_activation_runtime_hook_frame_output(command, &mut hook_frame_output);
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "hook_bridge: after normalize_activation_runtime_hook_frame_output",
                    );
                    control_state = hook_frame_output
                        .as_ref()
                        .and_then(|output| output.control_state.clone());
                    hook_input_decision = hook_frame_output
                        .as_ref()
                        .map(|output| output.hook_input_decision.clone());
                    frame_input_override = control_state
                        .as_ref()
                        .and_then(|state| state.frame_input_override.clone());
                    applied_control_state = hook_input_decision
                        .as_ref()
                        .and_then(|decision| decision.applied_control_state.clone());
                    applied_input_sample = applied_control_state
                        .as_ref()
                        .map(|state| state.applied_input_sample.clone());
                } else {
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        "hook_bridge: before normalize_activation_runtime_fields",
                    );
                    normalize_activation_runtime_fields(
                        command,
                        &mut control_state,
                        &mut frame_input_override,
                        &mut applied_input_sample,
                        &mut applied_control_state,
                        &mut hook_input_decision,
                    );
                    crate::skyline_stub::append_live_update_action_frame_trace(
                        frame_index,
                        format!(
                            "hook_bridge: after normalize_activation_runtime_fields control_state_present={} frame_input_override_present={} applied_input_sample_present={} applied_control_state_present={} hook_input_decision_present={}",
                            control_state.is_some(),
                            frame_input_override.is_some(),
                            applied_input_sample.is_some(),
                            applied_control_state.is_some(),
                            hook_input_decision.is_some(),
                        ),
                    );
                }
            }
            let hook_input_override_packet = hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_override_packet.clone())
                .or_else(|| hook_input_decision
                .clone()
                .map(runtime_hook_input_override_packet_from_decision));
            let hook_input_field_patch = hook_frame_output
                .as_ref()
                .map(|output| output.hook_input_field_patch.clone());
            let hook_frame_output = hook_frame_output.or_else(|| {
                hook_input_decision
                    .clone()
                    .map(|decision| runtime_hook_frame_output_from_parts(control_state.clone(), decision))
            });
            let runtime_applied_hook_frame_output = ai_input.and_then(|base_input| {
                hook_frame_output.clone().map(|output| {
                    let mut target = base_input;
                    apply_runtime_hook_frame_output_to_target(&mut target, output)
                })
            });
            let runtime_hook_application_state = runtime_applied_hook_frame_output
                .clone()
                .map(runtime_hook_application_state_from_applied_frame_output);

            (
                suggestion,
                command,
                active_command,
                control_intent,
                control_dispatch,
                input_recipe,
                resolved_input_plan,
                frame_input_override,
                applied_input_sample,
                applied_control_state,
                runtime_applied_hook_frame_output,
                runtime_hook_application_state,
                hook_input_decision,
                hook_input_field_patch,
                hook_input_override_packet,
                hook_frame_output,
                control_state,
            )
        } else {
            (None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None, None)
        };

        Ok(HookFrameIngestResult {
            events,
            runtime_suggestion,
            runtime_command,
            runtime_active_command,
            runtime_control_intent,
            runtime_control_dispatch,
            runtime_input_recipe,
            runtime_resolved_input_plan,
            runtime_frame_input_override,
            runtime_applied_input_sample,
            runtime_applied_control_state,
            runtime_applied_hook_frame_output,
            runtime_hook_application_state,
            runtime_hook_input_decision,
            runtime_hook_input_field_patch,
            runtime_hook_input_override_packet,
            runtime_hook_frame_output,
            runtime_control_state,
        })
    }

    pub fn ingest_match_observation_and_apply_to_target<T>(
        &mut self,
        observation: MatchObservation,
        target: &mut T,
    ) -> Result<HookFrameAppliedResult, PluginError>
    where
        T: RuntimeHookInputBuffer + ?Sized,
    {
        let frame_index = observation.tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "hook_bridge: ingest_match_observation_and_apply_to_target start",
        );
        let ai_facing = ai_facing_from_observation(&observation);
        let mut ingest_result = self.ingest_match_observation_with_runtime_suggestion(observation)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "hook_bridge: after ingest_match_observation_with_runtime_suggestion",
        );
        if self.pipeline.coordinator().plugin().config().diagnostic.skip_apply_to_target {
            crate::skyline_stub::append_live_update_action_frame_trace(
                frame_index,
                "hook_bridge: diagnostic skip apply_to_target",
            );
            return Ok(HookFrameAppliedResult {
                ingest_result,
                applied_runtime_hook_application_state: None,
            });
        }
        let runtime_hook_frame_output = ingest_result
            .runtime_hook_frame_output
            .clone()
            .or_else(|| {
                ai_facing.zip(ingest_result.runtime_control_state.clone()).map(
                    |(facing, control_state)| {
                        synthesize_runtime_hook_frame_output_from_control_state(
                            control_state,
                            facing,
                            target.snapshot_input(),
                        )
                    },
                )
            });

        if let Some(output) = runtime_hook_frame_output.clone() {
            if ingest_result.runtime_hook_input_decision.is_none() {
                ingest_result.runtime_hook_input_decision =
                    Some(output.hook_input_decision.clone());
            }
            if ingest_result.runtime_hook_input_override_packet.is_none() {
                ingest_result.runtime_hook_input_override_packet =
                    Some(output.hook_input_override_packet.clone());
            }
            if ingest_result.runtime_hook_input_field_patch.is_none() {
                ingest_result.runtime_hook_input_field_patch =
                    Some(output.hook_input_field_patch.clone());
            }
            if ingest_result.runtime_hook_frame_output.is_none() {
                ingest_result.runtime_hook_frame_output = Some(output);
            }
        }

        let applied_runtime_hook_application_state = runtime_hook_frame_output
            .map(|output| apply_runtime_hook_frame_output_to_target_with_state(target, output));
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            format!(
                "hook_bridge: after apply_to_target applied={}",
                applied_runtime_hook_application_state.is_some()
            ),
        );

        Ok(HookFrameAppliedResult {
            ingest_result,
            applied_runtime_hook_application_state,
        })
    }

    pub fn ingest_semantic_observation(
        &mut self,
        observation: SemanticObservation,
    ) -> Result<Vec<CoordinatorEvent>, PluginError> {
        if let Some(recorder) = self.trace_recorder.as_mut() {
            recorder.record(&ObservationRecord::Semantic(observation.clone()))?;
        }
        self.pipeline.ingest_semantic_observation(observation)
    }

    pub fn ingest_frame<S>(&mut self, source: &S) -> Result<Vec<CoordinatorEvent>, PluginError>
    where
        S: HookFrameSource + ?Sized,
    {
        Ok(self.ingest_frame_with_runtime_suggestion(source)?.events)
    }

    pub fn ingest_frame_with_runtime_suggestion<S>(
        &mut self,
        source: &S,
    ) -> Result<HookFrameIngestResult, PluginError>
    where
        S: HookFrameSource + ?Sized,
    {
        self.ingest_match_observation_with_runtime_suggestion(MatchObservation {
            observed_at: source.observed_at(),
            phase: source.phase(),
            stage: source.stage(),
            ai_character: source.ai_character(),
            opponent_identity: source.opponent_identity(),
            tick: source.frame_tick(),
        })
    }

    pub fn ingest_frame_and_apply_to_target<S, T>(
        &mut self,
        source: &S,
        target: &mut T,
    ) -> Result<HookFrameAppliedResult, PluginError>
    where
        S: HookFrameSource + ?Sized,
        T: RuntimeHookInputBuffer + ?Sized,
    {
        self.ingest_match_observation_and_apply_to_target(
            MatchObservation {
                observed_at: source.observed_at(),
                phase: source.phase(),
                stage: source.stage(),
                ai_character: source.ai_character(),
                opponent_identity: source.opponent_identity(),
                tick: source.frame_tick(),
            },
            target,
        )
    }

    pub fn ingest_semantic<S>(&mut self, source: &S) -> Result<Vec<CoordinatorEvent>, PluginError>
    where
        S: HookSemanticSource + ?Sized,
    {
        self.ingest_semantic_observation(SemanticObservation {
            phase: source.phase(),
            stage: source.stage(),
            ai_character: source.ai_character(),
            opponent_identity: source.opponent_identity(),
            tick: source.event_tick(),
        })
    }
}

fn ai_facing_from_observation(observation: &MatchObservation) -> Option<FacingDirection> {
    observation
        .tick
        .fighters
        .iter()
        .find(|fighter| fighter.fighter == CombatantId::AdaptiveAi)
        .map(|fighter| fighter.facing)
}

fn ai_input_from_observation(observation: &MatchObservation) -> Option<InputSample> {
    observation
        .tick
        .fighters
        .iter()
        .find(|fighter| fighter.fighter == CombatantId::AdaptiveAi)
        .and_then(|fighter| fighter.input.clone())
}

fn runtime_command_from_events(
    events: &[CoordinatorEvent],
    suggestion: Option<&RuntimeActionSuggestion>,
    frame_index: u64,
) -> Option<RuntimeActionCommand> {
    let CoordinatorEvent::RuntimeCommandReady {
        action_id,
        available_at_frame,
        committed_until_frame,
        source_mode,
    } = events.iter().find_map(|event| match event {
        CoordinatorEvent::RuntimeCommandReady {
            action_id,
            available_at_frame,
            committed_until_frame,
            source_mode,
        } => Some(CoordinatorEvent::RuntimeCommandReady {
            action_id: action_id.clone(),
            available_at_frame: *available_at_frame,
            committed_until_frame: *committed_until_frame,
            source_mode: *source_mode,
        }),
        _ => None,
    })?
    else {
        return None;
    };

    Some(RuntimeActionCommand {
        queried_frame: frame_index,
        source_mode,
        action_id,
        available_at_frame,
        committed_until_frame,
        confidence: suggestion.and_then(|entry| entry.confidence).unwrap_or(0.0),
    })
}

fn normalize_activation_runtime_fields(
    command: &RuntimeActionCommand,
    control_state: &mut Option<RuntimeControlState>,
    frame_input_override: &mut Option<RuntimeFrameInputOverride>,
    applied_input_sample: &mut Option<RuntimeAppliedInputSample>,
    applied_control_state: &mut Option<RuntimeAppliedControlState>,
    hook_input_decision: &mut Option<RuntimeHookInputDecision>,
) {
    let activation_override = control_state
        .as_ref()
        .and_then(|state| state.resolved_input_plan.clone())
        .or_else(|| {
            applied_control_state
                .as_ref()
                .and_then(|state| state.control_state.resolved_input_plan.clone())
        })
        .map(|plan| {
            runtime_frame_input_override_from_resolved_plan(
                plan,
                RuntimeFrameInputPhase::Activation,
            )
        });

    if let Some(state) = control_state.as_mut() {
        state.claimed_command = Some(command.clone());
        if let Some(activation_override) = activation_override.clone() {
            state.frame_input_override = Some(activation_override);
        } else if let Some(frame_input_override) = state.frame_input_override.as_mut() {
            frame_input_override.phase = RuntimeFrameInputPhase::Activation;
        }
    }

    if let Some(activation_override) = activation_override.clone() {
        *frame_input_override = Some(activation_override);
    } else if let Some(frame_input_override) = frame_input_override.as_mut() {
        frame_input_override.phase = RuntimeFrameInputPhase::Activation;
    }

    if let Some(applied_control_state) = applied_control_state.as_mut() {
        applied_control_state.control_state.claimed_command = Some(command.clone());
        if let Some(activation_override) = activation_override.clone() {
            applied_control_state.control_state.frame_input_override = Some(activation_override);
        } else if let Some(frame_input_override) =
            applied_control_state.control_state.frame_input_override.as_mut()
        {
            frame_input_override.phase = RuntimeFrameInputPhase::Activation;
        }
    }

    if let Some(hook_input_decision) = hook_input_decision.as_mut() {
        hook_input_decision.action_id = Some(command.action_id.clone());
        hook_input_decision.phase = Some(RuntimeFrameInputPhase::Activation);
        if let Some(applied_control_state) = hook_input_decision.applied_control_state.as_mut() {
            applied_control_state.control_state.claimed_command = Some(command.clone());
            if let Some(activation_override) = activation_override.clone() {
                applied_control_state.control_state.frame_input_override = Some(activation_override);
            } else if let Some(frame_input_override) =
                applied_control_state.control_state.frame_input_override.as_mut()
            {
                frame_input_override.phase = RuntimeFrameInputPhase::Activation;
            }
        }
        if let Some(activation_override) = activation_override.clone() {
            let activation_applied_input_sample = apply_runtime_frame_input_override(
                hook_input_decision.base_input.clone(),
                activation_override,
            );
            hook_input_decision.application_mode =
                Some(activation_applied_input_sample.application_mode);
            hook_input_decision.effective_input =
                activation_applied_input_sample.effective_input.clone();
            if let Some(applied_input_sample_slot) = applied_input_sample.as_mut() {
                *applied_input_sample_slot = activation_applied_input_sample.clone();
            }
            if let Some(applied_control_state) = applied_control_state.as_mut() {
                applied_control_state.applied_input_sample =
                    activation_applied_input_sample.clone();
            }
            if let Some(decision_applied_control_state) =
                hook_input_decision.applied_control_state.as_mut()
            {
                decision_applied_control_state.applied_input_sample =
                    activation_applied_input_sample;
            }
        } else if let Some(applied_input_sample) = applied_input_sample.as_mut() {
            applied_input_sample.phase = RuntimeFrameInputPhase::Activation;
            hook_input_decision.application_mode = Some(applied_input_sample.application_mode);
            hook_input_decision.effective_input = applied_input_sample.effective_input.clone();
            if let Some(applied_control_state) = applied_control_state.as_mut() {
                applied_control_state.applied_input_sample.phase =
                    RuntimeFrameInputPhase::Activation;
            }
            if let Some(decision_applied_control_state) =
                hook_input_decision.applied_control_state.as_mut()
            {
                decision_applied_control_state.applied_input_sample.phase =
                    RuntimeFrameInputPhase::Activation;
            }
        }
    }
}

fn normalize_activation_runtime_hook_frame_output(
    command: &RuntimeActionCommand,
    hook_frame_output: &mut Option<RuntimeHookFrameOutput>,
) {
    let Some(output) = hook_frame_output.as_mut() else {
        return;
    };

    let mut control_state = output.control_state.clone();
    let mut frame_input_override = control_state
        .as_ref()
        .and_then(|state| state.frame_input_override.clone());
    let mut applied_control_state = Some(
        output
            .hook_input_decision
            .applied_control_state
            .clone()
            .unwrap_or_else(|| RuntimeAppliedControlState {
                control_state: output
                    .control_state
                    .clone()
                    .unwrap_or_else(|| RuntimeControlState {
                        queried_frame: output.queried_frame,
                        suggestion: crate::session::RuntimeActionSuggestion {
                            queried_frame: output.queried_frame,
                            source_mode: command.source_mode,
                            state: crate::session::RuntimeSuggestionState::Active,
                            action_id: Some(command.action_id.clone()),
                            available_at_frame: Some(command.available_at_frame),
                            committed_until_frame: Some(command.committed_until_frame),
                            confidence: Some(command.confidence),
                        },
                        claimed_command: Some(command.clone()),
                        active_command: Some(command.clone()),
                        control_intent: None,
                        control_dispatch: None,
                        input_recipe: None,
                        resolved_input_plan: None,
                        frame_input_override: None,
                    }),
                applied_input_sample: RuntimeAppliedInputSample {
                    queried_frame: output.queried_frame,
                    action_id: command.action_id.clone(),
                    available_at_frame: command.available_at_frame,
                    committed_until_frame: command.committed_until_frame,
                    remaining_active_frames: command
                        .committed_until_frame
                        .saturating_sub(output.queried_frame),
                    confidence: command.confidence,
                    phase: RuntimeFrameInputPhase::Activation,
                    facing: output.facing,
                    application_mode: crate::control::RuntimeInputApplicationMode::ReplaceAll,
                    base_input: output.hook_input_decision.base_input.clone(),
                    effective_input: output.hook_input_decision.effective_input.clone(),
                },
            }),
    );
    let mut applied_input_sample = applied_control_state
        .as_ref()
        .map(|state| state.applied_input_sample.clone());
    let mut hook_input_decision = Some(output.hook_input_decision.clone());

    normalize_activation_runtime_fields(
        command,
        &mut control_state,
        &mut frame_input_override,
        &mut applied_input_sample,
        &mut applied_control_state,
        &mut hook_input_decision,
    );

    if let Some(control_state) = control_state {
        output.control_state = Some(control_state);
    }
    if let Some(hook_input_decision) = hook_input_decision {
        output.hook_input_override_packet =
            runtime_hook_input_override_packet_from_decision(hook_input_decision.clone());
        output.hook_input_field_patch = crate::control::runtime_hook_input_field_patch_from_override_packet(
            output.hook_input_override_packet.clone(),
        );
        output.hook_input_decision = hook_input_decision;
    }
}

fn synthesize_runtime_hook_frame_output_from_control_state(
    control_state: RuntimeControlState,
    facing: FacingDirection,
    base_input: InputSample,
) -> RuntimeHookFrameOutput {
    let frame_input_override = control_state.frame_input_override.clone().or_else(|| {
        control_state.resolved_input_plan.as_ref().and_then(|plan| {
            let phase = if control_state.claimed_command.is_some() {
                Some(RuntimeFrameInputPhase::Activation)
            } else if control_state.active_command.is_some() {
                Some(RuntimeFrameInputPhase::Sustain)
            } else {
                None
            }?;

            Some(runtime_frame_input_override_from_resolved_plan_ref(
                plan,
                phase,
            ))
        })
    });
    let applied_control_state = frame_input_override.map(|frame_input_override| {
        runtime_applied_control_state_from_parts(
            control_state.clone(),
            apply_runtime_frame_input_override(base_input.clone(), frame_input_override),
        )
    });
    let hook_input_decision = runtime_hook_input_decision_from_parts(
        control_state.queried_frame,
        facing,
        base_input,
        applied_control_state,
    );

    runtime_hook_frame_output_from_parts(Some(control_state), hook_input_decision)
}

pub fn configure_global_hook_bridge(config: PluginConfig) -> Result<(), PluginError> {
    crate::skyline_stub::apply_diagnostic_config(&config.diagnostic);
    let mut bridge = GLOBAL_HOOK_BRIDGE
        .lock()
        .map_err(|_| PluginError::LockPoisoned)?;
    *bridge = Some(HookBridge::from_config(config));
    Ok(())
}

pub fn load_global_hook_bridge_config(
    config_path: impl AsRef<Path>,
) -> Result<PluginConfig, PluginError> {
    let bridge = HookBridge::from_config_path(config_path.as_ref())?;
    let config = bridge.pipeline().config().clone();
    crate::skyline_stub::apply_diagnostic_config(&config.diagnostic);
    let mut global = GLOBAL_HOOK_BRIDGE
        .lock()
        .map_err(|_| PluginError::LockPoisoned)?;
    *global = Some(bridge);
    Ok(config)
}

pub fn with_global_hook_bridge<R>(
    action: impl FnOnce(&mut HookBridge) -> Result<R, PluginError>,
) -> Result<R, PluginError> {
    crate::skyline_stub::append_live_update_action_trace("hook_bridge: before GLOBAL_HOOK_BRIDGE lock");
    let mut bridge = match GLOBAL_HOOK_BRIDGE.try_lock() {
        Ok(bridge) => {
            crate::skyline_stub::append_live_aux_hook_trace(
                "hook_bridge: lock acquired without contention",
            );
            bridge
        }
        Err(_) => {
            crate::skyline_stub::note_live_hook_summary_hook_bridge_contention();
            crate::skyline_stub::append_live_aux_hook_trace("hook_bridge: lock contended");
            GLOBAL_HOOK_BRIDGE
                .lock()
                .map_err(|_| PluginError::LockPoisoned)?
        }
    };
    crate::skyline_stub::append_live_update_action_trace("hook_bridge: after GLOBAL_HOOK_BRIDGE lock");
    let bridge = bridge
        .as_mut()
        .ok_or(PluginError::HookBridgeNotInitialized)?;
    let result = action(bridge);
    crate::skyline_stub::note_live_hook_summary_hook_bridge_action();
    crate::skyline_stub::append_live_aux_hook_trace_lazy(|| {
        format!("hook_bridge: action complete ok={}", result.is_ok())
    });
    crate::skyline_stub::append_live_update_action_trace_lazy(|| {
        format!(
            "hook_bridge: after GLOBAL_HOOK_BRIDGE action ok={}",
            result.is_ok(),
        )
    });
    result
}

pub fn try_with_global_hook_bridge<R>(
    action: impl FnOnce(&mut HookBridge) -> Result<R, PluginError>,
) -> Result<Option<R>, PluginError> {
    let mut bridge = match GLOBAL_HOOK_BRIDGE.try_lock() {
        Ok(bridge) => bridge,
        Err(_) => {
            crate::skyline_stub::note_live_hook_summary_hook_bridge_contention();
            crate::skyline_stub::append_live_aux_hook_trace(
                "hook_bridge: try_with_global_hook_bridge contended",
            );
            return Ok(None);
        }
    };
    let bridge = bridge
        .as_mut()
        .ok_or(PluginError::HookBridgeNotInitialized)?;
    action(bridge).map(Some)
}

pub(crate) fn global_hook_bridge_has_active_session() -> bool {
    match GLOBAL_HOOK_BRIDGE.try_lock() {
        Ok(bridge) => bridge
            .as_ref()
            .map(|bridge| bridge.pipeline.coordinator().plugin().has_active_session())
            .unwrap_or(false),
        Err(_) => true,
    }
}

pub(crate) fn global_diagnostic_config() -> crate::config::DiagnosticConfig {
    match GLOBAL_HOOK_BRIDGE.try_lock() {
        Ok(bridge) => bridge
            .as_ref()
            .map(|bridge| bridge.pipeline.coordinator().plugin().config().diagnostic.clone())
            .unwrap_or_default(),
        Err(_) => crate::config::DiagnosticConfig::default(),
    }
}

pub fn ingest_global_match_observation(
    observation: MatchObservation,
) -> Result<Vec<CoordinatorEvent>, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation(observation))
}

pub fn ingest_global_match_observation_pipeline_only(
    observation: MatchObservation,
) -> Result<Vec<CoordinatorEvent>, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation_pipeline_only(observation))
}

pub fn ingest_global_match_observation_capture_only(
    observation: MatchObservation,
) -> Result<usize, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation_capture_only(observation))
}

pub fn ingest_global_match_observation_runtime_summary_only(
    observation: MatchObservation,
) -> Result<HookFrameCompactRuntimeSummary, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation_runtime_summary_only(observation))
}

pub fn ingest_global_match_observation_with_runtime_suggestion(
    observation: MatchObservation,
) -> Result<HookFrameIngestResult, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation_with_runtime_suggestion(observation))
}

pub fn ingest_global_frame_with_runtime_suggestion<S>(
    source: &S,
) -> Result<HookFrameIngestResult, PluginError>
where
    S: HookFrameSource + ?Sized,
{
    with_global_hook_bridge(|bridge| bridge.ingest_frame_with_runtime_suggestion(source))
}

pub fn ingest_global_match_observation_and_apply_to_target<T>(
    observation: MatchObservation,
    target: &mut T,
) -> Result<HookFrameAppliedResult, PluginError>
where
    T: RuntimeHookInputBuffer + ?Sized,
{
    with_global_hook_bridge(|bridge| bridge.ingest_match_observation_and_apply_to_target(observation, target))
}

pub fn ingest_global_frame_and_apply_to_target<S, T>(
    source: &S,
    target: &mut T,
) -> Result<HookFrameAppliedResult, PluginError>
where
    S: HookFrameSource + ?Sized,
    T: RuntimeHookInputBuffer + ?Sized,
{
    with_global_hook_bridge(|bridge| bridge.ingest_frame_and_apply_to_target(source, target))
}

pub fn ingest_global_semantic_observation(
    observation: SemanticObservation,
) -> Result<Vec<CoordinatorEvent>, PluginError> {
    with_global_hook_bridge(|bridge| bridge.ingest_semantic_observation(observation))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use adaptive_core::{
        habits::HabitKind,
        identity::{OpponentIdentity, PlayerSlot, ProfileKeyMode},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{CombatantId, FacingDirection, Situation, StageRegion},
    };
    use time::macros::datetime;

    use super::*;
    use crate::{RawFighterState, RawSemanticEvent};

    #[test]
    fn hook_bridge_can_boot_from_config_file_and_capture_frames() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config_path = temp.path().join("config").join("plugin.json");
        let store = JsonConfigStore::new(&config_path);
        store
            .save(&PluginConfig {
                data_root: temp.path().to_path_buf(),
                auto_capture_enabled: true,
                write_frame_telemetry: false,
                write_observation_traces: false,
                profile_key_mode: ProfileKeyMode::SlotAndCharacter,
                active_persona: None,
                active_state_signal_manifest: None,
                runtime_candidate_source_mode: Default::default(),
                realism: adaptive_core::realism::RealismConfig::default(),
                ..PluginConfig::default()
            })
            .expect("save config");
        let mut bridge = HookBridge::from_config_path(&config_path).expect("bridge");
        let first = MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 1,
                match_time_ms: 16,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        };
        let second = MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 2,
                match_time_ms: 32,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                ],
                ai_decision: None,
            },
        };
        let end = MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.048 UTC),
            phase: MatchPhase::Results,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 3,
                match_time_ms: 48,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        };

        let start_events = bridge.ingest_frame(&first).expect("start");
        let learn_events = bridge.ingest_frame(&second).expect("learn");
        let finish_events = bridge.ingest_frame(&end).expect("finish");

        assert!(matches!(
            start_events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 }
            ]
        ));
        assert!(matches!(
            learn_events.as_slice(),
            [CoordinatorEvent::FrameCaptured { updates: 1 }]
        ));
        assert!(matches!(
            finish_events.as_slice(),
            [CoordinatorEvent::MatchEnded { .. }]
        ));

        let profile = fs::read_to_string(temp.path().join("profiles").join("p2_mario.json"))
            .expect("profile");
        assert!(profile.contains("neutral_jump_rate"));
    }

    #[test]
    fn capture_only_ingest_returns_event_count_without_runtime_payloads() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut bridge = HookBridge::from_config(PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::SlotAndCharacter,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        });

        let event_count = bridge
            .ingest_match_observation_capture_only(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("capture only");

        assert_eq!(event_count, 2);
        assert!(bridge.pipeline().coordinator().plugin().has_active_session());
    }

    #[test]
    fn runtime_summary_ingest_returns_compact_runtime_flags() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        let mut bridge = HookBridge::from_config(config);

        let summary = bridge
            .ingest_match_observation_runtime_summary_only(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("runtime summary");

        assert!(summary.event_count >= 2);
        assert!(summary.runtime_suggestion_present);
        assert!(
            summary.runtime_control_state_present
                || summary.runtime_hook_application_state_present
                || summary.runtime_suggestion_present
        );
    }

    #[test]
    fn hook_bridge_can_capture_explicit_semantic_events() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut bridge = HookBridge::from_config(PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: true,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagOnly,
            active_persona: Some("partner_style".to_string()),
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        });
        let events = bridge
            .ingest_semantic(&MockSemanticSource {
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: OpponentIdentity {
                    slot: PlayerSlot::P2,
                    tag: Some("Partner".to_string()),
                    character: Some("Mario".to_string()),
                },
                tick: RawEventTick {
                    frame_index: 10,
                    observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                    subject: CombatantId::Opponent,
                    event: RawSemanticEvent::HabitObservation {
                        habit: HabitKind::LandingShieldRate,
                        occurred: true,
                    },
                },
            })
            .expect("semantic event");

        assert!(matches!(
            events.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::EventCaptured { learned: true }
            ]
        ));
    }

    #[test]
    fn hook_bridge_can_write_raw_observation_traces() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut bridge = HookBridge::from_config(PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: true,
            profile_key_mode: ProfileKeyMode::TagOnly,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        });

        bridge
            .ingest_frame(&MockFrameSource {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("start");
        bridge
            .ingest_frame(&MockFrameSource {
                observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("learn");
        bridge
            .ingest_frame(&MockFrameSource {
                observed_at: datetime!(2026-03-06 00:00:00.048 UTC),
                phase: MatchPhase::Results,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 3,
                    match_time_ms: 48,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("finish");

        let trace_files = collect_jsonl_files(&temp.path().join("observations"));
        let trace = fs::read_to_string(trace_files.first().expect("trace file")).expect("trace");

        assert_eq!(trace_files.len(), 1);
        assert_eq!(trace.lines().count(), 3);
        assert!(trace.contains("\"record_type\":\"frame\""));
        assert!(trace.contains("\"phase\":\"results\""));
    }

    #[test]
    fn global_hook_bridge_can_ingest_extracted_observations() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        configure_global_hook_bridge(PluginConfig {
            data_root: temp.path().to_path_buf(),
            auto_capture_enabled: true,
            write_frame_telemetry: false,
            write_observation_traces: false,
            profile_key_mode: ProfileKeyMode::TagAndCharacter,
            active_persona: None,
            active_state_signal_manifest: None,
            runtime_candidate_source_mode: Default::default(),
            realism: adaptive_core::realism::RealismConfig::default(),
            ..PluginConfig::default()
        })
        .expect("configure global bridge");

        let start = ingest_global_match_observation(MatchObservation {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 1,
                match_time_ms: 16,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        })
        .expect("start");
        let learn = ingest_global_match_observation(MatchObservation {
            observed_at: datetime!(2026-03-06 00:00:00.032 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 2,
                match_time_ms: 32,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                ],
                ai_decision: None,
            },
        })
        .expect("learn");
        let finish = ingest_global_match_observation(MatchObservation {
            observed_at: datetime!(2026-03-06 00:00:00.048 UTC),
            phase: MatchPhase::Results,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 3,
                match_time_ms: 48,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 5.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        })
        .expect("finish");

        assert!(matches!(
            start.as_slice(),
            [
                CoordinatorEvent::MatchStarted { .. },
                CoordinatorEvent::FrameCaptured { updates: 0 }
            ]
        ));
        assert!(matches!(
            learn.as_slice(),
            [CoordinatorEvent::FrameCaptured { updates: 1 }]
        ));
        assert!(matches!(
            finish.as_slice(),
            [CoordinatorEvent::MatchEnded { .. }]
        ));
    }

    #[test]
    fn global_hook_bridge_can_ingest_frame_and_apply_to_target() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX
            .lock()
            .expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure global bridge");

        let start_source = MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index: 1,
                match_time_ms: 16,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        };
        let first = ingest_global_frame_with_runtime_suggestion(&start_source).expect("first ingest");
        let available_at_frame = first
            .runtime_suggestion
            .as_ref()
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("scheduled runtime suggestion");

        let mut target = adaptive_core::telemetry::InputSample {
            left_stick: adaptive_core::telemetry::StickPosition { x: -0.35, y: 0.0 },
            c_stick: None,
            held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
            pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
        };
        let applied = ingest_global_frame_and_apply_to_target(
            &MockFrameSource {
                observed_at: datetime!(2026-03-06 00:00:01.000 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: available_at_frame,
                    match_time_ms: available_at_frame * 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            },
            &mut target,
        )
        .expect("applied ingest");

        assert_eq!(
            applied
                .ingest_result
                .runtime_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            applied
                .applied_runtime_hook_application_state
                .as_ref()
                .and_then(|state| state.applied_output.frame_output.hook_input_decision.phase),
            Some(RuntimeFrameInputPhase::Activation)
        );
        assert!(target.held_buttons.is_empty());
        assert_eq!(
            target.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[test]
    fn hook_bridge_can_ingest_and_apply_runtime_hook_output_to_target() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        let mut bridge = HookBridge::from_config(config);

        let first = bridge
            .ingest_match_observation_with_runtime_suggestion(MatchObservation {
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                phase: MatchPhase::InGame,
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_identity: identity(),
                tick: RawFrameTick {
                    frame_index: 1,
                    match_time_ms: 16,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                    ],
                    ai_decision: None,
                },
            })
            .expect("first ingest");
        let available_at_frame = first
            .runtime_suggestion
            .as_ref()
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("scheduled runtime suggestion");

        let mut target = adaptive_core::telemetry::InputSample {
            left_stick: adaptive_core::telemetry::StickPosition { x: -0.35, y: 0.0 },
            c_stick: None,
            held_buttons: vec![adaptive_core::telemetry::DigitalButton::Shield],
            pressed_buttons: vec![adaptive_core::telemetry::DigitalButton::Jump],
        };
        let second = bridge
            .ingest_match_observation_and_apply_to_target(
                MatchObservation {
                    observed_at: datetime!(2026-03-06 00:00:01.000 UTC),
                    phase: MatchPhase::InGame,
                    stage: Some("battlefield".to_string()),
                    ai_character: Some("Captain Falcon".to_string()),
                    opponent_identity: identity(),
                    tick: RawFrameTick {
                        frame_index: available_at_frame,
                        match_time_ms: available_at_frame * 16,
                        fighters: vec![
                            fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                            fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
                        ],
                        ai_decision: None,
                    },
                },
                &mut target,
            )
            .expect("second ingest");

        assert_eq!(
            second
                .ingest_result
                .runtime_command
                .as_ref()
                .map(|command| command.action_id.as_str()),
            Some("frame_trap_jab")
        );
        assert_eq!(
            second
                .applied_runtime_hook_application_state
                .as_ref()
                .and_then(|state| state.applied_output.frame_output.hook_input_decision.phase),
            Some(RuntimeFrameInputPhase::Activation)
        );
        assert!(target.held_buttons.is_empty());
        assert_eq!(
            target.pressed_buttons,
            vec![adaptive_core::telemetry::DigitalButton::Attack]
        );
    }

    #[derive(Clone)]
    struct MockFrameSource {
        observed_at: time::OffsetDateTime,
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        tick: RawFrameTick,
    }

    impl HookFrameSource for MockFrameSource {
        fn observed_at(&self) -> time::OffsetDateTime {
            self.observed_at
        }

        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<String> {
            self.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.opponent_identity.clone()
        }

        fn frame_tick(&self) -> RawFrameTick {
            self.tick.clone()
        }
    }

    #[derive(Clone)]
    struct MockSemanticSource {
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        tick: RawEventTick,
    }

    impl HookSemanticSource for MockSemanticSource {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<String> {
            self.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.opponent_identity.clone()
        }

        fn event_tick(&self) -> RawEventTick {
            self.tick.clone()
        }
    }

    fn identity() -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Partner".to_string()),
            character: Some("Mario".to_string()),
        }
    }

    fn collect_jsonl_files(root: &Path) -> Vec<std::path::PathBuf> {
        let mut files = Vec::new();

        if !root.exists() {
            return files;
        }

        for entry in fs::read_dir(root).expect("read observations root") {
            let entry = entry.expect("entry");
            let path = entry.path();

            if path.is_dir() {
                files.extend(collect_jsonl_files(&path));
            } else if path.extension().and_then(|ext| ext.to_str()) == Some("jsonl") {
                files.push(path);
            }
        }

        files.sort();
        files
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

    fn runtime_manifest() -> StateSignalManifest {
        StateSignalManifest {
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
                    model_score: 0.91,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                }],
            }],
            live_watch_regions: vec![],
        }
    }
}
