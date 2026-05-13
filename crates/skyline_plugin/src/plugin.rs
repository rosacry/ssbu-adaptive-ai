use std::{
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};
#[cfg(target_arch = "aarch64")]
use std::{
    sync::atomic::{AtomicBool, AtomicI64, Ordering},
    thread,
    time::Duration,
};

use adaptive_core::{
    policy::{DecisionCandidate, PolicyDecision, ShapedCandidatePool},
    runtime::{MatchRuntimeSummary, RuntimeError},
    telemetry::{FacingDirection, MatchMetadata},
};
use thiserror::Error;
use time::OffsetDateTime;

#[cfg(target_arch = "aarch64")]
use crate::live_update_action::{
    live_select_action_raw_engine_callbacks, live_update_action_raw_engine_callbacks,
};
use crate::{
    control::{
        RuntimeAppliedControlState, RuntimeAppliedHookFrameOutput, RuntimeAppliedInputSample,
        RuntimeControlDispatch, RuntimeControlIntent, RuntimeControlState, RuntimeFrameInputOverride,
        RuntimeHookApplicationState, RuntimeHookFrameOutput, RuntimeHookInputFieldPatch,
        RuntimeHookInputBuffer, RuntimeHookInputDecision, RuntimeHookInputOverridePacket, RuntimeInputRecipe,
        RuntimeResolvedInputPlan,
    },
    config::{ConfigError, JsonConfigStore, PluginConfig, RuntimeCandidateSourceMode},
    hook_bridge::load_global_hook_bridge_config,
    hooks::{
        HookBindingMode, HookBindingPlan, HookExecutionRoute, HookInstallStatus,
        HookKind, HookProcessingMode, HookRegistrarAction, HookStubEntrypoint, HookStubPayloadKind,
        SkylineEngineCallbackContract, SkylineEngineCallbackRequirement, SkylineReplacementStubAbi,
        SkylineTypedEngineContextContract, requested_hook_binding_plan,
    },
    skyline_install::{
        SkylineInstallAttempt, find_requested_skyline_install_request,
        install_requested_skyline_hook_for_current_target,
        install_requested_skyline_hooks_for_current_target,
    },
    skyline_stub::{
        RequestedHookEngineCallbackRegistrationError, RequestedHookEngineCallbacks,
        clear_requested_hook_engine_callbacks, register_requested_hook_engine_callbacks,
        requested_raw_hook_context,
        register_select_action_typed_engine_context, register_update_action_typed_engine_context,
        register_update_interrupt_typed_engine_context,
        SkylineRequestedHookInvocationResult,
        SkylineSelectActionEngineContext, SkylineUpdateActionEngineContext,
        SkylineUpdateInterruptEngineContext, invoke_requested_hook_replacement_stub_with_owned_raw_context,
        invoke_select_action_replacement_stub_with_select_action_context,
        invoke_update_action_replacement_stub_with_update_action_context,
        invoke_update_interrupt_replacement_stub_with_update_interrupt_context,
    },
    session::{
        AdaptiveSession, PreparedSessionAssets, RuntimeActionCommand, RuntimeActionSuggestion,
        SessionError,
    },
    RawEventTick, RawFrameTick,
};

pub const DEFAULT_PLUGIN_ROOT: &str = "sd:/ultimate/ssbu-adaptive-ai";
pub const DEFAULT_CONFIG_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/config/plugin.json";
#[cfg(target_arch = "aarch64")]
const SKYLINE_STARTUP_TRACE_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/startup_trace.txt";
#[cfg(target_arch = "aarch64")]
const PANIC_TRACE_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/panic_trace.txt";
#[cfg(target_arch = "aarch64")]
const LIVE_SELECT_ACTION_BRINGUP_ENABLED: bool = false;
#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_BRINGUP_ENABLED: bool = true;

static GLOBAL_PLUGIN: LazyLock<Mutex<AdaptiveAiPlugin>> =
    LazyLock::new(|| Mutex::new(AdaptiveAiPlugin::new(DEFAULT_PLUGIN_ROOT)));
#[cfg(target_arch = "aarch64")]
static COMMON_NRO_LOADED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static UPDATE_ACTION_INSTALLER_THREAD_STARTED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static SKYLINE_MAIN_START_TIME: AtomicI64 = AtomicI64::new(0);
#[cfg(target_arch = "aarch64")]
const HOOK_INSTALLED_SENTINEL_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/hook_installed.txt";

#[cfg(target_arch = "aarch64")]
fn install_panic_hook() {
    use std::fs::{self, OpenOptions};
    use std::io::Write;

    std::panic::set_hook(Box::new(|info| {
        let path = std::path::Path::new(PANIC_TRACE_PATH);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }

        let timestamp = time::OffsetDateTime::now_utc().unix_timestamp();
        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()))
            .unwrap_or_else(|| "unknown location".to_string());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".to_string()
        };
        let line = format!("[{timestamp}] PANIC at {location}: {payload}\n");

        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = file.write_all(line.as_bytes());
            let _ = file.sync_all();
        }

        skyline::println!("[ssbu_adaptive_ai] PANIC at {location}: {payload}");
    }));
}

#[cfg(target_arch = "aarch64")]
fn append_skyline_startup_trace(phase: &str, detail: impl AsRef<str>) {
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::path::Path;

    let path = Path::new(SKYLINE_STARTUP_TRACE_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let line = format!("[{timestamp}] {phase}: {}\n", detail.as_ref());
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }
}

#[cfg(target_arch = "aarch64")]
fn hook_installed(kind: HookKind) -> bool {
    with_global_plugin(|plugin| {
        Ok(plugin
            .hook_report
            .entries
            .iter()
            .any(|entry| entry.kind() == kind && entry.installed()))
    })
    .unwrap_or(false)
}

#[cfg(target_arch = "aarch64")]
extern "Rust" fn note_common_nro_load(info: &skyline::nro::NroInfo) {
    if info.name != "common" {
        return;
    }

    COMMON_NRO_LOADED.store(true, Ordering::Relaxed);
    append_skyline_startup_trace("common_nro_load", "nro=common observed");
}

#[cfg(target_arch = "aarch64")]
fn register_common_nro_load_hook() {
    match skyline::nro::add_hook(note_common_nro_load) {
        Ok(()) => append_skyline_startup_trace(
            "register_common_nro_load_hook",
            "registered common NRO load observer",
        ),
        Err(error) => append_skyline_startup_trace(
            "register_common_nro_load_hook",
            format!("error; {error}"),
        ),
    }
}

#[cfg(target_arch = "aarch64")]
fn spawn_deferred_hook_installer_thread(kind: HookKind, trace_label: &'static str) {
    if UPDATE_ACTION_INSTALLER_THREAD_STARTED.swap(true, Ordering::Relaxed) {
        return;
    }

    thread::spawn(move || {
        append_skyline_startup_trace(
            trace_label,
            "thread started",
        );

        let mut common_seen = false;
        for attempt in 1..=40 {
            if hook_installed(kind) {
                append_skyline_startup_trace(trace_label, "hook already installed");
                return;
            }

            if !common_seen && COMMON_NRO_LOADED.load(Ordering::Relaxed) {
                common_seen = true;

                // Timing-based NRO election: the first NRO to call
                // skyline_main has a LARGER gap between its start time and
                // common_nro_load (~10s), while the second NRO has a smaller
                // gap (~6s). Use this to assign roles:
                //   First NRO (gap >= 7s): short delay, proceeds to install
                //   Second NRO (gap < 7s): very long delay, then verify
                let my_start = SKYLINE_MAIN_START_TIME.load(Ordering::Relaxed);
                let now = OffsetDateTime::now_utc().unix_timestamp();
                let gap = (now - my_start).unsigned_abs();

                if gap >= 7 {
                    // First NRO — proceed with short delay
                    append_skyline_startup_trace(
                        trace_label,
                        format!("common observed; gap={gap}s -> FIRST NRO; short delay"),
                    );
                    thread::sleep(Duration::from_millis(1500));
                } else {
                    // Second NRO — wait long enough for first NRO to finish
                    append_skyline_startup_trace(
                        trace_label,
                        format!("common observed; gap={gap}s -> SECOND NRO; 15s delay then skip"),
                    );
                    thread::sleep(Duration::from_secs(15));

                    // After 15s, the first NRO has definitely installed.
                    // Check the file sentinel (may work now with the long delay)
                    // and also check in-memory state.
                    if hook_installed(kind) {
                        append_skyline_startup_trace(
                            trace_label,
                            "second NRO: hook already installed in-memory; skipping",
                        );
                        return;
                    }
                    if let Ok(content) = std::fs::read_to_string(HOOK_INSTALLED_SENTINEL_PATH) {
                        if content.trim() == "yes" {
                            append_skyline_startup_trace(
                                trace_label,
                                "second NRO: hook installed by file sentinel; skipping",
                            );
                            return;
                        }
                    }
                    // If neither check sees the install, fall through to attempt
                    // (handles edge case where only one NRO loaded)
                    append_skyline_startup_trace(
                        trace_label,
                        "second NRO: no install detected after 15s; attempting install",
                    );
                }
            }

            if common_seen {
                match install_global_hook(kind) {
                    Ok(entry) => {
                        append_skyline_startup_trace(
                            trace_label,
                            format!("attempt={attempt} -> {:?}; {}", entry.status, entry.detail),
                        );
                        if entry.installed() {
                            // Write file sentinel so other NRO instances know
                            if let Ok(mut f) = std::fs::OpenOptions::new()
                                .create(true).write(true).truncate(true)
                                .open(HOOK_INSTALLED_SENTINEL_PATH)
                            {
                                use std::io::Write;
                                let _ = f.write_all(b"yes");
                                let _ = f.sync_all();
                            }
                            skyline::println!(
                                "[ssbu_adaptive_ai] {} live hook status: {:?} ({})",
                                kind.symbol_name(),
                                entry.status,
                                entry.detail
                            );
                            return;
                        }
                    }
                    Err(error) => append_skyline_startup_trace(
                        trace_label,
                        format!("attempt={attempt} -> error; {error}"),
                    ),
                }
            }

            thread::sleep(Duration::from_millis(250));
        }

        append_skyline_startup_trace(
            trace_label,
            format!("thread finished without installing {}", kind.symbol_name()),
        );
    });
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookInstallReport {
    pub attempted: usize,
    pub installed: usize,
    pub pending: Vec<&'static str>,
    pub entries: Vec<HookInstallEntry>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookInstallRefreshResult {
    pub previous: HookInstallReport,
    pub current: HookInstallReport,
    pub newly_live_install_ready: Vec<&'static str>,
    pub newly_installed: Vec<&'static str>,
    pub no_longer_live_install_ready: Vec<&'static str>,
    pub still_blocked_by_missing_engine_callbacks: Vec<&'static str>,
    pub transitions: Vec<HookInstallTransitionEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HookInstallTransitionEntry {
    pub symbol_name: &'static str,
    pub previous_status: Option<HookInstallStatus>,
    pub current_status: HookInstallStatus,
    pub previous_live_install_ready: bool,
    pub current_live_install_ready: bool,
    pub became_live_install_ready: bool,
    pub became_installed: bool,
    pub blocked_by_missing_engine_callbacks: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HookInstallReconcileResult {
    pub kind: HookKind,
    pub entry: HookInstallEntry,
    pub refresh: HookInstallRefreshResult,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookInstallBatchReconcileResult {
    pub reconciled: Vec<HookInstallReconcileResult>,
    pub final_report: HookInstallReport,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HookInstallBringupResult {
    pub registered_symbols: Vec<&'static str>,
    pub callback_blocked_before: Vec<&'static str>,
    pub batch: HookInstallBatchReconcileResult,
}

#[derive(Clone, Copy)]
pub struct HookEngineCallbackRegistration {
    pub kind: HookKind,
    pub symbol_name: &'static str,
    pub callbacks: RequestedHookEngineCallbacks,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HookInstallEntry {
    pub plan: HookBindingPlan,
    pub status: HookInstallStatus,
    pub detail: &'static str,
    pub engine_callbacks_registered: bool,
}

impl From<SkylineInstallAttempt> for HookInstallEntry {
    fn from(attempt: SkylineInstallAttempt) -> Self {
        Self {
            plan: attempt.request.plan,
            status: attempt.outcome.status,
            detail: attempt.outcome.detail,
            engine_callbacks_registered: attempt.request.engine_callbacks_registered(),
        }
    }
}

impl HookInstallEntry {
    pub fn kind(&self) -> HookKind {
        self.plan.target.descriptor.kind
    }

    pub fn symbol_name(&self) -> &'static str {
        self.plan.target.descriptor.symbol_name
    }

    pub fn purpose(&self) -> &'static str {
        self.plan.target.descriptor.purpose
    }

    pub fn execution_route(&self) -> HookExecutionRoute {
        self.plan.target.execution_route
    }

    pub fn installed(&self) -> bool {
        self.status == HookInstallStatus::Installed
    }

    pub fn stub_entrypoint(&self) -> HookStubEntrypoint {
        self.plan.target.stub_entrypoint
    }

    pub fn stub_export_name(&self) -> &'static str {
        self.plan.stub_export_name
    }

    pub fn replacement_stub_export_name(&self) -> Option<&'static str> {
        self.plan.replacement_stub_export_name
    }

    pub fn replacement_stub_abi(&self) -> Option<SkylineReplacementStubAbi> {
        self.plan.replacement_stub_abi
    }

    pub fn stub_payload_kind(&self) -> HookStubPayloadKind {
        self.plan.stub_payload_kind
    }

    pub fn engine_callback_contract(&self) -> SkylineEngineCallbackContract {
        self.plan.engine_callback_contract
    }

    pub fn engine_callback_requirements(&self) -> &'static [SkylineEngineCallbackRequirement] {
        self.plan.engine_callback_contract.requirements()
    }

    pub fn typed_engine_context_contract(&self) -> Option<SkylineTypedEngineContextContract> {
        self.plan.typed_engine_context_contract
    }

    pub fn original_storage_symbol_name(&self) -> Option<&'static str> {
        self.plan.original_storage_symbol_name
    }

    pub fn binding_mode(&self) -> HookBindingMode {
        self.plan.binding_mode
    }

    pub fn binding_symbol_name(&self) -> &'static str {
        self.plan.binding_symbol_name
    }

    pub fn registrar_action(&self) -> HookRegistrarAction {
        self.plan.registrar_action()
    }

    pub fn engine_callbacks_registered(&self) -> bool {
        self.engine_callbacks_registered
    }

    pub fn ready_for_live_install(&self) -> bool {
        match self.registrar_action() {
            HookRegistrarAction::InstallSkylineSymbolHook { .. } => self.engine_callbacks_registered(),
            HookRegistrarAction::UseBuiltinLifecycleEntrypoint { .. } => true,
        }
    }
}

