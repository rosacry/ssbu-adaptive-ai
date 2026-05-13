#[cfg(target_arch = "aarch64")]
use std::ffi::CString;

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SkylineAarch64IndirectL2cValue {
    pub words: [u64; 3],
}

use crate::hooks::{
    HookBindingPlan, HookInstallOutcome, HookInstallStatus, HookKind, HookRegistrarAction,
    REQUESTED_HOOK_BINDING_PLANS, find_requested_hook_binding_plan, requested_hook_binding_plan,
};
#[cfg(target_arch = "aarch64")]
use crate::skyline_stub::replacement_stub_address_by_export_name;
use crate::skyline_stub::{
    requested_hook_engine_callbacks_registered,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineInstallRequest {
    pub plan: HookBindingPlan,
    pub action: HookRegistrarAction,
}

impl SkylineInstallRequest {
    pub const fn symbol_name(self) -> &'static str {
        self.plan.binding_symbol_name
    }

    pub const fn engine_callback_requirements(
        self,
    ) -> &'static [crate::hooks::SkylineEngineCallbackRequirement] {
        self.plan.engine_callback_contract.requirements()
    }

    fn engine_callback_description(self) -> &'static str {
        match self.plan.engine_callback_contract.callback_set {
            crate::hooks::SkylineEngineCallbackSet::None => "no engine callback contract",
            crate::hooks::SkylineEngineCallbackSet::RawFrameObserve => {
                "raw frame-engine callback table"
            }
            crate::hooks::SkylineEngineCallbackSet::RawFrameApply => {
                "raw frame-engine callback table with input setters"
            }
            crate::hooks::SkylineEngineCallbackSet::RawSemanticObserve => {
                "raw semantic-engine callback table"
            }
        }
    }

    fn typed_engine_context_description(self) -> &'static str {
        match self.plan.typed_engine_context_contract {
            Some(contract) => contract.invoke_helper_name,
            None => "no typed engine-context helper",
        }
    }

    pub fn binding_description(self) -> String {
        match (
            self.plan.replacement_stub_export_name,
            self.plan.replacement_stub_abi,
            self.plan.original_storage_symbol_name,
        ) {
            (Some(replacement), Some(abi), Some(storage)) => format!(
                "{} -> {} via {} [{storage}] ({abi:?}, {:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                replacement,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
            (Some(replacement), Some(abi), None) => format!(
                "{} -> {} via {} ({abi:?}, {:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                replacement,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
            (Some(replacement), None, Some(storage)) => format!(
                "{} -> {} via {} [{storage}] ({:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                replacement,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
            (Some(replacement), None, None) => format!(
                "{} -> {} via {} ({:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                replacement,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
            (None, _, Some(storage)) => format!(
                "{} -> {} [{storage}] ({:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
            (None, _, None) => format!(
                "{} -> {} ({:?}, {:?}, {}, {})",
                self.plan.binding_symbol_name,
                self.plan.stub_export_name,
                self.plan.stub_payload_kind,
                self.plan.target.execution_route,
                self.engine_callback_description(),
                self.typed_engine_context_description(),
            ),
        }
    }

    pub fn engine_callbacks_registered(self) -> bool {
        requested_hook_engine_callbacks_registered(self.plan.target.descriptor.kind)
    }

    pub fn ready_for_live_install(self) -> bool {
        match self.action {
            HookRegistrarAction::InstallSkylineSymbolHook { .. } => self.engine_callbacks_registered(),
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint { .. } => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineInstallAttempt {
    pub request: SkylineInstallRequest,
    pub outcome: HookInstallOutcome,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SkylineInstallReport {
    pub attempted: usize,
    pub installed: usize,
    pub pending_symbols: Vec<&'static str>,
    pub attempts: Vec<SkylineInstallAttempt>,
}

impl SkylineInstallReport {
    pub fn pending_binding_descriptions(&self) -> Vec<String> {
        self.attempts
            .iter()
            .filter(|attempt| attempt.outcome.status != HookInstallStatus::Installed)
            .map(|attempt| attempt.request.binding_description())
            .collect()
    }

    pub fn pending_engine_callback_requirements(
        &self,
    ) -> Vec<(&'static str, &'static [crate::hooks::SkylineEngineCallbackRequirement])> {
        self.attempts
            .iter()
            .filter(|attempt| attempt.outcome.status != HookInstallStatus::Installed)
            .map(|attempt| {
                (
                    attempt.request.symbol_name(),
                    attempt.request.engine_callback_requirements(),
                )
            })
            .collect()
    }

    pub fn live_install_ready_symbols(&self) -> Vec<&'static str> {
        self.attempts
            .iter()
            .filter(|attempt| attempt.request.ready_for_live_install())
            .map(|attempt| attempt.request.symbol_name())
            .collect()
    }

    pub fn blocked_by_missing_engine_callbacks(&self) -> Vec<&'static str> {
        self.attempts
            .iter()
            .filter(|attempt| {
                matches!(
                    attempt.request.action,
                    HookRegistrarAction::InstallSkylineSymbolHook { .. }
                ) && !attempt.request.engine_callbacks_registered()
            })
            .map(|attempt| attempt.request.symbol_name())
            .collect()
    }
}

pub const REQUESTED_SKYLINE_INSTALL_REQUESTS: [SkylineInstallRequest; 4] = [
    SkylineInstallRequest {
        plan: REQUESTED_HOOK_BINDING_PLANS[0],
        action: REQUESTED_HOOK_BINDING_PLANS[0].registrar_action(),
    },
    SkylineInstallRequest {
        plan: REQUESTED_HOOK_BINDING_PLANS[1],
        action: REQUESTED_HOOK_BINDING_PLANS[1].registrar_action(),
    },
    SkylineInstallRequest {
        plan: REQUESTED_HOOK_BINDING_PLANS[2],
        action: REQUESTED_HOOK_BINDING_PLANS[2].registrar_action(),
    },
    SkylineInstallRequest {
        plan: REQUESTED_HOOK_BINDING_PLANS[3],
        action: REQUESTED_HOOK_BINDING_PLANS[3].registrar_action(),
    },
];

pub const fn requested_skyline_install_request(kind: HookKind) -> SkylineInstallRequest {
    let plan = requested_hook_binding_plan(kind);
    SkylineInstallRequest {
        plan,
        action: plan.registrar_action(),
    }
}

pub fn find_requested_skyline_install_request(symbol_name: &str) -> Option<SkylineInstallRequest> {
    find_requested_hook_binding_plan(symbol_name).map(|plan| SkylineInstallRequest {
        plan,
        action: plan.registrar_action(),
    })
}

pub fn skyline_target_symbol_lookup_name(symbol_name: &'static str) -> &'static str {
    match symbol_name {
        "select_action" => "_ZN7lua2cpp20L2CFighterAIModeBase13select_actionEv",
        "update_action" => "_ZN7lua2cpp20L2CFighterAIModeBase13update_actionEv",
        "update_interrupt" => "_ZN7lua2cpp20L2CFighterAIModeBase16update_interruptEv",
        _ => symbol_name,
    }
}

pub trait SkylineHookBinder {
    fn install(&mut self, request: SkylineInstallRequest) -> HookInstallOutcome;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SkylineResolvedHookBinding {
    pub request: SkylineInstallRequest,
    pub symbol_address: usize,
    pub replacement_address: usize,
    pub original_address_storage: Option<usize>,
}

impl SkylineResolvedHookBinding {
    pub const fn symbol_name(self) -> &'static str {
        self.request.symbol_name()
    }
}

pub trait SkylineHookBindingResolver {
    fn resolve(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<SkylineResolvedHookBinding, HookInstallOutcome>;
}

pub trait SkylineSymbolAddressResolver {
    fn resolve_symbol_address(
        &mut self,
        symbol_name: &'static str,
    ) -> Result<usize, HookInstallOutcome>;
}

pub trait SkylineStubAddressResolver {
    fn resolve_stub_address(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<usize, HookInstallOutcome>;

    fn resolve_original_address_storage(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<Option<usize>, HookInstallOutcome>;
}

pub struct CompositeSkylineHookBindingResolver<S, T> {
    symbol_resolver: S,
    stub_resolver: T,
}

impl<S, T> CompositeSkylineHookBindingResolver<S, T> {
    pub const fn new(symbol_resolver: S, stub_resolver: T) -> Self {
        Self {
            symbol_resolver,
            stub_resolver,
        }
    }
}

impl<S, T> SkylineHookBindingResolver for CompositeSkylineHookBindingResolver<S, T>
where
    S: SkylineSymbolAddressResolver,
    T: SkylineStubAddressResolver,
{
    fn resolve(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<SkylineResolvedHookBinding, HookInstallOutcome> {
        let symbol_address = self
            .symbol_resolver
            .resolve_symbol_address(request.symbol_name())?;
        let replacement_address = self.stub_resolver.resolve_stub_address(request)?;
        let original_address_storage = self
            .stub_resolver
            .resolve_original_address_storage(request)?;

        Ok(SkylineResolvedHookBinding {
            request,
            symbol_address,
            replacement_address,
            original_address_storage,
        })
    }
}

pub trait SkylineResolvedHookInstaller {
    fn install_resolved(&mut self, binding: SkylineResolvedHookBinding) -> HookInstallOutcome;
}

pub struct ResolvedSkylineHookBinder<R, I> {
    resolver: R,
    installer: I,
}

impl<R, I> ResolvedSkylineHookBinder<R, I> {
    pub const fn new(resolver: R, installer: I) -> Self {
        Self { resolver, installer }
    }
}

impl<R, I> SkylineHookBinder for ResolvedSkylineHookBinder<R, I>
where
    R: SkylineHookBindingResolver,
    I: SkylineResolvedHookInstaller,
{
    fn install(&mut self, request: SkylineInstallRequest) -> HookInstallOutcome {
        match request.action {
            HookRegistrarAction::InstallSkylineSymbolHook { .. } => {
                match self.resolver.resolve(request) {
                    Ok(binding) => self.installer.install_resolved(binding),
                    Err(outcome) => outcome,
                }
            }
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint { .. } => HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "handled by the skyline::main lifecycle entrypoint",
            },
        }
    }
}

#[derive(Default)]
pub struct DryRunSkylineHookBinder;

#[derive(Default)]
pub struct HostUnsupportedSkylineHookBinder;

#[cfg(target_arch = "aarch64")]
#[derive(Default)]
pub struct LookupSymbolSkylineSymbolAddressResolver;

#[cfg(target_arch = "aarch64")]
#[derive(Default)]
pub struct ExportedTargetSkylineStubAddressResolver;

#[cfg(target_arch = "aarch64")]
#[derive(Default)]
pub struct A64HookFunctionSkylineInstaller;

#[cfg(target_arch = "aarch64")]
#[derive(Default)]
pub struct AbiPendingSkylineHookInstaller;

pub struct EngineCallbackAwareSkylineHookInstaller<I> {
    inner: I,
}

impl<I> EngineCallbackAwareSkylineHookInstaller<I> {
    pub const fn new(inner: I) -> Self {
        Self { inner }
    }
}

#[cfg(target_arch = "aarch64")]
static mut ORIGINAL_SELECT_ACTION_HOOK: *mut skyline::libc::c_void = core::ptr::null_mut();
#[cfg(target_arch = "aarch64")]
static mut ORIGINAL_UPDATE_ACTION_HOOK: *mut skyline::libc::c_void = core::ptr::null_mut();
#[cfg(target_arch = "aarch64")]
static mut ORIGINAL_UPDATE_INTERRUPT_HOOK: *mut skyline::libc::c_void = core::ptr::null_mut();

#[cfg(target_arch = "aarch64")]
pub unsafe fn call_original_update_action_hook(
    engine_context: *mut skyline::libc::c_void,
) -> Option<SkylineAarch64IndirectL2cValue> {
    let original = unsafe { ORIGINAL_UPDATE_ACTION_HOOK };
    if original.is_null() {
        return None;
    }

    let original: unsafe extern "C" fn(
        *mut skyline::libc::c_void,
    ) -> SkylineAarch64IndirectL2cValue =
        unsafe { core::mem::transmute(original) };
    Some(unsafe { original(engine_context) })
}

#[cfg(target_arch = "aarch64")]
pub unsafe fn call_original_select_action_hook(
    engine_context: *mut skyline::libc::c_void,
) -> bool {
    let original = unsafe { ORIGINAL_SELECT_ACTION_HOOK };
    if original.is_null() {
        return false;
    }

    let original: unsafe extern "C" fn(*mut skyline::libc::c_void) =
        unsafe { core::mem::transmute(original) };
    unsafe { original(engine_context) };
    true
}

#[cfg(target_arch = "aarch64")]
pub unsafe fn call_original_update_interrupt_hook(
    engine_context: *mut skyline::libc::c_void,
) -> bool {
    let original = unsafe { ORIGINAL_UPDATE_INTERRUPT_HOOK };
    if original.is_null() {
        return false;
    }

    let original: unsafe extern "C" fn(*mut skyline::libc::c_void) =
        unsafe { core::mem::transmute(original) };
    unsafe { original(engine_context) };
    true
}

impl SkylineHookBinder for DryRunSkylineHookBinder {
    fn install(&mut self, request: SkylineInstallRequest) -> HookInstallOutcome {
        match request.action {
            HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name,
                stub_export_name,
                ..
            } => HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: match (
                    symbol_name,
                    request.plan.replacement_stub_export_name,
                    stub_export_name,
                ) {
                    (
                        "select_action",
                        Some("skyline_select_action_replacement_stub"),
                        "run_select_action_hook_stub_with_target",
                    ) => {
                        "pending Skyline hook binding: select_action -> skyline_select_action_replacement_stub via run_select_action_hook_stub_with_target"
                    }
                    (
                        "update_action",
                        Some("skyline_update_action_replacement_stub"),
                        "run_update_action_hook_stub_with_target",
                    ) => {
                        "pending Skyline hook binding: update_action -> skyline_update_action_replacement_stub via run_update_action_hook_stub_with_target"
                    }
                    (
                        "update_interrupt",
                        Some("skyline_update_interrupt_replacement_stub"),
                        "run_update_interrupt_hook_stub",
                    ) => {
                        "pending Skyline hook binding: update_interrupt -> skyline_update_interrupt_replacement_stub via run_update_interrupt_hook_stub"
                    }
                    _ => "pending Skyline hook binding",
                },
            },
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint { .. } => HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "handled by the skyline::main lifecycle entrypoint",
            },
        }
    }
}

impl SkylineHookBinder for HostUnsupportedSkylineHookBinder {
    fn install(&mut self, request: SkylineInstallRequest) -> HookInstallOutcome {
        match request.action {
            HookRegistrarAction::InstallSkylineSymbolHook { .. } => HookInstallOutcome {
                status: HookInstallStatus::UnsupportedPlatform,
                detail: "Skyline symbol hooks are unavailable on the host build",
            },
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint { .. } => HookInstallOutcome {
                status: HookInstallStatus::UnsupportedPlatform,
                detail: "builtin lifecycle entrypoint is only active in the aarch64 Skyline build",
            },
        }
    }
}

fn has_registered_engine_callbacks(request: SkylineInstallRequest) -> bool {
    requested_hook_engine_callbacks_registered(request.plan.target.descriptor.kind)
}

fn missing_engine_callback_outcome(request: SkylineInstallRequest) -> HookInstallOutcome {
    HookInstallOutcome {
        status: HookInstallStatus::PendingBinding,
        detail: match request.plan.target.descriptor.kind {
            HookKind::SelectAction => {
                "replacement stub is wired for select_action, but the live raw frame-engine callback table is not registered yet"
            }
            HookKind::UpdateAction => {
                "replacement stub is wired for update_action, but the live raw frame-engine callback table with input setters is not registered yet"
            }
            HookKind::UpdateInterrupt => {
                "replacement stub is wired for update_interrupt, but the live raw semantic-engine callback table is not registered yet"
            }
            HookKind::Main => {
                "builtin lifecycle entrypoint does not require live engine callbacks"
            }
        },
    }
}

impl<I> SkylineResolvedHookInstaller for EngineCallbackAwareSkylineHookInstaller<I>
where
    I: SkylineResolvedHookInstaller,
{
    fn install_resolved(&mut self, binding: SkylineResolvedHookBinding) -> HookInstallOutcome {
        if !has_registered_engine_callbacks(binding.request) {
            return missing_engine_callback_outcome(binding.request);
        }

        self.inner.install_resolved(binding)
    }
}

#[cfg(target_arch = "aarch64")]
impl SkylineResolvedHookInstaller for A64HookFunctionSkylineInstaller {
    fn install_resolved(&mut self, binding: SkylineResolvedHookBinding) -> HookInstallOutcome {
        // Guard against the dual-NRO race: Yuzu loads the plugin twice into
        // isolated instances that share the same virtual address space.  Both
        // instances resolve the same target symbol and try to call
        // A64HookFunction concurrently on the same code bytes.
        // A64HookFunction is NOT thread-safe, so concurrent calls corrupt the
        // trampoline chain and cause intermittent freezes.
        //
        // The primary defense is the timing-based NRO election in the deferred
        // installer thread (plugin.rs). This instruction check is a secondary
        // safety net in case both NROs reach this point.
        //
        // A64InlineHook overwrites the target's first instruction with
        // LDR X16, [PC, #8] (0x58000050).  Check for this pattern.

        // Read and log the current instruction at the target for diagnostics.
        let insn1 = unsafe {
            core::ptr::read_volatile(binding.symbol_address as *const u32)
        };
        skyline::println!(
            "[ssbu_adaptive_ai] install_resolved: symbol={} addr=0x{:x} insn=0x{:08x}",
            binding.symbol_name(), binding.symbol_address, insn1
        );

        // Check: any LDR Xn, [PC, #8] pattern (mask out Rt register field)
        if (insn1 & 0xFFFFFFE0) == 0x58000040 {
            skyline::println!(
                "[ssbu_adaptive_ai] install_resolved: already hooked (insn=0x{:08x}); skipping",
                insn1
            );
            return HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "already hooked by another NRO instance; skipping",
            };
        }

        // All checks passed — this NRO instance won the race. Install.
        let original_out = binding.original_address_storage.map_or(core::ptr::null_mut(), |ptr| {
            ptr as *mut *mut skyline::libc::c_void
        });

        unsafe {
            skyline::hooks::A64HookFunction(
                binding.symbol_address as *const skyline::libc::c_void,
                binding.replacement_address as *const skyline::libc::c_void,
                original_out,
            );
        }

        HookInstallOutcome {
            status: HookInstallStatus::Installed,
            detail: "installed via skyline::hooks::A64HookFunction",
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn original_storage_slot_address(
    request: SkylineInstallRequest,
) -> Option<usize> {
    match request.plan.original_storage_symbol_name {
        Some("ORIGINAL_SELECT_ACTION_HOOK") => Some(core::ptr::addr_of_mut!(ORIGINAL_SELECT_ACTION_HOOK) as usize),
        Some("ORIGINAL_UPDATE_ACTION_HOOK") => Some(core::ptr::addr_of_mut!(ORIGINAL_UPDATE_ACTION_HOOK) as usize),
        Some("ORIGINAL_UPDATE_INTERRUPT_HOOK") => Some(core::ptr::addr_of_mut!(ORIGINAL_UPDATE_INTERRUPT_HOOK) as usize),
        Some(_) | None => None,
    }
}

#[cfg(target_arch = "aarch64")]
impl SkylineSymbolAddressResolver for LookupSymbolSkylineSymbolAddressResolver {
    fn resolve_symbol_address(
        &mut self,
        symbol_name: &'static str,
    ) -> Result<usize, HookInstallOutcome> {
        let c_string = CString::new(skyline_target_symbol_lookup_name(symbol_name)).map_err(
            |_| HookInstallOutcome {
            status: HookInstallStatus::PendingBinding,
            detail: "target symbol name contained an interior null byte",
        })?;
        let mut resolved_address = 0usize;
        unsafe {
            skyline::nn::ro::LookupSymbol(&mut resolved_address, c_string.as_ptr() as *const u8);
        }

        if resolved_address == 0 {
            Err(HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "skyline::nn::ro::LookupSymbol could not resolve target symbol",
            })
        } else {
            Ok(resolved_address)
        }
    }
}

#[cfg(target_arch = "aarch64")]
impl SkylineStubAddressResolver for ExportedTargetSkylineStubAddressResolver {
    fn resolve_stub_address(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<usize, HookInstallOutcome> {
        let replacement = request
            .plan
            .replacement_stub_export_name
            .ok_or(HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "replacement stub export is not declared for this install request",
            })?;

        replacement_stub_address_by_export_name(replacement).ok_or(HookInstallOutcome {
            status: HookInstallStatus::PendingBinding,
            detail: "target Skyline replacement stub export could not be resolved",
        })
    }

    fn resolve_original_address_storage(
        &mut self,
        request: SkylineInstallRequest,
    ) -> Result<Option<usize>, HookInstallOutcome> {
        Ok(original_storage_slot_address(request))
    }
}

#[cfg(target_arch = "aarch64")]
pub type PendingTargetSkylineStubAddressResolver = ExportedTargetSkylineStubAddressResolver;

#[cfg(target_arch = "aarch64")]
impl SkylineResolvedHookInstaller for AbiPendingSkylineHookInstaller {
    fn install_resolved(&mut self, binding: SkylineResolvedHookBinding) -> HookInstallOutcome {
        HookInstallOutcome {
            status: HookInstallStatus::PendingBinding,
            detail: match (
                binding.request.plan.replacement_stub_export_name,
                binding.request.plan.replacement_stub_abi,
            ) {
                (
                    Some("skyline_select_action_replacement_stub"),
                    Some(crate::hooks::SkylineReplacementStubAbi::SelectActionOpaqueAiContext),
                ) => {
                    "replacement stub address resolved for skyline_select_action_replacement_stub and the SelectActionOpaqueAiContext bridge can invoke the real hook stub through the raw frame-engine callback table, but live engine extractor/setter callbacks are not wired yet"
                }
                (
                    Some("skyline_update_action_replacement_stub"),
                    Some(crate::hooks::SkylineReplacementStubAbi::UpdateActionOpaqueAiContext),
                ) => {
                    "replacement stub address resolved for skyline_update_action_replacement_stub and the UpdateActionOpaqueAiContext bridge can invoke the real hook stub through the raw frame-engine callback table, but live engine extractor/setter callbacks are not wired yet"
                }
                (
                    Some("skyline_update_interrupt_replacement_stub"),
                    Some(
                        crate::hooks::SkylineReplacementStubAbi::UpdateInterruptOpaqueAiContext,
                    ),
                ) => {
                    "replacement stub address resolved for skyline_update_interrupt_replacement_stub and the UpdateInterruptOpaqueAiContext bridge can invoke the real hook stub through the raw semantic-engine callback table, but live engine extractor/event callbacks are not wired yet"
                }
                _ => {
                    "replacement stub address resolved and the opaque AI context bridge can invoke the real hook stub through the raw engine callback-table contract, but live engine extractor callbacks are not wired yet"
                }
            },
        }
    }
}

pub fn install_requested_hooks_with_skyline_binder<B>(binder: &mut B) -> SkylineInstallReport
where
    B: SkylineHookBinder,
{
    let attempts: Vec<_> = REQUESTED_SKYLINE_INSTALL_REQUESTS
        .into_iter()
        .map(|request| SkylineInstallAttempt {
            outcome: binder.install(request),
            request,
        })
        .collect();
    let attempted = attempts.len();
    let installed = attempts
        .iter()
        .filter(|attempt| attempt.outcome.status == HookInstallStatus::Installed)
        .count();
    let pending_symbols = attempts
        .iter()
        .filter_map(|attempt| {
            (attempt.outcome.status != HookInstallStatus::Installed)
                .then_some(attempt.request.symbol_name())
        })
        .collect();

    SkylineInstallReport {
        attempted,
        installed,
        pending_symbols,
        attempts,
    }
}

pub fn install_requested_hook_with_skyline_binder<B>(
    binder: &mut B,
    request: SkylineInstallRequest,
) -> SkylineInstallAttempt
where
    B: SkylineHookBinder,
{
    SkylineInstallAttempt {
        outcome: binder.install(request),
        request,
    }
}

pub fn install_requested_skyline_hooks_for_current_target() -> SkylineInstallReport {
    #[cfg(target_arch = "aarch64")]
    {
        let resolver = CompositeSkylineHookBindingResolver::new(
            LookupSymbolSkylineSymbolAddressResolver,
            ExportedTargetSkylineStubAddressResolver,
        );
        let installer = EngineCallbackAwareSkylineHookInstaller::new(A64HookFunctionSkylineInstaller);
        let mut binder = ResolvedSkylineHookBinder::new(resolver, installer);
        install_requested_hooks_with_skyline_binder(&mut binder)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut binder = HostUnsupportedSkylineHookBinder;
        install_requested_hooks_with_skyline_binder(&mut binder)
    }
}

pub fn install_requested_skyline_hook_for_current_target(kind: HookKind) -> SkylineInstallAttempt {
    let request = requested_skyline_install_request(kind);

    #[cfg(target_arch = "aarch64")]
    {
        let resolver = CompositeSkylineHookBindingResolver::new(
            LookupSymbolSkylineSymbolAddressResolver,
            ExportedTargetSkylineStubAddressResolver,
        );
        let installer = EngineCallbackAwareSkylineHookInstaller::new(A64HookFunctionSkylineInstaller);
        let mut binder = ResolvedSkylineHookBinder::new(resolver, installer);
        install_requested_hook_with_skyline_binder(&mut binder, request)
    }

    #[cfg(not(target_arch = "aarch64"))]
    {
        let mut binder = HostUnsupportedSkylineHookBinder;
        install_requested_hook_with_skyline_binder(&mut binder, request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook_bridge::GLOBAL_HOOK_BRIDGE_TEST_MUTEX;
    use crate::hooks::{HookExecutionRoute, HookStubPayloadKind};
    use crate::skyline_stub::{
        RequestedHookEngineCallbacks,
        clear_requested_hook_engine_callbacks,
        SkylineRawFrameHookEngineCallbacks, SkylineRawSemanticHookEngineCallbacks,
        clear_select_action_raw_engine_callbacks,
        clear_update_interrupt_raw_engine_callbacks, register_select_action_raw_engine_callbacks,
        register_requested_hook_engine_callbacks,
        register_update_interrupt_raw_engine_callbacks,
    };
    use adaptive_core::{
        identity::{OpponentIdentity, PlayerSlot},
        telemetry::{DigitalButton, InputSample, StickPosition},
    };
    use time::OffsetDateTime;
    use crate::{RawEventTick, RawFrameTick, coordinator::MatchPhase};

    #[derive(Default)]
    struct FakeResolver {
        next: Option<Result<SkylineResolvedHookBinding, HookInstallOutcome>>,
    }

    impl SkylineHookBindingResolver for FakeResolver {
        fn resolve(
            &mut self,
            _request: SkylineInstallRequest,
        ) -> Result<SkylineResolvedHookBinding, HookInstallOutcome> {
            self.next.take().expect("resolver result")
        }
    }

    #[derive(Default)]
    struct FakeInstaller {
        installed: Vec<SkylineResolvedHookBinding>,
    }

    impl SkylineResolvedHookInstaller for FakeInstaller {
        fn install_resolved(&mut self, binding: SkylineResolvedHookBinding) -> HookInstallOutcome {
            self.installed.push(binding);
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "installed by fake installer",
            }
        }
    }

    fn dummy_observed_at(_context: *const core::ffi::c_void) -> OffsetDateTime {
        OffsetDateTime::UNIX_EPOCH
    }

    fn dummy_phase(_context: *const core::ffi::c_void) -> MatchPhase {
        MatchPhase::InGame
    }

    fn dummy_stage(_context: *const core::ffi::c_void) -> Option<String> {
        Some("battlefield".to_string())
    }

    fn dummy_ai_character(_context: *const core::ffi::c_void) -> Option<String> {
        Some("Captain Falcon".to_string())
    }

    fn dummy_identity(_context: *const core::ffi::c_void) -> OpponentIdentity {
        OpponentIdentity {
            slot: PlayerSlot::P2,
            tag: Some("Training Dummy".to_string()),
            character: Some("Mario".to_string()),
        }
    }

    fn dummy_frame_tick(_context: *const core::ffi::c_void) -> RawFrameTick {
        RawFrameTick {
            frame_index: 0,
            match_time_ms: 0,
            fighters: Vec::new(),
            ai_decision: None,
        }
    }

    fn dummy_snapshot_input(_context: *const core::ffi::c_void) -> InputSample {
        InputSample {
            left_stick: StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::<DigitalButton>::new(),
            pressed_buttons: Vec::<DigitalButton>::new(),
        }
    }

    fn dummy_set_left_stick(_context: *mut core::ffi::c_void, _stick: StickPosition) {}

    fn dummy_set_c_stick(_context: *mut core::ffi::c_void, _stick: Option<StickPosition>) {}

    fn dummy_set_buttons(_context: *mut core::ffi::c_void, _buttons: &[DigitalButton]) {}

    fn dummy_event_tick(_context: *const core::ffi::c_void) -> RawEventTick {
        RawEventTick {
            frame_index: 0,
            observed_at: OffsetDateTime::UNIX_EPOCH,
            subject: adaptive_core::telemetry::CombatantId::Opponent,
            event: crate::RawSemanticEvent::HabitObservation {
                habit: adaptive_core::habits::HabitKind::LandingShieldRate,
                occurred: true,
            },
        }
    }

    fn dummy_emit_event(_context: *mut core::ffi::c_void, _event: crate::coordinator::CoordinatorEvent) {}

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
            set_held_buttons: dummy_set_buttons,
            set_pressed_buttons: dummy_set_buttons,
            emit_event: dummy_emit_event,
        }
    }

    fn dummy_semantic_callbacks() -> SkylineRawSemanticHookEngineCallbacks {
        SkylineRawSemanticHookEngineCallbacks {
            phase: dummy_phase,
            stage: dummy_stage,
            ai_character: dummy_ai_character,
            opponent_identity: dummy_identity,
            event_tick: dummy_event_tick,
            emit_event: dummy_emit_event,
        }
    }

    #[derive(Default)]
    struct FakeSymbolResolver {
        next: Option<Result<usize, HookInstallOutcome>>,
    }

    impl SkylineSymbolAddressResolver for FakeSymbolResolver {
        fn resolve_symbol_address(
            &mut self,
            _symbol_name: &'static str,
        ) -> Result<usize, HookInstallOutcome> {
            self.next.take().expect("symbol resolver result")
        }
    }

    #[derive(Default)]
    struct FakeStubResolver {
        next_stub: Option<Result<usize, HookInstallOutcome>>,
        next_original_storage: Option<Result<Option<usize>, HookInstallOutcome>>,
    }

    impl SkylineStubAddressResolver for FakeStubResolver {
        fn resolve_stub_address(
            &mut self,
            _request: SkylineInstallRequest,
        ) -> Result<usize, HookInstallOutcome> {
            self.next_stub.take().expect("stub resolver result")
        }

        fn resolve_original_address_storage(
            &mut self,
            _request: SkylineInstallRequest,
        ) -> Result<Option<usize>, HookInstallOutcome> {
            self.next_original_storage
                .take()
                .expect("original storage resolver result")
        }
    }

    #[test]
    fn requested_skyline_install_requests_report_expected_actions() {
        assert_eq!(
            requested_skyline_install_request(HookKind::SelectAction).action,
            HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name: "select_action",
                stub_export_name: "run_select_action_hook_stub_with_target",
                payload_kind: HookStubPayloadKind::FrameWithTarget,
                execution_route: HookExecutionRoute::FrameObserve,
            }
        );
        assert_eq!(
            requested_skyline_install_request(HookKind::Main).action,
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint {
                symbol_name: "main",
                stub_export_name: "run_main_hook_stub",
                execution_route: HookExecutionRoute::LifecycleOnly,
            }
        );
    }

    #[test]
    fn skyline_install_request_lookup_resolves_by_symbol() {
        let request = find_requested_skyline_install_request("update_action")
            .expect("request by symbol");
        assert_eq!(request.plan.target.descriptor.kind, HookKind::UpdateAction);
        assert!(find_requested_skyline_install_request("missing").is_none());
    }

    #[test]
    fn skyline_lookup_name_maps_requested_ai_methods_to_mangled_symbols() {
        assert_eq!(
            skyline_target_symbol_lookup_name("select_action"),
            "_ZN7lua2cpp20L2CFighterAIModeBase13select_actionEv"
        );
        assert_eq!(
            skyline_target_symbol_lookup_name("update_action"),
            "_ZN7lua2cpp20L2CFighterAIModeBase13update_actionEv"
        );
        assert_eq!(
            skyline_target_symbol_lookup_name("update_interrupt"),
            "_ZN7lua2cpp20L2CFighterAIModeBase16update_interruptEv"
        );
        assert_eq!(skyline_target_symbol_lookup_name("main"), "main");
    }

    #[test]
    fn dry_run_skyline_hook_binder_reports_pending_symbol_hooks_and_builtin_lifecycle() {
        let report = install_requested_hooks_with_skyline_binder(&mut DryRunSkylineHookBinder);

        assert_eq!(report.attempted, 4);
        assert_eq!(report.installed, 1);
        assert_eq!(
            report.pending_symbols,
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(
            report.attempts[0].outcome.detail,
            "pending Skyline hook binding: select_action -> skyline_select_action_replacement_stub via run_select_action_hook_stub_with_target"
        );
        assert_eq!(
            report.attempts[3].outcome,
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "handled by the skyline::main lifecycle entrypoint",
            }
        );
    }

    #[test]
    fn skyline_install_report_formats_pending_binding_descriptions() {
        let report = install_requested_hooks_with_skyline_binder(&mut DryRunSkylineHookBinder);

        assert_eq!(
            report.pending_binding_descriptions(),
            vec![
                "select_action -> skyline_select_action_replacement_stub via run_select_action_hook_stub_with_target [ORIGINAL_SELECT_ACTION_HOOK] (SelectActionOpaqueAiContext, FrameWithTarget, FrameObserve, raw frame-engine callback table, invoke_select_action_replacement_stub_with_select_action_context)".to_string(),
                "update_action -> skyline_update_action_replacement_stub via run_update_action_hook_stub_with_target [ORIGINAL_UPDATE_ACTION_HOOK] (UpdateActionOpaqueAiContext, FrameWithTarget, FrameApplyRuntimeControl, raw frame-engine callback table with input setters, invoke_update_action_replacement_stub_with_update_action_context)".to_string(),
                "update_interrupt -> skyline_update_interrupt_replacement_stub via run_update_interrupt_hook_stub [ORIGINAL_UPDATE_INTERRUPT_HOOK] (UpdateInterruptOpaqueAiContext, Semantic, SemanticObserve, raw semantic-engine callback table, invoke_update_interrupt_replacement_stub_with_update_interrupt_context)".to_string(),
            ]
        );
    }

    #[test]
    fn skyline_install_report_exposes_pending_engine_callback_requirements() {
        let report = install_requested_hooks_with_skyline_binder(&mut DryRunSkylineHookBinder);

        assert_eq!(
            report.pending_engine_callback_requirements(),
            vec![
                (
                    "select_action",
                    &[
                        crate::hooks::SkylineEngineCallbackRequirement::ObservedAt,
                        crate::hooks::SkylineEngineCallbackRequirement::Phase,
                        crate::hooks::SkylineEngineCallbackRequirement::Stage,
                        crate::hooks::SkylineEngineCallbackRequirement::AiCharacter,
                        crate::hooks::SkylineEngineCallbackRequirement::OpponentIdentity,
                        crate::hooks::SkylineEngineCallbackRequirement::FrameTick,
                        crate::hooks::SkylineEngineCallbackRequirement::SnapshotInput,
                        crate::hooks::SkylineEngineCallbackRequirement::SetLeftStick,
                        crate::hooks::SkylineEngineCallbackRequirement::SetCStick,
                        crate::hooks::SkylineEngineCallbackRequirement::SetHeldButtons,
                        crate::hooks::SkylineEngineCallbackRequirement::SetPressedButtons,
                        crate::hooks::SkylineEngineCallbackRequirement::EmitEvent,
                    ][..],
                ),
                (
                    "update_action",
                    &[
                        crate::hooks::SkylineEngineCallbackRequirement::ObservedAt,
                        crate::hooks::SkylineEngineCallbackRequirement::Phase,
                        crate::hooks::SkylineEngineCallbackRequirement::Stage,
                        crate::hooks::SkylineEngineCallbackRequirement::AiCharacter,
                        crate::hooks::SkylineEngineCallbackRequirement::OpponentIdentity,
                        crate::hooks::SkylineEngineCallbackRequirement::FrameTick,
                        crate::hooks::SkylineEngineCallbackRequirement::SnapshotInput,
                        crate::hooks::SkylineEngineCallbackRequirement::SetLeftStick,
                        crate::hooks::SkylineEngineCallbackRequirement::SetCStick,
                        crate::hooks::SkylineEngineCallbackRequirement::SetHeldButtons,
                        crate::hooks::SkylineEngineCallbackRequirement::SetPressedButtons,
                        crate::hooks::SkylineEngineCallbackRequirement::EmitEvent,
                    ][..],
                ),
                (
                    "update_interrupt",
                    &[
                        crate::hooks::SkylineEngineCallbackRequirement::Phase,
                        crate::hooks::SkylineEngineCallbackRequirement::Stage,
                        crate::hooks::SkylineEngineCallbackRequirement::AiCharacter,
                        crate::hooks::SkylineEngineCallbackRequirement::OpponentIdentity,
                        crate::hooks::SkylineEngineCallbackRequirement::EventTick,
                        crate::hooks::SkylineEngineCallbackRequirement::EmitEvent,
                    ][..],
                ),
            ]
        );
    }

    #[test]
    fn skyline_install_request_reports_live_install_readiness_from_callback_registration() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
        let select_request = requested_skyline_install_request(HookKind::SelectAction);
        let main_request = requested_skyline_install_request(HookKind::Main);

        assert!(!select_request.engine_callbacks_registered());
        assert!(!select_request.ready_for_live_install());
        assert!(main_request.ready_for_live_install());

        register_requested_hook_engine_callbacks(
            HookKind::SelectAction,
            RequestedHookEngineCallbacks::Frame(dummy_frame_callbacks()),
        )
        .expect("register select-action callbacks");

        assert!(select_request.engine_callbacks_registered());
        assert!(select_request.ready_for_live_install());

        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
    }

    #[test]
    fn skyline_install_report_surfaces_ready_and_blocked_symbols() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateInterrupt);

        register_requested_hook_engine_callbacks(
            HookKind::SelectAction,
            RequestedHookEngineCallbacks::Frame(dummy_frame_callbacks()),
        )
        .expect("register select-action callbacks");

        let report = install_requested_hooks_with_skyline_binder(&mut DryRunSkylineHookBinder);

        assert_eq!(report.live_install_ready_symbols(), vec!["select_action", "main"]);
        assert_eq!(
            report.blocked_by_missing_engine_callbacks(),
            vec!["update_action", "update_interrupt"]
        );

        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
    }

    #[test]
    fn host_unsupported_skyline_hook_binder_reports_unsupported_for_all_requests() {
        let report =
            install_requested_hooks_with_skyline_binder(&mut HostUnsupportedSkylineHookBinder);

        assert_eq!(report.attempted, 4);
        assert_eq!(report.installed, 0);
        assert!(report
            .attempts
            .iter()
            .all(|attempt| attempt.outcome.status == HookInstallStatus::UnsupportedPlatform));
    }

    #[test]
    fn resolved_skyline_hook_binder_uses_resolver_and_installer_for_symbol_hooks() {
        let request = requested_skyline_install_request(HookKind::UpdateAction);
        let binding = SkylineResolvedHookBinding {
            request,
            symbol_address: 0x1000,
            replacement_address: 0x2000,
            original_address_storage: Some(0x3000),
        };
        let resolver = FakeResolver {
            next: Some(Ok(binding)),
        };
        let installer = FakeInstaller::default();
        let mut binder = ResolvedSkylineHookBinder::new(resolver, installer);

        let outcome = binder.install(request);

        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "installed by fake installer",
            }
        );
        assert_eq!(binder.installer.installed, vec![binding]);
    }

    #[test]
    fn resolved_skyline_hook_binder_passes_through_resolver_outcome() {
        let request = requested_skyline_install_request(HookKind::SelectAction);
        let resolver = FakeResolver {
            next: Some(Err(HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "resolver could not find the live symbol address",
            })),
        };
        let installer = FakeInstaller::default();
        let mut binder = ResolvedSkylineHookBinder::new(resolver, installer);

        let outcome = binder.install(request);

        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "resolver could not find the live symbol address",
            }
        );
        assert!(binder.installer.installed.is_empty());
    }

    #[test]
    fn resolved_skyline_hook_binder_preserves_builtin_lifecycle_install() {
        let resolver = FakeResolver::default();
        let installer = FakeInstaller::default();
        let mut binder = ResolvedSkylineHookBinder::new(resolver, installer);

        let outcome = binder.install(requested_skyline_install_request(HookKind::Main));

        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "handled by the skyline::main lifecycle entrypoint",
            }
        );
        assert!(binder.installer.installed.is_empty());
    }

    #[test]
    fn callback_aware_installer_keeps_select_action_pending_when_callbacks_are_missing() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_select_action_raw_engine_callbacks();
        let request = requested_skyline_install_request(HookKind::SelectAction);
        let binding = SkylineResolvedHookBinding {
            request,
            symbol_address: 0x1000,
            replacement_address: 0x2000,
            original_address_storage: Some(0x3000),
        };
        let inner = FakeInstaller::default();
        let mut installer = EngineCallbackAwareSkylineHookInstaller::new(inner);

        let outcome = installer.install_resolved(binding);

        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "replacement stub is wired for select_action, but the live raw frame-engine callback table is not registered yet",
            }
        );
        assert!(installer.inner.installed.is_empty());
    }

    #[test]
    fn callback_aware_installer_delegates_when_select_action_callbacks_are_registered() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_select_action_raw_engine_callbacks();
        register_select_action_raw_engine_callbacks(dummy_frame_callbacks());
        let request = requested_skyline_install_request(HookKind::SelectAction);
        let binding = SkylineResolvedHookBinding {
            request,
            symbol_address: 0x1000,
            replacement_address: 0x2000,
            original_address_storage: Some(0x3000),
        };
        let inner = FakeInstaller::default();
        let mut installer = EngineCallbackAwareSkylineHookInstaller::new(inner);

        let outcome = installer.install_resolved(binding);

        clear_select_action_raw_engine_callbacks();
        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "installed by fake installer",
            }
        );
        assert_eq!(installer.inner.installed, vec![binding]);
    }

    #[test]
    fn callback_aware_installer_delegates_when_update_interrupt_callbacks_are_registered() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_update_interrupt_raw_engine_callbacks();
        register_update_interrupt_raw_engine_callbacks(dummy_semantic_callbacks());
        let request = requested_skyline_install_request(HookKind::UpdateInterrupt);
        let binding = SkylineResolvedHookBinding {
            request,
            symbol_address: 0x4000,
            replacement_address: 0x5000,
            original_address_storage: Some(0x6000),
        };
        let inner = FakeInstaller::default();
        let mut installer = EngineCallbackAwareSkylineHookInstaller::new(inner);

        let outcome = installer.install_resolved(binding);

        clear_update_interrupt_raw_engine_callbacks();
        assert_eq!(
            outcome,
            HookInstallOutcome {
                status: HookInstallStatus::Installed,
                detail: "installed by fake installer",
            }
        );
        assert_eq!(installer.inner.installed, vec![binding]);
    }

    #[test]
    fn composite_skyline_hook_binding_resolver_combines_symbol_and_stub_addresses() {
        let request = requested_skyline_install_request(HookKind::SelectAction);
        let mut resolver = CompositeSkylineHookBindingResolver::new(
            FakeSymbolResolver {
                next: Some(Ok(0x1000)),
            },
            FakeStubResolver {
                next_stub: Some(Ok(0x2000)),
                next_original_storage: Some(Ok(Some(0x3000))),
            },
        );

        let binding = resolver.resolve(request).expect("resolved binding");

        assert_eq!(
            binding,
            SkylineResolvedHookBinding {
                request,
                symbol_address: 0x1000,
                replacement_address: 0x2000,
                original_address_storage: Some(0x3000),
            }
        );
    }

    #[test]
    fn composite_skyline_hook_binding_resolver_propagates_symbol_resolution_failure() {
        let request = requested_skyline_install_request(HookKind::UpdateAction);
        let mut resolver = CompositeSkylineHookBindingResolver::new(
            FakeSymbolResolver {
                next: Some(Err(HookInstallOutcome {
                    status: HookInstallStatus::PendingBinding,
                    detail: "symbol not found",
                })),
            },
            FakeStubResolver::default(),
        );

        let error = resolver.resolve(request).expect_err("resolver should fail");

        assert_eq!(
            error,
            HookInstallOutcome {
                status: HookInstallStatus::PendingBinding,
                detail: "symbol not found",
            }
        );
    }
}
