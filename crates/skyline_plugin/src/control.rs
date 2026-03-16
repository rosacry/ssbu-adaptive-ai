use adaptive_core::telemetry::{
    DigitalButton, FacingDirection, InputSample, StickPosition,
};
use serde::Serialize;

use crate::session::{RuntimeActionCommand, RuntimeActionSuggestion};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeControlProfile {
    ReactivePressure,
    AntiAirIntercept,
    WhiffPunishBurst,
    SpacingReset,
    BurstPoke,
    StageHold,
    HardReadCommit,
    Custom,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeControlPrimitive {
    Jab,
    UpTilt,
    Grab,
    DashBack,
    Fair,
    HoldStage,
    PredictionCommit,
    Custom,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeMovementDirective {
    HoldNeutral,
    DashForwardBurst,
    DashBackReset,
    ShortHopForwardBurst,
    HoldStageSpace,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeControlIntent {
    pub command: RuntimeActionCommand,
    pub profile: RuntimeControlProfile,
    pub primitive: RuntimeControlPrimitive,
    pub movement: RuntimeMovementDirective,
    pub notes: &'static [&'static str],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeControlDispatch {
    pub queried_frame: u64,
    pub source_mode: crate::config::RuntimeCandidateSourceMode,
    pub action_id: String,
    pub profile: RuntimeControlProfile,
    pub primitive: RuntimeControlPrimitive,
    pub movement: RuntimeMovementDirective,
    pub available_at_frame: u64,
    pub committed_until_frame: u64,
    pub remaining_active_frames: u64,
    pub confidence: f32,
    pub notes: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeStickMode {
    Neutral,
    Advance,
    Retreat,
    UpCommit,
    ShortHopAdvance,
    HoldStageSpacing,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeInputRecipe {
    pub dispatch: RuntimeControlDispatch,
    pub stick_mode: RuntimeStickMode,
    pub c_stick_mode: Option<RuntimeStickMode>,
    pub held_buttons: Vec<DigitalButton>,
    pub pressed_buttons: Vec<DigitalButton>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeResolvedInputPlan {
    pub recipe: RuntimeInputRecipe,
    pub facing: FacingDirection,
    pub input: InputSample,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeFrameInputPhase {
    Activation,
    Sustain,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeFrameInputOverride {
    pub queried_frame: u64,
    pub action_id: String,
    pub available_at_frame: u64,
    pub committed_until_frame: u64,
    pub remaining_active_frames: u64,
    pub confidence: f32,
    pub phase: RuntimeFrameInputPhase,
    pub facing: FacingDirection,
    pub input: InputSample,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeInputApplicationMode {
    ReplaceAll,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeAppliedInputSample {
    pub queried_frame: u64,
    pub action_id: String,
    pub available_at_frame: u64,
    pub committed_until_frame: u64,
    pub remaining_active_frames: u64,
    pub confidence: f32,
    pub phase: RuntimeFrameInputPhase,
    pub facing: FacingDirection,
    pub application_mode: RuntimeInputApplicationMode,
    pub base_input: InputSample,
    pub effective_input: InputSample,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeControlState {
    pub queried_frame: u64,
    pub suggestion: RuntimeActionSuggestion,
    pub claimed_command: Option<RuntimeActionCommand>,
    pub active_command: Option<RuntimeActionCommand>,
    pub control_intent: Option<RuntimeControlIntent>,
    pub control_dispatch: Option<RuntimeControlDispatch>,
    pub input_recipe: Option<RuntimeInputRecipe>,
    pub resolved_input_plan: Option<RuntimeResolvedInputPlan>,
    pub frame_input_override: Option<RuntimeFrameInputOverride>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeAppliedControlState {
    pub control_state: RuntimeControlState,
    pub applied_input_sample: RuntimeAppliedInputSample,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeHookInputDecision {
    pub queried_frame: u64,
    pub facing: FacingDirection,
    pub base_input: InputSample,
    pub effective_input: InputSample,
    pub override_applied: bool,
    pub application_mode: Option<RuntimeInputApplicationMode>,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
    pub applied_control_state: Option<RuntimeAppliedControlState>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeHookInputMode {
    Passthrough,
    ReplaceAll,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeHookInputOverridePacket {
    pub queried_frame: u64,
    pub facing: FacingDirection,
    pub mode: RuntimeHookInputMode,
    pub input_to_apply: InputSample,
    pub override_applied: bool,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
    pub applied_control_state: Option<RuntimeAppliedControlState>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeHookInputFieldPatch {
    pub queried_frame: u64,
    pub facing: FacingDirection,
    pub mode: RuntimeHookInputMode,
    pub left_stick: Option<StickPosition>,
    pub c_stick: Option<Option<StickPosition>>,
    pub held_buttons: Option<Vec<DigitalButton>>,
    pub pressed_buttons: Option<Vec<DigitalButton>>,
    pub override_applied: bool,
    pub action_id: Option<String>,
    pub phase: Option<RuntimeFrameInputPhase>,
    pub applied_control_state: Option<RuntimeAppliedControlState>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeHookFrameOutput {
    pub queried_frame: u64,
    pub facing: FacingDirection,
    pub control_state: Option<RuntimeControlState>,
    pub hook_input_decision: RuntimeHookInputDecision,
    pub hook_input_override_packet: RuntimeHookInputOverridePacket,
    pub hook_input_field_patch: RuntimeHookInputFieldPatch,
}

pub trait RuntimeHookInputTarget {
    fn set_left_stick(&mut self, stick: StickPosition);
    fn set_c_stick(&mut self, stick: Option<StickPosition>);
    fn set_held_buttons(&mut self, buttons: &[DigitalButton]);
    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]);
}

pub trait RuntimeHookInputBuffer: RuntimeHookInputTarget {
    fn snapshot_input(&self) -> InputSample;
}

impl RuntimeHookInputTarget for InputSample {
    fn set_left_stick(&mut self, stick: StickPosition) {
        self.left_stick = stick;
    }

    fn set_c_stick(&mut self, stick: Option<StickPosition>) {
        self.c_stick = stick;
    }

    fn set_held_buttons(&mut self, buttons: &[DigitalButton]) {
        self.held_buttons = buttons.to_vec();
    }

    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]) {
        self.pressed_buttons = buttons.to_vec();
    }
}

impl RuntimeHookInputBuffer for InputSample {
    fn snapshot_input(&self) -> InputSample {
        self.clone()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeAppliedHookFrameOutput {
    pub frame_output: RuntimeHookFrameOutput,
    pub override_applied: bool,
    pub resulting_input: InputSample,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RuntimeHookApplicationState {
    pub frame_output: RuntimeHookFrameOutput,
    pub field_patch: RuntimeHookInputFieldPatch,
    pub applied_output: RuntimeAppliedHookFrameOutput,
}

pub fn runtime_control_intent_from_command(
    command: RuntimeActionCommand,
) -> RuntimeControlIntent {
    let (profile, primitive, movement, notes) = match command.action_id.as_str() {
        "frame_trap_jab" => (
            RuntimeControlProfile::ReactivePressure,
            RuntimeControlPrimitive::Jab,
            RuntimeMovementDirective::HoldNeutral,
            &["grounded_frame_trap", "low_commitment"][..],
        ),
        "anti_air_uptilt" => (
            RuntimeControlProfile::AntiAirIntercept,
            RuntimeControlPrimitive::UpTilt,
            RuntimeMovementDirective::HoldNeutral,
            &["anti_air", "vertical_intercept"][..],
        ),
        "whiff_punish_dash_grab" => (
            RuntimeControlProfile::WhiffPunishBurst,
            RuntimeControlPrimitive::Grab,
            RuntimeMovementDirective::DashForwardBurst,
            &["whiff_punish", "burst_forward"][..],
        ),
        "pressure_reset_dash_back" => (
            RuntimeControlProfile::SpacingReset,
            RuntimeControlPrimitive::DashBack,
            RuntimeMovementDirective::DashBackReset,
            &["reset_pressure", "spacing_reset"][..],
        ),
        "burst_poke_fair" => (
            RuntimeControlProfile::BurstPoke,
            RuntimeControlPrimitive::Fair,
            RuntimeMovementDirective::ShortHopForwardBurst,
            &["burst_poke", "aerial"][..],
        ),
        "hold_stage" => (
            RuntimeControlProfile::StageHold,
            RuntimeControlPrimitive::HoldStage,
            RuntimeMovementDirective::HoldStageSpace,
            &["space_denial", "hold_stage"][..],
        ),
        "prediction_read" => (
            RuntimeControlProfile::HardReadCommit,
            RuntimeControlPrimitive::PredictionCommit,
            RuntimeMovementDirective::DashForwardBurst,
            &["hard_read", "prediction_only"][..],
        ),
        _ => (
            RuntimeControlProfile::Custom,
            RuntimeControlPrimitive::Custom,
            RuntimeMovementDirective::HoldNeutral,
            &["unmapped_action"][..],
        ),
    };

    RuntimeControlIntent {
        command,
        profile,
        primitive,
        movement,
        notes,
    }
}

pub fn runtime_input_recipe_from_dispatch(
    dispatch: RuntimeControlDispatch,
) -> RuntimeInputRecipe {
    let (stick_mode, c_stick_mode, held_buttons, pressed_buttons) = match dispatch.primitive {
        RuntimeControlPrimitive::Jab => (
            RuntimeStickMode::Neutral,
            None,
            Vec::new(),
            vec![DigitalButton::Attack],
        ),
        RuntimeControlPrimitive::UpTilt => (
            RuntimeStickMode::UpCommit,
            None,
            Vec::new(),
            vec![DigitalButton::Attack],
        ),
        RuntimeControlPrimitive::Grab => (
            RuntimeStickMode::Advance,
            None,
            Vec::new(),
            vec![DigitalButton::Grab],
        ),
        RuntimeControlPrimitive::DashBack => (
            RuntimeStickMode::Retreat,
            None,
            Vec::new(),
            Vec::new(),
        ),
        RuntimeControlPrimitive::Fair => (
            RuntimeStickMode::ShortHopAdvance,
            None,
            Vec::new(),
            vec![DigitalButton::Jump, DigitalButton::Attack],
        ),
        RuntimeControlPrimitive::HoldStage => (
            RuntimeStickMode::HoldStageSpacing,
            None,
            vec![DigitalButton::Shield],
            Vec::new(),
        ),
        RuntimeControlPrimitive::PredictionCommit => (
            RuntimeStickMode::Advance,
            None,
            Vec::new(),
            vec![DigitalButton::Attack],
        ),
        RuntimeControlPrimitive::Custom => (
            RuntimeStickMode::Neutral,
            None,
            Vec::new(),
            Vec::new(),
        ),
    };

    RuntimeInputRecipe {
        dispatch,
        stick_mode,
        c_stick_mode,
        held_buttons,
        pressed_buttons,
    }
}

pub fn runtime_control_dispatch_from_intent(
    intent: RuntimeControlIntent,
    frame_index: u64,
) -> RuntimeControlDispatch {
    let RuntimeControlIntent {
        command,
        profile,
        primitive,
        movement,
        notes,
    } = intent;
    let RuntimeActionCommand {
        source_mode,
        action_id,
        available_at_frame,
        committed_until_frame,
        confidence,
        ..
    } = command;

    RuntimeControlDispatch {
        queried_frame: frame_index,
        source_mode,
        action_id,
        profile,
        primitive,
        movement,
        available_at_frame,
        committed_until_frame,
        remaining_active_frames: committed_until_frame.saturating_sub(frame_index),
        confidence,
        notes,
    }
}

pub fn runtime_resolved_input_plan_from_recipe(
    recipe: RuntimeInputRecipe,
    facing: FacingDirection,
) -> RuntimeResolvedInputPlan {
    let RuntimeInputRecipe {
        dispatch,
        stick_mode,
        c_stick_mode,
        held_buttons,
        pressed_buttons,
    } = recipe;
    let left_stick = resolve_stick_position(stick_mode, facing);
    let c_stick = c_stick_mode.map(|mode| resolve_stick_position(mode, facing));
    let input = InputSample {
        left_stick,
        c_stick,
        held_buttons,
        pressed_buttons,
    };

    RuntimeResolvedInputPlan {
        recipe: RuntimeInputRecipe {
            dispatch,
            stick_mode,
            c_stick_mode,
            held_buttons: input.held_buttons.clone(),
            pressed_buttons: input.pressed_buttons.clone(),
        },
        facing,
        input,
    }
}

pub fn runtime_frame_input_override_from_resolved_plan(
    plan: RuntimeResolvedInputPlan,
    phase: RuntimeFrameInputPhase,
) -> RuntimeFrameInputOverride {
    let RuntimeResolvedInputPlan { recipe, facing, input } = plan;
    let RuntimeInputRecipe { dispatch, .. } = recipe;
    let RuntimeControlDispatch {
        queried_frame,
        action_id,
        available_at_frame,
        committed_until_frame,
        remaining_active_frames,
        confidence,
        ..
    } = dispatch;
    let mut input = input;
    if phase == RuntimeFrameInputPhase::Sustain {
        input.pressed_buttons.clear();
    }

    RuntimeFrameInputOverride {
        queried_frame,
        action_id,
        available_at_frame,
        committed_until_frame,
        remaining_active_frames,
        confidence,
        phase,
        facing,
        input,
    }
}

pub fn runtime_frame_input_override_from_resolved_plan_ref(
    plan: &RuntimeResolvedInputPlan,
    phase: RuntimeFrameInputPhase,
) -> RuntimeFrameInputOverride {
    let dispatch = &plan.recipe.dispatch;
    let mut input = plan.input.clone();
    if phase == RuntimeFrameInputPhase::Sustain {
        input.pressed_buttons.clear();
    }

    RuntimeFrameInputOverride {
        queried_frame: dispatch.queried_frame,
        action_id: dispatch.action_id.clone(),
        available_at_frame: dispatch.available_at_frame,
        committed_until_frame: dispatch.committed_until_frame,
        remaining_active_frames: dispatch.remaining_active_frames,
        confidence: dispatch.confidence,
        phase,
        facing: plan.facing,
        input,
    }
}

pub fn apply_runtime_frame_input_override(
    base_input: InputSample,
    frame_override: RuntimeFrameInputOverride,
) -> RuntimeAppliedInputSample {
    RuntimeAppliedInputSample {
        queried_frame: frame_override.queried_frame,
        action_id: frame_override.action_id,
        available_at_frame: frame_override.available_at_frame,
        committed_until_frame: frame_override.committed_until_frame,
        remaining_active_frames: frame_override.remaining_active_frames,
        confidence: frame_override.confidence,
        phase: frame_override.phase,
        facing: frame_override.facing,
        application_mode: RuntimeInputApplicationMode::ReplaceAll,
        base_input,
        effective_input: frame_override.input,
    }
}

pub fn runtime_applied_control_state_from_parts(
    control_state: RuntimeControlState,
    applied_input_sample: RuntimeAppliedInputSample,
) -> RuntimeAppliedControlState {
    RuntimeAppliedControlState {
        control_state,
        applied_input_sample,
    }
}

pub fn runtime_hook_input_decision_from_parts(
    queried_frame: u64,
    facing: FacingDirection,
    base_input: InputSample,
    applied_control_state: Option<RuntimeAppliedControlState>,
) -> RuntimeHookInputDecision {
    let effective_input = applied_control_state
        .as_ref()
        .map(|state| state.applied_input_sample.effective_input.clone())
        .unwrap_or_else(|| base_input.clone());
    let application_mode = applied_control_state
        .as_ref()
        .map(|state| state.applied_input_sample.application_mode);
    let action_id = applied_control_state
        .as_ref()
        .map(|state| state.applied_input_sample.action_id.clone());
    let phase = applied_control_state
        .as_ref()
        .map(|state| state.applied_input_sample.phase);

    RuntimeHookInputDecision {
        queried_frame,
        facing,
        base_input,
        effective_input,
        override_applied: applied_control_state.is_some(),
        application_mode,
        action_id,
        phase,
        applied_control_state,
    }
}

pub fn runtime_hook_input_override_packet_from_decision(
    decision: RuntimeHookInputDecision,
) -> RuntimeHookInputOverridePacket {
    RuntimeHookInputOverridePacket {
        queried_frame: decision.queried_frame,
        facing: decision.facing,
        mode: if decision.override_applied {
            RuntimeHookInputMode::ReplaceAll
        } else {
            RuntimeHookInputMode::Passthrough
        },
        input_to_apply: decision.effective_input,
        override_applied: decision.override_applied,
        action_id: decision.action_id,
        phase: decision.phase,
        applied_control_state: decision.applied_control_state,
    }
}

pub fn runtime_hook_input_field_patch_from_override_packet(
    packet: RuntimeHookInputOverridePacket,
) -> RuntimeHookInputFieldPatch {
    let (left_stick, c_stick, held_buttons, pressed_buttons) = match packet.mode {
        RuntimeHookInputMode::Passthrough => (None, None, None, None),
        RuntimeHookInputMode::ReplaceAll => (
            Some(packet.input_to_apply.left_stick),
            Some(packet.input_to_apply.c_stick),
            Some(packet.input_to_apply.held_buttons.clone()),
            Some(packet.input_to_apply.pressed_buttons.clone()),
        ),
    };

    RuntimeHookInputFieldPatch {
        queried_frame: packet.queried_frame,
        facing: packet.facing,
        mode: packet.mode,
        left_stick,
        c_stick,
        held_buttons,
        pressed_buttons,
        override_applied: packet.override_applied,
        action_id: packet.action_id,
        phase: packet.phase,
        applied_control_state: packet.applied_control_state,
    }
}

pub fn runtime_hook_frame_output_from_parts(
    control_state: Option<RuntimeControlState>,
    hook_input_decision: RuntimeHookInputDecision,
) -> RuntimeHookFrameOutput {
    let queried_frame = hook_input_decision.queried_frame;
    let facing = hook_input_decision.facing;
    let hook_input_override_packet =
        runtime_hook_input_override_packet_from_decision(hook_input_decision.clone());
    let hook_input_field_patch =
        runtime_hook_input_field_patch_from_override_packet(hook_input_override_packet.clone());

    RuntimeHookFrameOutput {
        queried_frame,
        facing,
        control_state,
        hook_input_decision,
        hook_input_override_packet,
        hook_input_field_patch,
    }
}

pub fn apply_runtime_hook_input_field_patch<T>(
    target: &mut T,
    patch: &RuntimeHookInputFieldPatch,
) -> bool
where
    T: RuntimeHookInputTarget + ?Sized,
{
    match patch.mode {
        RuntimeHookInputMode::Passthrough => false,
        RuntimeHookInputMode::ReplaceAll => {
            if let Some(left_stick) = patch.left_stick {
                target.set_left_stick(left_stick);
            }
            if let Some(c_stick) = patch.c_stick {
                target.set_c_stick(c_stick);
            }
            if let Some(held_buttons) = patch.held_buttons.as_ref() {
                target.set_held_buttons(held_buttons);
            }
            if let Some(pressed_buttons) = patch.pressed_buttons.as_ref() {
                target.set_pressed_buttons(pressed_buttons);
            }
            true
        }
    }
}

pub fn apply_runtime_hook_input_override_packet<T>(
    target: &mut T,
    packet: &RuntimeHookInputOverridePacket,
) -> bool
where
    T: RuntimeHookInputTarget + ?Sized,
{
    let patch =
        runtime_hook_input_field_patch_from_override_packet(packet.clone());
    apply_runtime_hook_input_field_patch(target, &patch)
}

pub fn apply_runtime_hook_frame_output<T>(
    target: &mut T,
    output: &RuntimeHookFrameOutput,
) -> bool
where
    T: RuntimeHookInputTarget + ?Sized,
{
    apply_runtime_hook_input_field_patch(target, &output.hook_input_field_patch)
}

pub fn apply_runtime_hook_frame_output_to_target<T>(
    target: &mut T,
    output: RuntimeHookFrameOutput,
) -> RuntimeAppliedHookFrameOutput
where
    T: RuntimeHookInputBuffer + ?Sized,
{
    let override_applied = apply_runtime_hook_frame_output(target, &output);

    RuntimeAppliedHookFrameOutput {
        frame_output: output,
        override_applied,
        resulting_input: target.snapshot_input(),
    }
}

pub fn apply_runtime_hook_frame_output_to_target_with_state<T>(
    target: &mut T,
    output: RuntimeHookFrameOutput,
) -> RuntimeHookApplicationState
where
    T: RuntimeHookInputBuffer + ?Sized,
{
    runtime_hook_application_state_from_applied_frame_output(
        apply_runtime_hook_frame_output_to_target(target, output),
    )
}

pub fn runtime_hook_application_state_from_applied_frame_output(
    applied_output: RuntimeAppliedHookFrameOutput,
) -> RuntimeHookApplicationState {
    let field_patch = applied_output.frame_output.hook_input_field_patch.clone();
    let frame_output = applied_output.frame_output.clone();

    RuntimeHookApplicationState {
        frame_output,
        field_patch,
        applied_output,
    }
}

fn resolve_stick_position(mode: RuntimeStickMode, facing: FacingDirection) -> StickPosition {
    match mode {
        RuntimeStickMode::Neutral => StickPosition { x: 0.0, y: 0.0 },
        RuntimeStickMode::Advance => StickPosition {
            x: horizontal_toward_opponent(facing),
            y: 0.0,
        },
        RuntimeStickMode::Retreat => StickPosition {
            x: -horizontal_toward_opponent(facing),
            y: 0.0,
        },
        RuntimeStickMode::UpCommit => StickPosition { x: 0.0, y: 0.85 },
        RuntimeStickMode::ShortHopAdvance => StickPosition {
            x: horizontal_toward_opponent(facing),
            y: 0.65,
        },
        RuntimeStickMode::HoldStageSpacing => StickPosition {
            x: 0.0,
            y: 0.0,
        },
    }
}

fn horizontal_toward_opponent(facing: FacingDirection) -> f32 {
    match facing {
        FacingDirection::Left => -0.85,
        FacingDirection::Right => 0.85,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::RuntimeCandidateSourceMode, session::RuntimeActionCommand};

    #[test]
    fn known_runtime_action_maps_to_control_intent() {
        let intent = runtime_control_intent_from_command(RuntimeActionCommand {
            queried_frame: 120,
            source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
            action_id: "frame_trap_jab".to_string(),
            available_at_frame: 124,
            committed_until_frame: 133,
            confidence: 0.91,
        });

        assert_eq!(intent.profile, RuntimeControlProfile::ReactivePressure);
        assert_eq!(intent.primitive, RuntimeControlPrimitive::Jab);
        assert_eq!(intent.movement, RuntimeMovementDirective::HoldNeutral);
        assert!(intent.notes.contains(&"grounded_frame_trap"));
    }

    #[test]
    fn control_dispatch_carries_remaining_active_window() {
        let dispatch = runtime_control_dispatch_from_intent(
            runtime_control_intent_from_command(RuntimeActionCommand {
                queried_frame: 120,
                source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                action_id: "frame_trap_jab".to_string(),
                available_at_frame: 124,
                committed_until_frame: 133,
                confidence: 0.91,
            }),
            124,
        );

        assert_eq!(dispatch.action_id, "frame_trap_jab");
        assert_eq!(dispatch.profile, RuntimeControlProfile::ReactivePressure);
        assert_eq!(dispatch.remaining_active_frames, 9);
        assert_eq!(dispatch.available_at_frame, 124);
        assert_eq!(dispatch.committed_until_frame, 133);
    }

    #[test]
    fn input_recipe_maps_whiff_punish_dash_grab_to_advance_grab() {
        let recipe = runtime_input_recipe_from_dispatch(RuntimeControlDispatch {
            queried_frame: 124,
            source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
            action_id: "whiff_punish_dash_grab".to_string(),
            profile: RuntimeControlProfile::WhiffPunishBurst,
            primitive: RuntimeControlPrimitive::Grab,
            movement: RuntimeMovementDirective::DashForwardBurst,
            available_at_frame: 124,
            committed_until_frame: 136,
            remaining_active_frames: 12,
            confidence: 0.88,
            notes: &["whiff_punish"],
        });

        assert_eq!(recipe.stick_mode, RuntimeStickMode::Advance);
        assert_eq!(recipe.pressed_buttons, vec![DigitalButton::Grab]);
        assert!(recipe.held_buttons.is_empty());
    }

    #[test]
    fn resolved_input_plan_uses_facing_for_advance_and_retreat() {
        let plan = runtime_resolved_input_plan_from_recipe(
            RuntimeInputRecipe {
                dispatch: RuntimeControlDispatch {
                    queried_frame: 124,
                    source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                    action_id: "whiff_punish_dash_grab".to_string(),
                    profile: RuntimeControlProfile::WhiffPunishBurst,
                    primitive: RuntimeControlPrimitive::Grab,
                    movement: RuntimeMovementDirective::DashForwardBurst,
                    available_at_frame: 124,
                    committed_until_frame: 136,
                    remaining_active_frames: 12,
                    confidence: 0.88,
                    notes: &["whiff_punish"],
                },
                stick_mode: RuntimeStickMode::Advance,
                c_stick_mode: None,
                held_buttons: Vec::new(),
                pressed_buttons: vec![DigitalButton::Grab],
            },
            FacingDirection::Left,
        );

        assert_eq!(plan.input.left_stick.x, -0.85);
        assert_eq!(plan.input.left_stick.y, 0.0);
        assert_eq!(plan.input.pressed_buttons, vec![DigitalButton::Grab]);
    }

    #[test]
    fn frame_input_override_keeps_pressed_buttons_on_activation() {
        let override_plan = runtime_frame_input_override_from_resolved_plan(
            runtime_resolved_input_plan_from_recipe(
                RuntimeInputRecipe {
                    dispatch: RuntimeControlDispatch {
                        queried_frame: 124,
                        source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                        action_id: "frame_trap_jab".to_string(),
                        profile: RuntimeControlProfile::ReactivePressure,
                        primitive: RuntimeControlPrimitive::Jab,
                        movement: RuntimeMovementDirective::HoldNeutral,
                        available_at_frame: 124,
                        committed_until_frame: 136,
                        remaining_active_frames: 12,
                        confidence: 0.88,
                        notes: &["grounded_frame_trap"],
                    },
                    stick_mode: RuntimeStickMode::Neutral,
                    c_stick_mode: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                FacingDirection::Right,
            ),
            RuntimeFrameInputPhase::Activation,
        );

        assert_eq!(override_plan.phase, RuntimeFrameInputPhase::Activation);
        assert_eq!(override_plan.input.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn frame_input_override_from_ref_matches_owned_builder() {
        let plan = runtime_resolved_input_plan_from_recipe(
            RuntimeInputRecipe {
                dispatch: RuntimeControlDispatch {
                    queried_frame: 125,
                    source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                    action_id: "frame_trap_jab".to_string(),
                    profile: RuntimeControlProfile::ReactivePressure,
                    primitive: RuntimeControlPrimitive::Jab,
                    movement: RuntimeMovementDirective::HoldNeutral,
                    available_at_frame: 124,
                    committed_until_frame: 136,
                    remaining_active_frames: 11,
                    confidence: 0.88,
                    notes: &["grounded_frame_trap"],
                },
                stick_mode: RuntimeStickMode::Neutral,
                c_stick_mode: None,
                held_buttons: Vec::new(),
                pressed_buttons: vec![DigitalButton::Attack],
            },
            FacingDirection::Right,
        );

        let owned = runtime_frame_input_override_from_resolved_plan(
            plan.clone(),
            RuntimeFrameInputPhase::Sustain,
        );
        let borrowed = runtime_frame_input_override_from_resolved_plan_ref(
            &plan,
            RuntimeFrameInputPhase::Sustain,
        );

        assert_eq!(borrowed, owned);
        assert_eq!(plan.input.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn frame_input_override_clears_pressed_buttons_on_sustain() {
        let override_plan = runtime_frame_input_override_from_resolved_plan(
            runtime_resolved_input_plan_from_recipe(
                RuntimeInputRecipe {
                    dispatch: RuntimeControlDispatch {
                        queried_frame: 125,
                        source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                        action_id: "frame_trap_jab".to_string(),
                        profile: RuntimeControlProfile::ReactivePressure,
                        primitive: RuntimeControlPrimitive::Jab,
                        movement: RuntimeMovementDirective::HoldNeutral,
                        available_at_frame: 124,
                        committed_until_frame: 136,
                        remaining_active_frames: 11,
                        confidence: 0.88,
                        notes: &["grounded_frame_trap"],
                    },
                    stick_mode: RuntimeStickMode::Neutral,
                    c_stick_mode: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                FacingDirection::Right,
            ),
            RuntimeFrameInputPhase::Sustain,
        );

        assert_eq!(override_plan.phase, RuntimeFrameInputPhase::Sustain);
        assert!(override_plan.input.pressed_buttons.is_empty());
    }

    #[test]
    fn apply_runtime_frame_input_override_replaces_base_input_sample() {
        let applied = apply_runtime_frame_input_override(
            InputSample {
                left_stick: StickPosition { x: 0.6, y: 0.0 },
                c_stick: Some(StickPosition { x: 0.0, y: -1.0 }),
                held_buttons: vec![DigitalButton::Shield],
                pressed_buttons: vec![DigitalButton::Jump],
            },
            runtime_frame_input_override_from_resolved_plan(
                runtime_resolved_input_plan_from_recipe(
                    RuntimeInputRecipe {
                        dispatch: RuntimeControlDispatch {
                            queried_frame: 124,
                            source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                            action_id: "frame_trap_jab".to_string(),
                            profile: RuntimeControlProfile::ReactivePressure,
                            primitive: RuntimeControlPrimitive::Jab,
                            movement: RuntimeMovementDirective::HoldNeutral,
                            available_at_frame: 124,
                            committed_until_frame: 136,
                            remaining_active_frames: 12,
                            confidence: 0.88,
                            notes: &["grounded_frame_trap"],
                        },
                        stick_mode: RuntimeStickMode::Neutral,
                        c_stick_mode: None,
                        held_buttons: Vec::new(),
                        pressed_buttons: vec![DigitalButton::Attack],
                    },
                    FacingDirection::Right,
                ),
                RuntimeFrameInputPhase::Activation,
            ),
        );

        assert_eq!(applied.application_mode, RuntimeInputApplicationMode::ReplaceAll);
        assert_eq!(applied.base_input.left_stick.x, 0.6);
        assert_eq!(applied.base_input.held_buttons, vec![DigitalButton::Shield]);
        assert_eq!(applied.effective_input.left_stick.x, 0.0);
        assert_eq!(applied.effective_input.c_stick, None);
        assert!(applied.effective_input.held_buttons.is_empty());
        assert_eq!(applied.effective_input.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn runtime_applied_control_state_from_parts_bundles_control_and_input() {
        let control_state = RuntimeControlState {
            queried_frame: 124,
            suggestion: RuntimeActionSuggestion {
                queried_frame: 124,
                source_mode: RuntimeCandidateSourceMode::ManifestGenerated,
                state: crate::session::RuntimeSuggestionState::Active,
                action_id: Some("frame_trap_jab".to_string()),
                available_at_frame: Some(124),
                committed_until_frame: Some(136),
                confidence: Some(0.88),
            },
            claimed_command: None,
            active_command: None,
            control_intent: None,
            control_dispatch: None,
            input_recipe: None,
            resolved_input_plan: None,
            frame_input_override: None,
        };
        let applied_input_sample = RuntimeAppliedInputSample {
            queried_frame: 124,
            action_id: "frame_trap_jab".to_string(),
            available_at_frame: 124,
            committed_until_frame: 136,
            remaining_active_frames: 12,
            confidence: 0.88,
            phase: RuntimeFrameInputPhase::Activation,
            facing: FacingDirection::Right,
            application_mode: RuntimeInputApplicationMode::ReplaceAll,
            base_input: InputSample {
                left_stick: StickPosition { x: 0.0, y: 0.0 },
                c_stick: None,
                held_buttons: Vec::new(),
                pressed_buttons: Vec::new(),
            },
            effective_input: InputSample {
                left_stick: StickPosition { x: 0.0, y: 0.0 },
                c_stick: None,
                held_buttons: Vec::new(),
                pressed_buttons: vec![DigitalButton::Attack],
            },
        };

        let bundled = runtime_applied_control_state_from_parts(
            control_state.clone(),
            applied_input_sample.clone(),
        );

        assert_eq!(bundled.control_state, control_state);
        assert_eq!(bundled.applied_input_sample, applied_input_sample);
    }

    #[test]
    fn runtime_hook_input_decision_from_parts_passes_through_without_override() {
        let base_input = InputSample {
            left_stick: StickPosition { x: 0.25, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: Vec::new(),
        };

        let decision = runtime_hook_input_decision_from_parts(
            120,
            FacingDirection::Left,
            base_input.clone(),
            None,
        );

        assert!(!decision.override_applied);
        assert_eq!(decision.base_input, base_input);
        assert_eq!(decision.effective_input, base_input);
        assert!(decision.action_id.is_none());
        assert!(decision.phase.is_none());
    }

    #[test]
    fn runtime_hook_input_decision_from_parts_uses_applied_control_override() {
        let base_input = InputSample {
            left_stick: StickPosition { x: 0.25, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: Vec::new(),
        };
        let applied_control_state = runtime_applied_control_state_from_parts(
            RuntimeControlState {
                queried_frame: 124,
                suggestion: RuntimeActionSuggestion {
                    queried_frame: 124,
                    source_mode: crate::config::RuntimeCandidateSourceMode::ManifestGenerated,
                    state: crate::session::RuntimeSuggestionState::Active,
                    action_id: Some("frame_trap_jab".to_string()),
                    available_at_frame: Some(124),
                    committed_until_frame: Some(136),
                    confidence: Some(0.88),
                },
                claimed_command: None,
                active_command: None,
                control_intent: None,
                control_dispatch: None,
                input_recipe: None,
                resolved_input_plan: None,
                frame_input_override: None,
            },
            RuntimeAppliedInputSample {
                queried_frame: 124,
                action_id: "frame_trap_jab".to_string(),
                available_at_frame: 124,
                committed_until_frame: 136,
                remaining_active_frames: 12,
                confidence: 0.88,
                phase: RuntimeFrameInputPhase::Activation,
                facing: FacingDirection::Right,
                application_mode: RuntimeInputApplicationMode::ReplaceAll,
                base_input: base_input.clone(),
                effective_input: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
            },
        );

        let decision = runtime_hook_input_decision_from_parts(
            124,
            FacingDirection::Right,
            base_input,
            Some(applied_control_state),
        );

        assert!(decision.override_applied);
        assert_eq!(decision.action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(decision.phase, Some(RuntimeFrameInputPhase::Activation));
        assert_eq!(decision.effective_input.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn runtime_hook_input_override_packet_from_decision_passes_through_input() {
        let decision = runtime_hook_input_decision_from_parts(
            120,
            FacingDirection::Left,
            InputSample {
                left_stick: StickPosition { x: 0.25, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Shield],
                pressed_buttons: Vec::new(),
            },
            None,
        );

        let packet = runtime_hook_input_override_packet_from_decision(decision);

        assert_eq!(packet.mode, RuntimeHookInputMode::Passthrough);
        assert!(!packet.override_applied);
        assert_eq!(packet.input_to_apply.left_stick.x, 0.25);
        assert_eq!(packet.input_to_apply.held_buttons, vec![DigitalButton::Shield]);
        assert!(packet.action_id.is_none());
        assert!(packet.phase.is_none());
    }

    #[test]
    fn runtime_hook_input_override_packet_from_decision_uses_override_input() {
        let base_input = InputSample {
            left_stick: StickPosition { x: 0.25, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: Vec::new(),
        };
        let decision = runtime_hook_input_decision_from_parts(
            124,
            FacingDirection::Right,
            base_input,
            Some(runtime_applied_control_state_from_parts(
                RuntimeControlState {
                    queried_frame: 124,
                    suggestion: RuntimeActionSuggestion {
                        queried_frame: 124,
                        source_mode: crate::config::RuntimeCandidateSourceMode::ManifestGenerated,
                        state: crate::session::RuntimeSuggestionState::Active,
                        action_id: Some("frame_trap_jab".to_string()),
                        available_at_frame: Some(124),
                        committed_until_frame: Some(136),
                        confidence: Some(0.88),
                    },
                    claimed_command: None,
                    active_command: None,
                    control_intent: None,
                    control_dispatch: None,
                    input_recipe: None,
                    resolved_input_plan: None,
                    frame_input_override: None,
                },
                RuntimeAppliedInputSample {
                    queried_frame: 124,
                    action_id: "frame_trap_jab".to_string(),
                    available_at_frame: 124,
                    committed_until_frame: 136,
                    remaining_active_frames: 12,
                    confidence: 0.88,
                    phase: RuntimeFrameInputPhase::Activation,
                    facing: FacingDirection::Right,
                    application_mode: RuntimeInputApplicationMode::ReplaceAll,
                    base_input: InputSample {
                        left_stick: StickPosition { x: 0.25, y: 0.0 },
                        c_stick: None,
                        held_buttons: vec![DigitalButton::Shield],
                        pressed_buttons: Vec::new(),
                    },
                    effective_input: InputSample {
                        left_stick: StickPosition { x: 0.0, y: 0.0 },
                        c_stick: None,
                        held_buttons: Vec::new(),
                        pressed_buttons: vec![DigitalButton::Attack],
                    },
                },
            )),
        );

        let packet = runtime_hook_input_override_packet_from_decision(decision);

        assert_eq!(packet.mode, RuntimeHookInputMode::ReplaceAll);
        assert!(packet.override_applied);
        assert_eq!(packet.action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(packet.phase, Some(RuntimeFrameInputPhase::Activation));
        assert_eq!(packet.input_to_apply.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn runtime_hook_input_field_patch_from_override_packet_replaces_all_fields() {
        let patch =
            runtime_hook_input_field_patch_from_override_packet(RuntimeHookInputOverridePacket {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                input_to_apply: InputSample {
                    left_stick: StickPosition { x: 0.85, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![DigitalButton::Grab],
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            });

        assert_eq!(patch.mode, RuntimeHookInputMode::ReplaceAll);
        assert_eq!(patch.left_stick, Some(StickPosition { x: 0.85, y: 0.0 }));
        assert_eq!(patch.c_stick, Some(None));
        assert_eq!(patch.held_buttons, Some(vec![DigitalButton::Grab]));
        assert_eq!(patch.pressed_buttons, Some(vec![DigitalButton::Attack]));
        assert!(patch.override_applied);
        assert_eq!(patch.action_id.as_deref(), Some("frame_trap_jab"));
    }

    #[test]
    fn runtime_hook_input_field_patch_from_override_packet_passes_through_without_writes() {
        let patch =
            runtime_hook_input_field_patch_from_override_packet(RuntimeHookInputOverridePacket {
                queried_frame: 120,
                facing: FacingDirection::Left,
                mode: RuntimeHookInputMode::Passthrough,
                input_to_apply: InputSample {
                    left_stick: StickPosition { x: 0.25, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![DigitalButton::Shield],
                    pressed_buttons: Vec::new(),
                },
                override_applied: false,
                action_id: None,
                phase: None,
                applied_control_state: None,
            });

        assert_eq!(patch.mode, RuntimeHookInputMode::Passthrough);
        assert_eq!(patch.left_stick, None);
        assert_eq!(patch.c_stick, None);
        assert_eq!(patch.held_buttons, None);
        assert_eq!(patch.pressed_buttons, None);
        assert!(!patch.override_applied);
    }

    #[test]
    fn runtime_hook_frame_output_from_parts_bundles_state_decision_and_packet() {
        let control_state = RuntimeControlState {
            queried_frame: 124,
            suggestion: RuntimeActionSuggestion {
                queried_frame: 124,
                source_mode: crate::config::RuntimeCandidateSourceMode::ManifestGenerated,
                state: crate::session::RuntimeSuggestionState::Active,
                action_id: Some("frame_trap_jab".to_string()),
                available_at_frame: Some(124),
                committed_until_frame: Some(136),
                confidence: Some(0.88),
            },
            claimed_command: None,
            active_command: None,
            control_intent: None,
            control_dispatch: None,
            input_recipe: None,
            resolved_input_plan: None,
            frame_input_override: None,
        };
        let hook_input_decision = runtime_hook_input_decision_from_parts(
            124,
            FacingDirection::Right,
            InputSample {
                left_stick: StickPosition { x: 0.25, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Shield],
                pressed_buttons: Vec::new(),
            },
            Some(runtime_applied_control_state_from_parts(
                control_state.clone(),
                RuntimeAppliedInputSample {
                    queried_frame: 124,
                    action_id: "frame_trap_jab".to_string(),
                    available_at_frame: 124,
                    committed_until_frame: 136,
                    remaining_active_frames: 12,
                    confidence: 0.88,
                    phase: RuntimeFrameInputPhase::Activation,
                    facing: FacingDirection::Right,
                    application_mode: RuntimeInputApplicationMode::ReplaceAll,
                    base_input: InputSample {
                        left_stick: StickPosition { x: 0.25, y: 0.0 },
                        c_stick: None,
                        held_buttons: vec![DigitalButton::Shield],
                        pressed_buttons: Vec::new(),
                    },
                    effective_input: InputSample {
                        left_stick: StickPosition { x: 0.0, y: 0.0 },
                        c_stick: None,
                        held_buttons: Vec::new(),
                        pressed_buttons: vec![DigitalButton::Attack],
                    },
                },
            )),
        );

        let output =
            runtime_hook_frame_output_from_parts(Some(control_state.clone()), hook_input_decision);

        assert_eq!(output.queried_frame, 124);
        assert_eq!(output.facing, FacingDirection::Right);
        assert_eq!(output.control_state, Some(control_state));
        assert!(output.hook_input_decision.override_applied);
        assert_eq!(
            output.hook_input_decision.action_id.as_deref(),
            Some("frame_trap_jab")
        );
        assert_eq!(output.hook_input_override_packet.mode, RuntimeHookInputMode::ReplaceAll);
        assert_eq!(
            output.hook_input_override_packet.action_id.as_deref(),
            Some("frame_trap_jab")
        );
        assert_eq!(
            output.hook_input_override_packet.input_to_apply.pressed_buttons,
            vec![DigitalButton::Attack]
        );
        assert_eq!(output.hook_input_field_patch.mode, RuntimeHookInputMode::ReplaceAll);
        assert_eq!(
            output.hook_input_field_patch.pressed_buttons,
            Some(vec![DigitalButton::Attack])
        );
    }

    #[test]
    fn apply_runtime_hook_input_override_packet_replaces_target_input() {
        let mut target = InputSample {
            left_stick: StickPosition { x: -0.25, y: 0.0 },
            c_stick: Some(StickPosition { x: 0.1, y: 0.9 }),
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let packet = RuntimeHookInputOverridePacket {
            queried_frame: 129,
            facing: FacingDirection::Right,
            mode: RuntimeHookInputMode::ReplaceAll,
            input_to_apply: InputSample {
                left_stick: StickPosition { x: 0.85, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Grab],
                pressed_buttons: vec![DigitalButton::Attack],
            },
            override_applied: true,
            action_id: Some("frame_trap_jab".to_string()),
            phase: Some(RuntimeFrameInputPhase::Activation),
            applied_control_state: None,
        };

        let applied = apply_runtime_hook_input_override_packet(&mut target, &packet);

        assert!(applied);
        assert_eq!(target.left_stick, StickPosition { x: 0.85, y: 0.0 });
        assert_eq!(target.c_stick, None);
        assert_eq!(target.held_buttons, vec![DigitalButton::Grab]);
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn apply_runtime_hook_input_field_patch_replaces_target_input() {
        let mut target = InputSample {
            left_stick: StickPosition { x: -0.25, y: 0.0 },
            c_stick: Some(StickPosition { x: 0.1, y: 0.9 }),
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let patch = RuntimeHookInputFieldPatch {
            queried_frame: 129,
            facing: FacingDirection::Right,
            mode: RuntimeHookInputMode::ReplaceAll,
            left_stick: Some(StickPosition { x: 0.85, y: 0.0 }),
            c_stick: Some(None),
            held_buttons: Some(vec![DigitalButton::Grab]),
            pressed_buttons: Some(vec![DigitalButton::Attack]),
            override_applied: true,
            action_id: Some("frame_trap_jab".to_string()),
            phase: Some(RuntimeFrameInputPhase::Activation),
            applied_control_state: None,
        };

        let applied = apply_runtime_hook_input_field_patch(&mut target, &patch);

        assert!(applied);
        assert_eq!(target.left_stick, StickPosition { x: 0.85, y: 0.0 });
        assert_eq!(target.c_stick, None);
        assert_eq!(target.held_buttons, vec![DigitalButton::Grab]);
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn apply_runtime_hook_input_override_packet_leaves_target_unchanged_on_passthrough() {
        let original = InputSample {
            left_stick: StickPosition { x: -0.25, y: 0.0 },
            c_stick: Some(StickPosition { x: 0.1, y: 0.9 }),
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: vec![DigitalButton::Jump],
        };
        let mut target = original.clone();
        let packet = RuntimeHookInputOverridePacket {
            queried_frame: 129,
            facing: FacingDirection::Right,
            mode: RuntimeHookInputMode::Passthrough,
            input_to_apply: InputSample {
                left_stick: StickPosition { x: 0.85, y: 0.0 },
                c_stick: None,
                held_buttons: vec![DigitalButton::Grab],
                pressed_buttons: vec![DigitalButton::Attack],
            },
            override_applied: false,
            action_id: None,
            phase: None,
            applied_control_state: None,
        };

        let applied = apply_runtime_hook_input_override_packet(&mut target, &packet);

        assert!(!applied);
        assert_eq!(target, original);
    }

    #[test]
    fn apply_runtime_hook_frame_output_uses_embedded_override_packet() {
        let mut target = InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: Vec::new(),
        };
        let output = RuntimeHookFrameOutput {
            queried_frame: 129,
            facing: FacingDirection::Right,
            control_state: None,
            hook_input_decision: RuntimeHookInputDecision {
                queried_frame: 129,
                facing: FacingDirection::Right,
                base_input: target.clone(),
                effective_input: InputSample {
                    left_stick: StickPosition { x: 0.85, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                application_mode: Some(RuntimeInputApplicationMode::ReplaceAll),
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_override_packet: RuntimeHookInputOverridePacket {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                input_to_apply: InputSample {
                    left_stick: StickPosition { x: 0.85, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_field_patch: RuntimeHookInputFieldPatch {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                left_stick: Some(StickPosition { x: 0.85, y: 0.0 }),
                c_stick: Some(None),
                held_buttons: Some(Vec::new()),
                pressed_buttons: Some(vec![DigitalButton::Attack]),
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
        };

        let applied = apply_runtime_hook_frame_output(&mut target, &output);

        assert!(applied);
        assert_eq!(target.left_stick, StickPosition { x: 0.85, y: 0.0 });
        assert!(target.held_buttons.is_empty());
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }

    #[test]
    fn runtime_hook_application_state_from_applied_frame_output_carries_patch_and_result() {
        let output = RuntimeHookFrameOutput {
            queried_frame: 129,
            facing: FacingDirection::Right,
            control_state: None,
            hook_input_decision: RuntimeHookInputDecision {
                queried_frame: 129,
                facing: FacingDirection::Right,
                base_input: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: vec![DigitalButton::Shield],
                    pressed_buttons: Vec::new(),
                },
                effective_input: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                application_mode: Some(RuntimeInputApplicationMode::ReplaceAll),
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_override_packet: RuntimeHookInputOverridePacket {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                input_to_apply: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_field_patch: RuntimeHookInputFieldPatch {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                left_stick: Some(StickPosition { x: 0.0, y: 0.0 }),
                c_stick: Some(None),
                held_buttons: Some(Vec::new()),
                pressed_buttons: Some(vec![DigitalButton::Attack]),
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
        };
        let applied = RuntimeAppliedHookFrameOutput {
            frame_output: output.clone(),
            override_applied: true,
            resulting_input: InputSample {
                left_stick: StickPosition { x: 0.0, y: 0.0 },
                c_stick: None,
                held_buttons: Vec::new(),
                pressed_buttons: vec![DigitalButton::Attack],
            },
        };

        let application = runtime_hook_application_state_from_applied_frame_output(applied);

        assert_eq!(application.frame_output, output);
        assert_eq!(
            application.field_patch.pressed_buttons,
            Some(vec![DigitalButton::Attack])
        );
        assert!(application.applied_output.override_applied);
        assert_eq!(
            application.applied_output.resulting_input.pressed_buttons,
            vec![DigitalButton::Attack]
        );
    }

    #[test]
    fn apply_runtime_hook_frame_output_to_target_with_state_builds_application_bundle() {
        let mut target = InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: vec![DigitalButton::Shield],
            pressed_buttons: Vec::new(),
        };
        let output = RuntimeHookFrameOutput {
            queried_frame: 129,
            facing: FacingDirection::Right,
            control_state: None,
            hook_input_decision: RuntimeHookInputDecision {
                queried_frame: 129,
                facing: FacingDirection::Right,
                base_input: target.clone(),
                effective_input: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                application_mode: Some(RuntimeInputApplicationMode::ReplaceAll),
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_override_packet: RuntimeHookInputOverridePacket {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                input_to_apply: InputSample {
                    left_stick: StickPosition { x: 0.0, y: 0.0 },
                    c_stick: None,
                    held_buttons: Vec::new(),
                    pressed_buttons: vec![DigitalButton::Attack],
                },
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
            hook_input_field_patch: RuntimeHookInputFieldPatch {
                queried_frame: 129,
                facing: FacingDirection::Right,
                mode: RuntimeHookInputMode::ReplaceAll,
                left_stick: Some(StickPosition { x: 0.0, y: 0.0 }),
                c_stick: Some(None),
                held_buttons: Some(Vec::new()),
                pressed_buttons: Some(vec![DigitalButton::Attack]),
                override_applied: true,
                action_id: Some("frame_trap_jab".to_string()),
                phase: Some(RuntimeFrameInputPhase::Activation),
                applied_control_state: None,
            },
        };

        let application =
            apply_runtime_hook_frame_output_to_target_with_state(&mut target, output.clone());

        assert_eq!(application.frame_output, output);
        assert_eq!(application.field_patch, output.hook_input_field_patch);
        assert!(application.applied_output.override_applied);
        assert_eq!(application.applied_output.resulting_input, target);
        assert!(target.held_buttons.is_empty());
        assert_eq!(target.pressed_buttons, vec![DigitalButton::Attack]);
    }
}