impl HookInstallRefreshResult {
    pub fn newly_live_install_ready_symbols(&self) -> Vec<&'static str> {
        self.transitions
            .iter()
            .filter(|entry| entry.became_live_install_ready)
            .map(|entry| entry.symbol_name)
            .collect()
    }

    pub fn newly_installed_symbols(&self) -> Vec<&'static str> {
        self.transitions
            .iter()
            .filter(|entry| entry.became_installed)
            .map(|entry| entry.symbol_name)
            .collect()
    }

    pub fn callback_blocked_symbols(&self) -> Vec<&'static str> {
        self.transitions
            .iter()
            .filter(|entry| entry.blocked_by_missing_engine_callbacks)
            .map(|entry| entry.symbol_name)
            .collect()
    }

    pub fn transition_for(&self, symbol_name: &str) -> Option<&HookInstallTransitionEntry> {
        self.transitions
            .iter()
            .find(|entry| entry.symbol_name == symbol_name)
    }
}

impl HookInstallReconcileResult {
    pub fn symbol_name(&self) -> &'static str {
        self.entry.symbol_name()
    }

    pub fn transition(&self) -> &HookInstallTransitionEntry {
        self.refresh
            .transition_for(self.symbol_name())
            .expect("reconciled hook transition")
    }

    pub fn became_live_install_ready(&self) -> bool {
        self.transition().became_live_install_ready
    }

    pub fn became_installed(&self) -> bool {
        self.transition().became_installed
    }

    pub fn blocked_by_missing_engine_callbacks(&self) -> bool {
        self.transition().blocked_by_missing_engine_callbacks
    }
}

impl HookInstallBatchReconcileResult {
    pub fn reconciled_symbols(&self) -> Vec<&'static str> {
        self.reconciled.iter().map(HookInstallReconcileResult::symbol_name).collect()
    }

    pub fn reconcile_for(&self, symbol_name: &str) -> Option<&HookInstallReconcileResult> {
        self.reconciled
            .iter()
            .find(|result| result.symbol_name() == symbol_name)
    }

    pub fn newly_installed_symbols(&self) -> Vec<&'static str> {
        self.reconciled
            .iter()
            .filter(|result| result.became_installed())
            .map(HookInstallReconcileResult::symbol_name)
            .collect()
    }

    pub fn newly_live_install_ready_symbols(&self) -> Vec<&'static str> {
        self.reconciled
            .iter()
            .filter(|result| result.became_live_install_ready())
            .map(HookInstallReconcileResult::symbol_name)
            .collect()
    }
}

impl HookInstallBringupResult {
    pub fn reconciled_symbols(&self) -> Vec<&'static str> {
        self.batch.reconciled_symbols()
    }

    pub fn newly_installed_symbols(&self) -> Vec<&'static str> {
        self.batch.newly_installed_symbols()
    }

    pub fn newly_live_install_ready_symbols(&self) -> Vec<&'static str> {
        self.batch.newly_live_install_ready_symbols()
    }
}

impl HookEngineCallbackRegistration {
    pub fn for_kind(kind: HookKind, callbacks: RequestedHookEngineCallbacks) -> Self {
        Self {
            kind,
            symbol_name: requested_hook_binding_plan(kind).binding_symbol_name,
            callbacks,
        }
    }

    pub fn for_entry(entry: &HookInstallEntry, callbacks: RequestedHookEngineCallbacks) -> Self {
        Self {
            kind: entry.kind(),
            symbol_name: entry.symbol_name(),
            callbacks,
        }
    }
}

impl HookInstallReport {
    pub fn entry_for(&self, symbol_name: &str) -> Option<&HookInstallEntry> {
        self.entries
            .iter()
            .find(|entry| entry.symbol_name() == symbol_name)
    }

    pub fn entries_for_symbols<'a>(
        &'a self,
        symbols: impl IntoIterator<Item = &'a str>,
    ) -> Vec<&'a HookInstallEntry> {
        symbols
            .into_iter()
            .filter_map(|symbol_name| self.entry_for(symbol_name))
            .collect()
    }

    pub fn live_install_ready_symbols(&self) -> Vec<&'static str> {
        self.entries
            .iter()
            .filter(|entry| entry.ready_for_live_install())
            .map(HookInstallEntry::symbol_name)
            .collect()
    }

    pub fn live_install_ready_entries(&self) -> Vec<&HookInstallEntry> {
        self.entries
            .iter()
            .filter(|entry| entry.ready_for_live_install())
            .collect()
    }

    pub fn blocked_by_missing_engine_callbacks(&self) -> Vec<&'static str> {
        self.entries
            .iter()
            .filter(|entry| {
                matches!(
                    entry.registrar_action(),
                    HookRegistrarAction::InstallSkylineSymbolHook { .. }
                ) && !entry.engine_callbacks_registered()
            })
            .map(HookInstallEntry::symbol_name)
            .collect()
    }

    pub fn callback_blocked_entries(&self) -> Vec<&HookInstallEntry> {
        self.entries
            .iter()
            .filter(|entry| {
                matches!(
                    entry.registrar_action(),
                    HookRegistrarAction::InstallSkylineSymbolHook { .. }
                ) && !entry.engine_callbacks_registered()
            })
            .collect()
    }

    pub fn callback_blocked_entry_symbols(&self) -> Vec<&'static str> {
        self.callback_blocked_entries()
            .into_iter()
            .map(HookInstallEntry::symbol_name)
            .collect()
    }

    pub fn refresh_result_since(&self, previous: &HookInstallReport) -> HookInstallRefreshResult {
        let current_live_ready = self.live_install_ready_symbols();
        let previous_live_ready = previous.live_install_ready_symbols();
        let current_installed = self
            .entries
            .iter()
            .filter(|entry| entry.installed())
            .map(HookInstallEntry::symbol_name)
            .collect::<Vec<_>>();
        let previous_installed = previous
            .entries
            .iter()
            .filter(|entry| entry.installed())
            .map(HookInstallEntry::symbol_name)
            .collect::<Vec<_>>();

        let transitions = self
            .entries
            .iter()
            .map(|current_entry| {
                let previous_entry = previous
                    .entries
                    .iter()
                    .find(|entry| entry.symbol_name() == current_entry.symbol_name());
                let previous_status = previous_entry.map(|entry| entry.status);
                let previous_live_install_ready =
                    previous_entry.is_some_and(|entry| entry.ready_for_live_install());
                let current_live_install_ready = current_entry.ready_for_live_install();

                HookInstallTransitionEntry {
                    symbol_name: current_entry.symbol_name(),
                    previous_status,
                    current_status: current_entry.status,
                    previous_live_install_ready,
                    current_live_install_ready,
                    became_live_install_ready: !previous_live_install_ready
                        && current_live_install_ready,
                    became_installed: previous_status != Some(HookInstallStatus::Installed)
                        && current_entry.status == HookInstallStatus::Installed,
                    blocked_by_missing_engine_callbacks: matches!(
                        current_entry.registrar_action(),
                        HookRegistrarAction::InstallSkylineSymbolHook { .. }
                    ) && !current_entry.engine_callbacks_registered(),
                }
            })
            .collect();

        HookInstallRefreshResult {
            previous: previous.clone(),
            current: self.clone(),
            newly_live_install_ready: current_live_ready
                .iter()
                .copied()
                .filter(|symbol| !previous_live_ready.contains(symbol))
                .collect(),
            newly_installed: current_installed
                .iter()
                .copied()
                .filter(|symbol| !previous_installed.contains(symbol))
                .collect(),
            no_longer_live_install_ready: previous_live_ready
                .iter()
                .copied()
                .filter(|symbol| !current_live_ready.contains(symbol))
                .collect(),
            still_blocked_by_missing_engine_callbacks: self.blocked_by_missing_engine_callbacks(),
            transitions,
        }
    }

    pub fn transition_since(&self, previous: &HookInstallReport) -> HookInstallRefreshResult {
        self.refresh_result_since(previous)
    }

    pub fn with_attempt_replaced(&self, attempt: SkylineInstallAttempt) -> HookInstallReport {
        let mut entries = self.entries.clone();
        let new_entry: HookInstallEntry = attempt.into();
        if let Some(index) = entries
            .iter()
            .position(|entry| entry.symbol_name() == new_entry.symbol_name())
        {
            entries[index] = new_entry;
        } else {
            entries.push(new_entry);
        }
        entries.sort_by_key(|entry| match entry.kind() {
            HookKind::SelectAction => 0usize,
            HookKind::UpdateAction => 1,
            HookKind::UpdateInterrupt => 2,
            HookKind::Main => 3,
        });

        HookInstallReport {
            attempted: entries.len(),
            installed: entries.iter().filter(|entry| entry.installed()).count(),
            pending: entries
                .iter()
                .filter_map(|entry| (!entry.installed()).then_some(entry.symbol_name()))
                .collect(),
            entries,
        }
    }
}

#[derive(Debug, Error)]
pub enum PluginError {
    #[error("plugin state lock poisoned")]
    LockPoisoned,
    #[error("runtime error: {0}")]
    Runtime(#[from] RuntimeError),
    #[error("session error: {0}")]
    Session(#[from] SessionError),
    #[error("config error: {0}")]
    Config(#[from] ConfigError),
    #[error("observation trace error: {0}")]
    ObservationTrace(#[from] crate::observer::ObservationTraceError),
    #[error("global hook bridge is not initialized")]
    HookBridgeNotInitialized,
    #[error("hook bridge lock contended (frame skipped)")]
    HookBridgeLockContended,
    #[error("a match session is already active")]
    SessionAlreadyActive,
    #[error("no active match session")]
    NoActiveSession,
    #[error("hook payload does not match processing mode {processing_mode:?} for hook {kind:?}")]
    HookPayloadModeMismatch {
        kind: HookKind,
        processing_mode: HookProcessingMode,
    },
    #[error("unknown hook symbol: {0}")]
    UnknownHookSymbol(String),
    #[error("skyline replacement stub did not produce a hook result for {0}")]
    SkylineReplacementStubDidNotProduceResult(&'static str),
    #[error("requested hook engine callbacks are not registered for {0:?}")]
    RequestedHookEngineCallbacksNotRegistered(HookKind),
    #[error("hook engine callback registration error: {0}")]
    HookEngineCallbackRegistration(#[from] RequestedHookEngineCallbackRegistrationError),
}

pub struct AdaptiveAiPlugin {
    data_root: PathBuf,
    config: PluginConfig,
    config_loaded: bool,
    prepared_session_assets: Option<PreparedSessionAssets>,
    active_session: Option<AdaptiveSession>,
    hook_report: HookInstallReport,
}

impl AdaptiveAiPlugin {
    pub fn new(data_root: impl Into<PathBuf>) -> Self {
        let data_root = data_root.into();
        let mut config = PluginConfig::default();
        config.data_root = data_root.clone();

        Self {
            data_root,
            config,
            config_loaded: false,
            prepared_session_assets: None,
            active_session: None,
            hook_report: HookInstallReport::default(),
        }
    }

    pub fn from_config(config: PluginConfig) -> Self {
        Self {
            data_root: config.data_root.clone(),
            config,
            config_loaded: true,
            prepared_session_assets: None,
            active_session: None,
            hook_report: HookInstallReport::default(),
        }
    }

    pub fn data_root(&self) -> &Path {
        &self.data_root
    }

    pub fn config(&self) -> &PluginConfig {
        &self.config
    }

    pub fn effective_runtime_candidate_source_mode(&self) -> RuntimeCandidateSourceMode {
        self.config.effective_runtime_candidate_source_mode()
    }

    pub fn last_runtime_decision(&self) -> Option<&PolicyDecision> {
        self.active_session
            .as_ref()
            .and_then(AdaptiveSession::last_runtime_decision)
    }

    pub fn runtime_action_suggestion(
        &self,
        frame_index: u64,
    ) -> Result<RuntimeActionSuggestion, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.runtime_action_suggestion(frame_index))
    }

    pub fn current_runtime_action_command(
        &self,
        frame_index: u64,
    ) -> Result<Option<RuntimeActionCommand>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_action_command(frame_index))
    }

    pub fn current_runtime_control_intent(
        &self,
        frame_index: u64,
    ) -> Result<Option<RuntimeControlIntent>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_control_intent(frame_index))
    }

