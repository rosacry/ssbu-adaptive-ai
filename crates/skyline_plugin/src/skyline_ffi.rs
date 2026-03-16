use crate::{
    control::RuntimeFrameInputPhase,
    hooks::{
        requested_hook_binding_plan, HookInstallStatus, HookKind, SkylineEngineCallbackRequirement,
        SkylineEngineCallbackSet, SkylineTypedEngineContextKind,
    },
    hook_callback::HookCallbackStatus,
    plugin::{
        clear_global_requested_hook_engine_callbacks_and_refresh_state,
        reconcile_global_hook_install_state,
        reconcile_global_hook_install_states_for_symbols,
        refresh_global_hook_install_report,
        invoke_global_hook_with_owned_raw_context,
        register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks,
        register_global_requested_hook_engine_callbacks_and_refresh_state,
        HookEngineCallbackRegistration, HookInstallBringupResult, HookInstallReconcileResult,
    },
    skyline_stub::{
        invoke_requested_hook_with_registered_engine_callbacks,
        RequestedHookEngineCallbacks, SkylineRawFrameHookEngineCallbacks,
        SkylineRawSemanticHookEngineCallbacks,
    },
};
use adaptive_core::telemetry::{DigitalButton, FacingDirection};
use crate::control::{RuntimeHookApplicationState, RuntimeHookInputFieldPatch, RuntimeHookInputMode};

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineFfiStatus {
    Ok = 0,
    Error = 1,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineFfiErrorKind {
    #[default]
    None = 0,
    NullContext = 1,
    NullCallbacks = 2,
    CallbacksNotRegistered = 3,
    OperationFailed = 4,
}

impl Default for SkylineFfiStatus {
    fn default() -> Self {
        Self::Error
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineRequestedHookKindFfi {
    SelectAction = 0,
    UpdateAction = 1,
    UpdateInterrupt = 2,
    Main = 3,
}

impl SkylineRequestedHookKindFfi {
    pub const fn as_hook_kind(self) -> HookKind {
        match self {
            Self::SelectAction => HookKind::SelectAction,
            Self::UpdateAction => HookKind::UpdateAction,
            Self::UpdateInterrupt => HookKind::UpdateInterrupt,
            Self::Main => HookKind::Main,
        }
    }
}

impl From<HookKind> for SkylineRequestedHookKindFfi {
    fn from(value: HookKind) -> Self {
        match value {
            HookKind::SelectAction => Self::SelectAction,
            HookKind::UpdateAction => Self::UpdateAction,
            HookKind::UpdateInterrupt => Self::UpdateInterrupt,
            HookKind::Main => Self::Main,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineHookCallbackStatusFfi {
    #[default]
    Unhandled = 0,
    Observed = 1,
    OverrideApplied = 2,
}

impl From<HookCallbackStatus> for SkylineHookCallbackStatusFfi {
    fn from(value: HookCallbackStatus) -> Self {
        match value {
            HookCallbackStatus::Unhandled => Self::Unhandled,
            HookCallbackStatus::Observed => Self::Observed,
            HookCallbackStatus::OverrideApplied => Self::OverrideApplied,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineRuntimeFrameInputPhaseFfi {
    #[default]
    None = 0,
    Activation = 1,
    Sustain = 2,
}

impl From<Option<RuntimeFrameInputPhase>> for SkylineRuntimeFrameInputPhaseFfi {
    fn from(value: Option<RuntimeFrameInputPhase>) -> Self {
        match value {
            Some(RuntimeFrameInputPhase::Activation) => Self::Activation,
            Some(RuntimeFrameInputPhase::Sustain) => Self::Sustain,
            None => Self::None,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineFacingDirectionFfi {
    Left = 0,
    #[default]
    Right = 1,
}

impl From<FacingDirection> for SkylineFacingDirectionFfi {
    fn from(value: FacingDirection) -> Self {
        match value {
            FacingDirection::Left => Self::Left,
            FacingDirection::Right => Self::Right,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineRuntimeHookInputModeFfi {
    #[default]
    Passthrough = 0,
    ReplaceAll = 1,
}

impl From<RuntimeHookInputMode> for SkylineRuntimeHookInputModeFfi {
    fn from(value: RuntimeHookInputMode) -> Self {
        match value {
            RuntimeHookInputMode::Passthrough => Self::Passthrough,
            RuntimeHookInputMode::ReplaceAll => Self::ReplaceAll,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineOptionalStickStateFfi {
    #[default]
    Unchanged = 0,
    Cleared = 1,
    Set = 2,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SkylineHookInstallStatusFfi {
    Installed = 0,
    #[default]
    PendingBinding = 1,
    UnsupportedPlatform = 2,
}

impl From<HookInstallStatus> for SkylineHookInstallStatusFfi {
    fn from(value: HookInstallStatus) -> Self {
        match value {
            HookInstallStatus::Installed => Self::Installed,
            HookInstallStatus::PendingBinding => Self::PendingBinding,
            HookInstallStatus::UnsupportedPlatform => Self::UnsupportedPlatform,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkylineHookInputFieldPatchSummary {
    pub present: bool,
    pub queried_frame: u64,
    pub facing: SkylineFacingDirectionFfi,
    pub mode: SkylineRuntimeHookInputModeFfi,
    pub left_stick_present: bool,
    pub left_stick_x: f32,
    pub left_stick_y: f32,
    pub c_stick_state: SkylineOptionalStickStateFfi,
    pub c_stick_x: f32,
    pub c_stick_y: f32,
    pub held_buttons_present: bool,
    pub held_buttons_mask: u32,
    pub pressed_buttons_present: bool,
    pub pressed_buttons_mask: u32,
    pub override_applied: bool,
    pub input_phase: SkylineRuntimeFrameInputPhaseFfi,
}

impl SkylineHookInputFieldPatchSummary {
    const fn none() -> Self {
        Self {
            present: false,
            queried_frame: 0,
            facing: SkylineFacingDirectionFfi::Right,
            mode: SkylineRuntimeHookInputModeFfi::Passthrough,
            left_stick_present: false,
            left_stick_x: 0.0,
            left_stick_y: 0.0,
            c_stick_state: SkylineOptionalStickStateFfi::Unchanged,
            c_stick_x: 0.0,
            c_stick_y: 0.0,
            held_buttons_present: false,
            held_buttons_mask: 0,
            pressed_buttons_present: false,
            pressed_buttons_mask: 0,
            override_applied: false,
            input_phase: SkylineRuntimeFrameInputPhaseFfi::None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineHookBringupSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub hook_kind: SkylineRequestedHookKindFfi,
    pub hook_install_status: SkylineHookInstallStatusFfi,
    pub hook_callbacks_registered: bool,
    pub hook_live_install_ready: bool,
    pub hook_installed: bool,
    pub registered_symbol_count: u32,
    pub callback_blocked_before_count: u32,
    pub reconciled_symbol_count: u32,
    pub newly_live_install_ready_count: u32,
    pub newly_installed_count: u32,
}

impl SkylineHookBringupSummary {
    const fn default_for(hook_kind: SkylineRequestedHookKindFfi) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind: SkylineFfiErrorKind::OperationFailed,
            hook_kind,
            hook_install_status: SkylineHookInstallStatusFfi::PendingBinding,
            hook_callbacks_registered: false,
            hook_live_install_ready: false,
            hook_installed: false,
            registered_symbol_count: 0,
            callback_blocked_before_count: 0,
            reconciled_symbol_count: 0,
            newly_live_install_ready_count: 0,
            newly_installed_count: 0,
        }
    }

    const fn error(hook_kind: SkylineRequestedHookKindFfi, error_kind: SkylineFfiErrorKind) -> Self {
        let mut summary = Self::default_for(hook_kind);
        summary.error_kind = error_kind;
        summary
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkylineHookInvocationSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub hook_kind: SkylineRequestedHookKindFfi,
    pub callback_status: SkylineHookCallbackStatusFfi,
    pub handled: bool,
    pub override_applied: bool,
    pub should_continue_original: bool,
    pub emitted_event_count: u32,
    pub has_active_action: bool,
    pub input_phase: SkylineRuntimeFrameInputPhaseFfi,
    pub hook_input_field_patch: SkylineHookInputFieldPatchSummary,
}

impl SkylineHookInvocationSummary {
    const fn default_for(hook_kind: SkylineRequestedHookKindFfi) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind: SkylineFfiErrorKind::OperationFailed,
            hook_kind,
            callback_status: SkylineHookCallbackStatusFfi::Unhandled,
            handled: false,
            override_applied: false,
            should_continue_original: false,
            emitted_event_count: 0,
            has_active_action: false,
            input_phase: SkylineRuntimeFrameInputPhaseFfi::None,
            hook_input_field_patch: SkylineHookInputFieldPatchSummary::none(),
        }
    }

    const fn error(hook_kind: SkylineRequestedHookKindFfi, error_kind: SkylineFfiErrorKind) -> Self {
        let mut summary = Self::default_for(hook_kind);
        summary.error_kind = error_kind;
        summary
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkylineHookRunSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub hook_kind: SkylineRequestedHookKindFfi,
    pub hook_install_status: SkylineHookInstallStatusFfi,
    pub hook_callbacks_registered: bool,
    pub hook_live_install_ready: bool,
    pub hook_installed: bool,
    pub registered_symbol_count: u32,
    pub callback_blocked_before_count: u32,
    pub reconciled_symbol_count: u32,
    pub newly_live_install_ready_count: u32,
    pub newly_installed_count: u32,
    pub callback_status: SkylineHookCallbackStatusFfi,
    pub handled: bool,
    pub override_applied: bool,
    pub should_continue_original: bool,
    pub emitted_event_count: u32,
    pub has_active_action: bool,
    pub input_phase: SkylineRuntimeFrameInputPhaseFfi,
    pub hook_input_field_patch: SkylineHookInputFieldPatchSummary,
}

impl SkylineHookRunSummary {
    const fn default_for(hook_kind: SkylineRequestedHookKindFfi) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind: SkylineFfiErrorKind::OperationFailed,
            hook_kind,
            hook_install_status: SkylineHookInstallStatusFfi::PendingBinding,
            hook_callbacks_registered: false,
            hook_live_install_ready: false,
            hook_installed: false,
            registered_symbol_count: 0,
            callback_blocked_before_count: 0,
            reconciled_symbol_count: 0,
            newly_live_install_ready_count: 0,
            newly_installed_count: 0,
            callback_status: SkylineHookCallbackStatusFfi::Unhandled,
            handled: false,
            override_applied: false,
            should_continue_original: false,
            emitted_event_count: 0,
            has_active_action: false,
            input_phase: SkylineRuntimeFrameInputPhaseFfi::None,
            hook_input_field_patch: SkylineHookInputFieldPatchSummary::none(),
        }
    }

    const fn error(hook_kind: SkylineRequestedHookKindFfi, error_kind: SkylineFfiErrorKind) -> Self {
        let mut summary = Self::default_for(hook_kind);
        summary.error_kind = error_kind;
        summary
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineHookBatchBringupSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub callback_blocked_before_count: u32,
    pub reconciled_symbol_count: u32,
    pub newly_live_install_ready_count: u32,
    pub newly_installed_count: u32,
    pub final_live_install_ready_count: u32,
    pub final_installed_count: u32,
    pub final_callback_blocked_count: u32,
}

impl SkylineHookBatchBringupSummary {
    const fn error(error_kind: SkylineFfiErrorKind) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind,
            callback_blocked_before_count: 0,
            reconciled_symbol_count: 0,
            newly_live_install_ready_count: 0,
            newly_installed_count: 0,
            final_live_install_ready_count: 0,
            final_installed_count: 0,
            final_callback_blocked_count: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineAllHookBatchBringupStateSummary {
    pub batch: SkylineHookBatchBringupSummary,
    pub states: SkylineAllHookInstallStateSummary,
}

impl SkylineAllHookBatchBringupStateSummary {
    const fn error(error_kind: SkylineFfiErrorKind) -> Self {
        Self {
            batch: SkylineHookBatchBringupSummary::error(error_kind),
            states: SkylineAllHookInstallStateSummary::error(error_kind),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineHookInstallStateSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub hook_kind: SkylineRequestedHookKindFfi,
    pub hook_install_status: SkylineHookInstallStatusFfi,
    pub hook_callbacks_registered: bool,
    pub hook_live_install_ready: bool,
    pub hook_installed: bool,
    pub blocked_by_missing_engine_callbacks: bool,
}

impl SkylineHookInstallStateSummary {
    const fn default_for(hook_kind: SkylineRequestedHookKindFfi) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind: SkylineFfiErrorKind::OperationFailed,
            hook_kind,
            hook_install_status: SkylineHookInstallStatusFfi::PendingBinding,
            hook_callbacks_registered: false,
            hook_live_install_ready: false,
            hook_installed: false,
            blocked_by_missing_engine_callbacks: false,
        }
    }

    const fn error(hook_kind: SkylineRequestedHookKindFfi, error_kind: SkylineFfiErrorKind) -> Self {
        let mut summary = Self::default_for(hook_kind);
        summary.error_kind = error_kind;
        summary
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineAllHookInstallStateSummary {
    pub status: SkylineFfiStatus,
    pub error_kind: SkylineFfiErrorKind,
    pub requested_hook_count: u32,
    pub live_install_ready_count: u32,
    pub installed_count: u32,
    pub callback_blocked_count: u32,
    pub select_action: SkylineHookInstallStateSummary,
    pub update_action: SkylineHookInstallStateSummary,
    pub update_interrupt: SkylineHookInstallStateSummary,
    pub main: SkylineHookInstallStateSummary,
}

impl SkylineAllHookInstallStateSummary {
    const fn error(error_kind: SkylineFfiErrorKind) -> Self {
        Self {
            status: SkylineFfiStatus::Error,
            error_kind,
            requested_hook_count: 4,
            live_install_ready_count: 0,
            installed_count: 0,
            callback_blocked_count: 0,
            select_action: SkylineHookInstallStateSummary::default_for(
                SkylineRequestedHookKindFfi::SelectAction,
            ),
            update_action: SkylineHookInstallStateSummary::default_for(
                SkylineRequestedHookKindFfi::UpdateAction,
            ),
            update_interrupt: SkylineHookInstallStateSummary::default_for(
                SkylineRequestedHookKindFfi::UpdateInterrupt,
            ),
            main: SkylineHookInstallStateSummary::default_for(SkylineRequestedHookKindFfi::Main),
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineEngineCallbackSetFfi {
    None = 0,
    RawFrameObserve = 1,
    RawFrameApply = 2,
    RawSemanticObserve = 3,
}

impl From<SkylineEngineCallbackSet> for SkylineEngineCallbackSetFfi {
    fn from(value: SkylineEngineCallbackSet) -> Self {
        match value {
            SkylineEngineCallbackSet::None => Self::None,
            SkylineEngineCallbackSet::RawFrameObserve => Self::RawFrameObserve,
            SkylineEngineCallbackSet::RawFrameApply => Self::RawFrameApply,
            SkylineEngineCallbackSet::RawSemanticObserve => Self::RawSemanticObserve,
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineTypedEngineContextKindFfi {
    None = 0,
    SelectActionFrame = 1,
    UpdateActionFrame = 2,
    UpdateInterruptSemantic = 3,
}

impl From<Option<SkylineTypedEngineContextKind>> for SkylineTypedEngineContextKindFfi {
    fn from(value: Option<SkylineTypedEngineContextKind>) -> Self {
        match value {
            None => Self::None,
            Some(SkylineTypedEngineContextKind::SelectActionFrame) => Self::SelectActionFrame,
            Some(SkylineTypedEngineContextKind::UpdateActionFrame) => Self::UpdateActionFrame,
            Some(SkylineTypedEngineContextKind::UpdateInterruptSemantic) => {
                Self::UpdateInterruptSemantic
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineHookCapabilitySummary {
    pub hook_kind: SkylineRequestedHookKindFfi,
    pub callback_set: SkylineEngineCallbackSetFfi,
    pub requires_input_snapshot: bool,
    pub requires_input_setters: bool,
    pub requires_event_sink: bool,
    pub callback_requirement_mask: u32,
    pub typed_engine_context_kind: SkylineTypedEngineContextKindFfi,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineAllHookCapabilitySummary {
    pub select_action: SkylineHookCapabilitySummary,
    pub update_action: SkylineHookCapabilitySummary,
    pub update_interrupt: SkylineHookCapabilitySummary,
    pub main: SkylineHookCapabilitySummary,
}

fn to_count(value: usize) -> u32 {
    value.min(u32::MAX as usize) as u32
}

fn requirement_mask(requirements: &[SkylineEngineCallbackRequirement]) -> u32 {
    let mut mask = 0u32;
    for requirement in requirements {
        mask |= match requirement {
            SkylineEngineCallbackRequirement::ObservedAt => 1 << 0,
            SkylineEngineCallbackRequirement::Phase => 1 << 1,
            SkylineEngineCallbackRequirement::Stage => 1 << 2,
            SkylineEngineCallbackRequirement::AiCharacter => 1 << 3,
            SkylineEngineCallbackRequirement::OpponentIdentity => 1 << 4,
            SkylineEngineCallbackRequirement::FrameTick => 1 << 5,
            SkylineEngineCallbackRequirement::SnapshotInput => 1 << 6,
            SkylineEngineCallbackRequirement::SetLeftStick => 1 << 7,
            SkylineEngineCallbackRequirement::SetCStick => 1 << 8,
            SkylineEngineCallbackRequirement::SetHeldButtons => 1 << 9,
            SkylineEngineCallbackRequirement::SetPressedButtons => 1 << 10,
            SkylineEngineCallbackRequirement::EventTick => 1 << 11,
            SkylineEngineCallbackRequirement::EmitEvent => 1 << 12,
        };
    }
    mask
}

fn summary_for_hook_capability(kind: HookKind) -> SkylineHookCapabilitySummary {
    let plan = requested_hook_binding_plan(kind);
    let callback_contract = plan.engine_callback_contract;
    SkylineHookCapabilitySummary {
        hook_kind: kind.into(),
        callback_set: callback_contract.callback_set.into(),
        requires_input_snapshot: callback_contract.requires_input_snapshot,
        requires_input_setters: callback_contract.requires_input_setters,
        requires_event_sink: callback_contract.requires_event_sink,
        callback_requirement_mask: requirement_mask(callback_contract.requirements()),
        typed_engine_context_kind: plan
            .typed_engine_context_contract
            .map(|contract| contract.kind)
            .into(),
    }
}

fn summary_for_all_hook_capabilities() -> SkylineAllHookCapabilitySummary {
    SkylineAllHookCapabilitySummary {
        select_action: summary_for_hook_capability(HookKind::SelectAction),
        update_action: summary_for_hook_capability(HookKind::UpdateAction),
        update_interrupt: summary_for_hook_capability(HookKind::UpdateInterrupt),
        main: summary_for_hook_capability(HookKind::Main),
    }
}

fn button_mask(buttons: &[DigitalButton]) -> u32 {
    buttons.iter().fold(0u32, |mask, button| {
        mask | match button {
            DigitalButton::Attack => 1 << 0,
            DigitalButton::Special => 1 << 1,
            DigitalButton::Jump => 1 << 2,
            DigitalButton::Shield => 1 << 3,
            DigitalButton::Grab => 1 << 4,
            DigitalButton::Smash => 1 << 5,
            DigitalButton::TauntUp => 1 << 6,
            DigitalButton::TauntSide => 1 << 7,
            DigitalButton::TauntDown => 1 << 8,
        }
    })
}

fn summary_for_hook_input_field_patch(
    patch: Option<&RuntimeHookInputFieldPatch>,
) -> SkylineHookInputFieldPatchSummary {
    let Some(patch) = patch else {
        return SkylineHookInputFieldPatchSummary::none();
    };

    let (c_stick_state, c_stick_x, c_stick_y) = match patch.c_stick {
        Some(Some(stick)) => (SkylineOptionalStickStateFfi::Set, stick.x, stick.y),
        Some(None) => (SkylineOptionalStickStateFfi::Cleared, 0.0, 0.0),
        None => (SkylineOptionalStickStateFfi::Unchanged, 0.0, 0.0),
    };

    SkylineHookInputFieldPatchSummary {
        present: true,
        queried_frame: patch.queried_frame,
        facing: patch.facing.into(),
        mode: patch.mode.into(),
        left_stick_present: patch.left_stick.is_some(),
        left_stick_x: patch.left_stick.map(|stick| stick.x).unwrap_or(0.0),
        left_stick_y: patch.left_stick.map(|stick| stick.y).unwrap_or(0.0),
        c_stick_state,
        c_stick_x,
        c_stick_y,
        held_buttons_present: patch.held_buttons.is_some(),
        held_buttons_mask: patch
            .held_buttons
            .as_deref()
            .map(button_mask)
            .unwrap_or(0),
        pressed_buttons_present: patch.pressed_buttons.is_some(),
        pressed_buttons_mask: patch
            .pressed_buttons
            .as_deref()
            .map(button_mask)
            .unwrap_or(0),
        override_applied: patch.override_applied,
        input_phase: patch.phase.into(),
    }
}

fn summary_for_hook_application_state(
    state: Option<&RuntimeHookApplicationState>,
) -> SkylineHookInputFieldPatchSummary {
    summary_for_hook_input_field_patch(state.map(|state| &state.field_patch))
}

fn summary_for_bringup(
    kind: HookKind,
    bringup: HookInstallBringupResult,
) -> SkylineHookBringupSummary {
    let symbol_name = requested_hook_binding_plan(kind).binding_symbol_name;
    let final_entry = bringup.batch.final_report.entry_for(symbol_name);

    SkylineHookBringupSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        hook_kind: kind.into(),
        hook_install_status: final_entry
            .map(|entry| entry.status)
            .unwrap_or(HookInstallStatus::PendingBinding)
            .into(),
        hook_callbacks_registered: final_entry
            .map(|entry| entry.engine_callbacks_registered())
            .unwrap_or(false),
        hook_live_install_ready: final_entry
            .map(|entry| entry.ready_for_live_install())
            .unwrap_or(false),
        hook_installed: final_entry.map(|entry| entry.installed()).unwrap_or(false),
        registered_symbol_count: to_count(bringup.registered_symbols.len()),
        callback_blocked_before_count: to_count(bringup.callback_blocked_before.len()),
        reconciled_symbol_count: to_count(bringup.batch.reconciled.len()),
        newly_live_install_ready_count: to_count(bringup.newly_live_install_ready_symbols().len()),
        newly_installed_count: to_count(bringup.newly_installed_symbols().len()),
    }
}

fn summary_for_reconcile(
    kind: HookKind,
    reconcile: HookInstallReconcileResult,
) -> SkylineHookBringupSummary {
    SkylineHookBringupSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        hook_kind: kind.into(),
        hook_install_status: reconcile.entry.status.into(),
        hook_callbacks_registered: reconcile.entry.engine_callbacks_registered(),
        hook_live_install_ready: reconcile.entry.ready_for_live_install(),
        hook_installed: reconcile.entry.installed(),
        registered_symbol_count: 0,
        callback_blocked_before_count: to_count(
            reconcile.refresh.previous.callback_blocked_entry_symbols().len(),
        ),
        reconciled_symbol_count: 1,
        newly_live_install_ready_count: to_count(
            reconcile.refresh.newly_live_install_ready_symbols().len(),
        ),
        newly_installed_count: to_count(reconcile.refresh.newly_installed_symbols().len()),
    }
}

fn summary_for_install_state_from_report(
    kind: HookKind,
    report: crate::plugin::HookInstallReport,
) -> SkylineHookInstallStateSummary {
    let symbol_name = requested_hook_binding_plan(kind).binding_symbol_name;
    let Some(entry) = report.entry_for(symbol_name) else {
        return SkylineHookInstallStateSummary::error(
            kind.into(),
            SkylineFfiErrorKind::OperationFailed,
        );
    };

    SkylineHookInstallStateSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        hook_kind: kind.into(),
        hook_install_status: entry.status.into(),
        hook_callbacks_registered: entry.engine_callbacks_registered(),
        hook_live_install_ready: entry.ready_for_live_install(),
        hook_installed: entry.installed(),
        blocked_by_missing_engine_callbacks: !entry.installed()
            && !entry.ready_for_live_install()
            && !entry.engine_callbacks_registered(),
    }
}

fn summary_for_all_install_states_from_report(
    report: crate::plugin::HookInstallReport,
) -> SkylineAllHookInstallStateSummary {
    let live_install_ready_count = report.live_install_ready_symbols().len();
    let installed_count = report.entries.iter().filter(|entry| entry.installed()).count();
    let callback_blocked_count = report.callback_blocked_entry_symbols().len();

    SkylineAllHookInstallStateSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        requested_hook_count: 4,
        live_install_ready_count: to_count(live_install_ready_count),
        installed_count: to_count(installed_count),
        callback_blocked_count: to_count(callback_blocked_count),
        select_action: summary_for_install_state_from_report(HookKind::SelectAction, report.clone()),
        update_action: summary_for_install_state_from_report(HookKind::UpdateAction, report.clone()),
        update_interrupt: summary_for_install_state_from_report(
            HookKind::UpdateInterrupt,
            report.clone(),
        ),
        main: summary_for_install_state_from_report(HookKind::Main, report),
    }
}

fn summary_for_invocation(
    kind: HookKind,
    invocation: crate::skyline_stub::SkylineRequestedHookInvocationResult,
) -> SkylineHookInvocationSummary {
    let result = invocation.hook_result();

    SkylineHookInvocationSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        hook_kind: kind.into(),
        callback_status: result.status.into(),
        handled: result.handled(),
        override_applied: result.override_applied(),
        should_continue_original: result.should_continue_original(),
        emitted_event_count: to_count(result.emitted_event_count),
        has_active_action: result.action_id.is_some(),
        input_phase: result.phase.into(),
        hook_input_field_patch: summary_for_hook_application_state(
            result.applied_runtime_hook_application_state.as_ref(),
        ),
    }
}

fn summary_for_run(
    kind: HookKind,
    bringup: HookInstallBringupResult,
    invocation: crate::skyline_stub::SkylineRequestedHookInvocationResult,
) -> SkylineHookRunSummary {
    let bringup_summary = summary_for_bringup(kind, bringup);
    let invocation_summary = summary_for_invocation(kind, invocation);
    summary_for_run_summaries(kind, bringup_summary, invocation_summary)
}

fn summary_for_run_summaries(
    kind: HookKind,
    bringup_summary: SkylineHookBringupSummary,
    invocation_summary: SkylineHookInvocationSummary,
) -> SkylineHookRunSummary {
    if bringup_summary.status != SkylineFfiStatus::Ok {
        return SkylineHookRunSummary::error(kind.into(), bringup_summary.error_kind);
    }
    if invocation_summary.status != SkylineFfiStatus::Ok {
        return SkylineHookRunSummary::error(kind.into(), invocation_summary.error_kind);
    }

    SkylineHookRunSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        hook_kind: kind.into(),
        hook_install_status: bringup_summary.hook_install_status,
        hook_callbacks_registered: bringup_summary.hook_callbacks_registered,
        hook_live_install_ready: bringup_summary.hook_live_install_ready,
        hook_installed: bringup_summary.hook_installed,
        registered_symbol_count: bringup_summary.registered_symbol_count,
        callback_blocked_before_count: bringup_summary.callback_blocked_before_count,
        reconciled_symbol_count: bringup_summary.reconciled_symbol_count,
        newly_live_install_ready_count: bringup_summary.newly_live_install_ready_count,
        newly_installed_count: bringup_summary.newly_installed_count,
        callback_status: invocation_summary.callback_status,
        handled: invocation_summary.handled,
        override_applied: invocation_summary.override_applied,
        should_continue_original: invocation_summary.should_continue_original,
        emitted_event_count: invocation_summary.emitted_event_count,
        has_active_action: invocation_summary.has_active_action,
        input_phase: invocation_summary.input_phase,
        hook_input_field_patch: invocation_summary.hook_input_field_patch,
    }
}

fn summary_for_batch_bringup(
    callback_blocked_before_count: usize,
    batch: crate::plugin::HookInstallBatchReconcileResult,
) -> SkylineHookBatchBringupSummary {
    let final_live_install_ready_count = batch.final_report.live_install_ready_symbols().len();
    let final_installed_count = batch
        .final_report
        .entries
        .iter()
        .filter(|entry| entry.installed())
        .count();
    let final_callback_blocked_count = batch.final_report.callback_blocked_entry_symbols().len();

    SkylineHookBatchBringupSummary {
        status: SkylineFfiStatus::Ok,
        error_kind: SkylineFfiErrorKind::None,
        callback_blocked_before_count: to_count(callback_blocked_before_count),
        reconciled_symbol_count: to_count(batch.reconciled_symbols().len()),
        newly_live_install_ready_count: to_count(batch.newly_live_install_ready_symbols().len()),
        newly_installed_count: to_count(batch.newly_installed_symbols().len()),
        final_live_install_ready_count: to_count(final_live_install_ready_count),
        final_installed_count: to_count(final_installed_count),
        final_callback_blocked_count: to_count(final_callback_blocked_count),
    }
}

fn summary_for_batch_bringup_from_bringup(
    bringup: HookInstallBringupResult,
) -> SkylineHookBatchBringupSummary {
    summary_for_batch_bringup(bringup.callback_blocked_before.len(), bringup.batch)
}

fn summary_for_batch_bringup_state_from_bringup(
    bringup: HookInstallBringupResult,
) -> SkylineAllHookBatchBringupStateSummary {
    let callback_blocked_before_count = bringup.callback_blocked_before.len();
    let final_report = bringup.batch.final_report.clone();
    SkylineAllHookBatchBringupStateSummary {
        batch: summary_for_batch_bringup(callback_blocked_before_count, bringup.batch),
        states: summary_for_all_install_states_from_report(final_report),
    }
}

fn error_kind_for_plugin_error(error: &crate::plugin::PluginError) -> SkylineFfiErrorKind {
    match error {
        crate::plugin::PluginError::RequestedHookEngineCallbacksNotRegistered(_) => {
            SkylineFfiErrorKind::CallbacksNotRegistered
        }
        _ => SkylineFfiErrorKind::OperationFailed,
    }
}

fn requested_hook_callbacks_from_raw_pointers(
    kind: HookKind,
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> Result<RequestedHookEngineCallbacks, SkylineFfiErrorKind> {
    match kind {
        HookKind::SelectAction | HookKind::UpdateAction => {
            let Some(callbacks) = (unsafe { frame_callbacks.as_ref() }) else {
                return Err(SkylineFfiErrorKind::NullCallbacks);
            };
            Ok(RequestedHookEngineCallbacks::Frame(*callbacks))
        }
        HookKind::UpdateInterrupt => {
            let Some(callbacks) = (unsafe { semantic_callbacks.as_ref() }) else {
                return Err(SkylineFfiErrorKind::NullCallbacks);
            };
            Ok(RequestedHookEngineCallbacks::Semantic(*callbacks))
        }
        HookKind::Main => Err(SkylineFfiErrorKind::OperationFailed),
    }
}

fn requested_hook_callback_registrations_from_available_raw_pointers(
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> Result<Vec<HookEngineCallbackRegistration>, SkylineFfiErrorKind> {
    let mut registrations = Vec::new();

    if let Some(callbacks) = unsafe { frame_callbacks.as_ref() } {
        registrations.push(HookEngineCallbackRegistration::for_kind(
            HookKind::SelectAction,
            RequestedHookEngineCallbacks::Frame(*callbacks),
        ));
        registrations.push(HookEngineCallbackRegistration::for_kind(
            HookKind::UpdateAction,
            RequestedHookEngineCallbacks::Frame(*callbacks),
        ));
    }

    if let Some(callbacks) = unsafe { semantic_callbacks.as_ref() } {
        registrations.push(HookEngineCallbackRegistration::for_kind(
            HookKind::UpdateInterrupt,
            RequestedHookEngineCallbacks::Semantic(*callbacks),
        ));
    }

    if registrations.is_empty() {
        return Err(SkylineFfiErrorKind::NullCallbacks);
    }

    Ok(registrations)
}

fn bringup_requested_hook_callbacks(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> SkylineHookBringupSummary {
    match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(&[
        HookEngineCallbackRegistration::for_kind(kind, callbacks),
    ]) {
        Ok(bringup) => summary_for_bringup(kind, bringup),
        Err(_) => SkylineHookBringupSummary::error(
            kind.into(),
            SkylineFfiErrorKind::OperationFailed,
        ),
    }
}

fn invoke_requested_hook_callbacks(
    kind: HookKind,
    context: *mut core::ffi::c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> SkylineHookInvocationSummary {
    if context.is_null() {
        return SkylineHookInvocationSummary::error(kind.into(), SkylineFfiErrorKind::NullContext);
    }

    match unsafe { invoke_global_hook_with_owned_raw_context(kind, context, callbacks) } {
        Ok(invocation) => summary_for_invocation(kind, invocation),
        Err(error) => SkylineHookInvocationSummary::error(
            kind.into(),
            error_kind_for_plugin_error(&error),
        ),
    }
}

fn invoke_requested_registered_hook_callbacks(
    kind: HookKind,
    context: *mut core::ffi::c_void,
) -> SkylineHookInvocationSummary {
    if context.is_null() {
        return SkylineHookInvocationSummary::error(kind.into(), SkylineFfiErrorKind::NullContext);
    }

    match unsafe { invoke_requested_hook_with_registered_engine_callbacks(kind, context) } {
        Ok(invocation) => summary_for_invocation(kind, invocation),
        Err(error) => SkylineHookInvocationSummary::error(
            kind.into(),
            error_kind_for_plugin_error(&error),
        ),
    }
}

fn bringup_and_invoke_requested_hook_callbacks(
    kind: HookKind,
    context: *mut core::ffi::c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> SkylineHookRunSummary {
    if context.is_null() {
        return SkylineHookRunSummary::error(kind.into(), SkylineFfiErrorKind::NullContext);
    }

    let bringup = match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(&[
        HookEngineCallbackRegistration::for_kind(kind, callbacks),
    ]) {
        Ok(bringup) => bringup,
        Err(error) => {
            return SkylineHookRunSummary::error(kind.into(), error_kind_for_plugin_error(&error))
        }
    };

    match unsafe { invoke_global_hook_with_owned_raw_context(kind, context, callbacks) } {
        Ok(invocation) => summary_for_run(kind, bringup, invocation),
        Err(error) => {
            SkylineHookRunSummary::error(kind.into(), error_kind_for_plugin_error(&error))
        }
    }
}

fn refresh_requested_hook_install_state(kind: HookKind) -> SkylineHookInstallStateSummary {
    match refresh_global_hook_install_report() {
        Ok(report) => summary_for_install_state_from_report(kind, report),
        Err(_) => SkylineHookInstallStateSummary::error(kind.into(), SkylineFfiErrorKind::OperationFailed),
    }
}

fn register_requested_hook_callbacks_and_refresh_state(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> SkylineHookInstallStateSummary {
    match register_global_requested_hook_engine_callbacks_and_refresh_state(kind, callbacks) {
        Ok(refresh) => summary_for_install_state_from_report(kind, refresh.current),
        Err(error) => SkylineHookInstallStateSummary::error(
            kind.into(),
            error_kind_for_plugin_error(&error),
        ),
    }
}

fn clear_requested_hook_callbacks_and_refresh_state(
    kind: HookKind,
) -> SkylineHookInstallStateSummary {
    match clear_global_requested_hook_engine_callbacks_and_refresh_state(kind) {
        Ok(refresh) => summary_for_install_state_from_report(kind, refresh.current),
        Err(error) => SkylineHookInstallStateSummary::error(
            kind.into(),
            error_kind_for_plugin_error(&error),
        ),
    }
}

fn bringup_registered_requested_hook(kind: HookKind) -> SkylineHookBringupSummary {
    if !crate::skyline_stub::requested_hook_engine_callbacks_registered(kind) {
        return SkylineHookBringupSummary::error(
            kind.into(),
            SkylineFfiErrorKind::CallbacksNotRegistered,
        );
    }

    match reconcile_global_hook_install_state(kind) {
        Ok(reconcile) => summary_for_reconcile(kind, reconcile),
        Err(error) => SkylineHookBringupSummary::error(
            kind.into(),
            error_kind_for_plugin_error(&error),
        ),
    }
}

fn bringup_registered_live_install_ready_hooks() -> SkylineHookBatchBringupSummary {
    let report = match refresh_global_hook_install_report() {
        Ok(report) => report,
        Err(error) => {
            return SkylineHookBatchBringupSummary::error(error_kind_for_plugin_error(&error))
        }
    };

    let callback_blocked_before_count = report.callback_blocked_entry_symbols().len();
    let ready_symbols = report.live_install_ready_symbols();
    match reconcile_global_hook_install_states_for_symbols(&ready_symbols) {
        Ok(batch) => summary_for_batch_bringup(callback_blocked_before_count, batch),
        Err(error) => SkylineHookBatchBringupSummary::error(error_kind_for_plugin_error(&error)),
    }
}

fn register_available_requested_hook_callbacks_and_bringup_callback_blocked_hooks(
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookBatchBringupSummary {
    let registrations = match requested_hook_callback_registrations_from_available_raw_pointers(
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(registrations) => registrations,
        Err(error_kind) => return SkylineHookBatchBringupSummary::error(error_kind),
    };

    match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(
        &registrations,
    ) {
        Ok(bringup) => summary_for_batch_bringup_from_bringup(bringup),
        Err(error) => SkylineHookBatchBringupSummary::error(error_kind_for_plugin_error(&error)),
    }
}

fn run_registered_requested_hook(
    kind: HookKind,
    context: *mut core::ffi::c_void,
) -> SkylineHookRunSummary {
    if context.is_null() {
        return SkylineHookRunSummary::error(kind.into(), SkylineFfiErrorKind::NullContext);
    }

    let bringup_summary = bringup_registered_requested_hook(kind);
    let invocation_summary = invoke_requested_registered_hook_callbacks(kind, context);
    summary_for_run_summaries(kind, bringup_summary, invocation_summary)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_bringup_select_action_with_raw_engine_callbacks(
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookBringupSummary {
    unsafe {
        ssbu_adaptive_ai_bringup_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::SelectAction,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_bringup_requested_hook_with_raw_engine_callbacks(
    kind: SkylineRequestedHookKindFfi,
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookBringupSummary {
    let kind = kind.as_hook_kind();
    let callbacks = match requested_hook_callbacks_from_raw_pointers(
        kind,
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(callbacks) => callbacks,
        Err(error_kind) => return SkylineHookBringupSummary::error(kind.into(), error_kind),
    };

    bringup_requested_hook_callbacks(
        kind,
        callbacks,
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_bringup_update_action_with_raw_engine_callbacks(
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookBringupSummary {
    unsafe {
        ssbu_adaptive_ai_bringup_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateAction,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_bringup_update_interrupt_with_raw_engine_callbacks(
    callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookBringupSummary {
    unsafe {
        ssbu_adaptive_ai_bringup_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            core::ptr::null(),
            callbacks,
        )
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_requested_hook_engine_callbacks_registered(
    kind: SkylineRequestedHookKindFfi,
) -> bool {
    crate::skyline_stub::requested_hook_engine_callbacks_registered(kind.as_hook_kind())
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_refresh_hook_install_state(
    kind: SkylineRequestedHookKindFfi,
) -> SkylineHookInstallStateSummary {
    refresh_requested_hook_install_state(kind.as_hook_kind())
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_refresh_all_hook_install_states(
) -> SkylineAllHookInstallStateSummary {
    match refresh_global_hook_install_report() {
        Ok(report) => summary_for_all_install_states_from_report(report),
        Err(_) => SkylineAllHookInstallStateSummary::error(SkylineFfiErrorKind::OperationFailed),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_describe_all_requested_hook_capabilities(
) -> SkylineAllHookCapabilitySummary {
    summary_for_all_hook_capabilities()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_select_action_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::SelectAction,
            context,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_update_action_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateAction,
            context,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_update_interrupt_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            context,
            core::ptr::null(),
            callbacks,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_registered_select_action(
    context: *mut core::ffi::c_void,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_registered_requested_hook(
            SkylineRequestedHookKindFfi::SelectAction,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_registered_update_action(
    context: *mut core::ffi::c_void,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_registered_requested_hook(
            SkylineRequestedHookKindFfi::UpdateAction,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_registered_update_interrupt(
    context: *mut core::ffi::c_void,
) -> SkylineHookInvocationSummary {
    unsafe {
        ssbu_adaptive_ai_invoke_registered_requested_hook(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_select_action_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::SelectAction,
            context,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_update_action_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateAction,
            context,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_update_interrupt_with_raw_engine_callbacks(
    context: *mut core::ffi::c_void,
    callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            context,
            core::ptr::null(),
            callbacks,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_select_action_raw_engine_callbacks_and_refresh_state(
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookInstallStateSummary {
    unsafe {
        ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
            SkylineRequestedHookKindFfi::SelectAction,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
    callbacks: *const SkylineRawFrameHookEngineCallbacks,
) -> SkylineHookInstallStateSummary {
    unsafe {
        ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
            SkylineRequestedHookKindFfi::UpdateAction,
            callbacks,
            core::ptr::null(),
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_update_interrupt_raw_engine_callbacks_and_refresh_state(
    callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookInstallStateSummary {
    unsafe {
        ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            core::ptr::null(),
            callbacks,
        )
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_clear_select_action_raw_engine_callbacks_and_refresh_state(
) -> SkylineHookInstallStateSummary {
    ssbu_adaptive_ai_clear_requested_hook_engine_callbacks_and_refresh_state(
        SkylineRequestedHookKindFfi::SelectAction,
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_clear_update_action_raw_engine_callbacks_and_refresh_state(
) -> SkylineHookInstallStateSummary {
    ssbu_adaptive_ai_clear_requested_hook_engine_callbacks_and_refresh_state(
        SkylineRequestedHookKindFfi::UpdateAction,
    )
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_clear_update_interrupt_raw_engine_callbacks_and_refresh_state(
) -> SkylineHookInstallStateSummary {
    ssbu_adaptive_ai_clear_requested_hook_engine_callbacks_and_refresh_state(
        SkylineRequestedHookKindFfi::UpdateInterrupt,
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks(
    kind: SkylineRequestedHookKindFfi,
    context: *mut core::ffi::c_void,
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookInvocationSummary {
    let kind = kind.as_hook_kind();
    let callbacks = match requested_hook_callbacks_from_raw_pointers(
        kind,
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(callbacks) => callbacks,
        Err(error_kind) => return SkylineHookInvocationSummary::error(kind.into(), error_kind),
    };

    invoke_requested_hook_callbacks(kind, context, callbacks)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_invoke_registered_requested_hook(
    kind: SkylineRequestedHookKindFfi,
    context: *mut core::ffi::c_void,
) -> SkylineHookInvocationSummary {
    let kind = kind.as_hook_kind();
    if matches!(kind, HookKind::Main) {
        return SkylineHookInvocationSummary::error(kind.into(), SkylineFfiErrorKind::OperationFailed);
    }

    invoke_requested_registered_hook_callbacks(kind, context)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_requested_hook(
    kind: SkylineRequestedHookKindFfi,
) -> SkylineHookBringupSummary {
    let kind = kind.as_hook_kind();
    if matches!(kind, HookKind::Main) {
        return SkylineHookBringupSummary::error(kind.into(), SkylineFfiErrorKind::OperationFailed);
    }

    bringup_registered_requested_hook(kind)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_select_action(
) -> SkylineHookBringupSummary {
    ssbu_adaptive_ai_bringup_registered_requested_hook(SkylineRequestedHookKindFfi::SelectAction)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_update_action(
) -> SkylineHookBringupSummary {
    ssbu_adaptive_ai_bringup_registered_requested_hook(SkylineRequestedHookKindFfi::UpdateAction)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_update_interrupt(
) -> SkylineHookBringupSummary {
    ssbu_adaptive_ai_bringup_registered_requested_hook(SkylineRequestedHookKindFfi::UpdateInterrupt)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks(
) -> SkylineHookBatchBringupSummary {
    bringup_registered_live_install_ready_hooks()
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks_and_refresh_all_hook_install_states(
) -> SkylineAllHookBatchBringupStateSummary {
    let report = match refresh_global_hook_install_report() {
        Ok(report) => report,
        Err(error) => {
            return SkylineAllHookBatchBringupStateSummary::error(error_kind_for_plugin_error(&error))
        }
    };

    let ready_symbols = report.live_install_ready_symbols();
    let callback_blocked_before_count = report.callback_blocked_entry_symbols().len();
    match reconcile_global_hook_install_states_for_symbols(&ready_symbols) {
        Ok(batch) => SkylineAllHookBatchBringupStateSummary {
            batch: summary_for_batch_bringup(callback_blocked_before_count, batch.clone()),
            states: summary_for_all_install_states_from_report(batch.final_report),
        },
        Err(error) => {
            SkylineAllHookBatchBringupStateSummary::error(error_kind_for_plugin_error(&error))
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks(
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookBatchBringupSummary {
    register_available_requested_hook_callbacks_and_bringup_callback_blocked_hooks(
        frame_callbacks,
        semantic_callbacks,
    )
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks_and_refresh_all_hook_install_states(
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineAllHookBatchBringupStateSummary {
    let registrations = match requested_hook_callback_registrations_from_available_raw_pointers(
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(registrations) => registrations,
        Err(error_kind) => return SkylineAllHookBatchBringupStateSummary::error(error_kind),
    };

    match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(
        &registrations,
    ) {
        Ok(bringup) => summary_for_batch_bringup_state_from_bringup(bringup),
        Err(error) => SkylineAllHookBatchBringupStateSummary::error(error_kind_for_plugin_error(&error)),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_registered_requested_hook(
    kind: SkylineRequestedHookKindFfi,
    context: *mut core::ffi::c_void,
) -> SkylineHookRunSummary {
    let kind = kind.as_hook_kind();
    if matches!(kind, HookKind::Main) {
        return SkylineHookRunSummary::error(kind.into(), SkylineFfiErrorKind::OperationFailed);
    }

    run_registered_requested_hook(kind, context)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_registered_select_action(
    context: *mut core::ffi::c_void,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_registered_requested_hook(
            SkylineRequestedHookKindFfi::SelectAction,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_registered_update_action(
    context: *mut core::ffi::c_void,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_registered_requested_hook(
            SkylineRequestedHookKindFfi::UpdateAction,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_registered_update_interrupt(
    context: *mut core::ffi::c_void,
) -> SkylineHookRunSummary {
    unsafe {
        ssbu_adaptive_ai_run_registered_requested_hook(
            SkylineRequestedHookKindFfi::UpdateInterrupt,
            context,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks(
    kind: SkylineRequestedHookKindFfi,
    context: *mut core::ffi::c_void,
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookRunSummary {
    let kind = kind.as_hook_kind();
    let callbacks = match requested_hook_callbacks_from_raw_pointers(
        kind,
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(callbacks) => callbacks,
        Err(error_kind) => return SkylineHookRunSummary::error(kind.into(), error_kind),
    };

    bringup_and_invoke_requested_hook_callbacks(kind, context, callbacks)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
    kind: SkylineRequestedHookKindFfi,
    frame_callbacks: *const SkylineRawFrameHookEngineCallbacks,
    semantic_callbacks: *const SkylineRawSemanticHookEngineCallbacks,
) -> SkylineHookInstallStateSummary {
    let kind = kind.as_hook_kind();
    let callbacks = match requested_hook_callbacks_from_raw_pointers(
        kind,
        frame_callbacks,
        semantic_callbacks,
    ) {
        Ok(callbacks) => callbacks,
        Err(error_kind) => return SkylineHookInstallStateSummary::error(kind.into(), error_kind),
    };

    register_requested_hook_callbacks_and_refresh_state(kind, callbacks)
}

#[unsafe(no_mangle)]
pub extern "C" fn ssbu_adaptive_ai_clear_requested_hook_engine_callbacks_and_refresh_state(
    kind: SkylineRequestedHookKindFfi,
) -> SkylineHookInstallStateSummary {
    let kind = kind.as_hook_kind();
    if matches!(kind, HookKind::Main) {
        return SkylineHookInstallStateSummary::error(kind.into(), SkylineFfiErrorKind::OperationFailed);
    }

    clear_requested_hook_callbacks_and_refresh_state(kind)
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        habits::HabitKind,
        identity::{OpponentIdentity, PlayerSlot},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{CombatantId, DigitalButton, InputSample, StickPosition},
    };
    use core::ffi::c_void;
    use time::macros::datetime;

    use super::*;
    use crate::{
        config::PluginConfig,
        coordinator::{CoordinatorEvent, MatchPhase},
        hook_bridge::{
            configure_global_hook_bridge, ingest_global_frame_with_runtime_suggestion,
            GLOBAL_HOOK_BRIDGE_TEST_MUTEX, HookFrameSource, HookSemanticSource,
        },
        plugin::refresh_global_hook_install_report,
        skyline_stub::clear_requested_hook_engine_callbacks,
        RawEventTick, RawFighterState, RawFrameTick, RawSemanticEvent,
    };

    fn dummy_observed_at(_context: *const c_void) -> time::OffsetDateTime {
        datetime!(2026-03-09 00:00 UTC)
    }

    fn dummy_phase(_context: *const c_void) -> MatchPhase {
        MatchPhase::InGame
    }

    fn dummy_stage(_context: *const c_void) -> Option<String> {
        Some("battlefield".to_string())
    }

    fn dummy_ai_character(_context: *const c_void) -> Option<String> {
        Some("Captain Falcon".to_string())
    }

    fn dummy_identity(_context: *const c_void) -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Training Dummy".to_string()),
            character: Some("Mario".to_string()),
        }
    }

    fn dummy_frame_tick(_context: *const c_void) -> RawFrameTick {
        RawFrameTick {
            frame_index: 0,
            match_time_ms: 0,
            fighters: Vec::new(),
            ai_decision: None,
        }
    }

    fn dummy_snapshot_input(_context: *const c_void) -> InputSample {
        InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::new(),
            pressed_buttons: Vec::new(),
        }
    }

    fn dummy_set_left_stick(_context: *mut c_void, _stick: StickPosition) {}
    fn dummy_set_c_stick(_context: *mut c_void, _stick: Option<StickPosition>) {}
    fn dummy_set_held_buttons(_context: *mut c_void, _buttons: &[DigitalButton]) {}
    fn dummy_set_pressed_buttons(_context: *mut c_void, _buttons: &[DigitalButton]) {}
    fn dummy_emit_frame_event(_context: *mut c_void, _event: CoordinatorEvent) {}

    fn dummy_frame_callbacks() -> SkylineRawFrameHookEngineCallbacks {
        SkylineRawFrameHookEngineCallbacks {
            observed_at: dummy_observed_at,
            phase: dummy_phase,
            stage: dummy_stage,
            ai_character: dummy_ai_character,
            opponent_identity: dummy_identity,
            frame_tick: dummy_frame_tick,
            snapshot_input: dummy_snapshot_input,
            set_left_stick: dummy_set_left_stick,
            set_c_stick: dummy_set_c_stick,
            set_held_buttons: dummy_set_held_buttons,
            set_pressed_buttons: dummy_set_pressed_buttons,
            emit_event: dummy_emit_frame_event,
        }
    }

    fn dummy_event_tick(_context: *const c_void) -> RawEventTick {
        RawEventTick {
            frame_index: 0,
            observed_at: datetime!(2026-03-09 00:00 UTC),
            subject: CombatantId::AdaptiveAi,
            event: RawSemanticEvent::HabitObservation {
                habit: adaptive_core::habits::HabitKind::NeutralJumpRate,
                occurred: true,
            },
        }
    }

    fn dummy_emit_semantic_event(_context: *mut c_void, _event: CoordinatorEvent) {}

    fn dummy_semantic_callbacks() -> SkylineRawSemanticHookEngineCallbacks {
        SkylineRawSemanticHookEngineCallbacks {
            phase: dummy_phase,
            stage: dummy_stage,
            ai_character: dummy_ai_character,
            opponent_identity: dummy_identity,
            event_tick: dummy_event_tick,
            emit_event: dummy_emit_semantic_event,
        }
    }

    fn reset_global_install_state() {
        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateInterrupt);
        let _ = refresh_global_hook_install_report();
    }

    #[test]
    fn ffi_select_action_bringup_registers_and_reconciles_callback_blocked_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = dummy_frame_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_bringup_select_action_with_raw_engine_callbacks(&callbacks)
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(
            summary.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
        assert_eq!(summary.registered_symbol_count, 1);
        assert_eq!(summary.callback_blocked_before_count, 3);
        assert_eq!(summary.reconciled_symbol_count, 3);
        assert_eq!(summary.newly_live_install_ready_count, 1);
        assert_eq!(summary.newly_installed_count, 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_update_interrupt_bringup_registers_and_reconciles_callback_blocked_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = dummy_semantic_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_bringup_update_interrupt_with_raw_engine_callbacks(&callbacks)
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert_eq!(
            summary.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
        assert_eq!(summary.registered_symbol_count, 1);
        assert_eq!(summary.callback_blocked_before_count, 3);
        assert_eq!(summary.reconciled_symbol_count, 3);
        assert_eq!(summary.newly_live_install_ready_count, 1);
        assert_eq!(summary.newly_installed_count, 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_bringup_returns_error_for_null_callback_pointer() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary = unsafe {
            ssbu_adaptive_ai_bringup_select_action_with_raw_engine_callbacks(core::ptr::null())
        };

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(summary.registered_symbol_count, 0);
        assert_eq!(summary.reconciled_symbol_count, 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_select_action_invocation_reports_observed_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());
        let summary = unsafe {
            ssbu_adaptive_ai_invoke_select_action_with_raw_engine_callbacks(
                (&mut context as *mut MockFrameEngineContext).cast(),
                &raw_frame_engine_callbacks(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(summary.callback_status, SkylineHookCallbackStatusFfi::Observed);
        assert!(summary.handled);
        assert!(!summary.override_applied);
        assert!(summary.should_continue_original);
        assert!(summary.emitted_event_count > 0);
        assert_eq!(summary.input_phase, SkylineRuntimeFrameInputPhaseFfi::None);
        assert!(summary.hook_input_field_patch.present);
        assert_eq!(summary.hook_input_field_patch.mode, SkylineRuntimeHookInputModeFfi::Passthrough);
        assert!(!summary.hook_input_field_patch.override_applied);
        assert_eq!(
            summary.hook_input_field_patch.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::None
        );
        assert!(!summary.hook_input_field_patch.held_buttons_present);
        assert!(!summary.hook_input_field_patch.pressed_buttons_present);
    }

    #[test]
    fn ffi_update_action_invocation_reports_activation_override() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        let summary = unsafe {
            ssbu_adaptive_ai_invoke_update_action_with_raw_engine_callbacks(
                (&mut context as *mut MockFrameEngineContext).cast(),
                &raw_frame_engine_callbacks(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert_eq!(
            summary.callback_status,
            SkylineHookCallbackStatusFfi::OverrideApplied
        );
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert!(summary.has_active_action);
        assert_eq!(
            summary.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
        assert!(summary.hook_input_field_patch.present);
        assert!(summary.hook_input_field_patch.override_applied);
        assert_eq!(
            summary.hook_input_field_patch.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
        assert!(summary.hook_input_field_patch.pressed_buttons_present);
        assert_ne!(summary.hook_input_field_patch.pressed_buttons_mask & (1 << 0), 0);
    }

    #[test]
    fn ffi_update_interrupt_invocation_reports_observed_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let mut context = MockSemanticEngineContext::new(semantic_source(10));
        let summary = unsafe {
            ssbu_adaptive_ai_invoke_update_interrupt_with_raw_engine_callbacks(
                (&mut context as *mut MockSemanticEngineContext).cast(),
                &raw_semantic_engine_callbacks(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert_eq!(summary.callback_status, SkylineHookCallbackStatusFfi::Observed);
        assert!(summary.handled);
        assert!(!summary.override_applied);
        assert!(summary.should_continue_original);
        assert!(summary.emitted_event_count > 0);
        assert!(!summary.hook_input_field_patch.present);
    }

    #[test]
    fn ffi_invocation_returns_error_for_null_context_pointer() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();
        let callbacks = raw_frame_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_invoke_select_action_with_raw_engine_callbacks(
                core::ptr::null_mut(),
                &callbacks,
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert!(!summary.handled);
    }

    #[test]
    fn ffi_refresh_hook_install_state_reports_callback_blocked_status() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary =
            ssbu_adaptive_ai_refresh_hook_install_state(SkylineRequestedHookKindFfi::SelectAction);

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(
            summary.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(!summary.hook_callbacks_registered);
        assert!(!summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
        assert!(summary.blocked_by_missing_engine_callbacks);
    }

    #[test]
    fn ffi_refresh_all_hook_install_states_reports_initial_blocked_state() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary = ssbu_adaptive_ai_refresh_all_hook_install_states();

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.requested_hook_count, 4);
        assert_eq!(summary.live_install_ready_count, 1);
        assert_eq!(summary.installed_count, 0);
        assert_eq!(summary.callback_blocked_count, 3);
        assert_eq!(
            summary.select_action.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.select_action.blocked_by_missing_engine_callbacks);
        assert_eq!(
            summary.main.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.main.hook_live_install_ready);
    }

    #[test]
    fn ffi_refresh_all_hook_install_states_reports_registered_hook_readiness() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let registered = unsafe {
            ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let summary = ssbu_adaptive_ai_refresh_all_hook_install_states();

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.live_install_ready_count, 2);
        assert_eq!(summary.callback_blocked_count, 2);
        assert!(summary.update_action.hook_callbacks_registered);
        assert!(summary.update_action.hook_live_install_ready);
        assert!(!summary.select_action.hook_callbacks_registered);
        assert!(summary.select_action.blocked_by_missing_engine_callbacks);
        reset_global_install_state();
    }

    #[test]
    fn ffi_describe_all_requested_hook_capabilities_reports_expected_callback_shapes() {
        let summary = ssbu_adaptive_ai_describe_all_requested_hook_capabilities();

        assert_eq!(
            summary.select_action.callback_set,
            SkylineEngineCallbackSetFfi::RawFrameObserve
        );
        assert!(summary.select_action.requires_input_snapshot);
        assert!(summary.select_action.requires_input_setters);
        assert!(summary.select_action.requires_event_sink);
        assert_eq!(
            summary.select_action.typed_engine_context_kind,
            SkylineTypedEngineContextKindFfi::SelectActionFrame
        );

        assert_eq!(
            summary.update_action.callback_set,
            SkylineEngineCallbackSetFfi::RawFrameApply
        );
        assert_eq!(
            summary.update_action.typed_engine_context_kind,
            SkylineTypedEngineContextKindFfi::UpdateActionFrame
        );

        assert_eq!(
            summary.update_interrupt.callback_set,
            SkylineEngineCallbackSetFfi::RawSemanticObserve
        );
        assert_eq!(
            summary.update_interrupt.typed_engine_context_kind,
            SkylineTypedEngineContextKindFfi::UpdateInterruptSemantic
        );

        assert_eq!(summary.main.callback_set, SkylineEngineCallbackSetFfi::None);
        assert_eq!(
            summary.main.typed_engine_context_kind,
            SkylineTypedEngineContextKindFfi::None
        );
        assert_eq!(summary.main.callback_requirement_mask, 0);
    }

    #[test]
    fn ffi_register_select_action_callbacks_and_refresh_state_reports_live_ready() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_register_select_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(
            summary.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
        assert!(!summary.blocked_by_missing_engine_callbacks);
        reset_global_install_state();
    }

    #[test]
    fn ffi_bringup_registered_requested_hook_reports_callbacks_not_registered() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary = ssbu_adaptive_ai_bringup_registered_requested_hook(
            SkylineRequestedHookKindFfi::SelectAction,
        );

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert_eq!(summary.error_kind, SkylineFfiErrorKind::CallbacksNotRegistered);
        assert!(!summary.hook_callbacks_registered);
        assert!(!summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
    }

    #[test]
    fn ffi_bringup_registered_update_action_reconciles_live_ready_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let registered = unsafe {
            ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
                SkylineRequestedHookKindFfi::UpdateAction,
                &callbacks,
                core::ptr::null(),
            )
        };
        assert!(registered.hook_live_install_ready);

        let summary =
            ssbu_adaptive_ai_bringup_registered_requested_hook(SkylineRequestedHookKindFfi::UpdateAction);

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert_eq!(
            summary.hook_install_status,
            SkylineHookInstallStatusFfi::UnsupportedPlatform
        );
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert_eq!(summary.reconciled_symbol_count, 1);
        reset_global_install_state();
    }

    #[test]
    fn ffi_bringup_registered_live_install_ready_hooks_without_callbacks_only_reconciles_main() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary = ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks();

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.callback_blocked_before_count, 3);
        assert_eq!(summary.reconciled_symbol_count, 1);
        assert_eq!(summary.final_live_install_ready_count, 1);
        assert_eq!(summary.final_installed_count, 0);
        assert_eq!(summary.final_callback_blocked_count, 3);
    }

    #[test]
    fn ffi_bringup_registered_live_install_ready_hooks_reconciles_registered_symbol_too() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let registered = unsafe {
            ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let summary = ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks();

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.callback_blocked_before_count, 2);
        assert_eq!(summary.reconciled_symbol_count, 2);
        assert_eq!(summary.final_live_install_ready_count, 2);
        assert_eq!(summary.final_installed_count, 0);
        assert_eq!(summary.final_callback_blocked_count, 2);
        reset_global_install_state();
    }

    #[test]
    fn ffi_bringup_registered_live_install_ready_hooks_and_refresh_all_states_reports_final_state() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let registered = unsafe {
            ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let summary =
            ssbu_adaptive_ai_bringup_registered_live_install_ready_hooks_and_refresh_all_hook_install_states();

        assert_eq!(summary.batch.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.batch.reconciled_symbol_count, 2);
        assert_eq!(summary.states.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.states.live_install_ready_count, 2);
        assert!(summary.states.update_action.hook_callbacks_registered);
        assert!(summary.states.update_action.hook_live_install_ready);
        assert!(summary.states.main.hook_live_install_ready);
        reset_global_install_state();
    }

    #[test]
    fn ffi_register_available_callbacks_and_bringup_callback_blocked_hooks_reports_batch_ready_state() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let frame_callbacks = raw_frame_engine_callbacks();
        let semantic_callbacks = raw_semantic_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks(
                &frame_callbacks,
                &semantic_callbacks,
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.callback_blocked_before_count, 3);
        assert_eq!(summary.reconciled_symbol_count, 3);
        assert_eq!(summary.newly_live_install_ready_count, 3);
        assert_eq!(summary.newly_installed_count, 0);
        assert_eq!(summary.final_live_install_ready_count, 4);
        assert_eq!(summary.final_installed_count, 0);
        assert_eq!(summary.final_callback_blocked_count, 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_register_available_callbacks_and_bringup_callback_blocked_hooks_requires_a_callback_table() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();

        let summary = unsafe {
            ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks(
                core::ptr::null(),
                core::ptr::null(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.error_kind, SkylineFfiErrorKind::NullCallbacks);
    }

    #[test]
    fn ffi_register_available_callbacks_and_bringup_callback_blocked_hooks_and_refresh_all_states_reports_final_state() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let frame_callbacks = raw_frame_engine_callbacks();
        let semantic_callbacks = raw_semantic_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_register_available_raw_engine_callbacks_and_bringup_callback_blocked_hooks_and_refresh_all_hook_install_states(
                &frame_callbacks,
                &semantic_callbacks,
            )
        };

        assert_eq!(summary.batch.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.batch.reconciled_symbol_count, 3);
        assert_eq!(summary.states.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.states.live_install_ready_count, 4);
        assert_eq!(summary.states.callback_blocked_count, 0);
        assert!(summary.states.select_action.hook_live_install_ready);
        assert!(summary.states.update_action.hook_live_install_ready);
        assert!(summary.states.update_interrupt.hook_live_install_ready);
        assert!(summary.states.main.hook_live_install_ready);
        reset_global_install_state();
    }

    #[test]
    fn ffi_run_registered_requested_hook_reports_callbacks_not_registered() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());

        let summary = unsafe {
            ssbu_adaptive_ai_run_registered_requested_hook(
                SkylineRequestedHookKindFfi::UpdateAction,
                (&mut context as *mut MockFrameEngineContext).cast(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert_eq!(summary.error_kind, SkylineFfiErrorKind::CallbacksNotRegistered);
        assert!(!summary.hook_callbacks_registered);
        assert!(!summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
    }

    #[test]
    fn ffi_clear_select_action_callbacks_and_refresh_state_reports_blocked_again() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let registered = unsafe {
            ssbu_adaptive_ai_register_select_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let cleared = ssbu_adaptive_ai_clear_select_action_raw_engine_callbacks_and_refresh_state();
        assert_eq!(cleared.status, SkylineFfiStatus::Ok);
        assert_eq!(cleared.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert!(!cleared.hook_callbacks_registered);
        assert!(!cleared.hook_live_install_ready);
        assert!(!cleared.hook_installed);
        assert!(cleared.blocked_by_missing_engine_callbacks);
    }

    #[test]
    fn ffi_invoke_registered_update_action_uses_persisted_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let callbacks = raw_frame_engine_callbacks();
        let registered = unsafe {
            ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");
        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());

        let summary = unsafe {
            ssbu_adaptive_ai_invoke_registered_update_action(
                (&mut context as *mut MockFrameEngineContext).cast(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert_eq!(
            summary.callback_status,
            SkylineHookCallbackStatusFfi::OverrideApplied
        );
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert_eq!(
            summary.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
        reset_global_install_state();
    }

    #[test]
    fn ffi_invoke_registered_update_interrupt_uses_persisted_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let callbacks = raw_semantic_engine_callbacks();
        let registered = unsafe {
            ssbu_adaptive_ai_register_update_interrupt_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let mut context = MockSemanticEngineContext::new(semantic_source(10));
        let summary = unsafe {
            ssbu_adaptive_ai_invoke_registered_update_interrupt(
                (&mut context as *mut MockSemanticEngineContext).cast(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert_eq!(summary.callback_status, SkylineHookCallbackStatusFfi::Observed);
        assert!(summary.handled);
        assert!(!summary.override_applied);
        assert!(summary.emitted_event_count > 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_run_registered_update_action_brings_up_and_invokes_with_persisted_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let callbacks = raw_frame_engine_callbacks();
        let registered = unsafe {
            ssbu_adaptive_ai_register_update_action_raw_engine_callbacks_and_refresh_state(
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");
        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());

        let summary = unsafe {
            ssbu_adaptive_ai_run_registered_update_action(
                (&mut context as *mut MockFrameEngineContext).cast(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert_eq!(summary.reconciled_symbol_count, 1);
        assert_eq!(
            summary.callback_status,
            SkylineHookCallbackStatusFfi::OverrideApplied
        );
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert_eq!(
            summary.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
        reset_global_install_state();
    }

    #[test]
    fn ffi_run_update_action_brings_up_and_invokes_override() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        let callbacks = raw_frame_engine_callbacks();
        let summary = unsafe {
            ssbu_adaptive_ai_run_update_action_with_raw_engine_callbacks(
                (&mut context as *mut MockFrameEngineContext).cast(),
                &callbacks,
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert_eq!(
            summary.callback_status,
            SkylineHookCallbackStatusFfi::OverrideApplied
        );
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert!(summary.should_continue_original);
        assert!(summary.has_active_action);
        assert_eq!(
            summary.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
        assert!(summary.registered_symbol_count >= 1);
        assert!(summary.reconciled_symbol_count >= 1);
        assert!(summary.newly_live_install_ready_count >= 1);
    }

    #[test]
    fn ffi_run_update_interrupt_brings_up_and_invokes_semantic_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let mut context = MockSemanticEngineContext::new(semantic_source(10));
        let callbacks = raw_semantic_engine_callbacks();
        let summary = unsafe {
            ssbu_adaptive_ai_run_update_interrupt_with_raw_engine_callbacks(
                (&mut context as *mut MockSemanticEngineContext).cast(),
                &callbacks,
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert_eq!(summary.callback_status, SkylineHookCallbackStatusFfi::Observed);
        assert!(summary.handled);
        assert!(!summary.override_applied);
        assert!(summary.should_continue_original);
        assert!(summary.emitted_event_count > 0);
        assert!(summary.registered_symbol_count >= 1);
        assert!(summary.reconciled_symbol_count >= 1);
        assert!(summary.newly_live_install_ready_count >= 1);
    }

    #[test]
    fn ffi_generic_invoke_requested_hook_dispatches_update_action() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");
        let mut context =
            MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        let callbacks = raw_frame_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_invoke_requested_hook_with_raw_engine_callbacks(
                SkylineRequestedHookKindFfi::UpdateAction,
                (&mut context as *mut MockFrameEngineContext).cast(),
                &callbacks,
                core::ptr::null(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateAction);
        assert_eq!(
            summary.callback_status,
            SkylineHookCallbackStatusFfi::OverrideApplied
        );
        assert!(summary.handled);
        assert!(summary.override_applied);
        assert_eq!(
            summary.input_phase,
            SkylineRuntimeFrameInputPhaseFfi::Activation
        );
    }

    #[test]
    fn ffi_generic_invoke_registered_requested_hook_dispatches_update_interrupt() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let callbacks = raw_semantic_engine_callbacks();
        let registered = unsafe {
            ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
                SkylineRequestedHookKindFfi::UpdateInterrupt,
                core::ptr::null(),
                &callbacks,
            )
        };
        assert!(registered.hook_live_install_ready);

        let mut context = MockSemanticEngineContext::new(semantic_source(10));
        let summary = unsafe {
            ssbu_adaptive_ai_invoke_registered_requested_hook(
                SkylineRequestedHookKindFfi::UpdateInterrupt,
                (&mut context as *mut MockSemanticEngineContext).cast(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert_eq!(summary.callback_status, SkylineHookCallbackStatusFfi::Observed);
        assert!(summary.handled);
        assert!(!summary.override_applied);
        assert!(summary.emitted_event_count > 0);
        reset_global_install_state();
    }

    #[test]
    fn ffi_generic_run_requested_hook_requires_matching_callback_shape() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        configure_runtime_bridge();

        let mut context = MockSemanticEngineContext::new(semantic_source(10));
        let frame_callbacks = raw_frame_engine_callbacks();
        let summary = unsafe {
            ssbu_adaptive_ai_run_requested_hook_with_raw_engine_callbacks(
                SkylineRequestedHookKindFfi::UpdateInterrupt,
                (&mut context as *mut MockSemanticEngineContext).cast(),
                &frame_callbacks,
                core::ptr::null(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Error);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::UpdateInterrupt);
        assert_eq!(summary.error_kind, SkylineFfiErrorKind::NullCallbacks);
        assert!(!summary.handled);
    }

    #[test]
    fn ffi_generic_register_requested_hook_callbacks_and_refresh_state_dispatches_select_action() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        reset_global_install_state();
        let callbacks = raw_frame_engine_callbacks();

        let summary = unsafe {
            ssbu_adaptive_ai_register_requested_hook_raw_engine_callbacks_and_refresh_state(
                SkylineRequestedHookKindFfi::SelectAction,
                &callbacks,
                core::ptr::null(),
            )
        };

        assert_eq!(summary.status, SkylineFfiStatus::Ok);
        assert_eq!(summary.hook_kind, SkylineRequestedHookKindFfi::SelectAction);
        assert!(summary.hook_callbacks_registered);
        assert!(summary.hook_live_install_ready);
        assert!(!summary.hook_installed);
        assert!(!summary.blocked_by_missing_engine_callbacks);
        reset_global_install_state();
    }

    fn configure_runtime_bridge() {
        reset_global_install_state();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");
    }

    struct MockFrameEngineContext {
        source: MockFrameSource,
        input: InputSample,
        events: Vec<CoordinatorEvent>,
    }

    impl MockFrameEngineContext {
        fn new(source: MockFrameSource, input: InputSample) -> Self {
            Self {
                source,
                input,
                events: Vec::new(),
            }
        }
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

    struct MockSemanticEngineContext {
        source: MockSemanticSource,
        events: Vec<CoordinatorEvent>,
    }

    impl MockSemanticEngineContext {
        fn new(source: MockSemanticSource) -> Self {
            Self {
                source,
                events: Vec::new(),
            }
        }
    }

    fn raw_frame_engine_callbacks() -> SkylineRawFrameHookEngineCallbacks {
        SkylineRawFrameHookEngineCallbacks {
            observed_at: |context| unsafe { &*(context as *const MockFrameEngineContext) }.source.observed_at,
            phase: |context| unsafe { &*(context as *const MockFrameEngineContext) }.source.phase,
            stage: |context| unsafe { &*(context as *const MockFrameEngineContext) }.source.stage.clone(),
            ai_character: |context| unsafe {
                &*(context as *const MockFrameEngineContext)
            }
            .source
            .ai_character
            .clone(),
            opponent_identity: |context| unsafe {
                &*(context as *const MockFrameEngineContext)
            }
            .source
            .opponent_identity
            .clone(),
            frame_tick: |context| unsafe { &*(context as *const MockFrameEngineContext) }.source.tick.clone(),
            snapshot_input: |context| unsafe { &*(context as *const MockFrameEngineContext) }.input.clone(),
            set_left_stick: |context, stick| unsafe {
                &mut *(context as *mut MockFrameEngineContext)
            }
            .input
            .left_stick = stick,
            set_c_stick: |context, stick| unsafe { &mut *(context as *mut MockFrameEngineContext) }.input.c_stick = stick,
            set_held_buttons: |context, buttons| unsafe {
                &mut *(context as *mut MockFrameEngineContext)
            }
            .input
            .held_buttons = buttons.to_vec(),
            set_pressed_buttons: |context, buttons| unsafe {
                &mut *(context as *mut MockFrameEngineContext)
            }
            .input
            .pressed_buttons = buttons.to_vec(),
            emit_event: |context, event| unsafe {
                &mut *(context as *mut MockFrameEngineContext)
            }
            .events
            .push(event),
        }
    }

    fn raw_semantic_engine_callbacks() -> SkylineRawSemanticHookEngineCallbacks {
        SkylineRawSemanticHookEngineCallbacks {
            phase: |context| unsafe { &*(context as *const MockSemanticEngineContext) }.source.phase,
            stage: |context| unsafe { &*(context as *const MockSemanticEngineContext) }.source.stage.clone(),
            ai_character: |context| unsafe {
                &*(context as *const MockSemanticEngineContext)
            }
            .source
            .ai_character
            .clone(),
            opponent_identity: |context| unsafe {
                &*(context as *const MockSemanticEngineContext)
            }
            .source
            .opponent_identity
            .clone(),
            event_tick: |context| unsafe {
                &*(context as *const MockSemanticEngineContext)
            }
            .source
            .tick
            .clone(),
            emit_event: |context, event| unsafe {
                &mut *(context as *mut MockSemanticEngineContext)
            }
            .events
            .push(event),
        }
    }

    fn frame_source(frame_index: u64) -> MockFrameSource {
        MockFrameSource {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawFrameTick {
                frame_index,
                match_time_ms: frame_index * 16,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, adaptive_core::telemetry::Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, adaptive_core::telemetry::Situation::Grounded, "idle"),
                ],
                ai_decision: None,
            },
        }
    }

    fn semantic_source(frame_index: u64) -> MockSemanticSource {
        MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index,
                observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        }
    }

    fn fighter(
        fighter: CombatantId,
        position_x: f32,
        situation: adaptive_core::telemetry::Situation,
        action: &str,
    ) -> RawFighterState {
        RawFighterState {
            fighter,
            character: Some(match fighter {
                CombatantId::AdaptiveAi => "Captain Falcon".to_string(),
                CombatantId::Opponent => "Mario".to_string(),
            }),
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
            stage_region: adaptive_core::telemetry::StageRegion::Center,
            facing: if fighter == CombatantId::AdaptiveAi {
                adaptive_core::telemetry::FacingDirection::Right
            } else {
                adaptive_core::telemetry::FacingDirection::Left
            },
            input: Some(idle_input()),
        }
    }

    fn idle_input() -> InputSample {
        InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::new(),
            pressed_buttons: Vec::new(),
        }
    }

    fn identity() -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Training Mario".to_string()),
            character: Some("Mario".to_string()),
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
                base_address: 0x1E3CBCD0000,
                base_address_hex: "0x1E3CBCD0000".to_string(),
                end_address: 0x1E3CBCD1000,
                end_address_hex: "0x1E3CBCD1000".to_string(),
                signatures: vec!["sig_a".to_string()],
                selection_reason: "stable".to_string(),
                classifications: vec!["live_counter".to_string()],
                model_score: 0.91,
                decision: "integrate_now".to_string(),
                reason: "strong live counter".to_string(),
                live_changed_transition_count: Some(14),
                live_total_differing_byte_count: Some(48),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x120,
                    offset_hex: "0x120".to_string(),
                    address: 0x1E3CBCD0120,
                    address_hex: "0x1E3CBCD0120".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.91,
                    decision: "integrate_now".to_string(),
                    live_changed_transition_count: Some(14),
                    live_total_differing_byte_count: Some(48),
                }],
            }],
            live_watch_regions: vec![StateSignalRegion {
                role: "watch_live".to_string(),
                base_address: 0x1615ED8F000,
                base_address_hex: "0x1615ED8F000".to_string(),
                end_address: 0x1615ED90000,
                end_address_hex: "0x1615ED90000".to_string(),
                signatures: vec!["sig_watch".to_string()],
                selection_reason: "volatile".to_string(),
                classifications: vec!["watch_live".to_string()],
                model_score: 0.67,
                decision: "watch_live".to_string(),
                reason: "watch for follow-up".to_string(),
                live_changed_transition_count: Some(4),
                live_total_differing_byte_count: Some(8),
                top_offsets: vec![StateSignalOffset {
                    offset: 0x88,
                    offset_hex: "0x88".to_string(),
                    address: 0x1615ED8F088,
                    address_hex: "0x1615ED8F088".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.67,
                    decision: "watch_live".to_string(),
                    live_changed_transition_count: Some(4),
                    live_total_differing_byte_count: Some(8),
                }],
            }],
        }
    }
}
