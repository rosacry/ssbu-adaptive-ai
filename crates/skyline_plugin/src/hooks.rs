#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookKind {
    SelectAction,
    UpdateAction,
    UpdateInterrupt,
    Main,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookProcessingMode {
    ObserveFrame,
    ApplyRuntimeControl,
    ObserveSemantic,
    LifecycleOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookExecutionRoute {
    FrameObserve,
    FrameApplyRuntimeControl,
    SemanticObserve,
    LifecycleOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookStubEntrypoint {
    SelectActionWithTarget,
    UpdateActionWithTarget,
    UpdateInterruptSemantic,
    MainLifecycle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookStubPayloadKind {
    FrameWithTarget,
    Semantic,
    Lifecycle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookInstallStrategy {
    SkylineSymbolHook,
    BuiltinLifecycleEntrypoint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookBindingMode {
    SkylineSymbolToStub,
    BuiltinLifecycle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineEngineCallbackSet {
    None,
    RawFrameObserve,
    RawFrameApply,
    RawSemanticObserve,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineEngineCallbackRequirement {
    ObservedAt,
    Phase,
    Stage,
    AiCharacter,
    OpponentIdentity,
    FrameTick,
    SnapshotInput,
    SetLeftStick,
    SetCStick,
    SetHeldButtons,
    SetPressedButtons,
    EventTick,
    EmitEvent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineTypedEngineContextKind {
    SelectActionFrame,
    UpdateActionFrame,
    UpdateInterruptSemantic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineTypedEngineContextContract {
    pub kind: SkylineTypedEngineContextKind,
    pub invoke_helper_name: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineEngineCallbackContract {
    pub callback_set: SkylineEngineCallbackSet,
    pub requires_input_snapshot: bool,
    pub requires_input_setters: bool,
    pub requires_event_sink: bool,
}

impl SkylineEngineCallbackContract {
    pub const fn requirements(self) -> &'static [SkylineEngineCallbackRequirement] {
        match self.callback_set {
            SkylineEngineCallbackSet::None => &[],
            SkylineEngineCallbackSet::RawFrameObserve => &[
                SkylineEngineCallbackRequirement::ObservedAt,
                SkylineEngineCallbackRequirement::Phase,
                SkylineEngineCallbackRequirement::Stage,
                SkylineEngineCallbackRequirement::AiCharacter,
                SkylineEngineCallbackRequirement::OpponentIdentity,
                SkylineEngineCallbackRequirement::FrameTick,
                SkylineEngineCallbackRequirement::SnapshotInput,
                SkylineEngineCallbackRequirement::SetLeftStick,
                SkylineEngineCallbackRequirement::SetCStick,
                SkylineEngineCallbackRequirement::SetHeldButtons,
                SkylineEngineCallbackRequirement::SetPressedButtons,
                SkylineEngineCallbackRequirement::EmitEvent,
            ],
            SkylineEngineCallbackSet::RawFrameApply => &[
                SkylineEngineCallbackRequirement::ObservedAt,
                SkylineEngineCallbackRequirement::Phase,
                SkylineEngineCallbackRequirement::Stage,
                SkylineEngineCallbackRequirement::AiCharacter,
                SkylineEngineCallbackRequirement::OpponentIdentity,
                SkylineEngineCallbackRequirement::FrameTick,
                SkylineEngineCallbackRequirement::SnapshotInput,
                SkylineEngineCallbackRequirement::SetLeftStick,
                SkylineEngineCallbackRequirement::SetCStick,
                SkylineEngineCallbackRequirement::SetHeldButtons,
                SkylineEngineCallbackRequirement::SetPressedButtons,
                SkylineEngineCallbackRequirement::EmitEvent,
            ],
            SkylineEngineCallbackSet::RawSemanticObserve => &[
                SkylineEngineCallbackRequirement::Phase,
                SkylineEngineCallbackRequirement::Stage,
                SkylineEngineCallbackRequirement::AiCharacter,
                SkylineEngineCallbackRequirement::OpponentIdentity,
                SkylineEngineCallbackRequirement::EventTick,
                SkylineEngineCallbackRequirement::EmitEvent,
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SkylineReplacementStubAbi {
    SelectActionOpaqueAiContext,
    UpdateActionOpaqueAiContext,
    UpdateInterruptOpaqueAiContext,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookRegistrarAction {
    InstallSkylineSymbolHook {
        symbol_name: &'static str,
        stub_export_name: &'static str,
        payload_kind: HookStubPayloadKind,
        execution_route: HookExecutionRoute,
    },
    UseBuiltinLifecycleEntrypoint {
        symbol_name: &'static str,
        stub_export_name: &'static str,
        execution_route: HookExecutionRoute,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HookInstallStatus {
    Installed,
    PendingBinding,
    UnsupportedPlatform,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookInstallOutcome {
    pub status: HookInstallStatus,
    pub detail: &'static str,
}

impl HookKind {
    pub const fn symbol_name(self) -> &'static str {
        match self {
            HookKind::SelectAction => "select_action",
            HookKind::UpdateAction => "update_action",
            HookKind::UpdateInterrupt => "update_interrupt",
            HookKind::Main => "main",
        }
    }

    pub const fn processing_mode(self) -> HookProcessingMode {
        match self {
            HookKind::SelectAction => HookProcessingMode::ObserveFrame,
            HookKind::UpdateAction => HookProcessingMode::ApplyRuntimeControl,
            HookKind::UpdateInterrupt => HookProcessingMode::ObserveSemantic,
            HookKind::Main => HookProcessingMode::LifecycleOnly,
        }
    }

    pub const fn execution_route(self) -> HookExecutionRoute {
        match self {
            HookKind::SelectAction => HookExecutionRoute::FrameObserve,
            HookKind::UpdateAction => HookExecutionRoute::FrameApplyRuntimeControl,
            HookKind::UpdateInterrupt => HookExecutionRoute::SemanticObserve,
            HookKind::Main => HookExecutionRoute::LifecycleOnly,
        }
    }

    pub const fn install_strategy(self) -> HookInstallStrategy {
        match self {
            HookKind::SelectAction | HookKind::UpdateAction | HookKind::UpdateInterrupt => {
                HookInstallStrategy::SkylineSymbolHook
            }
            HookKind::Main => HookInstallStrategy::BuiltinLifecycleEntrypoint,
        }
    }

    pub const fn stub_entrypoint(self) -> HookStubEntrypoint {
        match self {
            HookKind::SelectAction => HookStubEntrypoint::SelectActionWithTarget,
            HookKind::UpdateAction => HookStubEntrypoint::UpdateActionWithTarget,
            HookKind::UpdateInterrupt => HookStubEntrypoint::UpdateInterruptSemantic,
            HookKind::Main => HookStubEntrypoint::MainLifecycle,
        }
    }
}

impl HookStubEntrypoint {
    pub const fn export_name(self) -> &'static str {
        match self {
            HookStubEntrypoint::SelectActionWithTarget => "run_select_action_hook_stub_with_target",
            HookStubEntrypoint::UpdateActionWithTarget => "run_update_action_hook_stub_with_target",
            HookStubEntrypoint::UpdateInterruptSemantic => "run_update_interrupt_hook_stub",
            HookStubEntrypoint::MainLifecycle => "run_main_hook_stub",
        }
    }

    pub const fn payload_kind(self) -> HookStubPayloadKind {
        match self {
            HookStubEntrypoint::SelectActionWithTarget
            | HookStubEntrypoint::UpdateActionWithTarget => HookStubPayloadKind::FrameWithTarget,
            HookStubEntrypoint::UpdateInterruptSemantic => HookStubPayloadKind::Semantic,
            HookStubEntrypoint::MainLifecycle => HookStubPayloadKind::Lifecycle,
        }
    }
}

impl HookDescriptor {
    pub const fn processing_mode(self) -> HookProcessingMode {
        self.kind.processing_mode()
    }

    pub const fn execution_route(self) -> HookExecutionRoute {
        self.kind.execution_route()
    }

    pub const fn install_strategy(self) -> HookInstallStrategy {
        self.kind.install_strategy()
    }

    pub const fn stub_entrypoint(self) -> HookStubEntrypoint {
        self.kind.stub_entrypoint()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookDescriptor {
    pub kind: HookKind,
    pub symbol_name: &'static str,
    pub purpose: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookInstallTarget {
    pub descriptor: HookDescriptor,
    pub execution_route: HookExecutionRoute,
    pub install_strategy: HookInstallStrategy,
    pub stub_entrypoint: HookStubEntrypoint,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookBindingPlan {
    pub target: HookInstallTarget,
    pub binding_mode: HookBindingMode,
    pub binding_symbol_name: &'static str,
    pub stub_export_name: &'static str,
    pub stub_payload_kind: HookStubPayloadKind,
    pub engine_callback_contract: SkylineEngineCallbackContract,
    pub typed_engine_context_contract: Option<SkylineTypedEngineContextContract>,
    pub replacement_stub_export_name: Option<&'static str>,
    pub replacement_stub_abi: Option<SkylineReplacementStubAbi>,
    pub original_storage_symbol_name: Option<&'static str>,
}

impl HookInstallTarget {
    pub const fn stub_export_name(self) -> &'static str {
        self.stub_entrypoint.export_name()
    }

    pub const fn stub_payload_kind(self) -> HookStubPayloadKind {
        self.stub_entrypoint.payload_kind()
    }

    pub const fn binding_mode(self) -> HookBindingMode {
        match self.install_strategy {
            HookInstallStrategy::SkylineSymbolHook => HookBindingMode::SkylineSymbolToStub,
            HookInstallStrategy::BuiltinLifecycleEntrypoint => HookBindingMode::BuiltinLifecycle,
        }
    }

    pub const fn binding_symbol_name(self) -> &'static str {
        self.descriptor.symbol_name
    }

    pub const fn binding_plan(self) -> HookBindingPlan {
        HookBindingPlan {
            target: self,
            binding_mode: self.binding_mode(),
            binding_symbol_name: self.binding_symbol_name(),
            stub_export_name: self.stub_export_name(),
            stub_payload_kind: self.stub_payload_kind(),
            engine_callback_contract: self.engine_callback_contract(),
            typed_engine_context_contract: self.typed_engine_context_contract(),
            replacement_stub_export_name: self.replacement_stub_export_name(),
            replacement_stub_abi: self.replacement_stub_abi(),
            original_storage_symbol_name: self.original_storage_symbol_name(),
        }
    }

    pub const fn engine_callback_contract(self) -> SkylineEngineCallbackContract {
        match self.execution_route {
            HookExecutionRoute::FrameObserve => SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawFrameObserve,
                requires_input_snapshot: true,
                requires_input_setters: true,
                requires_event_sink: true,
            },
            HookExecutionRoute::FrameApplyRuntimeControl => SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawFrameApply,
                requires_input_snapshot: true,
                requires_input_setters: true,
                requires_event_sink: true,
            },
            HookExecutionRoute::SemanticObserve => SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawSemanticObserve,
                requires_input_snapshot: false,
                requires_input_setters: false,
                requires_event_sink: true,
            },
            HookExecutionRoute::LifecycleOnly => SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::None,
                requires_input_snapshot: false,
                requires_input_setters: false,
                requires_event_sink: false,
            },
        }
    }

    pub const fn typed_engine_context_contract(self) -> Option<SkylineTypedEngineContextContract> {
        match self.descriptor.kind {
            HookKind::SelectAction => Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::SelectActionFrame,
                invoke_helper_name:
                    "invoke_select_action_replacement_stub_with_select_action_context",
            }),
            HookKind::UpdateAction => Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::UpdateActionFrame,
                invoke_helper_name:
                    "invoke_update_action_replacement_stub_with_update_action_context",
            }),
            HookKind::UpdateInterrupt => Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::UpdateInterruptSemantic,
                invoke_helper_name:
                    "invoke_update_interrupt_replacement_stub_with_update_interrupt_context",
            }),
            HookKind::Main => None,
        }
    }

    pub const fn replacement_stub_export_name(self) -> Option<&'static str> {
        match self.install_strategy {
            HookInstallStrategy::SkylineSymbolHook => Some(match self.descriptor.kind {
                HookKind::SelectAction => "skyline_select_action_replacement_stub",
                HookKind::UpdateAction => "skyline_update_action_replacement_stub",
                HookKind::UpdateInterrupt => "skyline_update_interrupt_replacement_stub",
                HookKind::Main => unreachable!(),
            }),
            HookInstallStrategy::BuiltinLifecycleEntrypoint => None,
        }
    }

    pub const fn replacement_stub_abi(self) -> Option<SkylineReplacementStubAbi> {
        match self.install_strategy {
            HookInstallStrategy::SkylineSymbolHook => Some(match self.descriptor.kind {
                HookKind::SelectAction => SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
                HookKind::UpdateAction => SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
                HookKind::UpdateInterrupt => {
                    SkylineReplacementStubAbi::UpdateInterruptOpaqueAiContext
                }
                HookKind::Main => unreachable!(),
            }),
            HookInstallStrategy::BuiltinLifecycleEntrypoint => None,
        }
    }

    pub const fn original_storage_symbol_name(self) -> Option<&'static str> {
        match self.descriptor.kind {
            HookKind::SelectAction => Some("ORIGINAL_SELECT_ACTION_HOOK"),
            HookKind::UpdateAction => Some("ORIGINAL_UPDATE_ACTION_HOOK"),
            HookKind::UpdateInterrupt => Some("ORIGINAL_UPDATE_INTERRUPT_HOOK"),
            HookKind::Main => None,
        }
    }
}

impl HookBindingPlan {
    pub const fn registrar_action(self) -> HookRegistrarAction {
        match self.binding_mode {
            HookBindingMode::SkylineSymbolToStub => HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name: self.binding_symbol_name,
                stub_export_name: self.stub_export_name,
                payload_kind: self.stub_payload_kind,
                execution_route: self.target.execution_route,
            },
            HookBindingMode::BuiltinLifecycle => HookRegistrarAction::UseBuiltinLifecycleEntrypoint {
                symbol_name: self.binding_symbol_name,
                stub_export_name: self.stub_export_name,
                execution_route: self.target.execution_route,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookInstallAttempt {
    pub plan: HookBindingPlan,
    pub outcome: HookInstallOutcome,
}

pub const REQUESTED_HOOKS: [HookDescriptor; 4] = [
    HookDescriptor {
        kind: HookKind::SelectAction,
        symbol_name: HookKind::SelectAction.symbol_name(),
        purpose: "Capture high-level CPU action selection decisions and pre-commit state.",
    },
    HookDescriptor {
        kind: HookKind::UpdateAction,
        symbol_name: HookKind::UpdateAction.symbol_name(),
        purpose: "Capture per-frame action updates during active gameplay.",
    },
    HookDescriptor {
        kind: HookKind::UpdateInterrupt,
        symbol_name: HookKind::UpdateInterrupt.symbol_name(),
        purpose: "Capture interrupts and branch decisions for segmented events.",
    },
    HookDescriptor {
        kind: HookKind::Main,
        symbol_name: HookKind::Main.symbol_name(),
        purpose: "Attach plugin lifecycle initialization to the AI module load path.",
    },
];

pub const REQUESTED_HOOK_INSTALL_TARGETS: [HookInstallTarget; 4] = [
    HookInstallTarget {
        descriptor: REQUESTED_HOOKS[0],
        execution_route: REQUESTED_HOOKS[0].execution_route(),
        install_strategy: REQUESTED_HOOKS[0].install_strategy(),
        stub_entrypoint: REQUESTED_HOOKS[0].stub_entrypoint(),
    },
    HookInstallTarget {
        descriptor: REQUESTED_HOOKS[1],
        execution_route: REQUESTED_HOOKS[1].execution_route(),
        install_strategy: REQUESTED_HOOKS[1].install_strategy(),
        stub_entrypoint: REQUESTED_HOOKS[1].stub_entrypoint(),
    },
    HookInstallTarget {
        descriptor: REQUESTED_HOOKS[2],
        execution_route: REQUESTED_HOOKS[2].execution_route(),
        install_strategy: REQUESTED_HOOKS[2].install_strategy(),
        stub_entrypoint: REQUESTED_HOOKS[2].stub_entrypoint(),
    },
    HookInstallTarget {
        descriptor: REQUESTED_HOOKS[3],
        execution_route: REQUESTED_HOOKS[3].execution_route(),
        install_strategy: REQUESTED_HOOKS[3].install_strategy(),
        stub_entrypoint: REQUESTED_HOOKS[3].stub_entrypoint(),
    },
];

pub const REQUESTED_HOOK_BINDING_PLANS: [HookBindingPlan; 4] = [
    REQUESTED_HOOK_INSTALL_TARGETS[0].binding_plan(),
    REQUESTED_HOOK_INSTALL_TARGETS[1].binding_plan(),
    REQUESTED_HOOK_INSTALL_TARGETS[2].binding_plan(),
    REQUESTED_HOOK_INSTALL_TARGETS[3].binding_plan(),
];

pub const fn requested_hook_descriptor(kind: HookKind) -> HookDescriptor {
    match kind {
        HookKind::SelectAction => REQUESTED_HOOKS[0],
        HookKind::UpdateAction => REQUESTED_HOOKS[1],
        HookKind::UpdateInterrupt => REQUESTED_HOOKS[2],
        HookKind::Main => REQUESTED_HOOKS[3],
    }
}

pub fn find_requested_hook_descriptor(symbol_name: &str) -> Option<HookDescriptor> {
    REQUESTED_HOOKS
        .iter()
        .copied()
        .find(|descriptor| descriptor.symbol_name == symbol_name)
}

pub const fn requested_hook_install_target(kind: HookKind) -> HookInstallTarget {
    match kind {
        HookKind::SelectAction => REQUESTED_HOOK_INSTALL_TARGETS[0],
        HookKind::UpdateAction => REQUESTED_HOOK_INSTALL_TARGETS[1],
        HookKind::UpdateInterrupt => REQUESTED_HOOK_INSTALL_TARGETS[2],
        HookKind::Main => REQUESTED_HOOK_INSTALL_TARGETS[3],
    }
}

pub fn find_requested_hook_install_target(symbol_name: &str) -> Option<HookInstallTarget> {
    REQUESTED_HOOK_INSTALL_TARGETS
        .iter()
        .copied()
        .find(|target| target.descriptor.symbol_name == symbol_name)
}

pub const fn requested_hook_binding_plan(kind: HookKind) -> HookBindingPlan {
    requested_hook_install_target(kind).binding_plan()
}

pub fn find_requested_hook_binding_plan(symbol_name: &str) -> Option<HookBindingPlan> {
    REQUESTED_HOOK_BINDING_PLANS
        .iter()
        .copied()
        .find(|plan| plan.binding_symbol_name == symbol_name)
}

pub const fn requested_hook_registrar_action(kind: HookKind) -> HookRegistrarAction {
    requested_hook_binding_plan(kind).registrar_action()
}

pub fn find_requested_hook_registrar_action(symbol_name: &str) -> Option<HookRegistrarAction> {
    find_requested_hook_binding_plan(symbol_name).map(HookBindingPlan::registrar_action)
}

pub trait HookRegistrar {
    fn install(&mut self, plan: HookBindingPlan) -> HookInstallOutcome;
}

#[derive(Default)]
pub struct PendingHookRegistrar;

impl HookRegistrar for PendingHookRegistrar {
    fn install(&mut self, _plan: HookBindingPlan) -> HookInstallOutcome {
        HookInstallOutcome {
            status: HookInstallStatus::PendingBinding,
            detail: "requested hook binding has not been wired yet",
        }
    }
}

#[derive(Default)]
pub struct HostUnsupportedHookRegistrar;

impl HookRegistrar for HostUnsupportedHookRegistrar {
    fn install(&mut self, plan: HookBindingPlan) -> HookInstallOutcome {
        HookInstallOutcome {
            status: HookInstallStatus::UnsupportedPlatform,
            detail: match plan.target.install_strategy {
                HookInstallStrategy::BuiltinLifecycleEntrypoint => {
                    "builtin lifecycle entrypoint is only active in the aarch64 Skyline build"
                }
                HookInstallStrategy::SkylineSymbolHook => {
                    "Skyline symbol hooks are unavailable on the host build"
                }
            },
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[derive(Default)]
pub struct SkylineHookRegistrar;

#[cfg(target_arch = "aarch64")]
impl HookRegistrar for SkylineHookRegistrar {
    fn install(&mut self, plan: HookBindingPlan) -> HookInstallOutcome {
        match plan.target.install_strategy {
            HookInstallStrategy::BuiltinLifecycleEntrypoint => HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "handled by the skyline::main lifecycle entrypoint",
            },
            HookInstallStrategy::SkylineSymbolHook => HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "Skyline hook binding has not been connected to a live game symbol yet",
            },
        }
    }
}

pub fn install_requested_hooks<R>(registrar: &mut R) -> (usize, usize, Vec<&'static str>)
where
    R: HookRegistrar,
{
    let attempts = install_requested_hooks_with_report(registrar);
    let attempted = attempts.len();
    let installed = attempts
        .iter()
        .filter(|attempt| attempt.outcome.status == HookInstallStatus::Installed)
        .count();
    let pending = attempts
        .into_iter()
        .filter_map(|attempt| {
            (attempt.outcome.status != HookInstallStatus::Installed)
                .then_some(attempt.plan.target.descriptor.symbol_name)
        })
        .collect();

    (attempted, installed, pending)
}

pub fn install_requested_hooks_with_report<R>(registrar: &mut R) -> Vec<HookInstallAttempt>
where
    R: HookRegistrar,
{
    REQUESTED_HOOK_INSTALL_TARGETS
        .into_iter()
        .map(HookInstallTarget::binding_plan)
        .map(|plan| HookInstallAttempt {
            outcome: registrar.install(plan),
            plan,
        })
        .collect()
}

pub fn install_requested_hooks_for_current_target() -> Vec<HookInstallAttempt> {
    #[cfg(target_arch = "aarch64")]
    {
        let mut registrar = SkylineHookRegistrar;
        install_requested_hooks_with_report(&mut registrar)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut registrar = HostUnsupportedHookRegistrar;
        install_requested_hooks_with_report(&mut registrar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct SelectiveRegistrar {
        installed: Vec<HookKind>,
    }

    impl HookRegistrar for SelectiveRegistrar {
        fn install(&mut self, plan: HookBindingPlan) -> HookInstallOutcome {
            let should_install = matches!(
                plan.target.descriptor.kind,
                HookKind::Main | HookKind::UpdateAction
            );

            if should_install {
                self.installed.push(plan.target.descriptor.kind);
            }

            HookInstallOutcome {
                status: if should_install {
                    HookInstallStatus::Installed
                } else {
                    HookInstallStatus::PendingBinding
                },
                detail: if should_install {
                    "installed by selective test registrar"
                } else {
                    "left pending by selective test registrar"
                },
            }
        }
    }

    #[test]
    fn hook_installation_reports_pending_symbols() {
        let mut registrar = SelectiveRegistrar::default();
        let (attempted, installed, pending) = install_requested_hooks(&mut registrar);

        assert_eq!(attempted, 4);
        assert_eq!(installed, 2);
        assert_eq!(pending, vec!["select_action", "update_interrupt"]);
        assert_eq!(
            registrar.installed,
            vec![HookKind::UpdateAction, HookKind::Main]
        );
    }

    #[test]
    fn hook_installation_detailed_report_preserves_targets_and_status() {
        let mut registrar = SelectiveRegistrar::default();
        let attempts = install_requested_hooks_with_report(&mut registrar);

        assert_eq!(attempts.len(), 4);
        assert_eq!(
            attempts
                .iter()
                .filter(|attempt| attempt.outcome.status == HookInstallStatus::Installed)
                .map(|attempt| attempt.plan.target.descriptor.kind)
                .collect::<Vec<_>>(),
            vec![HookKind::UpdateAction, HookKind::Main]
        );
        assert_eq!(
            attempts[1].plan.target.execution_route,
            HookExecutionRoute::FrameApplyRuntimeControl
        );
        assert_eq!(attempts[0].outcome.status, HookInstallStatus::PendingBinding);
        assert_eq!(attempts[1].outcome.status, HookInstallStatus::Installed);
    }

    #[test]
    fn requested_hook_install_targets_report_expected_install_strategy() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].install_strategy,
            HookInstallStrategy::SkylineSymbolHook
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].install_strategy,
            HookInstallStrategy::SkylineSymbolHook
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].install_strategy,
            HookInstallStrategy::SkylineSymbolHook
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].install_strategy,
            HookInstallStrategy::BuiltinLifecycleEntrypoint
        );
    }

    #[test]
    fn requested_hook_install_targets_report_expected_stub_entrypoint() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].stub_entrypoint,
            HookStubEntrypoint::SelectActionWithTarget
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].stub_entrypoint,
            HookStubEntrypoint::UpdateActionWithTarget
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].stub_entrypoint,
            HookStubEntrypoint::UpdateInterruptSemantic
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].stub_entrypoint,
            HookStubEntrypoint::MainLifecycle
        );
    }

    #[test]
    fn requested_hook_install_targets_report_expected_stub_export_names() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].stub_export_name(),
            "run_select_action_hook_stub_with_target"
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].stub_export_name(),
            "run_update_action_hook_stub_with_target"
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].stub_export_name(),
            "run_update_interrupt_hook_stub"
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].stub_export_name(),
            "run_main_hook_stub"
        );
    }

    #[test]
    fn requested_hook_install_targets_report_expected_stub_payload_kinds() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].stub_payload_kind(),
            HookStubPayloadKind::FrameWithTarget
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].stub_payload_kind(),
            HookStubPayloadKind::FrameWithTarget
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].stub_payload_kind(),
            HookStubPayloadKind::Semantic
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].stub_payload_kind(),
            HookStubPayloadKind::Lifecycle
        );
    }

    #[test]
    fn requested_hook_binding_plans_report_expected_binding_details() {
        let select = requested_hook_binding_plan(HookKind::SelectAction);
        assert_eq!(select.binding_mode, HookBindingMode::SkylineSymbolToStub);
        assert_eq!(select.binding_symbol_name, "select_action");
        assert_eq!(select.stub_export_name, "run_select_action_hook_stub_with_target");
        assert_eq!(select.stub_payload_kind, HookStubPayloadKind::FrameWithTarget);
        assert_eq!(
            select.replacement_stub_export_name,
            Some("skyline_select_action_replacement_stub")
        );
        assert_eq!(
            select.original_storage_symbol_name,
            Some("ORIGINAL_SELECT_ACTION_HOOK")
        );

        let main = requested_hook_binding_plan(HookKind::Main);
        assert_eq!(main.binding_mode, HookBindingMode::BuiltinLifecycle);
        assert_eq!(main.binding_symbol_name, "main");
        assert_eq!(main.stub_export_name, "run_main_hook_stub");
        assert_eq!(main.stub_payload_kind, HookStubPayloadKind::Lifecycle);
        assert_eq!(main.replacement_stub_export_name, None);
        assert_eq!(main.original_storage_symbol_name, None);
    }

    #[test]
    fn requested_hook_binding_plan_lookup_resolves_registered_symbol() {
        let plan = find_requested_hook_binding_plan("update_interrupt")
            .expect("binding plan by symbol");
        assert_eq!(plan.target.descriptor.kind, HookKind::UpdateInterrupt);
        assert_eq!(plan.stub_export_name, "run_update_interrupt_hook_stub");
        assert_eq!(plan.stub_payload_kind, HookStubPayloadKind::Semantic);
        assert_eq!(
            plan.engine_callback_contract,
            SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawSemanticObserve,
                requires_input_snapshot: false,
                requires_input_setters: false,
                requires_event_sink: true,
            }
        );
        assert_eq!(
            plan.typed_engine_context_contract,
            Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::UpdateInterruptSemantic,
                invoke_helper_name:
                    "invoke_update_interrupt_replacement_stub_with_update_interrupt_context",
            })
        );
        assert_eq!(
            plan.replacement_stub_export_name,
            Some("skyline_update_interrupt_replacement_stub")
        );
        assert_eq!(
            plan.original_storage_symbol_name,
            Some("ORIGINAL_UPDATE_INTERRUPT_HOOK")
        );
        assert!(find_requested_hook_binding_plan("missing").is_none());
    }

    #[test]
    fn requested_hook_registrar_actions_report_expected_binding_operations() {
        assert_eq!(
            requested_hook_registrar_action(HookKind::SelectAction),
            HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name: "select_action",
                stub_export_name: "run_select_action_hook_stub_with_target",
                payload_kind: HookStubPayloadKind::FrameWithTarget,
                execution_route: HookExecutionRoute::FrameObserve,
            }
        );
        assert_eq!(
            requested_hook_registrar_action(HookKind::Main),
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint {
                symbol_name: "main",
                stub_export_name: "run_main_hook_stub",
                execution_route: HookExecutionRoute::LifecycleOnly,
            }
        );
        assert!(matches!(
            find_requested_hook_registrar_action("update_action"),
            Some(HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name: "update_action",
                stub_export_name: "run_update_action_hook_stub_with_target",
                payload_kind: HookStubPayloadKind::FrameWithTarget,
                execution_route: HookExecutionRoute::FrameApplyRuntimeControl,
            })
        ));
        assert!(find_requested_hook_registrar_action("missing").is_none());
    }

    #[test]
    fn current_target_hook_install_report_uses_explicit_statuses() {
        let attempts = install_requested_hooks_for_current_target();
        assert_eq!(attempts.len(), 4);
        #[cfg(not(target_arch = "aarch64"))]
        assert!(attempts
            .iter()
            .all(|attempt| attempt.outcome.status == HookInstallStatus::UnsupportedPlatform));
    }

    #[test]
    fn hook_kind_reports_expected_processing_mode() {
        assert_eq!(
            HookKind::SelectAction.processing_mode(),
            HookProcessingMode::ObserveFrame
        );
        assert_eq!(
            HookKind::UpdateAction.processing_mode(),
            HookProcessingMode::ApplyRuntimeControl
        );
        assert_eq!(
            HookKind::UpdateInterrupt.processing_mode(),
            HookProcessingMode::ObserveSemantic
        );
        assert_eq!(
            HookKind::Main.processing_mode(),
            HookProcessingMode::LifecycleOnly
        );
    }

    #[test]
    fn hook_kind_reports_expected_execution_route() {
        assert_eq!(
            HookKind::SelectAction.execution_route(),
            HookExecutionRoute::FrameObserve
        );
        assert_eq!(
            HookKind::UpdateAction.execution_route(),
            HookExecutionRoute::FrameApplyRuntimeControl
        );
        assert_eq!(
            HookKind::UpdateInterrupt.execution_route(),
            HookExecutionRoute::SemanticObserve
        );
        assert_eq!(
            HookKind::Main.execution_route(),
            HookExecutionRoute::LifecycleOnly
        );
    }

    #[test]
    fn hook_descriptor_reports_expected_processing_mode() {
        assert_eq!(
            REQUESTED_HOOKS[0].processing_mode(),
            HookProcessingMode::ObserveFrame
        );
        assert_eq!(
            REQUESTED_HOOKS[1].processing_mode(),
            HookProcessingMode::ApplyRuntimeControl
        );
        assert_eq!(
            REQUESTED_HOOKS[2].processing_mode(),
            HookProcessingMode::ObserveSemantic
        );
        assert_eq!(
            REQUESTED_HOOKS[3].processing_mode(),
            HookProcessingMode::LifecycleOnly
        );
    }

    #[test]
    fn hook_descriptor_reports_expected_execution_route() {
        assert_eq!(
            REQUESTED_HOOKS[0].execution_route(),
            HookExecutionRoute::FrameObserve
        );
        assert_eq!(
            REQUESTED_HOOKS[1].execution_route(),
            HookExecutionRoute::FrameApplyRuntimeControl
        );
        assert_eq!(
            REQUESTED_HOOKS[2].execution_route(),
            HookExecutionRoute::SemanticObserve
        );
        assert_eq!(
            REQUESTED_HOOKS[3].execution_route(),
            HookExecutionRoute::LifecycleOnly
        );
    }

    #[test]
    fn hook_install_target_reports_expected_engine_callback_contract() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].engine_callback_contract(),
            SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawFrameObserve,
                requires_input_snapshot: true,
                requires_input_setters: true,
                requires_event_sink: true,
            }
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].engine_callback_contract(),
            SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawFrameApply,
                requires_input_snapshot: true,
                requires_input_setters: true,
                requires_event_sink: true,
            }
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].engine_callback_contract(),
            SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::RawSemanticObserve,
                requires_input_snapshot: false,
                requires_input_setters: false,
                requires_event_sink: true,
            }
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].engine_callback_contract(),
            SkylineEngineCallbackContract {
                callback_set: SkylineEngineCallbackSet::None,
                requires_input_snapshot: false,
                requires_input_setters: false,
                requires_event_sink: false,
            }
        );
    }

    #[test]
    fn hook_install_target_reports_expected_typed_engine_context_contract() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0].typed_engine_context_contract(),
            Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::SelectActionFrame,
                invoke_helper_name:
                    "invoke_select_action_replacement_stub_with_select_action_context",
            })
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[1].typed_engine_context_contract(),
            Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::UpdateActionFrame,
                invoke_helper_name:
                    "invoke_update_action_replacement_stub_with_update_action_context",
            })
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2].typed_engine_context_contract(),
            Some(SkylineTypedEngineContextContract {
                kind: SkylineTypedEngineContextKind::UpdateInterruptSemantic,
                invoke_helper_name:
                    "invoke_update_interrupt_replacement_stub_with_update_interrupt_context",
            })
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[3].typed_engine_context_contract(),
            None
        );
    }

    #[test]
    fn engine_callback_contract_reports_expected_requirement_lists() {
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[0]
                .engine_callback_contract()
                .requirements(),
            &[
                SkylineEngineCallbackRequirement::ObservedAt,
                SkylineEngineCallbackRequirement::Phase,
                SkylineEngineCallbackRequirement::Stage,
                SkylineEngineCallbackRequirement::AiCharacter,
                SkylineEngineCallbackRequirement::OpponentIdentity,
                SkylineEngineCallbackRequirement::FrameTick,
                SkylineEngineCallbackRequirement::SnapshotInput,
                SkylineEngineCallbackRequirement::SetLeftStick,
                SkylineEngineCallbackRequirement::SetCStick,
                SkylineEngineCallbackRequirement::SetHeldButtons,
                SkylineEngineCallbackRequirement::SetPressedButtons,
                SkylineEngineCallbackRequirement::EmitEvent,
            ]
        );
        assert_eq!(
            REQUESTED_HOOK_INSTALL_TARGETS[2]
                .engine_callback_contract()
                .requirements(),
            &[
                SkylineEngineCallbackRequirement::Phase,
                SkylineEngineCallbackRequirement::Stage,
                SkylineEngineCallbackRequirement::AiCharacter,
                SkylineEngineCallbackRequirement::OpponentIdentity,
                SkylineEngineCallbackRequirement::EventTick,
                SkylineEngineCallbackRequirement::EmitEvent,
            ]
        );
        assert!(
            REQUESTED_HOOK_INSTALL_TARGETS[3]
                .engine_callback_contract()
                .requirements()
                .is_empty()
        );
    }

    #[test]
    fn requested_hook_descriptor_returns_expected_entries() {
        assert_eq!(
            requested_hook_descriptor(HookKind::SelectAction),
            REQUESTED_HOOKS[0]
        );
        assert_eq!(
            requested_hook_descriptor(HookKind::UpdateAction),
            REQUESTED_HOOKS[1]
        );
        assert_eq!(
            requested_hook_descriptor(HookKind::UpdateInterrupt),
            REQUESTED_HOOKS[2]
        );
        assert_eq!(requested_hook_descriptor(HookKind::Main), REQUESTED_HOOKS[3]);
    }

    #[test]
    fn find_requested_hook_descriptor_resolves_by_symbol_name() {
        assert_eq!(
            find_requested_hook_descriptor("select_action"),
            Some(REQUESTED_HOOKS[0])
        );
        assert_eq!(
            find_requested_hook_descriptor("update_action"),
            Some(REQUESTED_HOOKS[1])
        );
        assert_eq!(
            find_requested_hook_descriptor("update_interrupt"),
            Some(REQUESTED_HOOKS[2])
        );
        assert_eq!(find_requested_hook_descriptor("main"), Some(REQUESTED_HOOKS[3]));
        assert_eq!(find_requested_hook_descriptor("unknown_symbol"), None);
    }

    #[test]
    fn requested_hook_install_target_returns_expected_entries() {
        assert_eq!(
            requested_hook_install_target(HookKind::SelectAction),
            REQUESTED_HOOK_INSTALL_TARGETS[0]
        );
        assert_eq!(
            requested_hook_install_target(HookKind::UpdateAction),
            REQUESTED_HOOK_INSTALL_TARGETS[1]
        );
        assert_eq!(
            requested_hook_install_target(HookKind::UpdateInterrupt),
            REQUESTED_HOOK_INSTALL_TARGETS[2]
        );
        assert_eq!(
            requested_hook_install_target(HookKind::Main),
            REQUESTED_HOOK_INSTALL_TARGETS[3]
        );
    }

    #[test]
    fn find_requested_hook_install_target_resolves_by_symbol_name() {
        assert_eq!(
            find_requested_hook_install_target("select_action"),
            Some(REQUESTED_HOOK_INSTALL_TARGETS[0])
        );
        assert_eq!(
            find_requested_hook_install_target("update_action"),
            Some(REQUESTED_HOOK_INSTALL_TARGETS[1])
        );
        assert_eq!(
            find_requested_hook_install_target("update_interrupt"),
            Some(REQUESTED_HOOK_INSTALL_TARGETS[2])
        );
        assert_eq!(
            find_requested_hook_install_target("main"),
            Some(REQUESTED_HOOK_INSTALL_TARGETS[3])
        );
        assert_eq!(find_requested_hook_install_target("unknown_symbol"), None);
    }
}