    pub fn current_runtime_control_dispatch(
        &self,
        frame_index: u64,
    ) -> Result<Option<RuntimeControlDispatch>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_control_dispatch(frame_index))
    }

    pub fn current_runtime_input_recipe(
        &self,
        frame_index: u64,
    ) -> Result<Option<RuntimeInputRecipe>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_input_recipe(frame_index))
    }

    pub fn current_runtime_resolved_input_plan(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<Option<RuntimeResolvedInputPlan>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_resolved_input_plan(frame_index, facing))
    }

    pub fn current_runtime_frame_input_override(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<Option<RuntimeFrameInputOverride>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_frame_input_override(frame_index, facing))
    }

    pub fn current_runtime_applied_input_sample(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<Option<RuntimeAppliedInputSample>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_applied_input_sample(frame_index, facing, base_input))
    }

    pub fn current_runtime_applied_control_state(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<Option<RuntimeAppliedControlState>, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_applied_control_state(frame_index, facing, base_input))
    }

    pub fn current_runtime_hook_input_decision(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputDecision, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_hook_input_decision(frame_index, facing, base_input))
    }

    pub fn current_runtime_hook_input_override_packet(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputOverridePacket, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_hook_input_override_packet(frame_index, facing, base_input))
    }

    pub fn current_runtime_hook_input_field_patch(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputFieldPatch, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_hook_input_field_patch(frame_index, facing, base_input))
    }

    pub fn current_runtime_hook_frame_output(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookFrameOutput, PluginError> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: before current_runtime_hook_frame_output",
        );
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        let output = session.current_runtime_hook_frame_output(frame_index, facing, base_input);
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: after current_runtime_hook_frame_output",
        );
        Ok(output)
    }

    pub fn apply_current_runtime_hook_frame_output<T>(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> Result<RuntimeAppliedHookFrameOutput, PluginError>
    where
        T: RuntimeHookInputBuffer,
    {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.apply_current_runtime_hook_frame_output(frame_index, facing, target))
    }

    pub fn current_runtime_hook_application_state<T>(
        &self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> Result<RuntimeHookApplicationState, PluginError>
    where
        T: RuntimeHookInputBuffer,
    {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_hook_application_state(frame_index, facing, target))
    }

    pub fn current_runtime_control_state(
        &self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<RuntimeControlState, PluginError> {
        let session = self
            .active_session
            .as_ref()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.current_runtime_control_state(frame_index, facing))
    }

    pub fn claim_runtime_action_command(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<RuntimeActionCommand>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_action_command(frame_index))
    }

    pub fn claim_runtime_control_intent(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<RuntimeControlIntent>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_control_intent(frame_index))
    }

    pub fn claim_runtime_control_dispatch(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<RuntimeControlDispatch>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_control_dispatch(frame_index))
    }

    pub fn claim_runtime_input_recipe(
        &mut self,
        frame_index: u64,
    ) -> Result<Option<RuntimeInputRecipe>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_input_recipe(frame_index))
    }

    pub fn claim_runtime_resolved_input_plan(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<Option<RuntimeResolvedInputPlan>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_resolved_input_plan(frame_index, facing))
    }

    pub fn claim_runtime_frame_input_override(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<Option<RuntimeFrameInputOverride>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_frame_input_override(frame_index, facing))
    }

    pub fn claim_runtime_applied_input_sample(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<Option<RuntimeAppliedInputSample>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_applied_input_sample(frame_index, facing, base_input))
    }

    pub fn claim_runtime_applied_control_state(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<Option<RuntimeAppliedControlState>, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_applied_control_state(frame_index, facing, base_input))
    }

    pub fn claim_runtime_hook_input_decision(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputDecision, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_hook_input_decision(frame_index, facing, base_input))
    }

    pub fn claim_runtime_hook_input_override_packet(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputOverridePacket, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_hook_input_override_packet(frame_index, facing, base_input))
    }

    pub fn claim_runtime_hook_input_field_patch(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookInputFieldPatch, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_hook_input_field_patch(frame_index, facing, base_input))
    }

    pub fn claim_runtime_hook_frame_output(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        base_input: adaptive_core::telemetry::InputSample,
    ) -> Result<RuntimeHookFrameOutput, PluginError> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: before claim_runtime_hook_frame_output",
        );
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        let output = session.claim_runtime_hook_frame_output(frame_index, facing, base_input);
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: after claim_runtime_hook_frame_output",
        );
        Ok(output)
    }

    pub fn apply_claim_runtime_hook_frame_output<T>(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> Result<RuntimeAppliedHookFrameOutput, PluginError>
    where
        T: RuntimeHookInputBuffer,
    {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.apply_claim_runtime_hook_frame_output(frame_index, facing, target))
    }

    pub fn claim_runtime_hook_application_state<T>(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
        target: &mut T,
    ) -> Result<RuntimeHookApplicationState, PluginError>
    where
        T: RuntimeHookInputBuffer,
    {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_hook_application_state(frame_index, facing, target))
    }

    pub fn claim_runtime_control_state(
        &mut self,
        frame_index: u64,
        facing: FacingDirection,
    ) -> Result<RuntimeControlState, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.claim_runtime_control_state(frame_index, facing))
    }

    pub fn hook_report(&self) -> &HookInstallReport {
        &self.hook_report
    }

    pub fn has_active_session(&self) -> bool {
        self.active_session.is_some()
    }

    pub fn load_config(&mut self, config_path: impl Into<PathBuf>) -> Result<PluginConfig, PluginError> {
        if self.has_active_session() {
            return Err(PluginError::SessionAlreadyActive);
        }

        let store = JsonConfigStore::new(config_path);
        let config = if store.path().exists() {
            store.load_or_default()?
        } else {
            let config = self.config.clone();
            store.save(&config)?;
            config
        };
        self.apply_config(config.clone());
        self.preload_session_assets()?;
        Ok(config)
    }

    pub fn apply_config(&mut self, config: PluginConfig) {
        self.data_root = config.data_root.clone();
        self.config = config;
        self.config_loaded = true;
        self.prepared_session_assets = None;
    }

    fn preload_session_assets(&mut self) -> Result<(), PluginError> {
        self.prepared_session_assets = Some(PreparedSessionAssets::from_config(&self.config)?);
        Ok(())
    }

    pub fn install_hooks(&mut self) -> HookInstallReport {
        let skyline_report = install_requested_skyline_hooks_for_current_target();
        let report = HookInstallReport {
            attempted: skyline_report.attempted,
            installed: skyline_report.installed,
            pending: skyline_report.pending_symbols,
            entries: skyline_report.attempts.into_iter().map(Into::into).collect(),
        };

        self.hook_report = report.clone();
        report
    }

    pub fn refresh_hook_install_report(&mut self) -> HookInstallReport {
        self.install_hooks()
    }

    pub fn install_hook(&mut self, kind: HookKind) -> HookInstallEntry {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let attempt = install_requested_skyline_hook_for_current_target(kind);
        let report = self.hook_report.with_attempt_replaced(attempt);
        let entry = report
            .entries
            .iter()
            .find(|entry| entry.kind() == kind)
            .cloned()
            .expect("requested hook install report entry");
        self.hook_report = report;
        entry
    }

    fn resolve_requested_hook_kind(&self, symbol_name: &str) -> Result<HookKind, PluginError> {
        find_requested_skyline_install_request(symbol_name)
            .map(|request| request.plan.target.descriptor.kind)
            .ok_or_else(|| PluginError::UnknownHookSymbol(symbol_name.to_owned()))
    }

    pub fn install_hook_for_symbol(
        &mut self,
        symbol_name: &str,
    ) -> Result<HookInstallEntry, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        Ok(self.install_hook(kind))
    }

    pub fn install_hook_entry(
        &mut self,
        entry: &HookInstallEntry,
    ) -> Result<HookInstallEntry, PluginError> {
        self.install_hook_for_symbol(entry.symbol_name())
    }

    pub fn refresh_hook_install_state(&mut self) -> HookInstallRefreshResult {
        let previous = self.hook_report.clone();
        let current = self.refresh_hook_install_report();
        current.refresh_result_since(&previous)
    }

    pub fn refresh_single_hook_install_state(&mut self, kind: HookKind) -> HookInstallRefreshResult {
        let previous = if self.hook_report.entries.is_empty() {
            self.install_hooks()
        } else {
            self.hook_report.clone()
        };
        let _ = self.install_hook(kind);
        self.hook_report.transition_since(&previous)
    }

    pub fn refresh_single_hook_install_state_for_symbol(
        &mut self,
        symbol_name: &str,
    ) -> Result<HookInstallRefreshResult, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        Ok(self.refresh_single_hook_install_state(kind))
    }

    pub fn reconcile_hook_install_state(&mut self, kind: HookKind) -> HookInstallReconcileResult {
        let refresh = self.refresh_single_hook_install_state(kind);
        let entry = refresh
            .current
            .entries
            .iter()
            .find(|entry| entry.kind() == kind)
            .cloned()
            .expect("reconciled hook entry");
        HookInstallReconcileResult { kind, entry, refresh }
    }

    pub fn reconcile_hook_install_state_for_symbol(
        &mut self,
        symbol_name: &str,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        Ok(self.reconcile_hook_install_state(kind))
    }

    pub fn reconcile_hook_install_entry(
        &mut self,
        entry: &HookInstallEntry,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        self.reconcile_hook_install_state_for_symbol(entry.symbol_name())
    }

    pub fn reconcile_live_install_ready_hooks(&mut self) -> HookInstallBatchReconcileResult {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let ready_kinds = self
            .hook_report
            .entries
            .iter()
            .filter(|entry| entry.ready_for_live_install() && !entry.installed())
            .map(HookInstallEntry::kind)
            .collect::<Vec<_>>();

        let reconciled = ready_kinds
            .into_iter()
            .map(|kind| self.reconcile_hook_install_state(kind))
            .collect::<Vec<_>>();

        HookInstallBatchReconcileResult {
            reconciled,
            final_report: self.hook_report.clone(),
        }
    }

    pub fn reconcile_live_install_ready_entries(
        &mut self,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let entries = self
            .hook_report
            .live_install_ready_entries()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();

        self.reconcile_hook_install_entries(entries.iter())
    }

    pub fn reconcile_hook_install_states_for_symbols<'a>(
        &mut self,
        symbol_names: impl IntoIterator<Item = &'a str>,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let mut kinds = Vec::new();
        for symbol_name in symbol_names {
            let kind = self.resolve_requested_hook_kind(symbol_name)?;
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }

        let reconciled = kinds
            .into_iter()
            .map(|kind| self.reconcile_hook_install_state(kind))
            .collect::<Vec<_>>();

        Ok(HookInstallBatchReconcileResult {
            reconciled,
            final_report: self.hook_report.clone(),
        })
    }

    pub fn reconcile_hook_install_entries<'a>(
        &mut self,
        entries: impl IntoIterator<Item = &'a HookInstallEntry>,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        self.reconcile_hook_install_states_for_symbols(
            entries.into_iter().map(HookInstallEntry::symbol_name),
        )
    }

    pub fn register_hook_engine_callbacks_and_refresh(
        &mut self,
        kind: HookKind,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallReport, PluginError> {
        register_requested_hook_engine_callbacks(kind, callbacks)?;
        Ok(self.refresh_hook_install_report())
    }

    pub fn register_hook_engine_callbacks_and_refresh_state(
        &mut self,
        kind: HookKind,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallRefreshResult, PluginError> {
        register_requested_hook_engine_callbacks(kind, callbacks)?;
        Ok(self.refresh_hook_install_state())
    }

    pub fn register_hook_engine_callbacks_and_refresh_single_hook_state(
        &mut self,
        kind: HookKind,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallRefreshResult, PluginError> {
        register_requested_hook_engine_callbacks(kind, callbacks)?;
        Ok(self.refresh_single_hook_install_state(kind))
    }

    pub fn register_hook_engine_callbacks_and_reconcile(
        &mut self,
        kind: HookKind,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        register_requested_hook_engine_callbacks(kind, callbacks)?;
        Ok(self.reconcile_hook_install_state(kind))
    }

    pub fn register_hook_engine_callbacks_and_reconcile_for_symbol(
        &mut self,
        symbol_name: &str,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        self.register_hook_engine_callbacks_and_reconcile(kind, callbacks)
    }

    pub fn register_hook_engine_callbacks_for_entry_and_reconcile(
        &mut self,
        entry: &HookInstallEntry,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        self.register_hook_engine_callbacks_and_reconcile_for_symbol(entry.symbol_name(), callbacks)
    }

    pub fn register_hook_engine_callback_registrations_and_reconcile(
        &mut self,
        registrations: impl IntoIterator<Item = HookEngineCallbackRegistration>,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let previous_report = self.hook_report.clone();
        let mut kinds = Vec::new();
        for registration in registrations {
            register_requested_hook_engine_callbacks(registration.kind, registration.callbacks)?;
            if !kinds.contains(&registration.kind) {
                kinds.push(registration.kind);
            }
        }

        let _ = self.refresh_hook_install_report();
        for &kind in &kinds {
            let _ = self.reconcile_hook_install_state(kind);
        }

        let refresh = self.hook_report.transition_since(&previous_report);
        let reconciled = kinds
            .into_iter()
            .map(|kind| HookInstallReconcileResult {
                kind,
                entry: self
                    .hook_report
                    .entries
                    .iter()
                    .find(|entry| entry.kind() == kind)
                    .cloned()
                    .expect("reconciled hook entry"),
                refresh: refresh.clone(),
            })
            .collect();

        Ok(HookInstallBatchReconcileResult {
            reconciled,
            final_report: self.hook_report.clone(),
        })
    }

    pub fn register_hook_engine_callback_registrations_for_entries_and_reconcile(
        &mut self,
        registrations: impl IntoIterator<Item = HookEngineCallbackRegistration>,
        entries: impl IntoIterator<Item = HookInstallEntry>,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let previous_report = self.hook_report.clone();
        for registration in registrations {
            register_requested_hook_engine_callbacks(registration.kind, registration.callbacks)?;
        }

        let _ = self.refresh_hook_install_report();
        let mut kinds = Vec::new();
        for entry in entries {
            if !kinds.contains(&entry.kind()) {
                kinds.push(entry.kind());
            }
            let _ = self.reconcile_hook_install_state(entry.kind());
        }

        let refresh = self.hook_report.transition_since(&previous_report);
        let reconciled = kinds
            .into_iter()
            .map(|kind| HookInstallReconcileResult {
                kind,
                entry: self
                    .hook_report
                    .entries
                    .iter()
                    .find(|entry| entry.kind() == kind)
                    .cloned()
                    .expect("reconciled hook entry"),
                refresh: refresh.clone(),
            })
            .collect();

        Ok(HookInstallBatchReconcileResult {
            reconciled,
            final_report: self.hook_report.clone(),
        })
    }

    pub fn register_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile(
        &mut self,
        registrations: impl IntoIterator<Item = HookEngineCallbackRegistration>,
    ) -> Result<HookInstallBatchReconcileResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let entries = self
            .hook_report
            .callback_blocked_entries()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();

        self.register_hook_engine_callback_registrations_for_entries_and_reconcile(
            registrations,
            entries,
        )
    }

    pub fn register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(
        &mut self,
        registrations: impl IntoIterator<Item = HookEngineCallbackRegistration>,
    ) -> Result<HookInstallBringupResult, PluginError> {
        if self.hook_report.entries.is_empty() {
            let _ = self.install_hooks();
        }

        let callback_blocked_before = self.hook_report.callback_blocked_entry_symbols();
        let registrations = registrations.into_iter().collect::<Vec<_>>();
        let registered_symbols = registrations
            .iter()
            .map(|registration| registration.symbol_name)
            .collect::<Vec<_>>();

        let batch =
            self.register_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile(
                registrations.into_iter(),
            )?;

        Ok(HookInstallBringupResult {
            registered_symbols,
            callback_blocked_before,
            batch,
        })
    }

    pub fn clear_hook_engine_callbacks_and_refresh(&mut self, kind: HookKind) -> HookInstallReport {
        clear_requested_hook_engine_callbacks(kind);
        self.refresh_hook_install_report()
    }

    pub fn clear_hook_engine_callbacks_and_refresh_state(
        &mut self,
        kind: HookKind,
    ) -> HookInstallRefreshResult {
        clear_requested_hook_engine_callbacks(kind);
        self.refresh_hook_install_state()
    }

    pub fn clear_hook_engine_callbacks_and_refresh_single_hook_state(
        &mut self,
        kind: HookKind,
    ) -> HookInstallRefreshResult {
        clear_requested_hook_engine_callbacks(kind);
        self.refresh_single_hook_install_state(kind)
    }

    pub fn clear_hook_engine_callbacks_and_reconcile(
        &mut self,
        kind: HookKind,
    ) -> HookInstallReconcileResult {
        clear_requested_hook_engine_callbacks(kind);
        self.reconcile_hook_install_state(kind)
    }

    pub fn clear_hook_engine_callbacks_and_reconcile_for_symbol(
        &mut self,
        symbol_name: &str,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        Ok(self.clear_hook_engine_callbacks_and_reconcile(kind))
    }

    pub fn clear_hook_engine_callbacks_for_entry_and_reconcile(
        &mut self,
        entry: &HookInstallEntry,
    ) -> Result<HookInstallReconcileResult, PluginError> {
        self.clear_hook_engine_callbacks_and_reconcile_for_symbol(entry.symbol_name())
    }

    pub fn register_select_action_typed_engine_context_and_refresh<C>(&mut self) -> HookInstallReport
    where
        C: SkylineSelectActionEngineContext,
    {
        register_select_action_typed_engine_context::<C>();
        self.refresh_hook_install_report()
    }

    pub fn register_select_action_typed_engine_context_and_refresh_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineSelectActionEngineContext,
    {
        register_select_action_typed_engine_context::<C>();
        self.refresh_hook_install_state()
    }

    pub fn register_select_action_typed_engine_context_and_refresh_single_hook_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineSelectActionEngineContext,
    {
        register_select_action_typed_engine_context::<C>();
        self.refresh_single_hook_install_state(HookKind::SelectAction)
    }

    pub fn register_select_action_typed_engine_context_and_reconcile<C>(
        &mut self,
    ) -> HookInstallReconcileResult
    where
        C: SkylineSelectActionEngineContext,
    {
        register_select_action_typed_engine_context::<C>();
        self.reconcile_hook_install_state(HookKind::SelectAction)
    }

    pub fn register_select_action_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
        &mut self,
    ) -> Result<HookInstallBringupResult, PluginError>
    where
        C: SkylineSelectActionEngineContext,
    {
        self.register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks([
            HookEngineCallbackRegistration::for_kind(
                HookKind::SelectAction,
                RequestedHookEngineCallbacks::Frame(
                    crate::skyline_stub::SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
                ),
            ),
        ])
    }

    pub fn register_update_action_typed_engine_context_and_refresh<C>(&mut self) -> HookInstallReport
    where
        C: SkylineUpdateActionEngineContext,
    {
        register_update_action_typed_engine_context::<C>();
        self.refresh_hook_install_report()
    }

    pub fn register_update_action_typed_engine_context_and_refresh_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineUpdateActionEngineContext,
    {
        register_update_action_typed_engine_context::<C>();
        self.refresh_hook_install_state()
    }

    pub fn register_update_action_typed_engine_context_and_refresh_single_hook_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineUpdateActionEngineContext,
    {
        register_update_action_typed_engine_context::<C>();
        self.refresh_single_hook_install_state(HookKind::UpdateAction)
    }

    pub fn register_update_action_typed_engine_context_and_reconcile<C>(
        &mut self,
    ) -> HookInstallReconcileResult
    where
        C: SkylineUpdateActionEngineContext,
    {
        register_update_action_typed_engine_context::<C>();
        self.reconcile_hook_install_state(HookKind::UpdateAction)
    }

    pub fn register_update_action_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
        &mut self,
    ) -> Result<HookInstallBringupResult, PluginError>
    where
        C: SkylineUpdateActionEngineContext,
    {
        self.register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks([
            HookEngineCallbackRegistration::for_kind(
                HookKind::UpdateAction,
                RequestedHookEngineCallbacks::Frame(
                    crate::skyline_stub::SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
                ),
            ),
        ])
    }

    pub fn register_update_interrupt_typed_engine_context_and_refresh<C>(
        &mut self,
    ) -> HookInstallReport
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        register_update_interrupt_typed_engine_context::<C>();
        self.refresh_hook_install_report()
    }

    pub fn register_update_interrupt_typed_engine_context_and_refresh_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        register_update_interrupt_typed_engine_context::<C>();
        self.refresh_hook_install_state()
    }

    pub fn register_update_interrupt_typed_engine_context_and_refresh_single_hook_state<C>(
        &mut self,
    ) -> HookInstallRefreshResult
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        register_update_interrupt_typed_engine_context::<C>();
        self.refresh_single_hook_install_state(HookKind::UpdateInterrupt)
    }

    pub fn register_update_interrupt_typed_engine_context_and_reconcile<C>(
        &mut self,
    ) -> HookInstallReconcileResult
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        register_update_interrupt_typed_engine_context::<C>();
        self.reconcile_hook_install_state(HookKind::UpdateInterrupt)
    }

    pub fn register_update_interrupt_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
        &mut self,
    ) -> Result<HookInstallBringupResult, PluginError>
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        self.register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks([
            HookEngineCallbackRegistration::for_kind(
                HookKind::UpdateInterrupt,
                RequestedHookEngineCallbacks::Semantic(
                    crate::skyline_stub::SkylineRawSemanticHookEngineCallbacks::for_typed_context::<C>(),
                ),
            ),
        ])
    }

    pub unsafe fn invoke_hook_with_owned_raw_context(
        &self,
        kind: HookKind,
        context: *mut core::ffi::c_void,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
        let payload = requested_raw_hook_context(kind, context, callbacks)?;
        unsafe { invoke_requested_hook_replacement_stub_with_owned_raw_context(payload) }
    }

    pub unsafe fn invoke_hook_for_symbol_with_owned_raw_context(
        &self,
        symbol_name: &str,
        context: *mut core::ffi::c_void,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        unsafe { self.invoke_hook_with_owned_raw_context(kind, context, callbacks) }
    }

    pub unsafe fn invoke_hook_entry_with_owned_raw_context(
        &self,
        entry: &HookInstallEntry,
        context: *mut core::ffi::c_void,
        callbacks: RequestedHookEngineCallbacks,
    ) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
        unsafe { self.invoke_hook_for_symbol_with_owned_raw_context(entry.symbol_name(), context, callbacks) }
    }

    pub fn invoke_select_action_hook_for_symbol_with_typed_context<C>(
        &self,
        symbol_name: &str,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineSelectActionEngineContext,
    {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        if kind != HookKind::SelectAction {
            return Err(PluginError::HookPayloadModeMismatch {
                kind,
                processing_mode: requested_hook_binding_plan(kind).target.descriptor.processing_mode(),
            });
        }

        invoke_select_action_replacement_stub_with_select_action_context(context)
    }

    pub fn invoke_update_action_hook_for_symbol_with_typed_context<C>(
        &self,
        symbol_name: &str,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineUpdateActionEngineContext,
    {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        if kind != HookKind::UpdateAction {
            return Err(PluginError::HookPayloadModeMismatch {
                kind,
                processing_mode: requested_hook_binding_plan(kind).target.descriptor.processing_mode(),
            });
        }

        invoke_update_action_replacement_stub_with_update_action_context(context)
    }

    pub fn invoke_update_interrupt_hook_for_symbol_with_typed_context<C>(
        &self,
        symbol_name: &str,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        let kind = self.resolve_requested_hook_kind(symbol_name)?;
        if kind != HookKind::UpdateInterrupt {
            return Err(PluginError::HookPayloadModeMismatch {
                kind,
                processing_mode: requested_hook_binding_plan(kind).target.descriptor.processing_mode(),
            });
        }

        invoke_update_interrupt_replacement_stub_with_update_interrupt_context(context)
    }

    pub fn invoke_select_action_hook_entry_with_typed_context<C>(
        &self,
        entry: &HookInstallEntry,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineSelectActionEngineContext,
    {
        self.invoke_select_action_hook_for_symbol_with_typed_context(entry.symbol_name(), context)
    }

    pub fn invoke_update_action_hook_entry_with_typed_context<C>(
        &self,
        entry: &HookInstallEntry,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineUpdateActionEngineContext,
    {
        self.invoke_update_action_hook_for_symbol_with_typed_context(entry.symbol_name(), context)
    }

    pub fn invoke_update_interrupt_hook_entry_with_typed_context<C>(
        &self,
        entry: &HookInstallEntry,
        context: &mut C,
    ) -> Result<crate::hook_stub::HookStubResult, PluginError>
    where
        C: SkylineUpdateInterruptEngineContext,
    {
        self.invoke_update_interrupt_hook_for_symbol_with_typed_context(entry.symbol_name(), context)
    }

    pub fn start_match(&mut self, metadata: MatchMetadata) -> Result<(), PluginError> {
        if self.active_session.is_some() {
            return Err(PluginError::SessionAlreadyActive);
        }

        crate::skyline_stub::append_live_update_action_trace(format!(
            "plugin: start_match begin match_id={}",
            metadata.match_id
        ));
        self.active_session = Some(AdaptiveSession::start_with_preloaded_assets(
            &self.data_root,
            metadata,
            &self.config,
            self.prepared_session_assets.as_ref(),
        )?);
        crate::skyline_stub::append_live_update_action_trace("plugin: start_match complete");
        Ok(())
    }

    pub fn capture_frame(
        &mut self,
        tick: RawFrameTick,
        observed_at: OffsetDateTime,
    ) -> Result<usize, PluginError> {
        let frame_index = tick.frame_index;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: before capture_frame",
        );
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        let updates = session.capture_frame(tick, observed_at)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            &format!("plugin: after capture_frame updates={updates}"),
        );
        Ok(updates)
    }

    pub fn capture_event(&mut self, tick: RawEventTick) -> Result<bool, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.capture_event(tick)?)
    }

    pub fn select_action(
        &mut self,
        frame_index: u64,
        candidates: &[DecisionCandidate],
    ) -> Result<PolicyDecision, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.select_action(frame_index, candidates)?)
    }

    pub fn shape_action_candidates(
        &mut self,
        candidates: &[DecisionCandidate],
    ) -> Result<ShapedCandidatePool, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.shape_action_candidates(candidates))
    }

    pub fn build_runtime_candidate_pool(
        &mut self,
        candidates: &[DecisionCandidate],
    ) -> Result<ShapedCandidatePool, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.build_runtime_candidate_pool(candidates))
    }

    pub fn build_manifest_guided_candidate_pool(&mut self) -> Result<ShapedCandidatePool, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.build_manifest_guided_candidate_pool())
    }

    pub fn select_manifest_guided_action(
        &mut self,
        frame_index: u64,
    ) -> Result<PolicyDecision, PluginError> {
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.select_manifest_guided_action(frame_index)?)
    }

    pub fn select_runtime_action(
        &mut self,
        frame_index: u64,
        candidates: &[DecisionCandidate],
    ) -> Result<PolicyDecision, PluginError> {
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: before select_runtime_action",
        );
        let session = self
            .active_session
            .as_mut()
            .ok_or(PluginError::NoActiveSession)?;

        let decision = session.select_runtime_action(frame_index, candidates)?;
        crate::skyline_stub::append_live_update_action_frame_trace(
            frame_index,
            "plugin: after select_runtime_action",
        );
        Ok(decision)
    }

    pub fn end_match(&mut self) -> Result<MatchRuntimeSummary, PluginError> {
        let session = self
            .active_session
            .take()
            .ok_or(PluginError::NoActiveSession)?;

        Ok(session.finalize()?)
    }
}

