You are taking over work on `C:\github\ssbu-adaptive-ai`.

Read these first:
- `C:\github\ssbu-adaptive-ai\AGENTS.md`
- `C:\github\ssbu-adaptive-ai\PROJECT_BRIEF.md`
- `C:\github\ssbu-adaptive-ai\README.md`

Primary objective:
- Fix the live Yuzu/Smash `update_action` freeze properly on `aarch64`.
- Do not settle for a diagnostic-only or partially-disabled end state.
- The user has already spent a week on manual validation. Do not send them through another broad run ladder.

Environment / workflow:
- Repo root: `C:\github\ssbu-adaptive-ai`
- Shell: PowerShell on Windows
- Reliable plugin build command:
  - from `C:\github\ssbu-adaptive-ai\crates\skyline_plugin`
  - `cargo skyline build --release`
- Reliable deploy command:
  - from `C:\github\ssbu-adaptive-ai`
  - `cargo run -p telemetry_cli -- deploy-yuzu target/aarch64-skyline-switch/release/libskyline_plugin.nro`
- Full test command:
  - `cargo test -q`

Current user-facing state:
- The final one-more-time attempt still froze.
- Latest user result:
  - `froze at 6:59.00`
- Because of that, the plugin deployed to Yuzu was restored to the stable backup immediately after:
  - `%APPDATA%\yuzu\sdmc\ultimate\mods\SSBU Adaptive AI\plugin.nro`
  - restored from `%APPDATA%\yuzu\sdmc\ultimate\mods\SSBU Adaptive AI\plugin.nro.bak`
- Do not ask the user for more runs until there is a materially different build.

Latest proven technical boundary:
- `update_action` live hook path can be stable on `aarch64` when it does:
  - capture / session start / frame ingest only
  - no spawned worker thread
  - no hook-side apply/writeback
  - no runtime-query/control-state work
  - returns only a tiny scalar result
- Re-introducing runtime-query/control-state work inside the bridge still freezes, even when the hook only receives a compact summary struct instead of the full `HookFrameIngestResult`.
- Therefore the current bug is not just "large payload crossing the hook boundary."
- The remaining unsafe region is inside the runtime-query / control-state path itself.

Latest decisive run pair:
1. Capture-only, no-worker, tiny-return build:
   - user result: `stable and clean`
   - meaning: live capture/pipeline entry itself can be safe

2. Compact runtime-summary build:
   - user result: `froze at 6:59.00`
   - meaning: runtime-query/control-state work is still unsafe even with a compact return path

Current strongest diagnosis:
- Proven unsafe:
  - doing real bridge work directly from `update_action`
  - spawned background worker ingestion / off-hook processing
  - runtime-query/control-state work inside the bridge, even when returning only a compact summary
- Proven safe:
  - no-worker capture-only bridge path with a small return value
- So the remaining fault is most likely inside one of:
  - `plugin.current_runtime_control_state(...)`
  - `plugin.claim_runtime_control_state(...)`
  - `session.current_runtime_control_state(...)`
  - `session.claim_runtime_control_state(...)`
  - helpers they call for intent / dispatch / recipe / plan / override computation

Latest Yuzu crash signature:
- Log file:
  - `%APPDATA%\yuzu\log\yuzu_log.txt`
- Immediately before the crash there are repeated low-address unmapped writes, for example:
  - `Unmapped Write16 @ 0x0000000000000002`
  - `Unmapped Write16 @ 0x0000000000000018`
  - `Unmapped Write64 @ 0x0000000000000000`
- Then:
  - `Cannot execute instruction at unmapped address 0x00000000000000`
  - backtrace logged with `pc=0000000000000004`
- Earlier runs also showed `scene_manager_update` in the backtrace vicinity, but the latest decisive evidence is still the repeated low-address writes followed by PC `0x0` / `0x4`.

Files most relevant now:
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\hook_runtime.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\hook_bridge.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\session.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\coordinator.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\plugin.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\skyline_stub.rs`
- `C:\github\ssbu-adaptive-ai\crates\skyline_plugin\src\live_update_action.rs`

Current source configuration that produced the final freeze:

`crates/skyline_plugin/src/hook_runtime.rs`
- Diagnostic enum includes:
  - `TouchGlobalHookBridgeOnly`
  - `BridgeCaptureOnlyPassthrough`
  - `BridgeRuntimeSummaryPassthrough`
  - `Full`
- Active mode:
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_MATCH_OBSERVATION_MODE = BridgeRuntimeSummaryPassthrough`

