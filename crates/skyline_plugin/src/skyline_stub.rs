use core::ffi::c_void;
#[cfg(any(target_arch = "aarch64", test))]
use std::collections::HashMap;
#[cfg(target_arch = "aarch64")]
use std::fs::{self, OpenOptions};
#[cfg(target_arch = "aarch64")]
use std::io::Write;
#[cfg(target_arch = "aarch64")]
use std::path::Path;
#[cfg(target_arch = "aarch64")]
use std::sync::atomic::{AtomicU64, AtomicUsize};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
#[cfg(any(target_arch = "aarch64", test))]
use std::sync::Mutex;
use std::sync::{LazyLock, RwLock};
#[cfg(target_arch = "aarch64")]
use std::sync::mpsc;

use adaptive_core::{
    identity::OpponentIdentity,
    telemetry::{DigitalButton, InputSample, StickPosition},
};
use thiserror::Error;
use time::OffsetDateTime;

use crate::{
    control::RuntimeHookInputBuffer,
    coordinator::{CoordinatorEvent, MatchPhase},
    hook_bridge::{HookFrameSource, HookSemanticSource},
    hook_callback::HookCallbackEventSink,
    hook_stub::{
        HookStubResult, run_select_action_hook_stub_with_target, run_update_action_hook_stub_with_target,
        run_update_interrupt_hook_stub,
    },
    plugin::PluginError,
    RawEventTick, RawFrameTick,
};
use crate::hooks::{HookKind, SkylineReplacementStubAbi};
#[cfg(target_arch = "aarch64")]
use crate::skyline_install::{SkylineAarch64IndirectL2cValue, call_original_update_action_hook};
#[cfg(target_arch = "aarch64")]
use crate::skyline_install::{call_original_select_action_hook, call_original_update_interrupt_hook};

pub type SkylineReplacementStubFn = unsafe extern "C" fn(*mut c_void);
pub type SkylineOpaqueAiContextCallback = unsafe extern "C" fn(*mut c_void) -> bool;