pub fn with_global_plugin<R>(
    action: impl FnOnce(&mut AdaptiveAiPlugin) -> Result<R, PluginError>,
) -> Result<R, PluginError> {
    let mut plugin = GLOBAL_PLUGIN.lock().map_err(|_| PluginError::LockPoisoned)?;
    action(&mut plugin)
}

pub fn install_global_plugin() -> Result<HookInstallReport, PluginError> {
    with_global_plugin(|plugin| {
        if !plugin.config_loaded {
            let _config = plugin.load_config(DEFAULT_CONFIG_PATH)?;
        }
        Ok(plugin.install_hooks())
    })
}

pub fn install_global_hook(kind: HookKind) -> Result<HookInstallEntry, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.install_hook(kind)))
}

pub fn install_global_hook_for_symbol(symbol_name: &str) -> Result<HookInstallEntry, PluginError> {
    with_global_plugin(|plugin| plugin.install_hook_for_symbol(symbol_name))
}

pub fn install_global_hook_entry(entry: &HookInstallEntry) -> Result<HookInstallEntry, PluginError> {
    with_global_plugin(|plugin| plugin.install_hook_entry(entry))
}

pub unsafe fn invoke_global_hook_with_owned_raw_context(
    kind: HookKind,
    context: *mut core::ffi::c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
    with_global_plugin(|plugin| unsafe { plugin.invoke_hook_with_owned_raw_context(kind, context, callbacks) })
}

pub unsafe fn invoke_global_hook_for_symbol_with_owned_raw_context(
    symbol_name: &str,
    context: *mut core::ffi::c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
    with_global_plugin(|plugin| unsafe {
        plugin.invoke_hook_for_symbol_with_owned_raw_context(symbol_name, context, callbacks)
    })
}

pub unsafe fn invoke_global_hook_entry_with_owned_raw_context(
    entry: &HookInstallEntry,
    context: *mut core::ffi::c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
    with_global_plugin(|plugin| unsafe {
        plugin.invoke_hook_entry_with_owned_raw_context(entry, context, callbacks)
    })
}

pub fn invoke_global_select_action_hook_for_symbol_with_typed_context<C>(
    symbol_name: &str,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| plugin.invoke_select_action_hook_for_symbol_with_typed_context(symbol_name, context))
}

pub fn invoke_global_update_action_hook_for_symbol_with_typed_context<C>(
    symbol_name: &str,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| plugin.invoke_update_action_hook_for_symbol_with_typed_context(symbol_name, context))
}

pub fn invoke_global_update_interrupt_hook_for_symbol_with_typed_context<C>(
    symbol_name: &str,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        plugin.invoke_update_interrupt_hook_for_symbol_with_typed_context(symbol_name, context)
    })
}

pub fn invoke_global_select_action_hook_entry_with_typed_context<C>(
    entry: &HookInstallEntry,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| plugin.invoke_select_action_hook_entry_with_typed_context(entry, context))
}

pub fn invoke_global_update_action_hook_entry_with_typed_context<C>(
    entry: &HookInstallEntry,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| plugin.invoke_update_action_hook_entry_with_typed_context(entry, context))
}

pub fn invoke_global_update_interrupt_hook_entry_with_typed_context<C>(
    entry: &HookInstallEntry,
    context: &mut C,
) -> Result<crate::hook_stub::HookStubResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| plugin.invoke_update_interrupt_hook_entry_with_typed_context(entry, context))
}

pub fn refresh_global_hook_install_report() -> Result<HookInstallReport, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.refresh_hook_install_report()))
}

pub fn refresh_global_hook_install_state() -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.refresh_hook_install_state()))
}

pub fn refresh_global_single_hook_install_state(
    kind: HookKind,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.refresh_single_hook_install_state(kind)))
}

pub fn refresh_global_single_hook_install_state_for_symbol(
    symbol_name: &str,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| plugin.refresh_single_hook_install_state_for_symbol(symbol_name))
}

pub fn reconcile_global_hook_install_state(
    kind: HookKind,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.reconcile_hook_install_state(kind)))
}

pub fn reconcile_global_hook_install_state_for_symbol(
    symbol_name: &str,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.reconcile_hook_install_state_for_symbol(symbol_name))
}

pub fn reconcile_global_hook_install_entry(
    entry: &HookInstallEntry,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.reconcile_hook_install_entry(entry))
}

pub fn reconcile_global_live_install_ready_hooks(
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.reconcile_live_install_ready_hooks()))
}

pub fn reconcile_global_live_install_ready_entries(
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.reconcile_live_install_ready_entries())
}

pub fn reconcile_global_hook_install_states_for_symbols(
    symbol_names: &[&str],
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.reconcile_hook_install_states_for_symbols(symbol_names.iter().copied()))
}

pub fn register_global_requested_hook_engine_callbacks(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallReport, PluginError> {
    with_global_plugin(|plugin| plugin.register_hook_engine_callbacks_and_refresh(kind, callbacks))
}

pub fn register_global_requested_hook_engine_callbacks_and_refresh_state(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| plugin.register_hook_engine_callbacks_and_refresh_state(kind, callbacks))
}