`crates/skyline_plugin/src/hook_bridge.rs`
- Contains:
  - `HookFrameCompactRuntimeSummary`
  - `ingest_match_observation_capture_only(...)`
  - `ingest_match_observation_runtime_summary_only(...)`
  - global wrappers for both
- Active aarch64 diagnostic constants:
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_POST_PIPELINE_RUNTIME_QUERIES = false`
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_POST_PIPELINE_CONTROL_QUERIES = false`
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_FORCE_CONTROL_STATE_ONLY = true`
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_APPLY_TO_TARGET = true`
- Important implication:
  - this final freeze happened while apply-to-target was still skipped
  - so writeback is not required to reproduce the issue

`crates/skyline_plugin/src/coordinator.rs`
- Active aarch64 diagnostic constants:
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_RUNTIME_DECISION_SELECTION = true`
  - `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_POST_CAPTURE_RUNTIME_FLOW = true`
- Meaning:
  - coordinator remains capture-only
  - the failing runtime work is the bridge-side post-pipeline query path, not coordinator post-capture flow

`crates/skyline_plugin/src/session.rs`
- `LIVE_UPDATE_ACTION_DIAGNOSTIC_SKIP_DECISION_TELEMETRY = true` on `aarch64`
- This was already proven necessary earlier; decision telemetry was one real freeze source

`crates/skyline_plugin/src/plugin.rs`
- spawned live observation worker was removed from the final attempt path
- do not reintroduce that worker design casually; it was already proven unsafe

Important prior findings that still matter:
1. Global per-frame dedupe mattered.
   - Duplicate early `update_action` invocations were a real issue.

2. Decision telemetry was unsafe.
   - Keep that disabled until the main live path is genuinely stable.

3. Sticky `InGame` phase logic mattered.
   - Early frame phase churn caused session instability before.

4. The "maybe it is only the large hook result object" theory is now disproved.
   - compact runtime summary still froze

5. The "maybe we can just move it to a background thread" theory is also disproved.
   - worker-thread/off-hook ingestion froze too

Verified build / test state at latest handoff:
- `cargo test -q`
  - passing groups:
    - `38`
    - `252`
    - `294`
- `cargo skyline build --release`
  - succeeded from `C:\github\ssbu-adaptive-ai\crates\skyline_plugin`
- Deploy succeeded for the final failing build before Yuzu was restored to backup

What not to do next:
- Do not go back to the spawned worker model.
- Do not assume shrinking the return payload is enough; latest freeze disproved that.
- Do not ask the user for another blind ladder of micro-probes.
- Do not call this "mostly fixed" just because capture-only is stable.

Recommended next debugging sequence:
1. Keep the worker removed.
2. Keep the compact-return approach available, because it produced the first clean stable proof and removes one confounder.
3. Bisect inside the bridge runtime-query/control-state region, not outside it.
4. Add extremely tight instrumentation around the first runtime/control calls after pipeline ingest:
   - `plugin.current_runtime_control_state(...)`
   - `plugin.claim_runtime_control_state(...)`
   - `session.current_runtime_control_state(...)`
   - `session.claim_runtime_control_state(...)`
5. If needed, add narrower cuts inside the session/plugin runtime-control path, in this order:
   - suggestion only
   - current runtime command only
   - claim runtime command only
   - control intent only
   - control dispatch only
   - input recipe only
   - resolved input plan only
   - frame input override only
6. Once the exact offending sub-step is proven, fix that root cause before re-enabling any broader behavior.
7. Only after that:
   - re-enable bridge runtime summary path cleanly
   - then restore real apply/writeback
   - then revisit telemetry

User collaboration guidance:
- The user is exhausted and frustrated.
- They explicitly asked for a full handoff if the last attempt still froze.
- Respect that: do not come in asking for more validation until the next build is materially different and higher-confidence.

Definition of success from here:
- Identify the exact runtime-query/control-state sub-step that causes the freeze even when:
  - worker is removed
  - apply-to-target is skipped
  - return payload is compact
- Fix that root cause.
- Then progressively restore the live path without permanent diagnostic compromises.