#[derive(Clone, Copy)]
pub enum RequestedHookEngineCallbacks {
    Frame(SkylineRawFrameHookEngineCallbacks),
    Semantic(SkylineRawSemanticHookEngineCallbacks),
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum RequestedHookEngineCallbackRegistrationError {
    #[error("lifecycle hook does not use engine callbacks")]
    LifecycleHookDoesNotUseEngineCallbacks,
    #[error("frame callbacks are required for this hook")]
    FrameCallbacksRequired,
    #[error("semantic callbacks are required for this hook")]
    SemanticCallbacksRequired,
}

static REGISTERED_SELECT_ACTION_RAW_ENGINE_CALLBACKS: LazyLock<
    RwLock<Option<SkylineRawFrameHookEngineCallbacks>>,
> = LazyLock::new(|| RwLock::new(None));
static REGISTERED_UPDATE_ACTION_RAW_ENGINE_CALLBACKS: LazyLock<
    RwLock<Option<SkylineRawFrameHookEngineCallbacks>>,
> = LazyLock::new(|| RwLock::new(None));
static REGISTERED_UPDATE_INTERRUPT_RAW_ENGINE_CALLBACKS: LazyLock<
    RwLock<Option<SkylineRawSemanticHookEngineCallbacks>>,
> = LazyLock::new(|| RwLock::new(None));
#[cfg(any(target_arch = "aarch64", test))]
static LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE: LazyLock<
    Mutex<HashMap<usize, LiveUpdateActionFrameDispatchEntry>>,
> = LazyLock::new(|| Mutex::new(HashMap::new()));
#[cfg(any(target_arch = "aarch64", test))]
static LIVE_UPDATE_ACTION_GLOBAL_FRAME_DISPATCH: LazyLock<
    Mutex<LiveUpdateActionFrameDispatchEntry>,
> = LazyLock::new(|| Mutex::new(LiveUpdateActionFrameDispatchEntry::default()));
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_OVERRIDE_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_ERROR_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_INVOKE_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_ENTRY_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_BEFORE_ORIGINAL_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_AFTER_ORIGINAL_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_CALLBACKS_SKIPPED_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_PREMATCH_SKIP_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static FIRST_LIVE_UPDATE_ACTION_FRAME0_SNAPSHOT_LOGGED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static LIVE_AUX_HOOK_TRACE_CLEARED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static LIVE_AUX_HOOK_TRACE_LINE_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_CLEARED: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_ENTRY_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME0_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME1_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_OTHER_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_OWNED_INVOKE_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_ACTION_DUPLICATE_GLOBAL_SKIP_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_SELECT_ACTION_ENTRY_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_UPDATE_INTERRUPT_ENTRY_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_HOOK_BRIDGE_ACTION_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_HOOK_BRIDGE_CONTENDED_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_POST_SESSION_SKIP_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_PANIC_CAUGHT_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX: AtomicU64 = AtomicU64::new(0);
#[cfg(target_arch = "aarch64")]
static LIVE_HOOK_SUMMARY_LAST_FLUSH_ENTRY_BUCKET: AtomicUsize = AtomicUsize::new(0);
#[cfg(target_arch = "aarch64")]
const CRASH_BREADCRUMB_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/crash_breadcrumb.txt";
#[cfg(target_arch = "aarch64")]
static CRASH_BREADCRUMB: AtomicU8 = AtomicU8::new(0);
// Breadcrumb phase values:
// 0 = idle/returned from hook
// 1 = entered update_action stub
// 2 = original trampoline returned
// 3 = entered diagnostic logic (inside catch_unwind)
// 4 = about to call callbacks.frame_tick() (reads game memory)
// 5 = before callbacks.snapshot_owned_context() (copies game state)
// 6 = after callbacks.snapshot_owned_context()
// 7 = before owned invoke (full pipeline execution)
// 10 = entered select_action stub
// 20 = entered update_interrupt stub
#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_TRACE_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/live_update_action_trace.txt";
#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_TRACE_ENABLED: bool = false;
#[cfg(target_arch = "aarch64")]
const LIVE_AUX_HOOK_TRACE_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/live_aux_hook_trace.txt";
#[cfg(target_arch = "aarch64")]
const LIVE_AUX_HOOK_TRACE_ENABLED: bool = false;
#[cfg(target_arch = "aarch64")]
const LIVE_AUX_HOOK_TRACE_MAX_LINES: usize = 128;
#[cfg(target_arch = "aarch64")]
const LIVE_HOOK_SUMMARY_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/live_hook_summary.txt";
#[cfg(target_arch = "aarch64")]
const DRAIN_ERROR_LOG_PATH: &str = "sd:/ultimate/ssbu-adaptive-ai/runtime/drain_errors.txt";
#[cfg(target_arch = "aarch64")]
// Keep diagnostics in memory by default on Switch; hook-context file I/O has
// repeatedly been an instability source while bring-up is still in progress.
const LIVE_HOOK_SUMMARY_ENABLED: bool = true;
static DIAGNOSTIC_SKIP_SELECT_ACTION_CALLBACKS: AtomicBool = AtomicBool::new(false);
static DIAGNOSTIC_SKIP_UPDATE_INTERRUPT_CALLBACKS: AtomicBool = AtomicBool::new(false);
#[cfg(target_arch = "aarch64")]
const LIVE_UPDATE_ACTION_DIAGNOSTIC_MAX_PROCESSED_FRAME_INDEX: Option<u64> = None;
static DIAGNOSTIC_SKIP_OWNED_CONTEXT_SNAPSHOT: AtomicBool = AtomicBool::new(false);
static DIAGNOSTIC_SKIP_OWNED_CONTEXT_INVOKE: AtomicBool = AtomicBool::new(false);
// Encode DiagnosticUpdateActionMode as u8: 0=Disabled, 1=SkipCallbacks, 2=OwnedInvokeNoWriteback, 3=OwnedInvokeWithWriteback
static DIAGNOSTIC_UPDATE_ACTION_MODE: AtomicU8 = AtomicU8::new(2);

// Build #26: off-thread observation channel. The stub sends MatchObservation
// through a lock-free mpsc channel; a background thread drains into the bridge.
// This keeps the hot-path thread completely free of Mutex contention.
#[cfg(target_arch = "aarch64")]
static OBSERVATION_CHANNEL: LazyLock<(
    Mutex<mpsc::Sender<crate::observer::MatchObservation>>,
    Mutex<Option<std::thread::JoinHandle<()>>>,
)> = LazyLock::new(|| {
    let (tx, rx) = mpsc::channel::<crate::observer::MatchObservation>();
    let handle = std::thread::Builder::new()
        .name("observation-drain".to_string())
        .spawn(move || {
            while let Ok(observation) = rx.recv() {
                // Build #28: log pipeline errors instead of silently discarding.
                if let Err(e) = crate::hook_bridge::ingest_global_match_observation_with_runtime_suggestion(
                    observation,
                ) {
                    let timestamp = time::OffsetDateTime::now_utc().unix_timestamp();
                    let line = format!("[{timestamp}] drain_thread pipeline error: {e}\n");
                    if let Ok(mut file) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(DRAIN_ERROR_LOG_PATH)
                    {
                        let _ = file.write_all(line.as_bytes());
                    }
                }
            }
        })
        .expect("spawn observation drain thread");
    (Mutex::new(tx), Mutex::new(Some(handle)))
});

#[cfg(target_arch = "aarch64")]
fn send_observation_to_drain(observation: crate::observer::MatchObservation) {
    // Access the sender — this Mutex is only contended between fighter threads
    // doing try_lock, never with the bridge. Use try_lock to stay non-blocking.
    if let Ok(tx) = OBSERVATION_CHANNEL.0.try_lock() {
        let _ = tx.send(observation);
    }
}

pub(crate) fn apply_diagnostic_config(config: &crate::config::DiagnosticConfig) {
    use std::sync::atomic::Ordering::Relaxed;
    DIAGNOSTIC_SKIP_SELECT_ACTION_CALLBACKS.store(config.skip_select_action_callbacks, Relaxed);
    DIAGNOSTIC_SKIP_UPDATE_INTERRUPT_CALLBACKS.store(config.skip_update_interrupt_callbacks, Relaxed);
    DIAGNOSTIC_SKIP_OWNED_CONTEXT_SNAPSHOT.store(config.skip_owned_context_snapshot, Relaxed);
    DIAGNOSTIC_SKIP_OWNED_CONTEXT_INVOKE.store(config.skip_owned_context_invoke, Relaxed);
    let mode_val = match config.update_action_mode {
        crate::config::DiagnosticUpdateActionMode::Disabled => 0u8,
        crate::config::DiagnosticUpdateActionMode::SkipCallbacks => 1,
        crate::config::DiagnosticUpdateActionMode::OwnedInvokeNoWriteback => 2,
        crate::config::DiagnosticUpdateActionMode::OwnedInvokeWithWriteback => 3,
    };
    DIAGNOSTIC_UPDATE_ACTION_MODE.store(mode_val, Relaxed);
}

#[cfg(any(target_arch = "aarch64", test))]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct LiveUpdateActionFrameDispatchEntry {
    max_processed_frame_index: Option<u64>,
    last_duplicate_logged_frame_index: Option<u64>,
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn append_live_update_action_trace(detail: impl AsRef<str>) {
    if !LIVE_UPDATE_ACTION_TRACE_ENABLED {
        let _ = detail;
        return;
    }

    let path = Path::new(LIVE_UPDATE_ACTION_TRACE_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let line = format!("[{timestamp}] {}\n", detail.as_ref());
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn append_live_update_action_trace(_detail: impl AsRef<str>) {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn append_live_update_action_trace_lazy(detail: impl FnOnce() -> String) {
    if !LIVE_UPDATE_ACTION_TRACE_ENABLED {
        let _ = detail;
        return;
    }

    append_live_update_action_trace(detail());
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn append_live_update_action_trace_lazy(_detail: impl FnOnce() -> String) {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn clear_live_aux_hook_trace_once() {
    if LIVE_AUX_HOOK_TRACE_CLEARED.swap(true, Ordering::Relaxed) {
        return;
    }

    let path = Path::new(LIVE_AUX_HOOK_TRACE_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(path);
    LIVE_AUX_HOOK_TRACE_LINE_COUNT.store(0, Ordering::Relaxed);
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn clear_live_aux_hook_trace_once() {}

#[cfg(target_arch = "aarch64")]
fn reset_live_hook_summary_counters() {
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_ENTRY_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME0_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME1_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_OTHER_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_OWNED_INVOKE_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_DUPLICATE_GLOBAL_SKIP_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_SELECT_ACTION_ENTRY_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_UPDATE_INTERRUPT_ENTRY_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_HOOK_BRIDGE_ACTION_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_HOOK_BRIDGE_CONTENDED_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_POST_SESSION_SKIP_COUNT.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.store(0, Ordering::Relaxed);
    LIVE_HOOK_SUMMARY_LAST_FLUSH_ENTRY_BUCKET.store(0, Ordering::Relaxed);
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn clear_live_hook_summary_once() {
    if LIVE_HOOK_SUMMARY_CLEARED.swap(true, Ordering::Relaxed) {
        return;
    }

    let path = Path::new(LIVE_HOOK_SUMMARY_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::remove_file(path);
    reset_live_hook_summary_counters();
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn clear_live_hook_summary_once() {}

#[cfg(target_arch = "aarch64")]
fn update_live_hook_summary_max_frame(frame_index: u64) {
    let mut current = LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.load(Ordering::Relaxed);
    while frame_index > current {
        match LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.compare_exchange_weak(
            current,
            frame_index,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => break,
            Err(observed) => current = observed,
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn maybe_flush_live_hook_summary(reason: &str) {
    if !LIVE_HOOK_SUMMARY_ENABLED {
        return;
    }

    let update_action_entries =
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_ENTRY_COUNT.load(Ordering::Relaxed);
    let owned_invokes = LIVE_HOOK_SUMMARY_UPDATE_ACTION_OWNED_INVOKE_COUNT.load(Ordering::Relaxed);
    let select_action_entries =
        LIVE_HOOK_SUMMARY_SELECT_ACTION_ENTRY_COUNT.load(Ordering::Relaxed);
    let update_interrupt_entries =
        LIVE_HOOK_SUMMARY_UPDATE_INTERRUPT_ENTRY_COUNT.load(Ordering::Relaxed);
    let hook_bridge_actions =
        LIVE_HOOK_SUMMARY_HOOK_BRIDGE_ACTION_COUNT.load(Ordering::Relaxed);
    let max_frame = LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.load(Ordering::Relaxed);

    // Ignore pre-match frame-0 churn; we only want summaries after real in-game activity.
    if max_frame == 0
        && owned_invokes == 0
        && select_action_entries == 0
        && update_interrupt_entries == 0
        && hook_bridge_actions == 0
    {
        return;
    }

    let entry_bucket = if update_action_entries == 0 {
        0
    } else {
        (usize::BITS - update_action_entries.leading_zeros()) as usize
    };
    let last_bucket = LIVE_HOOK_SUMMARY_LAST_FLUSH_ENTRY_BUCKET.load(Ordering::Relaxed);
    if entry_bucket <= last_bucket {
        return;
    }
    LIVE_HOOK_SUMMARY_LAST_FLUSH_ENTRY_BUCKET.store(entry_bucket, Ordering::Relaxed);

    let path = Path::new(LIVE_HOOK_SUMMARY_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let line = format!(
        concat!(
            "[{}] reason={} ",
            "update_action_entries={} snapshot_frame0={} snapshot_frame1={} snapshot_other={} ",
            "owned_invokes={} duplicate_global_skips={} max_frame={} ",
            "select_action_entries={} update_interrupt_entries={} ",
            "hook_bridge_actions={} hook_bridge_contentions={} post_session_skips={} panic_caught={}\n"
        ),
        timestamp,
        reason,
        update_action_entries,
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME0_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME1_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_OTHER_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_OWNED_INVOKE_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_UPDATE_ACTION_DUPLICATE_GLOBAL_SKIP_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_SELECT_ACTION_ENTRY_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_UPDATE_INTERRUPT_ENTRY_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_HOOK_BRIDGE_ACTION_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_HOOK_BRIDGE_CONTENDED_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_POST_SESSION_SKIP_COUNT.load(Ordering::Relaxed),
        LIVE_HOOK_SUMMARY_PANIC_CAUGHT_COUNT.load(Ordering::Relaxed),
    );

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
    {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }

    flush_crash_breadcrumb();
}

#[cfg(not(target_arch = "aarch64"))]
fn maybe_flush_live_hook_summary(_reason: &str) {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_update_action_entry() {
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_ENTRY_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_update_action_entry() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_update_action_snapshot(frame_index: u64) {
    update_live_hook_summary_max_frame(frame_index);
    match frame_index {
        0 => {
            LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME0_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        1 => {
            LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_FRAME1_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        _ => {
            LIVE_HOOK_SUMMARY_UPDATE_ACTION_SNAPSHOT_OTHER_COUNT.fetch_add(1, Ordering::Relaxed);
        }
    }
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_update_action_snapshot(_frame_index: u64) {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_update_action_owned_invoke() {
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_OWNED_INVOKE_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_update_action_owned_invoke() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_update_action_duplicate_global_skip() {
    LIVE_HOOK_SUMMARY_UPDATE_ACTION_DUPLICATE_GLOBAL_SKIP_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_update_action_duplicate_global_skip() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_select_action_entry() {
    LIVE_HOOK_SUMMARY_SELECT_ACTION_ENTRY_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_select_action_entry() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_update_interrupt_entry() {
    LIVE_HOOK_SUMMARY_UPDATE_INTERRUPT_ENTRY_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_update_interrupt_entry() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_hook_bridge_action() {
    LIVE_HOOK_SUMMARY_HOOK_BRIDGE_ACTION_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_hook_bridge_action() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_hook_bridge_contention() {
    LIVE_HOOK_SUMMARY_HOOK_BRIDGE_CONTENDED_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_hook_bridge_contention() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_post_session_skip() {
    LIVE_HOOK_SUMMARY_POST_SESSION_SKIP_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("update_action_entry_threshold");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_post_session_skip() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn note_live_hook_summary_panic_caught() {
    LIVE_HOOK_SUMMARY_PANIC_CAUGHT_COUNT.fetch_add(1, Ordering::Relaxed);
    maybe_flush_live_hook_summary("panic_caught");
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn note_live_hook_summary_panic_caught() {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn set_crash_breadcrumb(phase: u8) {
    CRASH_BREADCRUMB.store(phase, Ordering::Relaxed);
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn set_crash_breadcrumb(_phase: u8) {}

// Build #12 proved that per-frame flush_crash_breadcrumb() calls with sync_all()
// are REQUIRED for match stability. Builds #13-#15 demonstrated that removing
// the calls, rate-limiting them, or removing sync_all() all cause freezes.
// The sync_all() acts as a blocking timing barrier that throttles the hook,
// preventing a race condition between the plugin and the game engine.
// This causes occasional FPS drops but is currently necessary for stability.
// Future optimization: replace with a lighter synchronization primitive.
#[cfg(target_arch = "aarch64")]
fn flush_crash_breadcrumb() {
    let phase = CRASH_BREADCRUMB.load(Ordering::Relaxed);
    let max_frame = LIVE_HOOK_SUMMARY_MAX_FRAME_INDEX.load(Ordering::Relaxed);
    let entries = LIVE_HOOK_SUMMARY_UPDATE_ACTION_ENTRY_COUNT.load(Ordering::Relaxed);
    let path = Path::new(CRASH_BREADCRUMB_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let line = format!("[{timestamp}] breadcrumb={phase} max_frame={max_frame} entries={entries}\n");
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
    {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn check_stale_breadcrumb() -> Option<String> {
    std::fs::read_to_string(CRASH_BREADCRUMB_PATH).ok()
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn clear_crash_breadcrumb_file() {
    let _ = std::fs::remove_file(CRASH_BREADCRUMB_PATH);
}

#[cfg(target_arch = "aarch64")]
pub(crate) fn append_live_aux_hook_trace(detail: impl AsRef<str>) {
    if !LIVE_AUX_HOOK_TRACE_ENABLED {
        let _ = detail;
        return;
    }

    let line_index = LIVE_AUX_HOOK_TRACE_LINE_COUNT.fetch_add(1, Ordering::Relaxed);
    if line_index >= LIVE_AUX_HOOK_TRACE_MAX_LINES {
        return;
    }

    let path = Path::new(LIVE_AUX_HOOK_TRACE_PATH);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let timestamp = OffsetDateTime::now_utc().unix_timestamp();
    let line = format!("[{timestamp}] {}\n", detail.as_ref());
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(line.as_bytes());
        let _ = file.sync_all();
    }
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn append_live_aux_hook_trace(_detail: impl AsRef<str>) {}

#[cfg(target_arch = "aarch64")]
pub(crate) fn append_live_aux_hook_trace_lazy(detail: impl FnOnce() -> String) {
    if !LIVE_AUX_HOOK_TRACE_ENABLED {
        let _ = detail;
        return;
    }

    append_live_aux_hook_trace(detail());
}

#[cfg(not(target_arch = "aarch64"))]
pub(crate) fn append_live_aux_hook_trace_lazy(_detail: impl FnOnce() -> String) {}

pub(crate) fn append_live_update_action_frame_trace(
    frame_index: u64,
    detail: impl AsRef<str>,
) {
    if frame_index <= 2 {
        append_live_update_action_trace(format!("frame={frame_index} {}", detail.as_ref()));
    }
}

pub(crate) fn append_live_update_action_frame_trace_lazy(
    frame_index: u64,
    detail: impl FnOnce() -> String,
) {
    if frame_index <= 2 {
        append_live_update_action_trace(format!("frame={frame_index} {}", detail()));
    }
}

#[cfg(any(target_arch = "aarch64", test))]
fn should_process_live_update_action_frame(context_key: usize, frame_index: u64) -> bool {
    let mut cache = LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE
        .lock()
        .expect("live update_action frame dispatch cache lock poisoned");
    let entry = cache.entry(context_key).or_default();

    if entry
        .max_processed_frame_index
        .is_some_and(|max| frame_index <= max)
    {
        if entry.last_duplicate_logged_frame_index != Some(frame_index) {
            entry.last_duplicate_logged_frame_index = Some(frame_index);
            append_live_update_action_frame_trace(
                frame_index,
                format!(
                    "diagnostic mode: duplicate update_action invocation skipped context=0x{context_key:x}"
                ),
            );
        }
        return false;
    }

    entry.max_processed_frame_index = Some(frame_index);
    entry.last_duplicate_logged_frame_index = None;
    true
}

#[cfg(any(target_arch = "aarch64", test))]
fn reset_live_update_action_frame_dispatch() {
    LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE
        .lock()
        .expect("live update_action frame dispatch cache lock poisoned")
        .clear();
}

#[cfg(any(target_arch = "aarch64", test))]
fn reset_live_update_action_global_frame_dispatch() {
    let mut entry = LIVE_UPDATE_ACTION_GLOBAL_FRAME_DISPATCH
        .lock()
        .expect("live update_action global frame dispatch lock poisoned");
    *entry = LiveUpdateActionFrameDispatchEntry::default();
}

#[cfg(any(target_arch = "aarch64", test))]
fn should_reset_live_update_action_global_frame_dispatch(
    frame_index: u64,
    has_active_session: bool,
) -> bool {
    frame_index == 0 && !has_active_session
}

#[cfg(any(target_arch = "aarch64", test))]
fn should_process_live_update_action_frame_globally(frame_index: u64) -> bool {
    let mut entry = LIVE_UPDATE_ACTION_GLOBAL_FRAME_DISPATCH
        .lock()
        .expect("live update_action global frame dispatch lock poisoned");

    // Build #28: match-boundary reset. When frame_index drops to 0 after
    // gameplay (max > 0), a match just ended. Reset the dispatch and allow
    // this Loading-phase observation through so the coordinator calls
    // end_match(), which persists deferred captures and saves the profile.
    if frame_index == 0 && entry.max_processed_frame_index.is_some_and(|max| max > 0) {
        *entry = LiveUpdateActionFrameDispatchEntry::default();
        entry.max_processed_frame_index = Some(0);
        return true;
    }

    // Build #28: changed from monotonic-max gate (frame_index <= max → skip)
    // to consecutive-duplicate gate (frame_index == last → skip). The old
    // max-based gate had a race condition where out-of-order thread scheduling
    // let a high frame_index set the max before lower frames were processed,
    // reducing ~82 unique frames to only ~5 owned_invokes. The new approach
    // deduplicates consecutive identical frame_indices while allowing all
    // distinct frames through regardless of ordering.
    if entry.max_processed_frame_index == Some(frame_index) {
        if entry.last_duplicate_logged_frame_index != Some(frame_index) {
            entry.last_duplicate_logged_frame_index = Some(frame_index);
            note_live_hook_summary_update_action_duplicate_global_skip();
            append_live_update_action_frame_trace(
                frame_index,
                "diagnostic mode: duplicate update_action invocation skipped globally",
            );
        }
        return false;
    }

    entry.max_processed_frame_index = Some(frame_index);
    entry.last_duplicate_logged_frame_index = None;
    true
}

#[repr(C)]
pub struct SkylineOpaqueAiContextHeader {
    pub abi: SkylineReplacementStubAbi,
    pub callback: SkylineOpaqueAiContextCallback,
    pub callback_context: *mut c_void,
}

pub unsafe fn dispatch_skyline_opaque_ai_context(
    opaque_ai_context: *mut c_void,
    expected_abi: SkylineReplacementStubAbi,
) -> bool {
    let Some(header) = (unsafe { (opaque_ai_context as *mut SkylineOpaqueAiContextHeader).as_mut() }) else {
        return false;
    };

    if header.abi != expected_abi {
        return false;
    }

    unsafe { (header.callback)(header.callback_context) }
}

pub struct SkylineFrameHookStubInvocation<'a, S, T, E> {
    pub source: &'a S,
    pub target: &'a mut T,
    pub sink: &'a mut E,
    pub result: Option<Result<HookStubResult, PluginError>>,
}

impl<'a, S, T, E> SkylineFrameHookStubInvocation<'a, S, T, E>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    pub fn new(source: &'a S, target: &'a mut T, sink: &'a mut E) -> Self {
        Self {
            source,
            target,
            sink,
            result: None,
        }
    }

    pub fn select_action_header(&mut self) -> SkylineOpaqueAiContextHeader {
        SkylineOpaqueAiContextHeader {
            abi: SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
            callback: skyline_select_action_stub_callback::<S, T, E>,
            callback_context: (self as *mut Self).cast(),
        }
    }

    pub fn update_action_header(&mut self) -> SkylineOpaqueAiContextHeader {
        SkylineOpaqueAiContextHeader {
            abi: SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
            callback: skyline_update_action_stub_callback::<S, T, E>,
            callback_context: (self as *mut Self).cast(),
        }
    }

    pub fn take_result(&mut self) -> Option<Result<HookStubResult, PluginError>> {
        self.result.take()
    }
}

pub struct SkylineSemanticHookStubInvocation<'a, S, E> {
    pub source: &'a S,
    pub sink: &'a mut E,
    pub result: Option<Result<HookStubResult, PluginError>>,
}

impl<'a, S, E> SkylineSemanticHookStubInvocation<'a, S, E>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    pub fn new(source: &'a S, sink: &'a mut E) -> Self {
        Self {
            source,
            sink,
            result: None,
        }
    }

    pub fn update_interrupt_header(&mut self) -> SkylineOpaqueAiContextHeader {
        SkylineOpaqueAiContextHeader {
            abi: SkylineReplacementStubAbi::UpdateInterruptOpaqueAiContext,
            callback: skyline_update_interrupt_stub_callback::<S, E>,
            callback_context: (self as *mut Self).cast(),
        }
    }

    pub fn take_result(&mut self) -> Option<Result<HookStubResult, PluginError>> {
        self.result.take()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkylineRawFrameHookEngineCallbacks {
    pub observed_at: fn(*const c_void) -> OffsetDateTime,
    pub phase: fn(*const c_void) -> MatchPhase,
    pub stage: fn(*const c_void) -> Option<String>,
    pub ai_character: fn(*const c_void) -> Option<String>,
    pub opponent_identity: fn(*const c_void) -> OpponentIdentity,
    pub frame_tick: fn(*const c_void) -> RawFrameTick,
    pub snapshot_input: fn(*const c_void) -> InputSample,
    pub set_left_stick: fn(*mut c_void, StickPosition),
    pub set_c_stick: fn(*mut c_void, Option<StickPosition>),
    pub set_held_buttons: fn(*mut c_void, &[DigitalButton]),
    pub set_pressed_buttons: fn(*mut c_void, &[DigitalButton]),
    pub emit_event: fn(*mut c_void, CoordinatorEvent),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkylineRawSemanticHookEngineCallbacks {
    pub phase: fn(*const c_void) -> MatchPhase,
    pub stage: fn(*const c_void) -> Option<String>,
    pub ai_character: fn(*const c_void) -> Option<String>,
    pub opponent_identity: fn(*const c_void) -> OpponentIdentity,
    pub event_tick: fn(*const c_void) -> RawEventTick,
    pub emit_event: fn(*mut c_void, CoordinatorEvent),
}

pub fn register_select_action_raw_engine_callbacks(
    callbacks: SkylineRawFrameHookEngineCallbacks,
) {
    *REGISTERED_SELECT_ACTION_RAW_ENGINE_CALLBACKS
        .write()
        .expect("select-action raw engine callback registry lock poisoned") = Some(callbacks);
}

pub fn register_update_action_raw_engine_callbacks(
    callbacks: SkylineRawFrameHookEngineCallbacks,
) {
    *REGISTERED_UPDATE_ACTION_RAW_ENGINE_CALLBACKS
        .write()
        .expect("update-action raw engine callback registry lock poisoned") = Some(callbacks);
}

pub fn register_update_interrupt_raw_engine_callbacks(
    callbacks: SkylineRawSemanticHookEngineCallbacks,
) {
    *REGISTERED_UPDATE_INTERRUPT_RAW_ENGINE_CALLBACKS
        .write()
        .expect("update-interrupt raw engine callback registry lock poisoned") = Some(callbacks);
}

pub fn clear_select_action_raw_engine_callbacks() {
    *REGISTERED_SELECT_ACTION_RAW_ENGINE_CALLBACKS
        .write()
        .expect("select-action raw engine callback registry lock poisoned") = None;
}

pub fn clear_update_action_raw_engine_callbacks() {
    *REGISTERED_UPDATE_ACTION_RAW_ENGINE_CALLBACKS
        .write()
        .expect("update-action raw engine callback registry lock poisoned") = None;
}

pub fn clear_update_interrupt_raw_engine_callbacks() {
    *REGISTERED_UPDATE_INTERRUPT_RAW_ENGINE_CALLBACKS
        .write()
        .expect("update-interrupt raw engine callback registry lock poisoned") = None;
}

pub fn register_requested_hook_engine_callbacks(
    kind: HookKind,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<(), RequestedHookEngineCallbackRegistrationError> {
    match (kind, callbacks) {
        (
            HookKind::SelectAction | HookKind::UpdateAction,
            RequestedHookEngineCallbacks::Frame(callbacks),
        ) => {
            match kind {
                HookKind::SelectAction => register_select_action_raw_engine_callbacks(callbacks),
                HookKind::UpdateAction => register_update_action_raw_engine_callbacks(callbacks),
                HookKind::UpdateInterrupt | HookKind::Main => unreachable!(),
            }
            Ok(())
        }
        (HookKind::UpdateInterrupt, RequestedHookEngineCallbacks::Semantic(callbacks)) => {
            register_update_interrupt_raw_engine_callbacks(callbacks);
            Ok(())
        }
        (HookKind::Main, _) => Err(
            RequestedHookEngineCallbackRegistrationError::LifecycleHookDoesNotUseEngineCallbacks,
        ),
        (HookKind::SelectAction | HookKind::UpdateAction, RequestedHookEngineCallbacks::Semantic(_)) => {
            Err(RequestedHookEngineCallbackRegistrationError::FrameCallbacksRequired)
        }
        (HookKind::UpdateInterrupt, RequestedHookEngineCallbacks::Frame(_)) => {
            Err(RequestedHookEngineCallbackRegistrationError::SemanticCallbacksRequired)
        }
    }
}

pub fn clear_requested_hook_engine_callbacks(kind: HookKind) {
    match kind {
        HookKind::SelectAction => clear_select_action_raw_engine_callbacks(),
        HookKind::UpdateAction => clear_update_action_raw_engine_callbacks(),
        HookKind::UpdateInterrupt => clear_update_interrupt_raw_engine_callbacks(),
        HookKind::Main => {}
    }
}

pub fn requested_raw_hook_context(
    kind: HookKind,
    context: *mut c_void,
    callbacks: RequestedHookEngineCallbacks,
) -> Result<SkylineRequestedRawHookContext, RequestedHookEngineCallbackRegistrationError> {
    match (kind, callbacks) {
        (HookKind::SelectAction, RequestedHookEngineCallbacks::Frame(callbacks)) => {
            Ok(SkylineRequestedRawHookContext::SelectActionFrame { context, callbacks })
        }
        (HookKind::UpdateAction, RequestedHookEngineCallbacks::Frame(callbacks)) => {
            Ok(SkylineRequestedRawHookContext::UpdateActionFrame { context, callbacks })
        }
        (HookKind::UpdateInterrupt, RequestedHookEngineCallbacks::Semantic(callbacks)) => {
            Ok(SkylineRequestedRawHookContext::UpdateInterruptSemantic { context, callbacks })
        }
        (HookKind::Main, _) => Err(
            RequestedHookEngineCallbackRegistrationError::LifecycleHookDoesNotUseEngineCallbacks,
        ),
        (HookKind::SelectAction | HookKind::UpdateAction, RequestedHookEngineCallbacks::Semantic(_)) => {
            Err(RequestedHookEngineCallbackRegistrationError::FrameCallbacksRequired)
        }
        (HookKind::UpdateInterrupt, RequestedHookEngineCallbacks::Frame(_)) => {
            Err(RequestedHookEngineCallbackRegistrationError::SemanticCallbacksRequired)
        }
    }
}

pub fn requested_hook_engine_callbacks_registered(kind: HookKind) -> bool {
    match kind {
        HookKind::SelectAction => registered_select_action_raw_engine_callbacks().is_some(),
        HookKind::UpdateAction => registered_update_action_raw_engine_callbacks().is_some(),
        HookKind::UpdateInterrupt => registered_update_interrupt_raw_engine_callbacks().is_some(),
        HookKind::Main => true,
    }
}

pub fn registered_select_action_raw_engine_callbacks(
) -> Option<SkylineRawFrameHookEngineCallbacks> {
    *REGISTERED_SELECT_ACTION_RAW_ENGINE_CALLBACKS
        .read()
        .expect("select-action raw engine callback registry lock poisoned")
}

pub fn registered_update_action_raw_engine_callbacks(
) -> Option<SkylineRawFrameHookEngineCallbacks> {
    *REGISTERED_UPDATE_ACTION_RAW_ENGINE_CALLBACKS
        .read()
        .expect("update-action raw engine callback registry lock poisoned")
}

pub fn registered_update_interrupt_raw_engine_callbacks(
) -> Option<SkylineRawSemanticHookEngineCallbacks> {
    *REGISTERED_UPDATE_INTERRUPT_RAW_ENGINE_CALLBACKS
        .read()
        .expect("update-interrupt raw engine callback registry lock poisoned")
}

pub fn register_select_action_typed_engine_context<C>()
where
    C: SkylineSelectActionEngineContext,
{
    register_select_action_raw_engine_callbacks(
        SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
    );
}

pub fn register_update_action_typed_engine_context<C>()
where
    C: SkylineUpdateActionEngineContext,
{
    register_update_action_raw_engine_callbacks(
        SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
    );
}

pub fn register_update_interrupt_typed_engine_context<C>()
where
    C: SkylineUpdateInterruptEngineContext,
{
    register_update_interrupt_raw_engine_callbacks(
        SkylineRawSemanticHookEngineCallbacks::for_typed_context::<C>(),
    );
}

pub trait SkylineFrameHookEngineContext {
    fn observed_at(&self) -> OffsetDateTime;
    fn phase(&self) -> MatchPhase;
    fn stage(&self) -> Option<String>;
    fn ai_character(&self) -> Option<String>;
    fn opponent_identity(&self) -> OpponentIdentity;
    fn frame_tick(&self) -> RawFrameTick;
    fn snapshot_input(&self) -> InputSample;
    fn set_left_stick(&mut self, stick: StickPosition);
    fn set_c_stick(&mut self, stick: Option<StickPosition>);
    fn set_held_buttons(&mut self, buttons: &[DigitalButton]);
    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]);
    fn emit_event(&mut self, event: CoordinatorEvent);
}

pub trait SkylineSemanticHookEngineContext {
    fn phase(&self) -> MatchPhase;
    fn stage(&self) -> Option<String>;
    fn ai_character(&self) -> Option<String>;
    fn opponent_identity(&self) -> OpponentIdentity;
    fn event_tick(&self) -> RawEventTick;
    fn emit_event(&mut self, event: CoordinatorEvent);
}

pub trait SkylineSelectActionEngineContext: SkylineFrameHookEngineContext {}
impl<T> SkylineSelectActionEngineContext for T where T: SkylineFrameHookEngineContext {}

pub trait SkylineUpdateActionEngineContext: SkylineFrameHookEngineContext {}
impl<T> SkylineUpdateActionEngineContext for T where T: SkylineFrameHookEngineContext {}

pub trait SkylineUpdateInterruptEngineContext: SkylineSemanticHookEngineContext {}
impl<T> SkylineUpdateInterruptEngineContext for T where T: SkylineSemanticHookEngineContext {}

#[derive(Clone, Debug)]
pub struct SkylineOwnedFrameHookEngineContext {
    pub observed_at: OffsetDateTime,
    pub phase: MatchPhase,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_identity: OpponentIdentity,
    pub frame_tick: RawFrameTick,
    pub input: InputSample,
    pub events: Vec<CoordinatorEvent>,
}

impl SkylineOwnedFrameHookEngineContext {
    pub fn new(
        observed_at: OffsetDateTime,
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        frame_tick: RawFrameTick,
        input: InputSample,
    ) -> Self {
        Self {
            observed_at,
            phase,
            stage,
            ai_character,
            opponent_identity,
            frame_tick,
            input,
            events: Vec::new(),
        }
    }

    pub fn from_frame_source<S>(source: &S, input: InputSample) -> Self
    where
        S: HookFrameSource,
    {
        Self::new(
            source.observed_at(),
            source.phase(),
            source.stage(),
            source.ai_character(),
            source.opponent_identity(),
            source.frame_tick(),
            input,
        )
    }

    pub fn emitted_events(&self) -> &[CoordinatorEvent] {
        &self.events
    }

    pub fn take_emitted_events(&mut self) -> Vec<CoordinatorEvent> {
        core::mem::take(&mut self.events)
    }
}

impl SkylineFrameHookEngineContext for SkylineOwnedFrameHookEngineContext {
    fn observed_at(&self) -> OffsetDateTime {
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
        self.frame_tick.clone()
    }

    fn snapshot_input(&self) -> InputSample {
        self.input.clone()
    }

    fn set_left_stick(&mut self, stick: StickPosition) {
        self.input.left_stick = stick;
    }

    fn set_c_stick(&mut self, stick: Option<StickPosition>) {
        self.input.c_stick = stick;
    }

    fn set_held_buttons(&mut self, buttons: &[DigitalButton]) {
        self.input.held_buttons = buttons.to_vec();
    }

    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]) {
        self.input.pressed_buttons = buttons.to_vec();
    }

    fn emit_event(&mut self, event: CoordinatorEvent) {
        self.events.push(event);
    }
}

#[derive(Clone, Debug)]
pub struct SkylineOwnedSemanticHookEngineContext {
    pub phase: MatchPhase,
    pub stage: Option<String>,
    pub ai_character: Option<String>,
    pub opponent_identity: OpponentIdentity,
    pub event_tick: RawEventTick,
    pub events: Vec<CoordinatorEvent>,
}

impl SkylineOwnedSemanticHookEngineContext {
    pub fn new(
        phase: MatchPhase,
        stage: Option<String>,
        ai_character: Option<String>,
        opponent_identity: OpponentIdentity,
        event_tick: RawEventTick,
    ) -> Self {
        Self {
            phase,
            stage,
            ai_character,
            opponent_identity,
            event_tick,
            events: Vec::new(),
        }
    }

    pub fn from_semantic_source<S>(source: &S) -> Self
    where
        S: HookSemanticSource,
    {
        Self::new(
            source.phase(),
            source.stage(),
            source.ai_character(),
            source.opponent_identity(),
            source.event_tick(),
        )
    }

    pub fn emitted_events(&self) -> &[CoordinatorEvent] {
        &self.events
    }

    pub fn take_emitted_events(&mut self) -> Vec<CoordinatorEvent> {
        core::mem::take(&mut self.events)
    }
}

impl SkylineSemanticHookEngineContext for SkylineOwnedSemanticHookEngineContext {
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
        self.event_tick.clone()
    }

    fn emit_event(&mut self, event: CoordinatorEvent) {
        self.events.push(event);
    }
}

pub struct SkylineOwnedFrameHookInvocationResult {
    pub result: HookStubResult,
    pub context: SkylineOwnedFrameHookEngineContext,
}

pub struct SkylineOwnedSemanticHookInvocationResult {
    pub result: HookStubResult,
    pub context: SkylineOwnedSemanticHookEngineContext,
}

#[derive(Clone, Copy)]
pub enum SkylineRequestedRawHookContext {
    SelectActionFrame {
        context: *mut c_void,
        callbacks: SkylineRawFrameHookEngineCallbacks,
    },
    UpdateActionFrame {
        context: *mut c_void,
        callbacks: SkylineRawFrameHookEngineCallbacks,
    },
    UpdateInterruptSemantic {
        context: *mut c_void,
        callbacks: SkylineRawSemanticHookEngineCallbacks,
    },
}

impl SkylineRequestedRawHookContext {
    pub const fn kind(self) -> HookKind {
        match self {
            Self::SelectActionFrame { .. } => HookKind::SelectAction,
            Self::UpdateActionFrame { .. } => HookKind::UpdateAction,
            Self::UpdateInterruptSemantic { .. } => HookKind::UpdateInterrupt,
        }
    }
}

pub enum SkylineRequestedHookInvocationResult {
    Frame {
        kind: HookKind,
        invocation: SkylineOwnedFrameHookInvocationResult,
    },
    Semantic {
        kind: HookKind,
        invocation: SkylineOwnedSemanticHookInvocationResult,
    },
}

impl SkylineRequestedHookInvocationResult {
    pub const fn kind(&self) -> HookKind {
        match self {
            Self::Frame { kind, .. } | Self::Semantic { kind, .. } => *kind,
        }
    }

    pub const fn hook_result(&self) -> &HookStubResult {
        match self {
            Self::Frame { invocation, .. } => &invocation.result,
            Self::Semantic { invocation, .. } => &invocation.result,
        }
    }
}

impl SkylineRawFrameHookEngineCallbacks {
    pub fn for_typed_context<C: SkylineFrameHookEngineContext>() -> Self {
        Self {
            observed_at: typed_frame_observed_at::<C>,
            phase: typed_frame_phase::<C>,
            stage: typed_frame_stage::<C>,
            ai_character: typed_frame_ai_character::<C>,
            opponent_identity: typed_frame_opponent_identity::<C>,
            frame_tick: typed_frame_tick::<C>,
            snapshot_input: typed_frame_snapshot_input::<C>,
            set_left_stick: typed_frame_set_left_stick::<C>,
            set_c_stick: typed_frame_set_c_stick::<C>,
            set_held_buttons: typed_frame_set_held_buttons::<C>,
            set_pressed_buttons: typed_frame_set_pressed_buttons::<C>,
            emit_event: typed_frame_emit_event::<C>,
        }
    }

    pub unsafe fn snapshot_owned_context(
        self,
        context: *mut c_void,
    ) -> SkylineOwnedFrameHookEngineContext {
        SkylineOwnedFrameHookEngineContext::new(
            (self.observed_at)(context.cast_const()),
            (self.phase)(context.cast_const()),
            (self.stage)(context.cast_const()),
            (self.ai_character)(context.cast_const()),
            (self.opponent_identity)(context.cast_const()),
            (self.frame_tick)(context.cast_const()),
            (self.snapshot_input)(context.cast_const()),
        )
    }

    pub unsafe fn apply_owned_context(
        self,
        context: *mut c_void,
        owned: &SkylineOwnedFrameHookEngineContext,
    ) {
        (self.set_left_stick)(context, owned.input.left_stick);
        (self.set_c_stick)(context, owned.input.c_stick);
        (self.set_held_buttons)(context, &owned.input.held_buttons);
        (self.set_pressed_buttons)(context, &owned.input.pressed_buttons);
        for event in &owned.events {
            (self.emit_event)(context, event.clone());
        }
    }
}

impl SkylineRawSemanticHookEngineCallbacks {
    pub fn for_typed_context<C: SkylineSemanticHookEngineContext>() -> Self {
        Self {
            phase: typed_semantic_phase::<C>,
            stage: typed_semantic_stage::<C>,
            ai_character: typed_semantic_ai_character::<C>,
            opponent_identity: typed_semantic_opponent_identity::<C>,
            event_tick: typed_semantic_event_tick::<C>,
            emit_event: typed_semantic_emit_event::<C>,
        }
    }

    pub unsafe fn snapshot_owned_context(
        self,
        context: *mut c_void,
    ) -> SkylineOwnedSemanticHookEngineContext {
        SkylineOwnedSemanticHookEngineContext::new(
            (self.phase)(context.cast_const()),
            (self.stage)(context.cast_const()),
            (self.ai_character)(context.cast_const()),
            (self.opponent_identity)(context.cast_const()),
            (self.event_tick)(context.cast_const()),
        )
    }

    pub unsafe fn apply_owned_context(
        self,
        context: *mut c_void,
        owned: &SkylineOwnedSemanticHookEngineContext,
    ) {
        for event in &owned.events {
            (self.emit_event)(context, event.clone());
        }
    }
}

#[derive(Clone, Copy)]
pub struct SkylineRawFrameHookEngineAdapter {
    context: *mut c_void,
    callbacks: SkylineRawFrameHookEngineCallbacks,
}

#[repr(C)]
pub struct SkylineRawFrameHookOpaqueContext {
    pub header: SkylineOpaqueAiContextHeader,
    pub engine_context: *mut c_void,
    pub callbacks: SkylineRawFrameHookEngineCallbacks,
    result: Option<Result<HookStubResult, PluginError>>,
}

impl SkylineRawFrameHookOpaqueContext {
    pub fn select_action(
        engine_context: *mut c_void,
        callbacks: SkylineRawFrameHookEngineCallbacks,
    ) -> Self {
        Self {
            header: SkylineOpaqueAiContextHeader {
                abi: SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
                callback: skyline_select_action_raw_frame_context_callback,
                callback_context: core::ptr::null_mut(),
            },
            engine_context,
            callbacks,
            result: None,
        }
    }

    pub fn update_action(
        engine_context: *mut c_void,
        callbacks: SkylineRawFrameHookEngineCallbacks,
    ) -> Self {
        Self {
            header: SkylineOpaqueAiContextHeader {
                abi: SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
                callback: skyline_update_action_raw_frame_context_callback,
                callback_context: core::ptr::null_mut(),
            },
            engine_context,
            callbacks,
            result: None,
        }
    }

    pub fn select_action_for_typed_context<C: SkylineFrameHookEngineContext>(
        engine_context: &mut C,
    ) -> Self {
        Self::select_action(
            (engine_context as *mut C).cast(),
            SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
        )
    }

    pub fn update_action_for_typed_context<C: SkylineFrameHookEngineContext>(
        engine_context: &mut C,
    ) -> Self {
        Self::update_action(
            (engine_context as *mut C).cast(),
            SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>(),
        )
    }

    fn initialize_callback_context(&mut self) {
        self.header.callback_context = (self as *mut Self).cast();
    }

    pub fn as_opaque_ai_context_ptr(&mut self) -> *mut c_void {
        (self as *mut Self).cast()
    }

    pub fn take_result(&mut self) -> Option<Result<HookStubResult, PluginError>> {
        self.result.take()
    }
}

impl SkylineRawFrameHookEngineAdapter {
    pub const unsafe fn from_raw_context_unchecked(
        context: *mut c_void,
        callbacks: SkylineRawFrameHookEngineCallbacks,
    ) -> Self {
        Self { context, callbacks }
    }
}

impl HookFrameSource for SkylineRawFrameHookEngineAdapter {
    fn observed_at(&self) -> OffsetDateTime {
        (self.callbacks.observed_at)(self.context.cast_const())
    }

    fn phase(&self) -> MatchPhase {
        (self.callbacks.phase)(self.context.cast_const())
    }

    fn stage(&self) -> Option<String> {
        (self.callbacks.stage)(self.context.cast_const())
    }

    fn ai_character(&self) -> Option<String> {
        (self.callbacks.ai_character)(self.context.cast_const())
    }

    fn opponent_identity(&self) -> OpponentIdentity {
        (self.callbacks.opponent_identity)(self.context.cast_const())
    }

    fn frame_tick(&self) -> RawFrameTick {
        (self.callbacks.frame_tick)(self.context.cast_const())
    }
}

impl crate::control::RuntimeHookInputTarget for SkylineRawFrameHookEngineAdapter {
    fn set_left_stick(&mut self, stick: StickPosition) {
        (self.callbacks.set_left_stick)(self.context, stick);
    }

    fn set_c_stick(&mut self, stick: Option<StickPosition>) {
        (self.callbacks.set_c_stick)(self.context, stick);
    }

    fn set_held_buttons(&mut self, buttons: &[DigitalButton]) {
        (self.callbacks.set_held_buttons)(self.context, buttons);
    }

    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]) {
        (self.callbacks.set_pressed_buttons)(self.context, buttons);
    }
}

impl RuntimeHookInputBuffer for SkylineRawFrameHookEngineAdapter {
    fn snapshot_input(&self) -> InputSample {
        (self.callbacks.snapshot_input)(self.context.cast_const())
    }
}

impl HookCallbackEventSink for SkylineRawFrameHookEngineAdapter {
    fn emit(&mut self, event: CoordinatorEvent) {
        (self.callbacks.emit_event)(self.context, event);
    }
}

#[derive(Clone, Copy)]
pub struct SkylineRawSemanticHookEngineAdapter {
    context: *mut c_void,
    callbacks: SkylineRawSemanticHookEngineCallbacks,
}

#[repr(C)]
pub struct SkylineRawSemanticHookOpaqueContext {
    pub header: SkylineOpaqueAiContextHeader,
    pub engine_context: *mut c_void,
    pub callbacks: SkylineRawSemanticHookEngineCallbacks,
    result: Option<Result<HookStubResult, PluginError>>,
}

impl SkylineRawSemanticHookOpaqueContext {
    pub fn update_interrupt(
        engine_context: *mut c_void,
        callbacks: SkylineRawSemanticHookEngineCallbacks,
    ) -> Self {
        Self {
            header: SkylineOpaqueAiContextHeader {
                abi: SkylineReplacementStubAbi::UpdateInterruptOpaqueAiContext,
                callback: skyline_update_interrupt_raw_semantic_context_callback,
                callback_context: core::ptr::null_mut(),
            },
            engine_context,
            callbacks,
            result: None,
        }
    }

    pub fn update_interrupt_for_typed_context<C: SkylineSemanticHookEngineContext>(
        engine_context: &mut C,
    ) -> Self {
        Self::update_interrupt(
            (engine_context as *mut C).cast(),
            SkylineRawSemanticHookEngineCallbacks::for_typed_context::<C>(),
        )
    }

    fn initialize_callback_context(&mut self) {
        self.header.callback_context = (self as *mut Self).cast();
    }

    pub fn as_opaque_ai_context_ptr(&mut self) -> *mut c_void {
        (self as *mut Self).cast()
    }

    pub fn take_result(&mut self) -> Option<Result<HookStubResult, PluginError>> {
        self.result.take()
    }
}

impl SkylineRawSemanticHookEngineAdapter {
    pub const unsafe fn from_raw_context_unchecked(
        context: *mut c_void,
        callbacks: SkylineRawSemanticHookEngineCallbacks,
    ) -> Self {
        Self { context, callbacks }
    }
}

impl HookSemanticSource for SkylineRawSemanticHookEngineAdapter {
    fn phase(&self) -> MatchPhase {
        (self.callbacks.phase)(self.context.cast_const())
    }

    fn stage(&self) -> Option<String> {
        (self.callbacks.stage)(self.context.cast_const())
    }

    fn ai_character(&self) -> Option<String> {
        (self.callbacks.ai_character)(self.context.cast_const())
    }

    fn opponent_identity(&self) -> OpponentIdentity {
        (self.callbacks.opponent_identity)(self.context.cast_const())
    }

    fn event_tick(&self) -> RawEventTick {
        (self.callbacks.event_tick)(self.context.cast_const())
    }
}

impl HookCallbackEventSink for SkylineRawSemanticHookEngineAdapter {
    fn emit(&mut self, event: CoordinatorEvent) {
        (self.callbacks.emit_event)(self.context, event);
    }
}

pub struct SkylineFrameHookEngineAdapter<C> {
    context: *mut C,
    observed_at: fn(&C) -> OffsetDateTime,
    phase: fn(&C) -> MatchPhase,
    stage: fn(&C) -> Option<String>,
    ai_character: fn(&C) -> Option<String>,
    opponent_identity: fn(&C) -> OpponentIdentity,
    frame_tick: fn(&C) -> RawFrameTick,
    snapshot_input: fn(&C) -> InputSample,
    set_left_stick: fn(&mut C, StickPosition),
    set_c_stick: fn(&mut C, Option<StickPosition>),
    set_held_buttons: fn(&mut C, &[DigitalButton]),
    set_pressed_buttons: fn(&mut C, &[DigitalButton]),
    emit_event: fn(&mut C, CoordinatorEvent),
}

impl<C> Clone for SkylineFrameHookEngineAdapter<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C> Copy for SkylineFrameHookEngineAdapter<C> {}

impl<C> SkylineFrameHookEngineAdapter<C> {
    pub fn new(
        context: &mut C,
        observed_at: fn(&C) -> OffsetDateTime,
        phase: fn(&C) -> MatchPhase,
        stage: fn(&C) -> Option<String>,
        ai_character: fn(&C) -> Option<String>,
        opponent_identity: fn(&C) -> OpponentIdentity,
        frame_tick: fn(&C) -> RawFrameTick,
        snapshot_input: fn(&C) -> InputSample,
        set_left_stick: fn(&mut C, StickPosition),
        set_c_stick: fn(&mut C, Option<StickPosition>),
        set_held_buttons: fn(&mut C, &[DigitalButton]),
        set_pressed_buttons: fn(&mut C, &[DigitalButton]),
        emit_event: fn(&mut C, CoordinatorEvent),
    ) -> Self {
        Self {
            context: (context as *mut C),
            observed_at,
            phase,
            stage,
            ai_character,
            opponent_identity,
            frame_tick,
            snapshot_input,
            set_left_stick,
            set_c_stick,
            set_held_buttons,
            set_pressed_buttons,
            emit_event,
        }
    }

    pub const unsafe fn from_raw_context_unchecked(
        context: *mut C,
        observed_at: fn(&C) -> OffsetDateTime,
        phase: fn(&C) -> MatchPhase,
        stage: fn(&C) -> Option<String>,
        ai_character: fn(&C) -> Option<String>,
        opponent_identity: fn(&C) -> OpponentIdentity,
        frame_tick: fn(&C) -> RawFrameTick,
        snapshot_input: fn(&C) -> InputSample,
        set_left_stick: fn(&mut C, StickPosition),
        set_c_stick: fn(&mut C, Option<StickPosition>),
        set_held_buttons: fn(&mut C, &[DigitalButton]),
        set_pressed_buttons: fn(&mut C, &[DigitalButton]),
        emit_event: fn(&mut C, CoordinatorEvent),
    ) -> Self {
        Self {
            context,
            observed_at,
            phase,
            stage,
            ai_character,
            opponent_identity,
            frame_tick,
            snapshot_input,
            set_left_stick,
            set_c_stick,
            set_held_buttons,
            set_pressed_buttons,
            emit_event,
        }
    }

    fn context_ref(&self) -> &C {
        unsafe { &*self.context }
    }

    fn context_mut(&mut self) -> &mut C {
        unsafe { &mut *self.context }
    }
}

impl<C> HookFrameSource for SkylineFrameHookEngineAdapter<C> {
    fn observed_at(&self) -> OffsetDateTime {
        (self.observed_at)(self.context_ref())
    }

    fn phase(&self) -> MatchPhase {
        (self.phase)(self.context_ref())
    }

    fn stage(&self) -> Option<String> {
        (self.stage)(self.context_ref())
    }

    fn ai_character(&self) -> Option<String> {
        (self.ai_character)(self.context_ref())
    }

    fn opponent_identity(&self) -> OpponentIdentity {
        (self.opponent_identity)(self.context_ref())
    }

    fn frame_tick(&self) -> RawFrameTick {
        (self.frame_tick)(self.context_ref())
    }
}

impl<C> crate::control::RuntimeHookInputTarget for SkylineFrameHookEngineAdapter<C> {
    fn set_left_stick(&mut self, stick: StickPosition) {
        (self.set_left_stick)(self.context_mut(), stick);
    }

    fn set_c_stick(&mut self, stick: Option<StickPosition>) {
        (self.set_c_stick)(self.context_mut(), stick);
    }

    fn set_held_buttons(&mut self, buttons: &[DigitalButton]) {
        (self.set_held_buttons)(self.context_mut(), buttons);
    }

    fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]) {
        (self.set_pressed_buttons)(self.context_mut(), buttons);
    }
}

impl<C> RuntimeHookInputBuffer for SkylineFrameHookEngineAdapter<C> {
    fn snapshot_input(&self) -> InputSample {
        (self.snapshot_input)(self.context_ref())
    }
}

impl<C> HookCallbackEventSink for SkylineFrameHookEngineAdapter<C> {
    fn emit(&mut self, event: CoordinatorEvent) {
        (self.emit_event)(self.context_mut(), event);
    }
}

pub struct SkylineSemanticHookEngineAdapter<C> {
    context: *mut C,
    phase: fn(&C) -> MatchPhase,
    stage: fn(&C) -> Option<String>,
    ai_character: fn(&C) -> Option<String>,
    opponent_identity: fn(&C) -> OpponentIdentity,
    event_tick: fn(&C) -> RawEventTick,
    emit_event: fn(&mut C, CoordinatorEvent),
}

impl<C> Clone for SkylineSemanticHookEngineAdapter<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C> Copy for SkylineSemanticHookEngineAdapter<C> {}

impl<C> SkylineSemanticHookEngineAdapter<C> {
    pub fn new(
        context: &mut C,
        phase: fn(&C) -> MatchPhase,
        stage: fn(&C) -> Option<String>,
        ai_character: fn(&C) -> Option<String>,
        opponent_identity: fn(&C) -> OpponentIdentity,
        event_tick: fn(&C) -> RawEventTick,
        emit_event: fn(&mut C, CoordinatorEvent),
    ) -> Self {
        Self {
            context: (context as *mut C),
            phase,
            stage,
            ai_character,
            opponent_identity,
            event_tick,
            emit_event,
        }
    }

    pub const unsafe fn from_raw_context_unchecked(
        context: *mut C,
        phase: fn(&C) -> MatchPhase,
        stage: fn(&C) -> Option<String>,
        ai_character: fn(&C) -> Option<String>,
        opponent_identity: fn(&C) -> OpponentIdentity,
        event_tick: fn(&C) -> RawEventTick,
        emit_event: fn(&mut C, CoordinatorEvent),
    ) -> Self {
        Self {
            context,
            phase,
            stage,
            ai_character,
            opponent_identity,
            event_tick,
            emit_event,
        }
    }

    fn context_ref(&self) -> &C {
        unsafe { &*self.context }
    }

    fn context_mut(&mut self) -> &mut C {
        unsafe { &mut *self.context }
    }
}

impl<C> HookSemanticSource for SkylineSemanticHookEngineAdapter<C> {
    fn phase(&self) -> MatchPhase {
        (self.phase)(self.context_ref())
    }

    fn stage(&self) -> Option<String> {
        (self.stage)(self.context_ref())
    }

    fn ai_character(&self) -> Option<String> {
        (self.ai_character)(self.context_ref())
    }

    fn opponent_identity(&self) -> OpponentIdentity {
        (self.opponent_identity)(self.context_ref())
    }

    fn event_tick(&self) -> RawEventTick {
        (self.event_tick)(self.context_ref())
    }
}

impl<C> HookCallbackEventSink for SkylineSemanticHookEngineAdapter<C> {
    fn emit(&mut self, event: CoordinatorEvent) {
        (self.emit_event)(self.context_mut(), event);
    }
}

fn take_hook_stub_result(
    result: Option<Result<HookStubResult, PluginError>>,
    stub_name: &'static str,
) -> Result<HookStubResult, PluginError> {
    result.ok_or(PluginError::SkylineReplacementStubDidNotProduceResult(stub_name))?
}

pub fn invoke_select_action_replacement_stub<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let mut invocation = SkylineFrameHookStubInvocation::new(source, target, sink);
    let mut header = invocation.select_action_header();

    unsafe {
        skyline_select_action_replacement_stub(
            (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
        );
    }

    take_hook_stub_result(
        invocation.take_result(),
        "skyline_select_action_replacement_stub",
    )
}

pub fn invoke_update_action_replacement_stub<S, T, E>(
    source: &S,
    target: &mut T,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let mut invocation = SkylineFrameHookStubInvocation::new(source, target, sink);
    let mut header = invocation.update_action_header();

    unsafe {
        skyline_update_action_replacement_stub(
            (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
        );
    }

    take_hook_stub_result(
        invocation.take_result(),
        "skyline_update_action_replacement_stub",
    )
}

pub fn invoke_update_interrupt_replacement_stub<S, E>(
    source: &S,
    sink: &mut E,
) -> Result<HookStubResult, PluginError>
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    let mut invocation = SkylineSemanticHookStubInvocation::new(source, sink);
    let mut header = invocation.update_interrupt_header();

    unsafe {
        skyline_update_interrupt_replacement_stub(
            (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
        );
    }

    take_hook_stub_result(
        invocation.take_result(),
        "skyline_update_interrupt_replacement_stub",
    )
}

pub fn invoke_select_action_replacement_stub_with_engine_adapter<C>(
    adapter: SkylineFrameHookEngineAdapter<C>,
) -> Result<HookStubResult, PluginError> {
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    invoke_select_action_replacement_stub(&source, &mut target, &mut sink)
}

pub fn invoke_update_action_replacement_stub_with_engine_adapter<C>(
    adapter: SkylineFrameHookEngineAdapter<C>,
) -> Result<HookStubResult, PluginError> {
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    invoke_update_action_replacement_stub(&source, &mut target, &mut sink)
}

#[cfg(target_arch = "aarch64")]
fn typed_frame_engine_adapter<C>(context: &mut C) -> SkylineFrameHookEngineAdapter<C>
where
    C: SkylineFrameHookEngineContext,
{
    SkylineFrameHookEngineAdapter::new(
        context,
        <C as SkylineFrameHookEngineContext>::observed_at,
        <C as SkylineFrameHookEngineContext>::phase,
        <C as SkylineFrameHookEngineContext>::stage,
        <C as SkylineFrameHookEngineContext>::ai_character,
        <C as SkylineFrameHookEngineContext>::opponent_identity,
        <C as SkylineFrameHookEngineContext>::frame_tick,
        <C as SkylineFrameHookEngineContext>::snapshot_input,
        <C as SkylineFrameHookEngineContext>::set_left_stick,
        <C as SkylineFrameHookEngineContext>::set_c_stick,
        <C as SkylineFrameHookEngineContext>::set_held_buttons,
        <C as SkylineFrameHookEngineContext>::set_pressed_buttons,
        <C as SkylineFrameHookEngineContext>::emit_event,
    )
}

#[cfg(target_arch = "aarch64")]
fn run_update_action_hook_stub_with_typed_frame_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineFrameHookEngineContext,
{
    let adapter = typed_frame_engine_adapter(context);
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    run_update_action_hook_stub_with_target(&source, &mut target, &mut sink)
}

pub fn invoke_update_interrupt_replacement_stub_with_engine_adapter<C>(
    adapter: SkylineSemanticHookEngineAdapter<C>,
) -> Result<HookStubResult, PluginError> {
    let source = adapter;
    let mut sink = adapter;
    invoke_update_interrupt_replacement_stub(&source, &mut sink)
}

pub fn invoke_select_action_replacement_stub_with_typed_frame_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineFrameHookEngineContext,
{
    let callbacks = SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>();
    unsafe {
        invoke_select_action_replacement_stub_with_raw_frame_context(
            (context as *mut C).cast(),
            callbacks,
        )
    }
}

pub fn invoke_select_action_replacement_stub_with_select_action_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineSelectActionEngineContext,
{
    invoke_select_action_replacement_stub_with_typed_frame_context(context)
}

pub fn invoke_update_action_replacement_stub_with_typed_frame_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineFrameHookEngineContext,
{
    let callbacks = SkylineRawFrameHookEngineCallbacks::for_typed_context::<C>();
    unsafe {
        invoke_update_action_replacement_stub_with_raw_frame_context(
            (context as *mut C).cast(),
            callbacks,
        )
    }
}

pub fn invoke_update_action_replacement_stub_with_update_action_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineUpdateActionEngineContext,
{
    invoke_update_action_replacement_stub_with_typed_frame_context(context)
}

pub fn invoke_update_interrupt_replacement_stub_with_typed_semantic_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineSemanticHookEngineContext,
{
    let callbacks = SkylineRawSemanticHookEngineCallbacks::for_typed_context::<C>();
    unsafe {
        invoke_update_interrupt_replacement_stub_with_raw_semantic_context(
            (context as *mut C).cast(),
            callbacks,
        )
    }
}

pub fn invoke_update_interrupt_replacement_stub_with_update_interrupt_context<C>(
    context: &mut C,
) -> Result<HookStubResult, PluginError>
where
    C: SkylineUpdateInterruptEngineContext,
{
    invoke_update_interrupt_replacement_stub_with_typed_semantic_context(context)
}

pub fn invoke_select_action_replacement_stub_with_owned_frame_context<S>(
    source: &S,
    input: InputSample,
) -> Result<SkylineOwnedFrameHookInvocationResult, PluginError>
where
    S: HookFrameSource,
{
    let mut context = SkylineOwnedFrameHookEngineContext::from_frame_source(source, input);
    let result = invoke_select_action_replacement_stub_with_select_action_context(&mut context)?;
    Ok(SkylineOwnedFrameHookInvocationResult { result, context })
}

pub fn invoke_update_action_replacement_stub_with_owned_frame_context<S>(
    source: &S,
    input: InputSample,
) -> Result<SkylineOwnedFrameHookInvocationResult, PluginError>
where
    S: HookFrameSource,
{
    let mut context = SkylineOwnedFrameHookEngineContext::from_frame_source(source, input);
    let result = invoke_update_action_replacement_stub_with_update_action_context(&mut context)?;
    Ok(SkylineOwnedFrameHookInvocationResult { result, context })
}

pub fn invoke_update_interrupt_replacement_stub_with_owned_semantic_context<S>(
    source: &S,
) -> Result<SkylineOwnedSemanticHookInvocationResult, PluginError>
where
    S: HookSemanticSource,
{
    let mut context = SkylineOwnedSemanticHookEngineContext::from_semantic_source(source);
    let result =
        invoke_update_interrupt_replacement_stub_with_update_interrupt_context(&mut context)?;
    Ok(SkylineOwnedSemanticHookInvocationResult { result, context })
}

pub unsafe fn invoke_select_action_replacement_stub_with_raw_frame_context(
    context: *mut c_void,
    callbacks: SkylineRawFrameHookEngineCallbacks,
) -> Result<HookStubResult, PluginError> {
    let mut opaque = SkylineRawFrameHookOpaqueContext::select_action(context, callbacks);
    opaque.initialize_callback_context();
    unsafe {
        skyline_select_action_replacement_stub(opaque.as_opaque_ai_context_ptr());
    }
    take_hook_stub_result(
        opaque.take_result(),
        "skyline_select_action_replacement_stub",
    )
}

pub unsafe fn invoke_update_action_replacement_stub_with_raw_frame_context(
    context: *mut c_void,
    callbacks: SkylineRawFrameHookEngineCallbacks,
) -> Result<HookStubResult, PluginError> {
    let mut opaque = SkylineRawFrameHookOpaqueContext::update_action(context, callbacks);
    opaque.initialize_callback_context();
    unsafe {
        skyline_update_action_replacement_stub(opaque.as_opaque_ai_context_ptr());
    }
    take_hook_stub_result(
        opaque.take_result(),
        "skyline_update_action_replacement_stub",
    )
}

pub unsafe fn invoke_update_interrupt_replacement_stub_with_raw_semantic_context(
    context: *mut c_void,
    callbacks: SkylineRawSemanticHookEngineCallbacks,
) -> Result<HookStubResult, PluginError> {
    let mut opaque = SkylineRawSemanticHookOpaqueContext::update_interrupt(context, callbacks);
    opaque.initialize_callback_context();
    unsafe {
        skyline_update_interrupt_replacement_stub(opaque.as_opaque_ai_context_ptr());
    }
    take_hook_stub_result(
        opaque.take_result(),
        "skyline_update_interrupt_replacement_stub",
    )
}

pub unsafe fn invoke_select_action_replacement_stub_with_owned_raw_frame_context(
    context: *mut c_void,
    callbacks: SkylineRawFrameHookEngineCallbacks,
) -> Result<SkylineOwnedFrameHookInvocationResult, PluginError> {
    let mut owned = unsafe { callbacks.snapshot_owned_context(context) };
    let result = invoke_select_action_replacement_stub_with_select_action_context(&mut owned)?;
    unsafe { callbacks.apply_owned_context(context, &owned) };
    Ok(SkylineOwnedFrameHookInvocationResult {
        result,
        context: owned,
    })
}

pub unsafe fn invoke_update_action_replacement_stub_with_owned_raw_frame_context(
    context: *mut c_void,
    callbacks: SkylineRawFrameHookEngineCallbacks,
) -> Result<SkylineOwnedFrameHookInvocationResult, PluginError> {
    let mut owned = unsafe { callbacks.snapshot_owned_context(context) };
    let result = invoke_update_action_replacement_stub_with_update_action_context(&mut owned)?;
    unsafe { callbacks.apply_owned_context(context, &owned) };
    Ok(SkylineOwnedFrameHookInvocationResult {
        result,
        context: owned,
    })
}

pub unsafe fn invoke_update_interrupt_replacement_stub_with_owned_raw_semantic_context(
    context: *mut c_void,
    callbacks: SkylineRawSemanticHookEngineCallbacks,
) -> Result<SkylineOwnedSemanticHookInvocationResult, PluginError> {
    let mut owned = unsafe { callbacks.snapshot_owned_context(context) };
    let result =
        invoke_update_interrupt_replacement_stub_with_update_interrupt_context(&mut owned)?;
    unsafe { callbacks.apply_owned_context(context, &owned) };
    Ok(SkylineOwnedSemanticHookInvocationResult {
        result,
        context: owned,
    })
}

pub unsafe fn invoke_requested_hook_replacement_stub_with_owned_raw_context(
    payload: SkylineRequestedRawHookContext,
) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
    match payload {
        SkylineRequestedRawHookContext::SelectActionFrame { context, callbacks } => {
            let invocation =
                unsafe { invoke_select_action_replacement_stub_with_owned_raw_frame_context(context, callbacks) }?;
            Ok(SkylineRequestedHookInvocationResult::Frame {
                kind: HookKind::SelectAction,
                invocation,
            })
        }
        SkylineRequestedRawHookContext::UpdateActionFrame { context, callbacks } => {
            let invocation =
                unsafe { invoke_update_action_replacement_stub_with_owned_raw_frame_context(context, callbacks) }?;
            Ok(SkylineRequestedHookInvocationResult::Frame {
                kind: HookKind::UpdateAction,
                invocation,
            })
        }
        SkylineRequestedRawHookContext::UpdateInterruptSemantic { context, callbacks } => {
            let invocation = unsafe {
                invoke_update_interrupt_replacement_stub_with_owned_raw_semantic_context(
                    context, callbacks,
                )
            }?;
            Ok(SkylineRequestedHookInvocationResult::Semantic {
                kind: HookKind::UpdateInterrupt,
                invocation,
            })
        }
    }
}

unsafe fn frame_invocation_context_mut<'a, S, T, E>(
    callback_context: *mut c_void,
) -> Option<&'a mut SkylineFrameHookStubInvocation<'a, S, T, E>> {
    unsafe { (callback_context as *mut SkylineFrameHookStubInvocation<'a, S, T, E>).as_mut() }
}

unsafe fn semantic_invocation_context_mut<'a, S, E>(
    callback_context: *mut c_void,
) -> Option<&'a mut SkylineSemanticHookStubInvocation<'a, S, E>> {
    unsafe { (callback_context as *mut SkylineSemanticHookStubInvocation<'a, S, E>).as_mut() }
}

unsafe fn raw_frame_opaque_context_mut<'a>(
    callback_context: *mut c_void,
) -> Option<&'a mut SkylineRawFrameHookOpaqueContext> {
    unsafe { (callback_context as *mut SkylineRawFrameHookOpaqueContext).as_mut() }
}

unsafe fn raw_semantic_opaque_context_mut<'a>(
    callback_context: *mut c_void,
) -> Option<&'a mut SkylineRawSemanticHookOpaqueContext> {
    unsafe { (callback_context as *mut SkylineRawSemanticHookOpaqueContext).as_mut() }
}

unsafe fn typed_frame_context_ref<'a, C: SkylineFrameHookEngineContext>(
    context: *const c_void,
) -> &'a C {
    unsafe { &*(context as *const C) }
}

unsafe fn typed_frame_context_mut<'a, C: SkylineFrameHookEngineContext>(
    context: *mut c_void,
) -> &'a mut C {
    unsafe { &mut *(context as *mut C) }
}

unsafe fn typed_semantic_context_ref<'a, C: SkylineSemanticHookEngineContext>(
    context: *const c_void,
) -> &'a C {
    unsafe { &*(context as *const C) }
}

unsafe fn typed_semantic_context_mut<'a, C: SkylineSemanticHookEngineContext>(
    context: *mut c_void,
) -> &'a mut C {
    unsafe { &mut *(context as *mut C) }
}

fn typed_frame_observed_at<C: SkylineFrameHookEngineContext>(context: *const c_void) -> OffsetDateTime {
    unsafe { typed_frame_context_ref::<C>(context) }.observed_at()
}

fn typed_frame_phase<C: SkylineFrameHookEngineContext>(context: *const c_void) -> MatchPhase {
    unsafe { typed_frame_context_ref::<C>(context) }.phase()
}

fn typed_frame_stage<C: SkylineFrameHookEngineContext>(context: *const c_void) -> Option<String> {
    unsafe { typed_frame_context_ref::<C>(context) }.stage()
}

fn typed_frame_ai_character<C: SkylineFrameHookEngineContext>(context: *const c_void) -> Option<String> {
    unsafe { typed_frame_context_ref::<C>(context) }.ai_character()
}

fn typed_frame_opponent_identity<C: SkylineFrameHookEngineContext>(context: *const c_void) -> OpponentIdentity {
    unsafe { typed_frame_context_ref::<C>(context) }.opponent_identity()
}

fn typed_frame_tick<C: SkylineFrameHookEngineContext>(context: *const c_void) -> RawFrameTick {
    unsafe { typed_frame_context_ref::<C>(context) }.frame_tick()
}

fn typed_frame_snapshot_input<C: SkylineFrameHookEngineContext>(context: *const c_void) -> InputSample {
    unsafe { typed_frame_context_ref::<C>(context) }.snapshot_input()
}

fn typed_frame_set_left_stick<C: SkylineFrameHookEngineContext>(context: *mut c_void, stick: StickPosition) {
    unsafe { typed_frame_context_mut::<C>(context) }.set_left_stick(stick);
}

fn typed_frame_set_c_stick<C: SkylineFrameHookEngineContext>(context: *mut c_void, stick: Option<StickPosition>) {
    unsafe { typed_frame_context_mut::<C>(context) }.set_c_stick(stick);
}

fn typed_frame_set_held_buttons<C: SkylineFrameHookEngineContext>(context: *mut c_void, buttons: &[DigitalButton]) {
    unsafe { typed_frame_context_mut::<C>(context) }.set_held_buttons(buttons);
}

fn typed_frame_set_pressed_buttons<C: SkylineFrameHookEngineContext>(
    context: *mut c_void,
    buttons: &[DigitalButton],
) {
    unsafe { typed_frame_context_mut::<C>(context) }.set_pressed_buttons(buttons);
}

fn typed_frame_emit_event<C: SkylineFrameHookEngineContext>(context: *mut c_void, event: CoordinatorEvent) {
    unsafe { typed_frame_context_mut::<C>(context) }.emit_event(event);
}

fn typed_semantic_phase<C: SkylineSemanticHookEngineContext>(context: *const c_void) -> MatchPhase {
    unsafe { typed_semantic_context_ref::<C>(context) }.phase()
}

fn typed_semantic_stage<C: SkylineSemanticHookEngineContext>(context: *const c_void) -> Option<String> {
    unsafe { typed_semantic_context_ref::<C>(context) }.stage()
}

fn typed_semantic_ai_character<C: SkylineSemanticHookEngineContext>(context: *const c_void) -> Option<String> {
    unsafe { typed_semantic_context_ref::<C>(context) }.ai_character()
}

fn typed_semantic_opponent_identity<C: SkylineSemanticHookEngineContext>(
    context: *const c_void,
) -> OpponentIdentity {
    unsafe { typed_semantic_context_ref::<C>(context) }.opponent_identity()
}

fn typed_semantic_event_tick<C: SkylineSemanticHookEngineContext>(context: *const c_void) -> RawEventTick {
    unsafe { typed_semantic_context_ref::<C>(context) }.event_tick()
}

fn typed_semantic_emit_event<C: SkylineSemanticHookEngineContext>(context: *mut c_void, event: CoordinatorEvent) {
    unsafe { typed_semantic_context_mut::<C>(context) }.emit_event(event);
}

unsafe extern "C" fn skyline_select_action_stub_callback<S, T, E>(
    callback_context: *mut c_void,
) -> bool
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let Some(invocation) = (unsafe { frame_invocation_context_mut::<S, T, E>(callback_context) }) else {
        return false;
    };

    let result = run_select_action_hook_stub_with_target(invocation.source, invocation.target, invocation.sink);
    let ok = result.is_ok();
    invocation.result = Some(result);
    ok
}

unsafe extern "C" fn skyline_update_action_stub_callback<S, T, E>(
    callback_context: *mut c_void,
) -> bool
where
    S: HookFrameSource,
    T: RuntimeHookInputBuffer,
    E: HookCallbackEventSink,
{
    let Some(invocation) = (unsafe { frame_invocation_context_mut::<S, T, E>(callback_context) }) else {
        return false;
    };

    let result = run_update_action_hook_stub_with_target(invocation.source, invocation.target, invocation.sink);
    let ok = result.is_ok();
    invocation.result = Some(result);
    ok
}

unsafe extern "C" fn skyline_update_interrupt_stub_callback<S, E>(
    callback_context: *mut c_void,
) -> bool
where
    S: HookSemanticSource,
    E: HookCallbackEventSink,
{
    let Some(invocation) = (unsafe { semantic_invocation_context_mut::<S, E>(callback_context) }) else {
        return false;
    };

    let result = run_update_interrupt_hook_stub(invocation.source, invocation.sink);
    let ok = result.is_ok();
    invocation.result = Some(result);
    ok
}

unsafe extern "C" fn skyline_select_action_raw_frame_context_callback(
    callback_context: *mut c_void,
) -> bool {
    let Some(context) = (unsafe { raw_frame_opaque_context_mut(callback_context) }) else {
        return false;
    };

    let adapter = unsafe {
        SkylineRawFrameHookEngineAdapter::from_raw_context_unchecked(
            context.engine_context,
            context.callbacks,
        )
    };
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;

    let result = run_select_action_hook_stub_with_target(&source, &mut target, &mut sink);
    let ok = result.is_ok();
    context.result = Some(result);
    ok
}

unsafe extern "C" fn skyline_update_action_raw_frame_context_callback(
    callback_context: *mut c_void,
) -> bool {
    let Some(context) = (unsafe { raw_frame_opaque_context_mut(callback_context) }) else {
        return false;
    };

    let adapter = unsafe {
        SkylineRawFrameHookEngineAdapter::from_raw_context_unchecked(
            context.engine_context,
            context.callbacks,
        )
    };
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    let frame_index = source.frame_tick().frame_index;

    append_live_update_action_frame_trace(
        frame_index,
        "raw callback: before run_update_action_hook_stub_with_target",
    );

    let result = run_update_action_hook_stub_with_target(&source, &mut target, &mut sink);
    let ok = result.is_ok();
    append_live_update_action_frame_trace(
        frame_index,
        format!("raw callback: after run_update_action_hook_stub_with_target ok={ok}"),
    );
    context.result = Some(result);
    ok
}

unsafe extern "C" fn skyline_update_interrupt_raw_semantic_context_callback(
    callback_context: *mut c_void,
) -> bool {
    let Some(context) = (unsafe { raw_semantic_opaque_context_mut(callback_context) }) else {
        return false;
    };

    let adapter = unsafe {
        SkylineRawSemanticHookEngineAdapter::from_raw_context_unchecked(
            context.engine_context,
            context.callbacks,
        )
    };
    let source = adapter;
    let mut sink = adapter;

    let result = run_update_interrupt_hook_stub(&source, &mut sink);
    let ok = result.is_ok();
    context.result = Some(result);
    ok
}

pub unsafe fn invoke_registered_select_action_raw_engine_callbacks(
    engine_context: *mut c_void,
) -> Result<HookStubResult, PluginError> {
    let callbacks = registered_select_action_raw_engine_callbacks()
        .ok_or(PluginError::RequestedHookEngineCallbacksNotRegistered(HookKind::SelectAction))?;
    let adapter = unsafe {
        SkylineRawFrameHookEngineAdapter::from_raw_context_unchecked(engine_context, callbacks)
    };
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    run_select_action_hook_stub_with_target(
        &source,
        &mut target,
        &mut sink,
    )
}

pub unsafe fn invoke_registered_update_action_raw_engine_callbacks(
    engine_context: *mut c_void,
) -> Result<HookStubResult, PluginError> {
    let callbacks = registered_update_action_raw_engine_callbacks()
        .ok_or(PluginError::RequestedHookEngineCallbacksNotRegistered(HookKind::UpdateAction))?;
    let adapter = unsafe {
        SkylineRawFrameHookEngineAdapter::from_raw_context_unchecked(engine_context, callbacks)
    };
    let source = adapter;
    let mut target = adapter;
    let mut sink = adapter;
    run_update_action_hook_stub_with_target(
        &source,
        &mut target,
        &mut sink,
    )
}

pub unsafe fn invoke_registered_update_interrupt_raw_engine_callbacks(
    engine_context: *mut c_void,
) -> Result<HookStubResult, PluginError> {
    let callbacks = registered_update_interrupt_raw_engine_callbacks().ok_or(
        PluginError::RequestedHookEngineCallbacksNotRegistered(HookKind::UpdateInterrupt),
    )?;
    let adapter = unsafe {
        SkylineRawSemanticHookEngineAdapter::from_raw_context_unchecked(engine_context, callbacks)
    };
    let source = adapter;
    let mut sink = adapter;
    run_update_interrupt_hook_stub(&source, &mut sink)
}

pub unsafe fn invoke_requested_hook_with_registered_engine_callbacks(
    kind: HookKind,
    engine_context: *mut c_void,
) -> Result<SkylineRequestedHookInvocationResult, PluginError> {
    match kind {
        HookKind::SelectAction => Ok(SkylineRequestedHookInvocationResult::Frame {
            kind,
            invocation: SkylineOwnedFrameHookInvocationResult {
                result: unsafe { invoke_registered_select_action_raw_engine_callbacks(engine_context) }?,
                context: unsafe {
                    registered_select_action_raw_engine_callbacks()
                        .ok_or(PluginError::RequestedHookEngineCallbacksNotRegistered(kind))?
                        .snapshot_owned_context(engine_context)
                },
            },
        }),
        HookKind::UpdateAction => Ok(SkylineRequestedHookInvocationResult::Frame {
            kind,
            invocation: SkylineOwnedFrameHookInvocationResult {
                result: unsafe { invoke_registered_update_action_raw_engine_callbacks(engine_context) }?,
                context: unsafe {
                    registered_update_action_raw_engine_callbacks()
                        .ok_or(PluginError::RequestedHookEngineCallbacksNotRegistered(kind))?
                        .snapshot_owned_context(engine_context)
                },
            },
        }),
        HookKind::UpdateInterrupt => Ok(SkylineRequestedHookInvocationResult::Semantic {
            kind,
            invocation: SkylineOwnedSemanticHookInvocationResult {
                result: unsafe { invoke_registered_update_interrupt_raw_engine_callbacks(engine_context) }?,
                context: unsafe {
                    registered_update_interrupt_raw_engine_callbacks()
                        .ok_or(PluginError::RequestedHookEngineCallbacksNotRegistered(kind))?
                        .snapshot_owned_context(engine_context)
                },
            },
        }),
        HookKind::Main => Err(PluginError::RequestedHookEngineCallbacksNotRegistered(kind)),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skyline_select_action_replacement_stub(opaque_ai_context: *mut c_void) {
    if unsafe {
        dispatch_skyline_opaque_ai_context(
            opaque_ai_context,
            SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
        )
    } {
        return;
    }

    let ctx_addr = opaque_ai_context as usize;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let opaque_ai_context = ctx_addr as *mut c_void;
        set_crash_breadcrumb(10); // entered select_action
        note_live_hook_summary_select_action_entry();
        append_live_aux_hook_trace(format!(
            "select_action: replacement entry callbacks_registered={}",
            registered_select_action_raw_engine_callbacks().is_some()
        ));
        if !DIAGNOSTIC_SKIP_SELECT_ACTION_CALLBACKS.load(Ordering::Relaxed) {
            let result = unsafe { invoke_registered_select_action_raw_engine_callbacks(opaque_ai_context) };
            append_live_aux_hook_trace(format!(
                "select_action: registered callback invoke ok={}",
                result.is_ok()
            ));
        }
    }));
    if result.is_err() {
        note_live_hook_summary_panic_caught();
    }

    #[cfg(target_arch = "aarch64")]
    {
        append_live_aux_hook_trace("select_action: before original");
        let forwarded = unsafe { call_original_select_action_hook(opaque_ai_context.cast()) };
        append_live_aux_hook_trace(format!(
            "select_action: after original forwarded={forwarded}"
        ));
    }
}

#[cfg(target_arch = "aarch64")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skyline_update_action_replacement_stub(
    opaque_ai_context: *mut c_void,
) -> SkylineAarch64IndirectL2cValue {
    if unsafe {
        dispatch_skyline_opaque_ai_context(
            opaque_ai_context,
            SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
        )
    } {
        return SkylineAarch64IndirectL2cValue::default();
    }

    // Call original trampoline first (preserves original AI behavior).
    let original_result = match unsafe { call_original_update_action_hook(opaque_ai_context.cast()) } {
        Some(result) => result,
        None => return SkylineAarch64IndirectL2cValue::default(),
    };

    // Diagnostic mode dispatch (0=Disabled, 1=SkipCallbacks,
    // 2=OwnedInvokeNoWriteback, 3=OwnedInvokeWithWriteback).
    let mode = DIAGNOSTIC_UPDATE_ACTION_MODE.load(Ordering::Relaxed);
    if mode == 0 {
        return original_result;
    }

    set_crash_breadcrumb(1);
    // Build #23: removed per-frame flush_crash_breadcrumb(). The Build #12 theory that
    // sync_all() was required for stability was invalidated — the freezes were caused by
    // the stale duplicate NRO, not missing sync_all. Breadcrumb is still flushed
    // periodically via maybe_flush_live_hook_summary() at log2 thresholds.
    note_live_hook_summary_update_action_entry();

    if mode == 1 {
        set_crash_breadcrumb(0);
        return original_result;
    }

    // Modes 2-3: owned-context pipeline.
    let ctx_addr = opaque_ai_context as usize;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let opaque_ai_context = ctx_addr as *mut c_void;

        set_crash_breadcrumb(2);

        let callbacks = match registered_update_action_raw_engine_callbacks() {
            Some(cb) => cb,
            None => return,
        };

        if DIAGNOSTIC_SKIP_OWNED_CONTEXT_SNAPSHOT.load(Ordering::Relaxed) {
            set_crash_breadcrumb(0);
            return;
        }

        // Snapshot game state into an owned Rust struct.
        set_crash_breadcrumb(5);
        let mut owned = unsafe { callbacks.snapshot_owned_context(opaque_ai_context) };
        set_crash_breadcrumb(6);

        let frame_index = owned.frame_tick.frame_index;
        note_live_hook_summary_update_action_snapshot(frame_index);

        // Duplicate-frame gating: only process each frame once globally.
        if !should_process_live_update_action_frame_globally(frame_index) {
            set_crash_breadcrumb(0);
            return;
        }

        if DIAGNOSTIC_SKIP_OWNED_CONTEXT_INVOKE.load(Ordering::Relaxed) {
            set_crash_breadcrumb(0);
            return;
        }

        // Build #26: send observation to a background drain thread via mpsc
        // channel. The bridge Mutex is never touched from the hot-path thread.
        set_crash_breadcrumb(7);
        note_live_hook_summary_update_action_owned_invoke();
        let observation = crate::observer::MatchObservation {
            observed_at: owned.observed_at,
            phase: owned.phase,
            stage: owned.stage.clone(),
            ai_character: owned.ai_character.clone(),
            opponent_identity: owned.opponent_identity.clone(),
            tick: owned.frame_tick.clone(),
        };
        send_observation_to_drain(observation);

        // Mode 3: write back AI-computed inputs to game memory.
        if mode == 3 && !DIAGNOSTIC_SKIP_OWNED_CONTEXT_SNAPSHOT.load(Ordering::Relaxed) {
            set_crash_breadcrumb(8);
            unsafe { callbacks.apply_owned_context(opaque_ai_context, &owned) };
        }

        set_crash_breadcrumb(0);
    }));

    original_result
}

#[cfg(not(target_arch = "aarch64"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skyline_update_action_replacement_stub(opaque_ai_context: *mut c_void) {
    if unsafe {
        dispatch_skyline_opaque_ai_context(
            opaque_ai_context,
            SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
        )
    } {
        return;
    }

    let _ = unsafe { invoke_registered_update_action_raw_engine_callbacks(opaque_ai_context) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skyline_update_interrupt_replacement_stub(
    opaque_ai_context: *mut c_void,
) {
    if unsafe {
        dispatch_skyline_opaque_ai_context(
            opaque_ai_context,
            SkylineReplacementStubAbi::UpdateInterruptOpaqueAiContext,
        )
    } {
        return;
    }

    let ctx_addr = opaque_ai_context as usize;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let opaque_ai_context = ctx_addr as *mut c_void;
        set_crash_breadcrumb(20); // entered update_interrupt
        note_live_hook_summary_update_interrupt_entry();
        append_live_aux_hook_trace(format!(
            "update_interrupt: replacement entry callbacks_registered={}",
            registered_update_interrupt_raw_engine_callbacks().is_some()
        ));
        if !DIAGNOSTIC_SKIP_UPDATE_INTERRUPT_CALLBACKS.load(Ordering::Relaxed) {
            let result = unsafe { invoke_registered_update_interrupt_raw_engine_callbacks(opaque_ai_context) };
            append_live_aux_hook_trace(format!(
                "update_interrupt: registered callback invoke ok={}",
                result.is_ok()
            ));
        }
    }));
    if result.is_err() {
        note_live_hook_summary_panic_caught();
    }

    #[cfg(target_arch = "aarch64")]
    {
        append_live_aux_hook_trace("update_interrupt: before original");
        let forwarded = unsafe { call_original_update_interrupt_hook(opaque_ai_context.cast()) };
        append_live_aux_hook_trace(format!(
            "update_interrupt: after original forwarded={forwarded}"
        ));
    }
}

pub fn replacement_stub_address_by_export_name(export_name: &str) -> Option<usize> {
    match export_name {
        "skyline_select_action_replacement_stub" => {
            Some(skyline_select_action_replacement_stub as *const () as usize)
        }
        "skyline_update_action_replacement_stub" => {
            Some(skyline_update_action_replacement_stub as *const () as usize)
        }
        "skyline_update_interrupt_replacement_stub" => {
            Some(skyline_update_interrupt_replacement_stub as *const () as usize)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use adaptive_core::{
        habits::HabitKind,
        identity::{OpponentIdentity, PlayerSlot},
        state_signals::{JsonStateSignalStore, StateSignalManifest, StateSignalOffset, StateSignalRegion},
        telemetry::{
            CombatantId, DigitalButton, FacingDirection, InputSample, Situation, StageRegion,
            StickPosition,
        },
    };
    use time::macros::datetime;

    use crate::{
        RawEventTick, RawFighterState, RawFrameTick, RawSemanticEvent,
        config::PluginConfig,
        coordinator::{CoordinatorEvent, MatchPhase},
        hook_bridge::{
            GLOBAL_HOOK_BRIDGE_TEST_MUTEX, HookFrameSource, HookSemanticSource,
            configure_global_hook_bridge,
            ingest_global_frame_with_runtime_suggestion,
        },
        hook_callback::HookCallbackEventSink,
        hooks::SkylineReplacementStubAbi,
    };

    use super::{
        RequestedHookEngineCallbackRegistrationError, RequestedHookEngineCallbacks,
        clear_select_action_raw_engine_callbacks, clear_update_action_raw_engine_callbacks,
        clear_requested_hook_engine_callbacks,
        clear_update_interrupt_raw_engine_callbacks,
        reset_live_update_action_frame_dispatch,
        reset_live_update_action_global_frame_dispatch,
        should_process_live_update_action_frame, should_process_live_update_action_frame_globally,
        LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE,
        SkylineFrameHookEngineAdapter, SkylineFrameHookStubInvocation, SkylineOpaqueAiContextHeader,
        SkylineFrameHookEngineContext, SkylineSemanticHookEngineContext,
        SkylineOwnedFrameHookEngineContext, SkylineOwnedSemanticHookEngineContext,
        register_requested_hook_engine_callbacks,
        register_select_action_raw_engine_callbacks, register_update_action_raw_engine_callbacks,
        register_update_interrupt_raw_engine_callbacks,
        requested_hook_engine_callbacks_registered,
        SkylineRawFrameHookEngineCallbacks, SkylineRawSemanticHookEngineCallbacks,
        SkylineSemanticHookEngineAdapter, SkylineSemanticHookStubInvocation,
        dispatch_skyline_opaque_ai_context, invoke_select_action_replacement_stub,
        invoke_select_action_replacement_stub_with_engine_adapter,
        invoke_select_action_replacement_stub_with_raw_frame_context,
        invoke_update_action_replacement_stub_with_update_action_context,
        invoke_select_action_replacement_stub_with_typed_frame_context,
        invoke_update_action_replacement_stub, invoke_update_interrupt_replacement_stub,
        invoke_update_action_replacement_stub_with_engine_adapter,
        invoke_update_action_replacement_stub_with_owned_frame_context,
        invoke_requested_hook_replacement_stub_with_owned_raw_context,
        invoke_update_action_replacement_stub_with_owned_raw_frame_context,
        invoke_update_action_replacement_stub_with_raw_frame_context,
        invoke_update_action_replacement_stub_with_typed_frame_context,
        invoke_update_interrupt_replacement_stub_with_engine_adapter,
        invoke_update_interrupt_replacement_stub_with_owned_semantic_context,
        invoke_update_interrupt_replacement_stub_with_owned_raw_semantic_context,
        invoke_update_interrupt_replacement_stub_with_raw_semantic_context,
        invoke_update_interrupt_replacement_stub_with_update_interrupt_context,
        invoke_update_interrupt_replacement_stub_with_typed_semantic_context,
        replacement_stub_address_by_export_name, skyline_select_action_replacement_stub,
        SkylineRequestedRawHookContext,
        skyline_update_action_replacement_stub,
        skyline_update_interrupt_replacement_stub,
    };

    static CALLBACK_COUNTER: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn test_callback(_context: *mut core::ffi::c_void) -> bool {
        CALLBACK_COUNTER.fetch_add(1, Ordering::SeqCst);
        true
    }

    #[test]
    fn replacement_stub_address_resolver_returns_known_exports() {
        assert!(
            replacement_stub_address_by_export_name("skyline_select_action_replacement_stub")
                .is_some()
        );
        assert!(
            replacement_stub_address_by_export_name("skyline_update_action_replacement_stub")
                .is_some()
        );
        assert!(
            replacement_stub_address_by_export_name("skyline_update_interrupt_replacement_stub")
                .is_some()
        );
        assert!(replacement_stub_address_by_export_name("missing").is_none());
    }

    #[test]
    fn dispatch_rejects_null_context() {
        let handled = unsafe {
            dispatch_skyline_opaque_ai_context(
                core::ptr::null_mut(),
                SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
            )
        };

        assert!(!handled);
    }

    #[test]
    fn dispatch_rejects_mismatched_abi() {
        CALLBACK_COUNTER.store(0, Ordering::SeqCst);
        let mut header = SkylineOpaqueAiContextHeader {
            abi: SkylineReplacementStubAbi::UpdateActionOpaqueAiContext,
            callback: test_callback,
            callback_context: core::ptr::null_mut(),
        };

        let handled = unsafe {
            dispatch_skyline_opaque_ai_context(
                (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
                SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
            )
        };

        assert!(!handled);
        assert_eq!(CALLBACK_COUNTER.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn replacement_stub_dispatches_matching_context_header() {
        CALLBACK_COUNTER.store(0, Ordering::SeqCst);
        let mut header = SkylineOpaqueAiContextHeader {
            abi: SkylineReplacementStubAbi::SelectActionOpaqueAiContext,
            callback: test_callback,
            callback_context: core::ptr::null_mut(),
        };

        unsafe {
            skyline_select_action_replacement_stub(
                (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
            );
        }

        assert_eq!(CALLBACK_COUNTER.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn select_action_replacement_stub_runs_hook_stub_invocation() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let frame_source = frame_source(1);
        let mut target = idle_input();
        let mut sink = VecEventSink::default();
        let mut invocation =
            SkylineFrameHookStubInvocation::new(&frame_source, &mut target, &mut sink);
        let mut header = invocation.select_action_header();

        unsafe {
            skyline_select_action_replacement_stub(
                (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
            );
        }

        let result = invocation
            .take_result()
            .expect("stored result")
            .expect("successful hook stub");
        assert_eq!(result.kind, crate::hooks::HookKind::SelectAction);
        assert!(result.handled());
    }

    #[test]
    fn update_interrupt_replacement_stub_runs_hook_stub_invocation() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let semantic_source = MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index: 10,
                observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        };
        let mut sink = VecEventSink::default();
        let mut invocation = SkylineSemanticHookStubInvocation::new(&semantic_source, &mut sink);
        let mut header = invocation.update_interrupt_header();

        unsafe {
            skyline_update_interrupt_replacement_stub(
                (&mut header as *mut SkylineOpaqueAiContextHeader).cast(),
            );
        }

        let result = invocation
            .take_result()
            .expect("stored result")
            .expect("successful semantic hook stub");
        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
    }

    #[test]
    fn owned_frame_engine_context_copies_frame_source_snapshot() {
        let source = frame_source(42);
        let context = SkylineOwnedFrameHookEngineContext::from_frame_source(&source, idle_input());

        assert_eq!(context.observed_at, source.observed_at);
        assert_eq!(context.phase, source.phase);
        assert_eq!(context.stage, source.stage);
        assert_eq!(context.ai_character, source.ai_character);
        assert_eq!(context.opponent_identity, source.opponent_identity);
        assert_eq!(context.frame_tick, source.tick);
        assert!(context.emitted_events().is_empty());
    }

    #[test]
    fn update_action_replacement_stub_runs_with_owned_frame_engine_context() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = SkylineOwnedFrameHookEngineContext::from_frame_source(
            &frame_source(available_at_frame),
            idle_input(),
        );

        let result = invoke_update_action_replacement_stub_with_update_action_context(&mut context)
            .expect("invoke update_action stub");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(
            !context.input.pressed_buttons.is_empty(),
            "expected owned frame context input to be mutated by runtime control"
        );
    }

    #[test]
    fn update_interrupt_replacement_stub_runs_with_owned_semantic_engine_context() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("lock global bridge");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context =
            SkylineOwnedSemanticHookEngineContext::from_semantic_source(&semantic_source(129));
        let result =
            invoke_update_interrupt_replacement_stub_with_update_interrupt_context(&mut context)
                .expect("invoke update_interrupt stub");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
    }

    #[test]
    fn owned_frame_invocation_helper_returns_mutated_context() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let invocation = invoke_update_action_replacement_stub_with_owned_frame_context(
            &frame_source(available_at_frame),
            idle_input(),
        )
        .expect("owned frame invocation");

        assert_eq!(invocation.result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(
            !invocation.context.input.pressed_buttons.is_empty(),
            "expected owned invocation helper to return runtime-mutated input"
        );
    }

    #[test]
    fn owned_semantic_invocation_helper_returns_emitted_events() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let invocation =
            invoke_update_interrupt_replacement_stub_with_owned_semantic_context(&semantic_source(
                129,
            ))
            .expect("owned semantic invocation");

        assert_eq!(invocation.result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(
            !invocation.context.emitted_events().is_empty(),
            "expected semantic invocation helper to capture emitted events"
        );
    }

    #[test]
    fn raw_owned_frame_invocation_helper_writes_back_to_engine_context() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        let invocation = unsafe {
            invoke_update_action_replacement_stub_with_owned_raw_frame_context(
                (&mut context as *mut MockFrameEngineContext).cast(),
                raw_frame_engine_callbacks(),
            )
        }
        .expect("owned raw frame invocation");

        assert_eq!(invocation.result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(
            !invocation.context.input.pressed_buttons.is_empty(),
            "expected owned raw invocation helper to capture mutated input"
        );
        assert!(
            !context.input.pressed_buttons.is_empty(),
            "expected owned raw invocation helper to write back to the original engine context"
        );
    }

    #[test]
    fn raw_owned_semantic_invocation_helper_writes_back_events_to_engine_context() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockSemanticEngineContext::new(semantic_source(129));
        let invocation = unsafe {
            invoke_update_interrupt_replacement_stub_with_owned_raw_semantic_context(
                (&mut context as *mut MockSemanticEngineContext).cast(),
                raw_semantic_engine_callbacks(),
            )
        }
        .expect("owned raw semantic invocation");

        assert_eq!(invocation.result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(
            !invocation.context.emitted_events().is_empty(),
            "expected owned raw semantic invocation helper to capture emitted events"
        );
        assert!(
            !context.events.is_empty(),
            "expected owned raw semantic invocation helper to write emitted events back to the original engine context"
        );
    }

    #[test]
    fn requested_raw_frame_invocation_helper_dispatches_update_action_and_writes_back() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        let invocation = unsafe {
            invoke_requested_hook_replacement_stub_with_owned_raw_context(
                SkylineRequestedRawHookContext::UpdateActionFrame {
                    context: (&mut context as *mut MockFrameEngineContext).cast(),
                    callbacks: raw_frame_engine_callbacks(),
                },
            )
        }
        .expect("requested raw frame invocation");

        assert_eq!(invocation.kind(), crate::hooks::HookKind::UpdateAction);
        assert_eq!(
            invocation.hook_result().kind,
            crate::hooks::HookKind::UpdateAction
        );
        assert!(
            !context.input.pressed_buttons.is_empty(),
            "expected unified requested raw frame helper to write back runtime-mutated input"
        );
    }

    #[test]
    fn requested_raw_semantic_invocation_helper_dispatches_update_interrupt_and_writes_back() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockSemanticEngineContext::new(semantic_source(129));
        let invocation = unsafe {
            invoke_requested_hook_replacement_stub_with_owned_raw_context(
                SkylineRequestedRawHookContext::UpdateInterruptSemantic {
                    context: (&mut context as *mut MockSemanticEngineContext).cast(),
                    callbacks: raw_semantic_engine_callbacks(),
                },
            )
        }
        .expect("requested raw semantic invocation");

        assert_eq!(invocation.kind(), crate::hooks::HookKind::UpdateInterrupt);
        assert_eq!(
            invocation.hook_result().kind,
            crate::hooks::HookKind::UpdateInterrupt
        );
        assert!(
            !context.events.is_empty(),
            "expected unified requested raw semantic helper to write emitted events back to the original engine context"
        );
    }

    #[test]
    fn select_action_replacement_stub_falls_back_to_registered_raw_engine_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        register_select_action_raw_engine_callbacks(raw_frame_engine_callbacks());

        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());
        unsafe {
            skyline_select_action_replacement_stub((&mut context as *mut MockFrameEngineContext).cast());
        }

        clear_select_action_raw_engine_callbacks();

        assert!(
            !context.events.is_empty(),
            "expected coordinator events to be emitted through registered callbacks"
        );
    }

    #[test]
    fn requested_hook_engine_callbacks_register_and_clear_by_kind() {
        clear_requested_hook_engine_callbacks(crate::hooks::HookKind::SelectAction);
        assert!(!requested_hook_engine_callbacks_registered(
            crate::hooks::HookKind::SelectAction
        ));

        register_requested_hook_engine_callbacks(
            crate::hooks::HookKind::SelectAction,
            RequestedHookEngineCallbacks::Frame(raw_frame_engine_callbacks()),
        )
        .expect("register select-action frame callbacks");

        assert!(requested_hook_engine_callbacks_registered(
            crate::hooks::HookKind::SelectAction
        ));

        clear_requested_hook_engine_callbacks(crate::hooks::HookKind::SelectAction);
        assert!(!requested_hook_engine_callbacks_registered(
            crate::hooks::HookKind::SelectAction
        ));
    }

    #[test]
    fn requested_hook_engine_callbacks_validate_expected_callback_shape() {
        let error = register_requested_hook_engine_callbacks(
            crate::hooks::HookKind::UpdateInterrupt,
            RequestedHookEngineCallbacks::Frame(raw_frame_engine_callbacks()),
        )
        .expect_err("semantic hook should reject frame callbacks");
        assert_eq!(
            error,
            RequestedHookEngineCallbackRegistrationError::SemanticCallbacksRequired
        );

        let error = register_requested_hook_engine_callbacks(
            crate::hooks::HookKind::Main,
            RequestedHookEngineCallbacks::Semantic(raw_semantic_engine_callbacks()),
        )
        .expect_err("lifecycle hook should reject engine callbacks");
        assert_eq!(
            error,
            RequestedHookEngineCallbackRegistrationError::LifecycleHookDoesNotUseEngineCallbacks
        );
    }

    #[test]
    fn update_action_replacement_stub_falls_back_to_registered_raw_engine_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        register_update_action_raw_engine_callbacks(raw_frame_engine_callbacks());

        let available_at_frame = ingest_global_frame_with_runtime_suggestion(&frame_source(1))
            .expect("schedule suggestion")
            .runtime_suggestion
            .and_then(|suggestion| suggestion.available_at_frame)
            .expect("available frame");

        let mut context = MockFrameEngineContext::new(frame_source(available_at_frame), idle_input());
        unsafe {
            skyline_update_action_replacement_stub((&mut context as *mut MockFrameEngineContext).cast());
        }

        clear_update_action_raw_engine_callbacks();

        assert!(
            !context.input.pressed_buttons.is_empty(),
            "expected runtime control to apply through registered callbacks"
        );
    }

    #[test]
    fn update_interrupt_replacement_stub_falls_back_to_registered_raw_engine_callbacks() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        register_update_interrupt_raw_engine_callbacks(raw_semantic_engine_callbacks());

        let mut context = MockSemanticEngineContext::new(semantic_source(129));
        unsafe {
            skyline_update_interrupt_replacement_stub(
                (&mut context as *mut MockSemanticEngineContext).cast(),
            );
        }

        clear_update_interrupt_raw_engine_callbacks();

        assert!(
            !context.events.is_empty(),
            "expected semantic events to be emitted through registered callbacks"
        );
    }

    #[test]
    fn invoke_select_action_replacement_stub_returns_result_directly() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let frame_source = frame_source(1);
        let mut target = idle_input();
        let mut sink = VecEventSink::default();

        let result =
            invoke_select_action_replacement_stub(&frame_source, &mut target, &mut sink)
                .expect("select action helper");

        assert_eq!(result.kind, crate::hooks::HookKind::SelectAction);
        assert!(result.handled());
    }

    #[test]
    fn invoke_update_action_replacement_stub_returns_result_directly() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let frame_source = frame_source(1);
        let mut target = idle_input();
        let mut sink = VecEventSink::default();

        let result =
            invoke_update_action_replacement_stub(&frame_source, &mut target, &mut sink)
                .expect("update action helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(result.handled());
    }

    #[test]
    fn invoke_update_interrupt_replacement_stub_returns_result_directly() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let semantic_source = MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index: 10,
                observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        };
        let mut sink = VecEventSink::default();

        let result = invoke_update_interrupt_replacement_stub(&semantic_source, &mut sink)
            .expect("update interrupt helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
    }

    #[test]
    fn invoke_select_action_replacement_stub_with_engine_adapter_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());
        let adapter = frame_engine_adapter(&mut context);

        let result = invoke_select_action_replacement_stub_with_engine_adapter(adapter)
            .expect("select action engine adapter helper");

        assert_eq!(result.kind, crate::hooks::HookKind::SelectAction);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[test]
    fn invoke_update_action_replacement_stub_with_engine_adapter_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(129), idle_input());
        let adapter = frame_engine_adapter(&mut context);

        let result = invoke_update_action_replacement_stub_with_engine_adapter(adapter)
            .expect("update action engine adapter helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(result.handled());
    }

    #[test]
    fn invoke_update_interrupt_replacement_stub_with_engine_adapter_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let semantic_source = MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index: 10,
                observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        };
        let mut context = MockSemanticEngineContext::new(semantic_source);
        let adapter = semantic_engine_adapter(&mut context);

        let result = invoke_update_interrupt_replacement_stub_with_engine_adapter(adapter)
            .expect("update interrupt engine adapter helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[test]
    fn invoke_select_action_replacement_stub_with_raw_frame_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());

        let result = unsafe {
            invoke_select_action_replacement_stub_with_raw_frame_context(
                (&mut context as *mut MockFrameEngineContext).cast(),
                raw_frame_engine_callbacks(),
            )
        }
        .expect("select action raw frame helper");

        assert_eq!(result.kind, crate::hooks::HookKind::SelectAction);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[test]
    fn invoke_update_action_replacement_stub_with_raw_frame_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(129), idle_input());