pub fn register_global_requested_hook_engine_callbacks_and_refresh_single_hook_state(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callbacks_and_refresh_single_hook_state(kind, callbacks)
    })
}

pub fn register_global_requested_hook_engine_callbacks_and_reconcile(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.register_hook_engine_callbacks_and_reconcile(kind, callbacks))
}

pub fn register_global_requested_hook_engine_callbacks_and_reconcile_for_symbol(
    symbol_name: &str,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callbacks_and_reconcile_for_symbol(symbol_name, callbacks)
    })
}

pub fn register_global_requested_hook_engine_callback_registrations_and_reconcile(
    registrations: &[HookEngineCallbackRegistration],
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callback_registrations_and_reconcile(
            registrations.iter().copied(),
        )
    })
}

pub fn register_global_requested_hook_engine_callback_registrations_for_entries_and_reconcile(
    registrations: &[HookEngineCallbackRegistration],
    entries: &[HookInstallEntry],
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callback_registrations_for_entries_and_reconcile(
            registrations.iter().copied(),
            entries.iter().cloned(),
        )
    })
}

pub fn register_global_requested_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile(
    registrations: &[HookEngineCallbackRegistration],
) -> Result<HookInstallBatchReconcileResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile(
            registrations.iter().copied(),
        )
    })
}

pub fn register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(
    registrations: &[HookEngineCallbackRegistration],
) -> Result<HookInstallBringupResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(
            registrations.iter().copied(),
        )
    })
}

pub fn register_global_requested_hook_engine_callbacks_for_entry_and_reconcile(
    entry: &HookInstallEntry,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| {
        plugin.register_hook_engine_callbacks_for_entry_and_reconcile(entry, callbacks)
    })
}

pub fn clear_global_requested_hook_engine_callbacks(
    kind: HookKind,
) -> Result<HookInstallReport, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.clear_hook_engine_callbacks_and_refresh(kind)))
}

pub fn clear_global_requested_hook_engine_callbacks_and_refresh_state(
    kind: HookKind,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.clear_hook_engine_callbacks_and_refresh_state(kind)))
}

pub fn clear_global_requested_hook_engine_callbacks_and_refresh_single_hook_state(
    kind: HookKind,
) -> Result<HookInstallRefreshResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.clear_hook_engine_callbacks_and_refresh_single_hook_state(kind)))
}

pub fn clear_global_requested_hook_engine_callbacks_and_reconcile(
    kind: HookKind,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.clear_hook_engine_callbacks_and_reconcile(kind)))
}

pub fn clear_global_requested_hook_engine_callbacks_and_reconcile_for_symbol(
    symbol_name: &str,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.clear_hook_engine_callbacks_and_reconcile_for_symbol(symbol_name))
}

pub fn clear_global_requested_hook_engine_callbacks_for_entry_and_reconcile(
    entry: &HookInstallEntry,
) -> Result<HookInstallReconcileResult, PluginError> {
    with_global_plugin(|plugin| plugin.clear_hook_engine_callbacks_for_entry_and_reconcile(entry))
}

pub fn register_global_select_action_typed_engine_context<C>() -> Result<HookInstallReport, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| Ok(plugin.register_select_action_typed_engine_context_and_refresh::<C>()))
}

pub fn register_global_select_action_typed_engine_context_and_refresh_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_select_action_typed_engine_context_and_refresh_state::<C>())
    })
}

pub fn register_global_select_action_typed_engine_context_and_refresh_single_hook_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_select_action_typed_engine_context_and_refresh_single_hook_state::<C>())
    })
}

pub fn register_global_select_action_typed_engine_context_and_reconcile<C>(
) -> Result<HookInstallReconcileResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| Ok(plugin.register_select_action_typed_engine_context_and_reconcile::<C>()))
}

pub fn register_global_select_action_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
) -> Result<HookInstallBringupResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    with_global_plugin(|plugin| {
        plugin.register_select_action_typed_engine_context_and_bringup_callback_blocked_hooks::<C>()
    })
}

pub fn register_global_update_action_typed_engine_context<C>() -> Result<HookInstallReport, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| Ok(plugin.register_update_action_typed_engine_context_and_refresh::<C>()))
}

pub fn register_global_update_action_typed_engine_context_and_refresh_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_action_typed_engine_context_and_refresh_state::<C>())
    })
}

pub fn register_global_update_action_typed_engine_context_and_refresh_single_hook_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_action_typed_engine_context_and_refresh_single_hook_state::<C>())
    })
}

pub fn register_global_update_action_typed_engine_context_and_reconcile<C>(
) -> Result<HookInstallReconcileResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| Ok(plugin.register_update_action_typed_engine_context_and_reconcile::<C>()))
}

pub fn register_global_update_action_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
) -> Result<HookInstallBringupResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    with_global_plugin(|plugin| {
        plugin.register_update_action_typed_engine_context_and_bringup_callback_blocked_hooks::<C>()
    })
}

pub fn register_global_update_interrupt_typed_engine_context<C>() -> Result<HookInstallReport, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_interrupt_typed_engine_context_and_refresh::<C>())
    })
}

pub fn register_global_update_interrupt_typed_engine_context_and_refresh_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_interrupt_typed_engine_context_and_refresh_state::<C>())
    })
}

pub fn register_global_update_interrupt_typed_engine_context_and_refresh_single_hook_state<C>(
) -> Result<HookInstallRefreshResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_interrupt_typed_engine_context_and_refresh_single_hook_state::<C>())
    })
}

pub fn register_global_update_interrupt_typed_engine_context_and_reconcile<C>(
) -> Result<HookInstallReconcileResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        Ok(plugin.register_update_interrupt_typed_engine_context_and_reconcile::<C>())
    })
}

pub fn register_global_update_interrupt_typed_engine_context_and_bringup_callback_blocked_hooks<C>(
) -> Result<HookInstallBringupResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    with_global_plugin(|plugin| {
        plugin
            .register_update_interrupt_typed_engine_context_and_bringup_callback_blocked_hooks::<C>()
    })
}

pub fn initialize_global_runtime(
    config_path: impl AsRef<Path>,
) -> Result<HookInstallReport, PluginError> {
    let config = load_global_hook_bridge_config(config_path.as_ref())?;
    with_global_plugin(|plugin| {
        if plugin.has_active_session() {
            return Err(PluginError::SessionAlreadyActive);
        }

        plugin.apply_config(config);
        plugin.preload_session_assets()?;
        Ok(plugin.install_hooks())
    })
}

pub fn load_global_plugin_config(
    config_path: impl Into<PathBuf>,
) -> Result<PluginConfig, PluginError> {
    with_global_plugin(|plugin| plugin.load_config(config_path))
}

pub fn set_global_data_root(data_root: impl Into<PathBuf>) -> Result<(), PluginError> {
    with_global_plugin(|plugin| {
        if plugin.has_active_session() {
            return Err(PluginError::SessionAlreadyActive);
        }

        plugin.data_root = data_root.into();
        plugin.config.data_root = plugin.data_root.clone();
        plugin.config_loaded = true;
        plugin.prepared_session_assets = None;
        Ok(())
    })
}

pub fn start_global_match(metadata: MatchMetadata) -> Result<(), PluginError> {
    with_global_plugin(|plugin| plugin.start_match(metadata))
}

pub fn capture_global_frame(
    tick: RawFrameTick,
    observed_at: OffsetDateTime,
) -> Result<usize, PluginError> {
    with_global_plugin(|plugin| plugin.capture_frame(tick, observed_at))
}

pub fn capture_global_event(tick: RawEventTick) -> Result<bool, PluginError> {
    with_global_plugin(|plugin| plugin.capture_event(tick))
}

pub fn select_global_action(
    frame_index: u64,
    candidates: &[DecisionCandidate],
) -> Result<PolicyDecision, PluginError> {
    with_global_plugin(|plugin| plugin.select_action(frame_index, candidates))
}

pub fn shape_global_action_candidates(
    candidates: &[DecisionCandidate],
) -> Result<ShapedCandidatePool, PluginError> {
    with_global_plugin(|plugin| plugin.shape_action_candidates(candidates))
}

pub fn build_global_runtime_candidate_pool(
    candidates: &[DecisionCandidate],
) -> Result<ShapedCandidatePool, PluginError> {
    with_global_plugin(|plugin| plugin.build_runtime_candidate_pool(candidates))
}

pub fn build_global_manifest_guided_candidate_pool() -> Result<ShapedCandidatePool, PluginError> {
    with_global_plugin(|plugin| plugin.build_manifest_guided_candidate_pool())
}

pub fn select_global_manifest_guided_action(frame_index: u64) -> Result<PolicyDecision, PluginError> {
    with_global_plugin(|plugin| plugin.select_manifest_guided_action(frame_index))
}

pub fn select_global_runtime_action(
    frame_index: u64,
    candidates: &[DecisionCandidate],
) -> Result<PolicyDecision, PluginError> {
    with_global_plugin(|plugin| plugin.select_runtime_action(frame_index, candidates))
}

pub fn latest_global_runtime_decision() -> Result<Option<PolicyDecision>, PluginError> {
    with_global_plugin(|plugin| Ok(plugin.last_runtime_decision().cloned()))
}

pub fn global_runtime_action_suggestion(
    frame_index: u64,
) -> Result<RuntimeActionSuggestion, PluginError> {
    with_global_plugin(|plugin| plugin.runtime_action_suggestion(frame_index))
}

pub fn global_current_runtime_action_command(
    frame_index: u64,
) -> Result<Option<RuntimeActionCommand>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_action_command(frame_index))
}

pub fn global_current_runtime_control_intent(
    frame_index: u64,
) -> Result<Option<RuntimeControlIntent>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_control_intent(frame_index))
}

pub fn global_current_runtime_control_dispatch(
    frame_index: u64,
) -> Result<Option<RuntimeControlDispatch>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_control_dispatch(frame_index))
}

pub fn global_current_runtime_input_recipe(
    frame_index: u64,
) -> Result<Option<RuntimeInputRecipe>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_input_recipe(frame_index))
}

pub fn global_current_runtime_resolved_input_plan(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<Option<RuntimeResolvedInputPlan>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_resolved_input_plan(frame_index, facing))
}

pub fn global_current_runtime_frame_input_override(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<Option<RuntimeFrameInputOverride>, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_frame_input_override(frame_index, facing))
}

pub fn global_current_runtime_applied_input_sample(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<Option<RuntimeAppliedInputSample>, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_applied_input_sample(frame_index, facing, base_input)
    })
}

pub fn global_current_runtime_applied_control_state(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<Option<RuntimeAppliedControlState>, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_applied_control_state(frame_index, facing, base_input)
    })
}

pub fn global_current_runtime_hook_input_decision(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputDecision, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_hook_input_decision(frame_index, facing, base_input)
    })
}

pub fn global_current_runtime_hook_input_override_packet(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputOverridePacket, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_hook_input_override_packet(frame_index, facing, base_input)
    })
}

pub fn global_current_runtime_hook_input_field_patch(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputFieldPatch, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_hook_input_field_patch(frame_index, facing, base_input)
    })
}

pub fn global_current_runtime_hook_frame_output(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookFrameOutput, PluginError> {
    with_global_plugin(|plugin| {
        plugin.current_runtime_hook_frame_output(frame_index, facing, base_input)
    })
}

pub fn global_apply_current_runtime_hook_frame_output<T>(
    frame_index: u64,
    facing: FacingDirection,
    target: &mut T,
) -> Result<RuntimeAppliedHookFrameOutput, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    with_global_plugin(|plugin| {
        plugin.apply_current_runtime_hook_frame_output(frame_index, facing, target)
    })
}

pub fn global_current_runtime_hook_application_state<T>(
    frame_index: u64,
    facing: FacingDirection,
    target: &mut T,
) -> Result<RuntimeHookApplicationState, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    with_global_plugin(|plugin| {
        plugin.current_runtime_hook_application_state(frame_index, facing, target)
    })
}

pub fn global_current_runtime_control_state(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<RuntimeControlState, PluginError> {
    with_global_plugin(|plugin| plugin.current_runtime_control_state(frame_index, facing))
}

pub fn global_claim_runtime_action_command(
    frame_index: u64,
) -> Result<Option<RuntimeActionCommand>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_action_command(frame_index))
}

pub fn global_claim_runtime_control_intent(
    frame_index: u64,
) -> Result<Option<RuntimeControlIntent>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_control_intent(frame_index))
}

pub fn global_claim_runtime_control_dispatch(
    frame_index: u64,
) -> Result<Option<RuntimeControlDispatch>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_control_dispatch(frame_index))
}

pub fn global_claim_runtime_input_recipe(
    frame_index: u64,
) -> Result<Option<RuntimeInputRecipe>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_input_recipe(frame_index))
}

pub fn global_claim_runtime_resolved_input_plan(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<Option<RuntimeResolvedInputPlan>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_resolved_input_plan(frame_index, facing))
}

pub fn global_claim_runtime_frame_input_override(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<Option<RuntimeFrameInputOverride>, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_frame_input_override(frame_index, facing))
}

pub fn global_claim_runtime_applied_input_sample(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<Option<RuntimeAppliedInputSample>, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_applied_input_sample(frame_index, facing, base_input)
    })
}

pub fn global_claim_runtime_applied_control_state(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<Option<RuntimeAppliedControlState>, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_applied_control_state(frame_index, facing, base_input)
    })
}

pub fn global_claim_runtime_hook_input_decision(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputDecision, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_hook_input_decision(frame_index, facing, base_input)
    })
}

pub fn global_claim_runtime_hook_input_override_packet(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputOverridePacket, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_hook_input_override_packet(frame_index, facing, base_input)
    })
}

pub fn global_claim_runtime_hook_input_field_patch(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookInputFieldPatch, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_hook_input_field_patch(frame_index, facing, base_input)
    })
}

pub fn global_claim_runtime_hook_frame_output(
    frame_index: u64,
    facing: FacingDirection,
    base_input: adaptive_core::telemetry::InputSample,
) -> Result<RuntimeHookFrameOutput, PluginError> {
    with_global_plugin(|plugin| {
        plugin.claim_runtime_hook_frame_output(frame_index, facing, base_input)
    })
}

pub fn global_apply_claim_runtime_hook_frame_output<T>(
    frame_index: u64,
    facing: FacingDirection,
    target: &mut T,
) -> Result<RuntimeAppliedHookFrameOutput, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    with_global_plugin(|plugin| {
        plugin.apply_claim_runtime_hook_frame_output(frame_index, facing, target)
    })
}

pub fn global_claim_runtime_hook_application_state<T>(
    frame_index: u64,
    facing: FacingDirection,
    target: &mut T,
) -> Result<RuntimeHookApplicationState, PluginError>
where
    T: RuntimeHookInputBuffer,
{
    with_global_plugin(|plugin| {
        plugin.claim_runtime_hook_application_state(frame_index, facing, target)
    })
}

pub fn global_claim_runtime_control_state(
    frame_index: u64,
    facing: FacingDirection,
) -> Result<RuntimeControlState, PluginError> {
    with_global_plugin(|plugin| plugin.claim_runtime_control_state(frame_index, facing))
}

pub fn end_global_match() -> Result<MatchRuntimeSummary, PluginError> {
    with_global_plugin(|plugin| plugin.end_match())
}

#[cfg(target_arch = "aarch64")]
const INIT_SENTINEL_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/init_sentinel.txt";

#[cfg(target_arch = "aarch64")]
#[skyline::main(name = "ssbu_adaptive_ai")]
pub fn skyline_main() {
    // Record start time FIRST — the deferred installer thread uses this
    // to determine which NRO instance we are (first vs second).
    let now = OffsetDateTime::now_utc().unix_timestamp();
    SKYLINE_MAIN_START_TIME.store(now, Ordering::Relaxed);

    // Guard: the Yuzu emulator can invoke skyline_main twice (loading the NRO
    // into two separate instances with duplicated statics). In-memory AtomicBool
    // guards don't work across instances, so we use a filesystem-based sentinel.
    // If the sentinel file was written within the last 15 seconds, this is a
    // duplicate invocation — bail out to prevent double hook installation.
    //
    // NOTE: Build #19-20 proved that file sentinels are NOT reliably visible
    // across NRO instances in Yuzu's virtual filesystem. The real coordination
    // happens in the deferred installer thread via timing-based NRO election.
    // This guard is kept as a best-effort backup.
    {
        use std::fs::{self, OpenOptions};
        use std::io::Write;
        match fs::read_to_string(INIT_SENTINEL_PATH) {
            Ok(content) => {
                match content.trim().parse::<i64>() {
                    Ok(prev_ts) => {
                        let delta = (now - prev_ts).unsigned_abs();
                        if delta < 15 {
                            append_skyline_startup_trace(
                                "duplicate_guard",
                                format!("duplicate skyline_main detected (sentinel delta={delta}s); skipping all init"),
                            );
                            skyline::println!(
                                "[ssbu_adaptive_ai] duplicate skyline_main detected (sentinel delta={delta}s); skipping",
                            );
                            return;
                        } else {
                            append_skyline_startup_trace(
                                "init_sentinel_check",
                                format!("sentinel exists but stale (delta={delta}s); proceeding"),
                            );
                        }
                    }
                    Err(e) => {
                        append_skyline_startup_trace(
                            "init_sentinel_check",
                            format!("sentinel read but parse failed: content={content:?} err={e}"),
                        );
                    }
                }
            }
            Err(e) => {
                append_skyline_startup_trace(
                    "init_sentinel_check",
                    format!("sentinel read failed: {e}"),
                );
            }
        }
        // Ensure runtime directory exists, then write sentinel with sync_all
        let sentinel_path = std::path::Path::new(INIT_SENTINEL_PATH);
        if let Some(parent) = sentinel_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new().create(true).write(true).truncate(true).open(INIT_SENTINEL_PATH) {
            let _ = file.write_all(format!("{now}").as_bytes());
            let _ = file.sync_all();
        }
    }

    install_panic_hook();
    // Clear the hook-installed sentinel at the start of a fresh session
    // so the deferred installer thread can proceed in this instance.
    let _ = std::fs::remove_file(HOOK_INSTALLED_SENTINEL_PATH);
    if let Some(stale) = crate::skyline_stub::check_stale_breadcrumb() {
        append_skyline_startup_trace("stale_breadcrumb", &stale);
        skyline::println!("[ssbu_adaptive_ai] WARNING: stale crash breadcrumb from previous run: {stale}");
    }
    crate::skyline_stub::clear_crash_breadcrumb_file();
    crate::skyline_stub::clear_live_aux_hook_trace_once();
    crate::skyline_stub::clear_live_hook_summary_once();
    clear_requested_hook_engine_callbacks(HookKind::SelectAction);
    clear_requested_hook_engine_callbacks(HookKind::UpdateAction);
    append_skyline_startup_trace("enter", "skyline_main invoked");
    append_skyline_startup_trace("select_action_bringup_mode", if LIVE_SELECT_ACTION_BRINGUP_ENABLED {
        "enabled on aarch64 fallback path"
    } else {
        "disabled"
    });
    append_skyline_startup_trace("update_action_bringup_mode", if LIVE_UPDATE_ACTION_BRINGUP_ENABLED {
        "enabled"
    } else {
        "disabled on aarch64 fallback path"
    });
    if LIVE_SELECT_ACTION_BRINGUP_ENABLED || LIVE_UPDATE_ACTION_BRINGUP_ENABLED {
        register_common_nro_load_hook();
    }
    if LIVE_SELECT_ACTION_BRINGUP_ENABLED {
        spawn_deferred_hook_installer_thread(HookKind::SelectAction, "deferred_select_action_installer");
    }
    if LIVE_UPDATE_ACTION_BRINGUP_ENABLED {
        spawn_deferred_hook_installer_thread(HookKind::UpdateAction, "deferred_update_action_installer");
    } else {
        skyline::println!(
            "[ssbu_adaptive_ai] update_action live hook disabled on aarch64 fallback path"
        );
    }

    match initialize_global_runtime(DEFAULT_CONFIG_PATH) {
        Ok(report) => {
            append_skyline_startup_trace(
                "initialize_global_runtime",
                format!("ok; attempted={} installed={}", report.attempted, report.installed),
            );
            let pending_details = report
                .entries
                .iter()
                .filter(|entry| !entry.installed())
                .map(|entry| {
                    format!(
                        "{} -> {} ({:?}, {:?})",
                        entry.binding_symbol_name(),
                        entry.stub_export_name(),
                        entry.stub_payload_kind(),
                        entry.execution_route()
                    )
                })
                .collect::<Vec<_>>();
            skyline::println!(
                "[ssbu_adaptive_ai] hook scaffold initialized; pending hooks: {}",
                pending_details.join(", ")
            );

            if LIVE_SELECT_ACTION_BRINGUP_ENABLED {
                match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(&[
                    HookEngineCallbackRegistration {
                        kind: HookKind::SelectAction,
                        symbol_name: requested_hook_binding_plan(HookKind::SelectAction)
                            .binding_symbol_name,
                        callbacks: RequestedHookEngineCallbacks::Frame(
                            live_select_action_raw_engine_callbacks(),
                        ),
                    },
                ]) {
                    Ok(bringup) => {
                        if let Some(entry) = bringup
                            .batch
                            .final_report
                            .entries
                            .iter()
                            .find(|entry| entry.kind() == HookKind::SelectAction)
                        {
                            append_skyline_startup_trace(
                                "select_action_bringup",
                                format!("{:?}; {}", entry.status, entry.detail),
                            );
                            skyline::println!(
                                "[ssbu_adaptive_ai] select_action live hook status: {:?} ({})",
                                entry.status,
                                entry.detail
                            );
                        }
                    }
                    Err(error) => {
                        append_skyline_startup_trace(
                            "select_action_bringup",
                            format!("error; {error}"),
                        );
                        skyline::println!(
                            "[ssbu_adaptive_ai] select_action live hook bring-up failed: {error}"
                        );
                    }
                }
            } else {
                append_skyline_startup_trace(
                    "select_action_bringup",
                    "skipped; disabled on aarch64 fallback path",
                );
            }
            if LIVE_UPDATE_ACTION_BRINGUP_ENABLED {
                match register_global_requested_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks(&[
                    HookEngineCallbackRegistration {
                        kind: HookKind::UpdateAction,
                        symbol_name: requested_hook_binding_plan(HookKind::UpdateAction)
                            .binding_symbol_name,
                        callbacks: RequestedHookEngineCallbacks::Frame(
                            live_update_action_raw_engine_callbacks(),
                        ),
                    },
                ]) {
                    Ok(bringup) => {
                        if let Some(entry) = bringup
                            .batch
                            .final_report
                            .entries
                            .iter()
                            .find(|entry| entry.kind() == HookKind::UpdateAction)
                        {
                            append_skyline_startup_trace(
                                "update_action_bringup",
                                format!("{:?}; {}", entry.status, entry.detail),
                            );
                            skyline::println!(
                                "[ssbu_adaptive_ai] update_action live hook status: {:?} ({})",
                                entry.status,
                                entry.detail
                            );
                        }
                    }
                    Err(error) => {
                        append_skyline_startup_trace(
                            "update_action_bringup",
                            format!("error; {error}"),
                        );
                        skyline::println!(
                            "[ssbu_adaptive_ai] update_action live hook bring-up failed: {error}"
                        );
                    }
                }
            } else {
                append_skyline_startup_trace(
                    "update_action_bringup",
                    "skipped; disabled on aarch64 fallback path",
                );
            }

            // Startup self-diagnostics: log binary info, loaded config, safety net status
            append_skyline_startup_trace("binary_info", format!(
                "build=diagnostic_safety_nets pkg_version={} target_arch={}",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::ARCH,
            ));
            match with_global_plugin(|plugin| Ok(plugin.config().clone())) {
                Ok(config) => {
                    append_skyline_startup_trace("config_loaded", format!(
                        "data_root={} auto_capture={} write_telemetry={} write_obs_traces={} persona={:?} candidate_mode={:?}",
                        config.data_root.display(),
                        config.auto_capture_enabled,
                        config.write_frame_telemetry,
                        config.write_observation_traces,
                        config.active_persona,
                        config.runtime_candidate_source_mode,
                    ));
                    append_skyline_startup_trace("diagnostic_config", format!(
                        "skip_start_match={} skip_capture={} skip_runtime_flow={} skip_decision_sel={} skip_apply_target={} match_obs_mode={:?} update_action_mode={:?}",
                        config.diagnostic.skip_start_match,
                        config.diagnostic.skip_capture_frame,
                        config.diagnostic.skip_post_capture_runtime_flow,
                        config.diagnostic.skip_runtime_decision_selection,
                        config.diagnostic.skip_apply_to_target,
                        config.diagnostic.match_observation_mode,
                        config.diagnostic.update_action_mode,
                    ));
                }
                Err(e) => {
                    append_skyline_startup_trace("config_loaded", format!("failed to read: {e}"));
                }
            }
            append_skyline_startup_trace("safety_nets", concat!(
                "panic_hook=installed catch_unwind=enabled ",
                "never_block_lock=enabled hook_summary_flush=enabled ",
                "sync_all=enabled breadcrumbs=enabled",
            ));
            append_skyline_startup_trace("ready", "skyline_main completed successfully");
        }
        Err(error) => {
            append_skyline_startup_trace("initialize_global_runtime", format!("error; {error}"));
            skyline::println!("[ssbu_adaptive_ai] initialization failed: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use adaptive_core::{
        policy::DecisionCandidate,
        realism::CueComplexity,
        state_signals::{
            JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion,
        },
        telemetry::{CombatantId, FacingDirection, Situation, StageRegion},
    };
    use time::macros::datetime;

    use super::*;
    use crate::RawFighterState;
    use crate::hook_bridge::GLOBAL_HOOK_BRIDGE_TEST_MUTEX;

    fn clear_test_hook_engine_callbacks() {
        clear_requested_hook_engine_callbacks(HookKind::SelectAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateAction);
        clear_requested_hook_engine_callbacks(HookKind::UpdateInterrupt);
    }

    fn dummy_observed_at(_context: *const core::ffi::c_void) -> OffsetDateTime {
        datetime!(2026-03-09 00:00 UTC)
    }

    fn dummy_phase(_context: *const core::ffi::c_void) -> crate::coordinator::MatchPhase {
        crate::coordinator::MatchPhase::InGame
    }

    fn dummy_stage(_context: *const core::ffi::c_void) -> Option<String> {
        Some("battlefield".to_string())
    }

    fn dummy_ai_character(_context: *const core::ffi::c_void) -> Option<String> {
        Some("Captain Falcon".to_string())
    }

    fn dummy_identity(_context: *const core::ffi::c_void) -> adaptive_core::identity::OpponentIdentity {
        adaptive_core::identity::OpponentIdentity {
            slot: adaptive_core::identity::PlayerSlot::P2,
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

    fn dummy_snapshot_input(_context: *const core::ffi::c_void) -> adaptive_core::telemetry::InputSample {
        adaptive_core::telemetry::InputSample {
            left_stick: adaptive_core::telemetry::StickPosition { x: 0.0, y: 0.0 },
            c_stick: None,
            held_buttons: Vec::new(),
            pressed_buttons: Vec::new(),
        }
    }

    fn dummy_set_left_stick(
        _context: *mut core::ffi::c_void,
        _stick: adaptive_core::telemetry::StickPosition,
    ) {
    }

    fn dummy_set_c_stick(
        _context: *mut core::ffi::c_void,
        _stick: Option<adaptive_core::telemetry::StickPosition>,
    ) {
    }

    fn dummy_set_held_buttons(
        _context: *mut core::ffi::c_void,
        _buttons: &[adaptive_core::telemetry::DigitalButton],
    ) {
    }

    fn dummy_set_pressed_buttons(
        _context: *mut core::ffi::c_void,
        _buttons: &[adaptive_core::telemetry::DigitalButton],
    ) {
    }

    fn dummy_emit_frame_event(
        _context: *mut core::ffi::c_void,
        _event: crate::coordinator::CoordinatorEvent,
    ) {
    }

    fn dummy_frame_callbacks() -> RequestedHookEngineCallbacks {
        RequestedHookEngineCallbacks::Frame(crate::skyline_stub::SkylineRawFrameHookEngineCallbacks {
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
        })
    }

    fn dummy_event_tick(_context: *const core::ffi::c_void) -> RawEventTick {
        RawEventTick {
            frame_index: 0,
            observed_at: datetime!(2026-03-09 00:00 UTC),
            subject: CombatantId::AdaptiveAi,
            event: crate::RawSemanticEvent::HabitObservation {
                habit: adaptive_core::habits::HabitKind::NeutralJumpRate,
                occurred: true,
            },
        }
    }

    fn dummy_emit_semantic_event(
        _context: *mut core::ffi::c_void,
        _event: crate::coordinator::CoordinatorEvent,
    ) {
    }

    fn dummy_semantic_callbacks() -> RequestedHookEngineCallbacks {
        RequestedHookEngineCallbacks::Semantic(
            crate::skyline_stub::SkylineRawSemanticHookEngineCallbacks {
                phase: dummy_phase,
                stage: dummy_stage,
                ai_character: dummy_ai_character,
                opponent_identity: dummy_identity,
                event_tick: dummy_event_tick,
                emit_event: dummy_emit_semantic_event,
            },
        )
    }

    struct DummyTypedFrameEngineContext;

    impl crate::skyline_stub::SkylineFrameHookEngineContext for DummyTypedFrameEngineContext {
        fn observed_at(&self) -> OffsetDateTime {
            datetime!(2026-03-09 00:00 UTC)
        }

        fn phase(&self) -> crate::coordinator::MatchPhase {
            crate::coordinator::MatchPhase::InGame
        }

        fn stage(&self) -> Option<String> {
            Some("battlefield".to_string())
        }

        fn ai_character(&self) -> Option<String> {
            Some("Captain Falcon".to_string())
        }

        fn opponent_identity(&self) -> adaptive_core::identity::OpponentIdentity {
            adaptive_core::identity::OpponentIdentity {
                slot: adaptive_core::identity::PlayerSlot::P2,
                tag: Some("Training Dummy".to_string()),
                character: Some("Mario".to_string()),
            }
        }

        fn frame_tick(&self) -> RawFrameTick {
            RawFrameTick {
                frame_index: 0,
                match_time_ms: 0,
                fighters: Vec::new(),
                ai_decision: None,
            }
        }

        fn snapshot_input(&self) -> adaptive_core::telemetry::InputSample {
            adaptive_core::telemetry::InputSample {
                left_stick: adaptive_core::telemetry::StickPosition { x: 0.0, y: 0.0 },
                c_stick: None,
                held_buttons: Vec::new(),
                pressed_buttons: Vec::new(),
            }
        }

        fn set_left_stick(&mut self, _stick: adaptive_core::telemetry::StickPosition) {}

        fn set_c_stick(&mut self, _stick: Option<adaptive_core::telemetry::StickPosition>) {}

        fn set_held_buttons(&mut self, _buttons: &[adaptive_core::telemetry::DigitalButton]) {}

        fn set_pressed_buttons(&mut self, _buttons: &[adaptive_core::telemetry::DigitalButton]) {}

        fn emit_event(&mut self, _event: crate::coordinator::CoordinatorEvent) {}
    }

    struct DummyTypedSemanticEngineContext;

    impl crate::skyline_stub::SkylineSemanticHookEngineContext for DummyTypedSemanticEngineContext {
        fn phase(&self) -> crate::coordinator::MatchPhase {
            crate::coordinator::MatchPhase::InGame
        }

        fn stage(&self) -> Option<String> {
            Some("battlefield".to_string())
        }

        fn ai_character(&self) -> Option<String> {
            Some("Captain Falcon".to_string())
        }

        fn opponent_identity(&self) -> adaptive_core::identity::OpponentIdentity {
            adaptive_core::identity::OpponentIdentity {
                slot: adaptive_core::identity::PlayerSlot::P2,
                tag: Some("Training Dummy".to_string()),
                character: Some("Mario".to_string()),
            }
        }

        fn event_tick(&self) -> RawEventTick {
            RawEventTick {
                frame_index: 0,
                observed_at: datetime!(2026-03-09 00:00 UTC),
                subject: CombatantId::AdaptiveAi,
                event: crate::RawSemanticEvent::HabitObservation {
                    habit: adaptive_core::habits::HabitKind::NeutralJumpRate,
                    occurred: true,
                },
            }
        }

        fn emit_event(&mut self, _event: crate::coordinator::CoordinatorEvent) {}
    }

    #[test]
    fn plugin_controller_runs_match_lifecycle() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        let report = plugin.install_hooks();
        assert_eq!(report.attempted, 4);
        assert_eq!(report.installed, 0);
        assert_eq!(report.entries.len(), 4);
        assert_eq!(report.live_install_ready_symbols(), vec!["main"]);
        assert_eq!(
            report.blocked_by_missing_engine_callbacks(),
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(
            report.entries[0].execution_route(),
            HookExecutionRoute::FrameObserve
        );
        assert_eq!(
            report.entries[1].execution_route(),
            HookExecutionRoute::FrameApplyRuntimeControl
        );
        assert_eq!(
            report.entries[1].stub_entrypoint(),
            HookStubEntrypoint::UpdateActionWithTarget
        );
        assert_eq!(
            report.entries[1].stub_export_name(),
            "run_update_action_hook_stub_with_target"
        );
        assert_eq!(
            report.entries[1].replacement_stub_export_name(),
            Some("skyline_update_action_replacement_stub")
        );
        assert_eq!(
            report.entries[1].stub_payload_kind(),
            HookStubPayloadKind::FrameWithTarget
        );
        assert_eq!(
            report.entries[1].original_storage_symbol_name(),
            Some("ORIGINAL_UPDATE_ACTION_HOOK")
        );
        assert_eq!(
            report.entries[1].binding_mode(),
            HookBindingMode::SkylineSymbolToStub
        );
        assert_eq!(report.entries[1].binding_symbol_name(), "update_action");
        assert_eq!(
            report.entries[1].registrar_action(),
            HookRegistrarAction::InstallSkylineSymbolHook {
                symbol_name: "update_action",
                stub_export_name: "run_update_action_hook_stub_with_target",
                payload_kind: HookStubPayloadKind::FrameWithTarget,
                execution_route: HookExecutionRoute::FrameApplyRuntimeControl,
            }
        );
        assert!(report.entries.iter().all(|entry| !entry.installed()));
        assert!(report.entries.iter().all(|entry| matches!(
            entry.status,
            HookInstallStatus::UnsupportedPlatform
        )));
        assert!(!plugin.has_active_session());

        plugin.start_match(metadata).expect("start match");
        assert!(plugin.has_active_session());

        let first_updates = plugin
            .capture_frame(
                RawFrameTick {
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
            .expect("first frame");
        let updates = plugin
            .capture_frame(
                RawFrameTick {
                    frame_index: 2,
                    match_time_ms: 32,
                    fighters: vec![
                        fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                        fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                    ],
                    ai_decision: None,
                },
                datetime!(2026-03-06 00:00:00.032 UTC),
            )
            .expect("second frame");

        assert_eq!(first_updates, 0);
        assert_eq!(updates, 1);

        let summary = plugin.end_match().expect("end match");
        let profile = fs::read_to_string(summary.profile_path).expect("profile");

        assert!(profile.contains("neutral_jump_rate"));
        assert!(!plugin.has_active_session());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn plugin_register_hook_engine_callbacks_refreshes_install_report() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let initial = plugin.install_hooks();
        assert_eq!(initial.live_install_ready_symbols(), vec!["main"]);
        assert_eq!(
            initial.blocked_by_missing_engine_callbacks(),
            vec!["select_action", "update_action", "update_interrupt"]
        );

        let refreshed = plugin
            .register_hook_engine_callbacks_and_refresh(HookKind::SelectAction, dummy_frame_callbacks())
            .expect("register and refresh");

        assert_eq!(
            refreshed.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );
        assert_eq!(
            refreshed.blocked_by_missing_engine_callbacks(),
            vec!["update_action", "update_interrupt"]
        );

        let cleared = plugin.clear_hook_engine_callbacks_and_refresh(HookKind::SelectAction);
        assert_eq!(cleared.live_install_ready_symbols(), vec!["main"]);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn plugin_register_typed_engine_context_refreshes_install_report() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let refreshed = plugin
            .register_select_action_typed_engine_context_and_refresh::<DummyTypedFrameEngineContext>();
        assert_eq!(
            refreshed.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );

        let refreshed = plugin
            .register_update_interrupt_typed_engine_context_and_refresh::<
                DummyTypedSemanticEngineContext,
            >();
        assert_eq!(
            refreshed.live_install_ready_symbols(),
            vec!["select_action", "update_interrupt", "main"]
        );

        let cleared = plugin.clear_hook_engine_callbacks_and_refresh(HookKind::SelectAction);
        assert_eq!(
            cleared.live_install_ready_symbols(),
            vec!["update_interrupt", "main"]
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn plugin_register_typed_engine_context_refreshes_install_state() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let refreshed = plugin
            .register_select_action_typed_engine_context_and_refresh_state::<
                DummyTypedFrameEngineContext,
            >();
        assert_eq!(refreshed.newly_live_install_ready, vec!["select_action", "main"]);
        assert_eq!(
            refreshed.newly_live_install_ready_symbols(),
            vec!["select_action", "main"]
        );
        assert_eq!(
            refreshed.current.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );

        let refreshed = plugin
            .register_update_interrupt_typed_engine_context_and_refresh_state::<
                DummyTypedSemanticEngineContext,
            >();
        assert_eq!(refreshed.newly_live_install_ready, vec!["update_interrupt"]);
        assert_eq!(refreshed.newly_live_install_ready_symbols(), vec!["update_interrupt"]);
        assert_eq!(
            refreshed.current.live_install_ready_symbols(),
            vec!["select_action", "update_interrupt", "main"]
        );

        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn hook_install_refresh_result_tracks_live_ready_transitions() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let initial = plugin.refresh_hook_install_state();
        assert_eq!(initial.previous.live_install_ready_symbols(), Vec::<&'static str>::new());
        assert_eq!(initial.current.live_install_ready_symbols(), vec!["main"]);
        assert_eq!(initial.newly_live_install_ready, vec!["main"]);

        let refreshed = plugin
            .register_hook_engine_callbacks_and_refresh_state(HookKind::SelectAction, dummy_frame_callbacks())
            .expect("register and refresh state");
        assert_eq!(refreshed.newly_live_install_ready, vec!["select_action"]);
        assert_eq!(refreshed.newly_live_install_ready_symbols(), vec!["select_action"]);
        assert_eq!(
            refreshed.callback_blocked_symbols(),
            vec!["update_action", "update_interrupt"]
        );
        assert_eq!(
            refreshed
                .transition_for("select_action")
                .map(|entry| (entry.previous_live_install_ready, entry.current_live_install_ready, entry.became_live_install_ready)),
            Some((false, true, true))
        );
        assert_eq!(
            refreshed.current.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );

        let cleared = plugin.clear_hook_engine_callbacks_and_refresh_state(HookKind::SelectAction);
        assert_eq!(cleared.no_longer_live_install_ready, vec!["select_action"]);
        assert_eq!(cleared.newly_live_install_ready_symbols(), Vec::<&'static str>::new());
        assert_eq!(
            cleared
                .transition_for("select_action")
                .map(|entry| (entry.previous_live_install_ready, entry.current_live_install_ready, entry.became_live_install_ready)),
            Some((true, false, false))
        );
        assert_eq!(cleared.current.live_install_ready_symbols(), vec!["main"]);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn single_hook_refresh_only_retries_the_requested_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let initial = plugin.install_hooks();
        assert_eq!(initial.live_install_ready_symbols(), vec!["main"]);

        let refreshed = plugin
            .register_hook_engine_callbacks_and_refresh_single_hook_state(
                HookKind::SelectAction,
                dummy_frame_callbacks(),
            )
            .expect("register and refresh single hook state");

        assert_eq!(refreshed.newly_live_install_ready_symbols(), vec!["select_action"]);
        assert_eq!(
            refreshed.current.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );
        assert_eq!(
            refreshed.callback_blocked_symbols(),
            vec!["update_action", "update_interrupt"]
        );
        assert_eq!(
            refreshed
                .transition_for("update_action")
                .map(|entry| (entry.previous_status, entry.current_status)),
            Some((
                Some(HookInstallStatus::UnsupportedPlatform),
                HookInstallStatus::UnsupportedPlatform,
            ))
        );

        let cleared =
            plugin.clear_hook_engine_callbacks_and_refresh_single_hook_state(HookKind::SelectAction);
        assert_eq!(cleared.no_longer_live_install_ready, vec!["select_action"]);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn single_hook_typed_context_refresh_only_retries_the_requested_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let refreshed = plugin
            .register_select_action_typed_engine_context_and_refresh_single_hook_state::<
                DummyTypedFrameEngineContext,
            >();

        assert_eq!(refreshed.newly_live_install_ready_symbols(), vec!["select_action"]);
        assert_eq!(
            refreshed.current.live_install_ready_symbols(),
            vec!["select_action", "main"]
        );
        assert_eq!(
            refreshed
                .transition_for("update_interrupt")
                .map(|entry| (entry.previous_status, entry.current_status)),
            Some((
                Some(HookInstallStatus::UnsupportedPlatform),
                HookInstallStatus::UnsupportedPlatform,
            ))
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn reconcile_result_returns_requested_hook_transition_and_entry() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let reconciled = plugin
            .register_hook_engine_callbacks_and_reconcile(HookKind::SelectAction, dummy_frame_callbacks())
            .expect("register and reconcile");

        assert_eq!(reconciled.kind, HookKind::SelectAction);
        assert_eq!(reconciled.symbol_name(), "select_action");
        assert!(reconciled.became_live_install_ready());
        assert!(!reconciled.became_installed());
        assert!(!reconciled.blocked_by_missing_engine_callbacks());
        assert_eq!(reconciled.entry.kind(), HookKind::SelectAction);
        assert_eq!(reconciled.transition().symbol_name, "select_action");
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn symbol_reconcile_returns_requested_hook_transition_and_entry() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let reconciled = plugin
            .register_hook_engine_callbacks_and_reconcile_for_symbol(
                "select_action",
                dummy_frame_callbacks(),
            )
            .expect("register and reconcile by symbol");

        assert_eq!(reconciled.kind, HookKind::SelectAction);
        assert_eq!(reconciled.symbol_name(), "select_action");
        assert_eq!(reconciled.entry.symbol_name(), "select_action");
        assert!(
            reconciled
                .refresh
                .current
                .entry_for("select_action")
                .is_some()
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn symbol_reconcile_rejects_unknown_symbol() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let error = plugin
            .reconcile_hook_install_state_for_symbol("missing_symbol")
            .expect_err("unknown symbol should fail");

        assert!(matches!(error, PluginError::UnknownHookSymbol(symbol) if symbol == "missing_symbol"));
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn hook_entry_owned_raw_invocation_dispatches_select_action() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let entry = report
            .entry_for("select_action")
            .expect("select action entry")
            .clone();

        let result = unsafe {
            plugin.invoke_hook_entry_with_owned_raw_context(
                &entry,
                core::ptr::null_mut(),
                dummy_frame_callbacks(),
            )
        }
        .expect("invoke hook entry with owned raw context");

        assert_eq!(result.kind(), HookKind::SelectAction);
        assert_eq!(result.hook_result().kind, HookKind::SelectAction);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn hook_symbol_owned_raw_invocation_dispatches_update_interrupt() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin = AdaptiveAiPlugin::new(temp.path());

        let result = unsafe {
            plugin.invoke_hook_for_symbol_with_owned_raw_context(
                "update_interrupt",
                core::ptr::null_mut(),
                dummy_semantic_callbacks(),
            )
        }
        .expect("invoke hook by symbol with owned raw context");

        assert_eq!(result.kind(), HookKind::UpdateInterrupt);
        assert_eq!(result.hook_result().kind, HookKind::UpdateInterrupt);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn hook_entry_typed_invocation_dispatches_select_action() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let entry = report
            .entry_for("select_action")
            .expect("select action entry")
            .clone();
        let mut context = DummyTypedFrameEngineContext;

        let result = plugin
            .invoke_select_action_hook_entry_with_typed_context(&entry, &mut context)
            .expect("invoke select-action entry with typed context");

        assert_eq!(result.kind, HookKind::SelectAction);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn hook_symbol_typed_invocation_dispatches_update_interrupt() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let plugin = AdaptiveAiPlugin::new(temp.path());
        let mut context = DummyTypedSemanticEngineContext;

        let result = plugin
            .invoke_update_interrupt_hook_for_symbol_with_typed_context(
                "update_interrupt",
                &mut context,
            )
            .expect("invoke update_interrupt symbol with typed context");

        assert_eq!(result.kind, HookKind::UpdateInterrupt);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn batch_reconcile_retries_all_live_ready_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let _ = plugin
            .register_hook_engine_callbacks_and_refresh_single_hook_state(
                HookKind::SelectAction,
                dummy_frame_callbacks(),
            )
            .expect("register select");
        let _ = plugin
            .register_update_interrupt_typed_engine_context_and_refresh_single_hook_state::<
                DummyTypedSemanticEngineContext,
            >();

        let batch = plugin.reconcile_live_install_ready_hooks();
        assert_eq!(
            batch.reconciled_symbols(),
            vec!["select_action", "update_interrupt", "main"]
        );
        assert_eq!(batch.newly_installed_symbols(), Vec::<&'static str>::new());
        assert_eq!(
            batch.final_report.live_install_ready_symbols(),
            vec!["select_action", "update_interrupt", "main"]
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn batch_reconcile_by_symbols_only_retries_requested_hooks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let entries = report.entries_for_symbols(["select_action", "update_interrupt"]);
        let batch = plugin
            .reconcile_hook_install_entries(entries)
            .expect("reconcile selected entries");

        assert_eq!(batch.reconciled_symbols(), vec!["select_action", "update_interrupt"]);
        assert!(batch.reconcile_for("select_action").is_some());
        assert!(batch.reconcile_for("update_interrupt").is_some());
        assert!(batch.reconcile_for("update_action").is_none());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn batch_registration_reconciles_requested_hook_registrations() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let select_entry = report.entry_for("select_action").expect("select action entry").clone();
        let update_interrupt_entry = report
            .entry_for("update_interrupt")
            .expect("update interrupt entry")
            .clone();

        let batch = plugin
            .register_hook_engine_callback_registrations_and_reconcile([
                HookEngineCallbackRegistration::for_entry(&select_entry, dummy_frame_callbacks()),
                HookEngineCallbackRegistration::for_entry(
                    &update_interrupt_entry,
                    dummy_semantic_callbacks(),
                ),
            ])
            .expect("batch register and reconcile");

        assert_eq!(
            batch.reconciled_symbols(),
            vec!["select_action", "update_interrupt"]
        );
        assert_eq!(
            batch.newly_live_install_ready_symbols(),
            vec!["select_action", "update_interrupt"]
        );
        assert!(batch
            .final_report
            .entry_for("select_action")
            .expect("select action final entry")
            .engine_callbacks_registered());
        assert!(batch
            .final_report
            .entry_for("update_interrupt")
            .expect("update interrupt final entry")
            .engine_callbacks_registered());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn batch_registration_for_entries_only_reconciles_requested_entries() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let select_entry = report.entry_for("select_action").expect("select action entry").clone();
        let update_interrupt_entry = report
            .entry_for("update_interrupt")
            .expect("update interrupt entry")
            .clone();

        let batch = plugin
            .register_hook_engine_callback_registrations_for_entries_and_reconcile(
                [
                    HookEngineCallbackRegistration::for_entry(
                        &select_entry,
                        dummy_frame_callbacks(),
                    ),
                    HookEngineCallbackRegistration::for_entry(
                        &update_interrupt_entry,
                        dummy_semantic_callbacks(),
                    ),
                ],
                [select_entry.clone()],
            )
            .expect("batch register for selected entries and reconcile");

        assert_eq!(batch.reconciled_symbols(), vec!["select_action"]);
        assert!(batch
            .final_report
            .entry_for("select_action")
            .expect("select action final entry")
            .engine_callbacks_registered());
        assert!(batch
            .final_report
            .entry_for("update_interrupt")
            .expect("update interrupt final entry")
            .engine_callbacks_registered());
        assert!(batch.reconcile_for("update_interrupt").is_none());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn entry_reconcile_registers_and_retries_requested_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let entry = report.entry_for("select_action").expect("select action entry").clone();
        let reconciled = plugin
            .register_hook_engine_callbacks_for_entry_and_reconcile(
                &entry,
                dummy_frame_callbacks(),
            )
            .expect("register entry callbacks and reconcile");

        assert_eq!(reconciled.symbol_name(), "select_action");
        assert!(reconciled.refresh.current.entry_for("select_action").is_some());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn entry_reconcile_clear_uses_requested_hook() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        let entry = report.entry_for("select_action").expect("select action entry").clone();
        let _ = plugin
            .register_hook_engine_callbacks_for_entry_and_reconcile(
                &entry,
                dummy_frame_callbacks(),
            )
            .expect("register entry callbacks and reconcile");

        let cleared = plugin
            .clear_hook_engine_callbacks_for_entry_and_reconcile(&entry)
            .expect("clear entry callbacks and reconcile");

        assert_eq!(cleared.symbol_name(), "select_action");
        assert!(
            cleared
                .refresh
                .no_longer_live_install_ready
                .contains(&"select_action")
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn batch_reconcile_by_symbols_rejects_unknown_symbol() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let error = plugin
            .reconcile_hook_install_states_for_symbols(["select_action", "missing_symbol"])
            .expect_err("unknown symbol should fail");

        assert!(matches!(error, PluginError::UnknownHookSymbol(symbol) if symbol == "missing_symbol"));
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn callback_blocked_entry_batch_registration_only_reconciles_blocked_entries() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let report = plugin.install_hooks();
        assert_eq!(
            report.callback_blocked_entry_symbols(),
            vec!["select_action", "update_action", "update_interrupt"]
        );

        let batch = plugin
            .register_hook_engine_callback_registrations_for_callback_blocked_entries_and_reconcile([
                HookEngineCallbackRegistration::for_kind(
                    HookKind::SelectAction,
                    dummy_frame_callbacks(),
                ),
                HookEngineCallbackRegistration::for_kind(
                    HookKind::UpdateInterrupt,
                    dummy_semantic_callbacks(),
                ),
            ])
            .expect("register blocked entries and reconcile");

        assert_eq!(
            batch.reconciled_symbols(),
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert!(batch
            .final_report
            .entry_for("select_action")
            .expect("select final entry")
            .engine_callbacks_registered());
        assert!(batch
            .final_report
            .entry_for("update_interrupt")
            .expect("update interrupt final entry")
            .engine_callbacks_registered());
        assert!(!batch
            .final_report
            .entry_for("update_action")
            .expect("update action final entry")
            .engine_callbacks_registered());
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn callback_blocked_entry_bringup_reports_registered_and_reconciled_symbols() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let bringup = plugin
            .register_hook_engine_callback_registrations_and_bringup_callback_blocked_hooks([
                HookEngineCallbackRegistration::for_kind(
                    HookKind::SelectAction,
                    dummy_frame_callbacks(),
                ),
                HookEngineCallbackRegistration::for_kind(
                    HookKind::UpdateInterrupt,
                    dummy_semantic_callbacks(),
                ),
            ])
            .expect("batch bringup blocked hooks");

        assert_eq!(
            bringup.callback_blocked_before,
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(
            bringup.registered_symbols,
            vec!["select_action", "update_interrupt"]
        );
        assert_eq!(
            bringup.reconciled_symbols(),
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(
            bringup.newly_live_install_ready_symbols(),
            vec!["select_action", "update_interrupt"]
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn select_action_typed_bringup_reports_registered_and_reconciled_symbols() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let bringup = plugin
            .register_select_action_typed_engine_context_and_bringup_callback_blocked_hooks::<
                DummyTypedFrameEngineContext,
            >()
            .expect("typed select-action bringup");

        assert_eq!(
            bringup.callback_blocked_before,
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(bringup.registered_symbols, vec!["select_action"]);
        assert_eq!(
            bringup.reconciled_symbols(),
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(bringup.newly_live_install_ready_symbols(), vec!["select_action"]);
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn update_interrupt_typed_bringup_reports_registered_and_reconciled_symbols() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        clear_test_hook_engine_callbacks();
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());

        let _ = plugin.install_hooks();
        let bringup = plugin
            .register_update_interrupt_typed_engine_context_and_bringup_callback_blocked_hooks::<
                DummyTypedSemanticEngineContext,
            >()
            .expect("typed update-interrupt bringup");

        assert_eq!(bringup.registered_symbols, vec!["update_interrupt"]);
        assert_eq!(
            bringup.reconciled_symbols(),
            vec!["select_action", "update_action", "update_interrupt"]
        );
        assert_eq!(
            bringup.newly_live_install_ready_symbols(),
            vec!["update_interrupt"]
        );
        clear_test_hook_engine_callbacks();
    }

    #[test]
    fn plugin_tracks_last_runtime_decision_after_manifest_guided_selection() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        plugin.config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(plugin.config.state_signals_root());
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

        plugin
            .start_match(MatchMetadata {
                session_id: "session-1".to_string(),
                match_id: "match-001".to_string(),
                started_at: datetime!(2026-03-06 00:00 UTC),
                stage: Some("battlefield".to_string()),
                ai_character: Some("Captain Falcon".to_string()),
                opponent_character: Some("Mario".to_string()),
                opponent_key: "player1_default".to_string(),
            })
            .expect("start match");

        let decision = plugin
            .select_runtime_action(120, &[])
            .expect("select runtime action");

        assert_eq!(decision.chosen_action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(
            plugin
                .last_runtime_decision()
                .and_then(|decision| decision.chosen_action_id.as_deref()),
            Some("frame_trap_jab")
        );
    }

    #[test]
    fn plugin_rejects_duplicate_match_start() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        let metadata = MatchMetadata::new("match-001", "player1_default");

        plugin.start_match(metadata.clone()).expect("start");

        let error = plugin
            .start_match(metadata)
            .expect_err("duplicate session should fail");

        assert!(matches!(error, PluginError::SessionAlreadyActive));
    }

    #[test]
    fn global_plugin_flow_can_be_reconfigured_for_host_tests() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config_path = temp.path().join("config").join("plugin.json");

        set_global_data_root(temp.path()).expect("set data root");
        load_global_plugin_config(&config_path).expect("load config");
        install_global_plugin().expect("install");
        start_global_match(MatchMetadata {
            session_id: "session-global".to_string(),
            match_id: "match-global".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: None,
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        })
        .expect("start global match");

        let first_updates = capture_global_frame(
            RawFrameTick {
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
        .expect("frame one");
        let updates = capture_global_frame(
            RawFrameTick {
                frame_index: 2,
                match_time_ms: 32,
                fighters: vec![
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 5.0, Situation::Airborne, "jump_f"),
                ],
                ai_decision: None,
            },
            datetime!(2026-03-06 00:00:00.032 UTC),
        )
        .expect("frame two");
        let summary = end_global_match().expect("end global match");

        assert_eq!(first_updates, 0);
        assert_eq!(updates, 1);
        assert!(summary.profile_path.exists());
        assert!(config_path.exists());
    }

    #[test]
    fn plugin_can_load_and_apply_config() {
        let temp = tempfile::tempdir().expect("temp dir");
        let config_path = temp.path().join("config").join("plugin.json");
        let store = JsonConfigStore::new(&config_path);
        let config = PluginConfig {
            data_root: temp.path().join("custom-root"),
            ..PluginConfig::default()
        };

        store.save(&config).expect("save config");

        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        let loaded = plugin.load_config(&config_path).expect("load config");

        assert_eq!(loaded, config);
        assert_eq!(plugin.data_root(), config.data_root.as_path());
    }

    #[test]
    fn plugin_select_action_logs_scheduled_decision_event() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        plugin.start_match(metadata).expect("start match");
        let decision = plugin
            .select_action(
                120,
                &[
                    DecisionCandidate {
                        action_id: "short_hop_nair".to_string(),
                        base_priority: 0.84,
                        cue_complexity: CueComplexity::SingleCue,
                        desired_commitment_frames: 12,
                        spacing_precision: 0.8,
                        bias_affinities: vec![],
                        persona_affinities: vec![],
                    },
                    DecisionCandidate {
                        action_id: "dash_back".to_string(),
                        base_priority: 0.35,
                        cue_complexity: CueComplexity::Ambiguous,
                        desired_commitment_frames: 10,
                        spacing_precision: 0.9,
                        bias_affinities: vec![],
                        persona_affinities: vec![],
                    },
                ],
            )
            .expect("select action");
        let summary = plugin.end_match().expect("end match");
        let capture = fs::read_to_string(summary.capture_path).expect("capture");

        assert_eq!(decision.chosen_action_id.as_deref(), Some("short_hop_nair"));
        assert!(capture.contains("\"event_kind\":\"decision\""));
        assert!(capture.contains("\"short_hop_nair\""));
        assert!(capture.contains("\"policy_selected\""));
    }

    #[test]
    fn plugin_can_expose_shaped_candidate_pool() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        let metadata = MatchMetadata {
            session_id: "session-1".to_string(),
            match_id: "match-001".to_string(),
            started_at: datetime!(2026-03-06 00:00 UTC),
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_character: Some("Mario".to_string()),
            opponent_key: "player1_default".to_string(),
        };

        plugin.start_match(metadata).expect("start match");
        let shaped = plugin
            .shape_action_candidates(&[
                DecisionCandidate {
                    action_id: "short_hop_nair".to_string(),
                    base_priority: 0.84,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 12,
                    spacing_precision: 0.8,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "dash_back".to_string(),
                    base_priority: 0.35,
                    cue_complexity: CueComplexity::Ambiguous,
                    desired_commitment_frames: 10,
                    spacing_precision: 0.9,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ])
            .expect("shape candidates");

        assert_eq!(shaped.input_candidate_count, 2);
        assert_eq!(shaped.output_candidate_count, 2);
        assert_eq!(shaped.candidates.len(), 2);
        assert!(shaped.guidance.is_none());
    }

    #[test]
    fn plugin_can_build_manifest_guided_candidate_pool_without_explicit_candidates() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        plugin.config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        let store = JsonStateSignalStore::new(plugin.config.state_signals_root());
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

        plugin.start_match(metadata).expect("start match");
        let runtime_shaped = plugin
            .build_runtime_candidate_pool(&[])
            .expect("build runtime candidate pool");
        let shaped = plugin
            .build_manifest_guided_candidate_pool()
            .expect("build manifest guided candidate pool");

        assert_eq!(
            plugin.effective_runtime_candidate_source_mode(),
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
    fn plugin_runtime_candidate_mode_can_force_provided_candidates_even_with_manifest() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mut plugin = AdaptiveAiPlugin::new(temp.path());
        plugin.config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        plugin.config.runtime_candidate_source_mode = RuntimeCandidateSourceMode::ProvidedCandidates;
        let store = JsonStateSignalStore::new(plugin.config.state_signals_root());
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

        plugin.start_match(metadata).expect("start match");
        let shaped = plugin
            .build_runtime_candidate_pool(&[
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
            ])
            .expect("build runtime candidate pool");

        assert_eq!(
            plugin.effective_runtime_candidate_source_mode(),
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