        let result = unsafe {
            invoke_update_action_replacement_stub_with_raw_frame_context(
                (&mut context as *mut MockFrameEngineContext).cast(),
                raw_frame_engine_callbacks(),
            )
        }
        .expect("update action raw frame helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(result.handled());
    }

    #[test]
    fn invoke_update_interrupt_replacement_stub_with_raw_semantic_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let semantic_source = MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index: 10,
                observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        };
        let mut context = MockSemanticEngineContext::new(semantic_source);

        let result = unsafe {
            invoke_update_interrupt_replacement_stub_with_raw_semantic_context(
                (&mut context as *mut MockSemanticEngineContext).cast(),
                raw_semantic_engine_callbacks(),
            )
        }
        .expect("update interrupt raw semantic helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[test]
    fn invoke_select_action_replacement_stub_with_typed_frame_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(1), idle_input());
        let result = invoke_select_action_replacement_stub_with_typed_frame_context(&mut context)
            .expect("select action typed frame helper");

        assert_eq!(result.kind, crate::hooks::HookKind::SelectAction);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[test]
    fn invoke_update_action_replacement_stub_with_typed_frame_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let mut context = MockFrameEngineContext::new(frame_source(129), idle_input());
        let result = invoke_update_action_replacement_stub_with_typed_frame_context(&mut context)
            .expect("update action typed frame helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateAction);
        assert!(result.handled());
    }

    #[test]
    fn invoke_update_interrupt_replacement_stub_with_typed_semantic_context_returns_result() {
        let _guard = GLOBAL_HOOK_BRIDGE_TEST_MUTEX.lock().expect("lock global bridge");
        let temp = tempfile::tempdir().expect("temp dir");
        let mut config = PluginConfig::default();
        config.data_root = temp.path().to_path_buf();
        config.active_state_signal_manifest = Some("match_vs_training_runtime_v1".to_string());
        JsonStateSignalStore::new(config.state_signals_root())
            .save(&runtime_manifest())
            .expect("save manifest");
        configure_global_hook_bridge(config).expect("configure bridge");

        let semantic_source = MockSemanticSource {
            phase: MatchPhase::InGame,
            stage: Some("battlefield".to_string()),
            ai_character: Some("Captain Falcon".to_string()),
            opponent_identity: identity(),
            tick: RawEventTick {
                frame_index: 10,
                observed_at: datetime!(2026-03-06 00:00:00.160 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        };
        let mut context = MockSemanticEngineContext::new(semantic_source);
        let result =
            invoke_update_interrupt_replacement_stub_with_typed_semantic_context(&mut context)
                .expect("update interrupt typed semantic helper");

        assert_eq!(result.kind, crate::hooks::HookKind::UpdateInterrupt);
        assert!(result.handled());
        assert!(!context.events.is_empty());
    }

    #[derive(Default)]
    struct VecEventSink {
        events: Vec<CoordinatorEvent>,
    }

    impl HookCallbackEventSink for VecEventSink {
        fn emit(&mut self, event: CoordinatorEvent) {
            self.events.push(event);
        }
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

    impl SkylineFrameHookEngineContext for MockFrameEngineContext {
        fn observed_at(&self) -> time::OffsetDateTime {
            self.source.observed_at
        }

        fn phase(&self) -> MatchPhase {
            self.source.phase
        }

        fn stage(&self) -> Option<String> {
            self.source.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.source.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.source.opponent_identity.clone()
        }

        fn frame_tick(&self) -> RawFrameTick {
            self.source.tick.clone()
        }

        fn snapshot_input(&self) -> InputSample {
            self.input.clone()
        }

        fn set_left_stick(&mut self, stick: StickPosition) {
            self.input.left_stick = stick;
        }

        fn set_c_stick(&mut self, stick: Option<StickPosition>) {
            self.input.c_stick = stick;
        }

        fn set_held_buttons(&mut self, buttons: &[DigitalButton]) {
            self.input.held_buttons = buttons.to_vec();
        }

        fn set_pressed_buttons(&mut self, buttons: &[DigitalButton]) {
            self.input.pressed_buttons = buttons.to_vec();
        }

        fn emit_event(&mut self, event: CoordinatorEvent) {
            self.events.push(event);
        }
    }

    impl SkylineSemanticHookEngineContext for MockSemanticEngineContext {
        fn phase(&self) -> MatchPhase {
            self.source.phase
        }

        fn stage(&self) -> Option<String> {
            self.source.stage.clone()
        }

        fn ai_character(&self) -> Option<String> {
            self.source.ai_character.clone()
        }

        fn opponent_identity(&self) -> OpponentIdentity {
            self.source.opponent_identity.clone()
        }

        fn event_tick(&self) -> RawEventTick {
            self.source.tick.clone()
        }

        fn emit_event(&mut self, event: CoordinatorEvent) {
            self.events.push(event);
        }
    }

    fn frame_engine_adapter(
        context: &mut MockFrameEngineContext,
    ) -> SkylineFrameHookEngineAdapter<MockFrameEngineContext> {
        SkylineFrameHookEngineAdapter::new(
            context,
            |context| context.source.observed_at,
            |context| context.source.phase,
            |context| context.source.stage.clone(),
            |context| context.source.ai_character.clone(),
            |context| context.source.opponent_identity.clone(),
            |context| context.source.tick.clone(),
            |context| context.input.clone(),
            |context, stick| context.input.left_stick = stick,
            |context, stick| context.input.c_stick = stick,
            |context, buttons| context.input.held_buttons = buttons.to_vec(),
            |context, buttons| context.input.pressed_buttons = buttons.to_vec(),
            |context, event| context.events.push(event),
        )
    }

    fn semantic_engine_adapter(
        context: &mut MockSemanticEngineContext,
    ) -> SkylineSemanticHookEngineAdapter<MockSemanticEngineContext> {
        SkylineSemanticHookEngineAdapter::new(
            context,
            |context| context.source.phase,
            |context| context.source.stage.clone(),
            |context| context.source.ai_character.clone(),
            |context| context.source.opponent_identity.clone(),
            |context| context.source.tick.clone(),
            |context, event| context.events.push(event),
        )
    }

    fn raw_frame_engine_callbacks() -> SkylineRawFrameHookEngineCallbacks {
        SkylineRawFrameHookEngineCallbacks {
            observed_at: |context| {
                unsafe { &*(context as *const MockFrameEngineContext) }.source.observed_at
            },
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
                    fighter(CombatantId::AdaptiveAi, 10.0, Situation::Grounded, "idle"),
                    fighter(CombatantId::Opponent, 0.0, Situation::Grounded, "idle"),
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
        situation: Situation,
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
            stage_region: StageRegion::Center,
            facing: if fighter == CombatantId::AdaptiveAi {
                FacingDirection::Right
            } else {
                FacingDirection::Left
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

    #[test]
    fn live_update_action_frame_gate_skips_duplicate_frames_per_context() {
        LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE
            .lock()
            .expect("live update_action frame dispatch cache lock poisoned")
            .clear();

        let first_context = 0x1234usize;
        let second_context = 0x5678usize;

        assert!(should_process_live_update_action_frame(first_context, 1));
        assert!(!should_process_live_update_action_frame(first_context, 1));
        assert!(should_process_live_update_action_frame(first_context, 2));
        assert!(!should_process_live_update_action_frame(first_context, 1));
        assert!(should_process_live_update_action_frame(second_context, 1));

        LIVE_UPDATE_ACTION_FRAME_DISPATCH_CACHE
            .lock()
            .expect("live update_action frame dispatch cache lock poisoned")
            .clear();
    }

    #[test]
    fn live_update_action_frame_gate_reset_clears_per_context_history() {
        let context_key = 0x1234usize;

        assert!(should_process_live_update_action_frame(context_key, 1));
        assert!(!should_process_live_update_action_frame(context_key, 1));

        reset_live_update_action_frame_dispatch();

        assert!(should_process_live_update_action_frame(context_key, 1));

        reset_live_update_action_frame_dispatch();
    }

    #[test]
    fn live_update_action_frame_gate_skips_duplicate_frames_globally() {
        reset_live_update_action_global_frame_dispatch();

        // Build #28: consecutive-duplicate gate (not monotonic-max gate).
        // Same frame as last → skipped. Different frame → passes.
        assert!(should_process_live_update_action_frame_globally(1));
        assert!(!should_process_live_update_action_frame_globally(1));
        assert!(should_process_live_update_action_frame_globally(2));
        // Frame 1 is different from last (2), so it passes now
        assert!(should_process_live_update_action_frame_globally(1));
        // Frame 2 is different from last (1), so it passes now
        assert!(should_process_live_update_action_frame_globally(2));
        assert!(should_process_live_update_action_frame_globally(3));

        reset_live_update_action_global_frame_dispatch();
        assert!(should_process_live_update_action_frame_globally(1));
    }

    #[test]
    fn live_update_action_global_frame_gate_resets_on_match_boundary() {
        reset_live_update_action_global_frame_dispatch();

        // Simulate gameplay: frames 1 → 82
        assert!(should_process_live_update_action_frame_globally(1));
        assert!(should_process_live_update_action_frame_globally(82));
        assert!(!should_process_live_update_action_frame_globally(82));

        // Match ends: frame_index drops to 0 after max > 0 → reset + pass
        assert!(should_process_live_update_action_frame_globally(0));
        // Consecutive frame_index=0 during loading → skipped
        assert!(!should_process_live_update_action_frame_globally(0));

        // New match: frame_index=1 passes
        assert!(should_process_live_update_action_frame_globally(1));

        reset_live_update_action_global_frame_dispatch();
    }
}
