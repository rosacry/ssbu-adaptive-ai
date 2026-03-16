# SSBU Adaptive AI

This repository is the working home for a new Super Smash Bros. Ultimate AI project built around three goals:

- persistent learning across matches and sessions
- player-style imitation from high-quality gameplay data
- human-realistic behavior rather than inhuman perfect reactions

The detailed project brief is in [PROJECT_BRIEF.md](C:/github/ssbu-adaptive-ai/PROJECT_BRIEF.md).

The first implementation milestone is now scaffolded as a Rust workspace:

- `crates/adaptive_core`: telemetry capture models, JSONL recording, persistent opponent profiles, and a decay-aware habit learner
- `crates/skyline_plugin`: a Skyline-facing adapter layer that translates hook data into the core telemetry domain
- `crates/telemetry_cli`: host-side tooling to inspect captures, rebuild profiles, and generate plugin config files

Run the current test suite from the repo root with:

```powershell
cargo test
```

Host-side telemetry workflows:

If you are using Git Bash / MINGW64, prefer forward slashes in placeholder paths. Backslashes in unquoted arguments are treated as escapes there.

```powershell
cargo run -p telemetry_cli -- summarize path/to/capture.jsonl
cargo run -p telemetry_cli -- rebuild-profile path/to/capture.jsonl path/to/profile.json
cargo run -p telemetry_cli -- init-config path/to/plugin-config.json
cargo run -p telemetry_cli -- replay-observations path/to/plugin-config.json path/to/observations.jsonl
cargo run -p telemetry_cli -- show-emulator-processes
cargo run -p telemetry_cli -- show-yuzu-session [mod-name]
cargo run -p telemetry_cli -- show-yuzu-active-state-signal-manifest [mod-name]
cargo run -p telemetry_cli -- show-yuzu-discovery-status
cargo run -p telemetry_cli -- summarize-yuzu-discovery-runs [path/to/discovery-runs]
cargo run -p telemetry_cli -- show-latest-yuzu-discovery-run [path/to/discovery-runs]
cargo run -p telemetry_cli -- scan-yuzu-signatures [mod-name]
cargo run -p telemetry_cli -- scan-yuzu-memory [mod-name]
cargo run -p telemetry_cli -- snapshot-yuzu-memory path/to/scan.json [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-memory-series path/to/snapshot-dir 5 250 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-memory-transition path/to/baseline-dir path/to/target-dir 5 250 1000 [mod-name]
cargo run -p telemetry_cli -- await-yuzu-memory-transition path/to/baseline-dir path/to/target-dir 5 250 1000 30000 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-memory-experiment path/to/experiments 5 250 1000 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-memory-focused-experiment path/to/experiments/experiment-123/report.json path/to/focused-experiments 4 3 250 1000 [mod-name]
cargo run -p telemetry_cli -- recommend-yuzu-focused-regions path/to/experiments/experiment-123/report.json 4
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-bytes path/to/experiments/experiment-123/report.json path/to/focused-bytes.json 4 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-series path/to/experiments/experiment-123/report.json path/to/focused-byte-series 4 5 250 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-experiment path/to/experiments/experiment-123/report.json path/to/focused-byte-experiments 4 5 250 1000 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-experiment-with-label path/to/experiments/experiment-123/report.json training_idle path/to/focused-byte-experiments 4 5 250 1000 [mod-name]
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probes path/to/focused-byte-experiment/report.json 8 16
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-values path/to/focused-byte-experiment/report.json path/to/live-probes.json 8 16 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-experiment path/to/focused-byte-experiment/report.json path/to/live-probe-experiments 1000 8 16 [mod-name]
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-values-for-labels path/to/focused-byte-experiments menu_idle training_idle path/to/live-probes.json 8 16 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-experiment-for-labels path/to/focused-byte-experiments menu_idle training_idle path/to/live-probe-experiments 1000 8 16 [mod-name]
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probes-for-labels path/to/focused-byte-experiments menu_idle training_idle 8 16
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-values path/to/left-live-probes.json path/to/right-live-probes.json
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-experiments path/to/live-probe-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-experiment-label-pairs path/to/live-probe-experiments
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-live-watchlist path/to/live-probe-experiments menu_idle training_idle 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-live-watchlist-values path/to/live-probe-experiments menu_idle training_idle path/to/watchlist-values.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-live-watchlist-series path/to/live-probe-experiments menu_idle training_idle path/to/watch-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-live-series path/to/watch-series
cargo run -p telemetry_cli -- analyze-yuzu-focused-region-byte-probe-live-series-scalars path/to/watch-series 4 8 3
cargo run -p telemetry_cli -- analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses path/to/state-candidate-experiments/experiment-123/report.json 4 8 3
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses path/to/state-candidate-experiments 4 8 3
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs path/to/state-candidate-experiments 4 8 3
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs path/to/state-candidate-experiments menu_idle menu_idle menu_idle training_idle 4 8 3
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist path/to/state-candidate-experiments menu_idle training_idle 4 8 3
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values path/to/state-candidate-experiments menu_idle training_idle path/to/hypothesis-watch-values.json 4 8 3 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series path/to/state-candidate-experiments menu_idle training_idle path/to/hypothesis-series 5 250 4 8 3 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-live-series path/to/hypothesis-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-live-series path/to/left-hypothesis-series path/to/right-hypothesis-series
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment path/to/state-candidate-experiments menu_idle training_idle path/to/hypothesis-experiments 5 250 1000 4 8 3 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiments path/to/hypothesis-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs path/to/hypothesis-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs path/to/hypothesis-experiments menu_idle menu_idle menu_idle training_idle
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators path/to/hypothesis-experiments menu_idle menu_idle menu_idle training_idle 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values path/to/hypothesis-experiments menu_idle menu_idle menu_idle training_idle path/to/hypothesis-discriminator-live.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series path/to/hypothesis-experiments menu_idle menu_idle menu_idle training_idle path/to/hypothesis-discriminator-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series path/to/hypothesis-discriminator-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series path/to/left-hypothesis-discriminator-series path/to/right-hypothesis-discriminator-series
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment path/to/hypothesis-experiments menu_idle menu_idle menu_idle training_idle path/to/hypothesis-discriminator-experiments 5 250 1000 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiments path/to/hypothesis-discriminator-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs path/to/hypothesis-discriminator-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs path/to/hypothesis-discriminator-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators path/to/hypothesis-discriminator-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values path/to/hypothesis-discriminator-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live path/to/hypothesis-discriminator-rollup-live.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series path/to/hypothesis-discriminator-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live path/to/hypothesis-discriminator-rollup-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series path/to/hypothesis-discriminator-rollup-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series path/to/left-hypothesis-discriminator-rollup-series path/to/right-hypothesis-discriminator-rollup-series
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment path/to/hypothesis-discriminator-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live path/to/hypothesis-discriminator-rollup-experiments 5 250 1000 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiments path/to/hypothesis-discriminator-rollup-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs path/to/hypothesis-discriminator-rollup-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs path/to/hypothesis-discriminator-rollup-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle grand_finals
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators path/to/hypothesis-discriminator-rollup-experiments menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle match_live menu_idle menu_idle menu_idle training_idle menu_idle menu_idle menu_idle grand_finals 4 8
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-candidates path/to/live-probe-experiments menu_idle training_idle path/to/watch-series 4 8
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-experiment path/to/live-probe-experiments menu_idle training_idle path/to/state-candidate-experiments 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-experiments path/to/state-candidate-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pairs path/to/state-candidate-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pairs path/to/state-candidate-experiments menu_idle training_idle menu_idle match_live
cargo run -p telemetry_cli -- synthesize-yuzu-focused-region-byte-probe-state-model path/to/state-candidate-experiments menu_idle training_idle match_live 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values path/to/state-model-report.json path/to/state-model-live.json [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-model-watchlist-series path/to/state-model-report.json path/to/state-model-series 5 250 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-model-watchlist-series path/to/state-model-series
cargo run -p telemetry_cli -- analyze-yuzu-focused-region-byte-probe-state-model path/to/state-model-report.json [path/to/state-model-series]
cargo run -p telemetry_cli -- install-yuzu-focused-region-byte-probe-state-model-manifest path/to/state-model-decision.json match_live_bias_v1 [mod-name]
cargo run -p telemetry_cli -- snapshot-yuzu-active-state-signal-manifest-values path/to/active-state-signals-live.json [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-active-state-signal-manifest-series path/to/active-state-signals-series 5 250 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-active-state-signal-manifest-series path/to/active-state-signals-series
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators path/to/state-candidate-experiments menu_idle training_idle menu_idle match_live 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values path/to/state-candidate-experiments menu_idle training_idle menu_idle match_live path/to/state-candidate-live.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series path/to/state-candidate-experiments menu_idle training_idle menu_idle match_live path/to/state-candidate-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series path/to/state-candidate-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series path/to/left-state-candidate-series path/to/right-state-candidate-series
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment path/to/state-candidate-experiments menu_idle training_idle menu_idle match_live path/to/state-candidate-discriminator-experiments 5 250 1000 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiments path/to/state-candidate-discriminator-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs path/to/state-candidate-discriminator-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs path/to/state-candidate-discriminator-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminators path/to/state-candidate-discriminator-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values path/to/state-candidate-discriminator-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals path/to/state-candidate-discriminator-live.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/state-candidate-discriminator-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals path/to/state-candidate-discriminator-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/state-candidate-discriminator-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/left-state-candidate-discriminator-series path/to/right-state-candidate-discriminator-series
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiments path/to/state-candidate-discriminator-rollup-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs path/to/state-candidate-discriminator-rollup-experiments
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs path/to/state-candidate-discriminator-rollup-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle top_8
cargo run -p telemetry_cli -- recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators path/to/state-candidate-discriminator-rollup-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle top_8 4 8
cargo run -p telemetry_cli -- snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-values path/to/state-candidate-discriminator-rollup-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle top_8 path/to/state-candidate-discriminator-rollup-live.json 4 8 [mod-name]
cargo run -p telemetry_cli -- capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/state-candidate-discriminator-rollup-experiments menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle grand_finals menu_idle training_idle menu_idle match_live menu_idle training_idle menu_idle top_8 path/to/state-candidate-discriminator-rollup-series 5 250 4 8 [mod-name]
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/state-candidate-discriminator-rollup-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminator-series path/to/left-state-candidate-discriminator-rollup-series path/to/right-state-candidate-discriminator-rollup-series
cargo run -p telemetry_cli -- set-yuzu-focused-region-byte-experiment-label path/to/focused-byte-experiment/report.json menu_idle
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-experiments path/to/focused-byte-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-experiment-labels path/to/focused-byte-experiments
cargo run -p telemetry_cli -- summarize-yuzu-focused-region-byte-series path/to/focused-byte-series
cargo run -p telemetry_cli -- analyze-yuzu-focused-region-byte-series path/to/focused-byte-series 16
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-series path/to/baseline-byte-series path/to/target-byte-series
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-experiment-labels path/to/focused-byte-experiments menu_idle training_idle
cargo run -p telemetry_cli -- compare-yuzu-focused-region-byte-experiments path/to/baseline-byte-experiment/report.json path/to/target-byte-experiment/report.json
cargo run -p telemetry_cli -- compare-yuzu-focused-region-bytes path/to/left-bytes.json path/to/right-bytes.json
cargo run -p telemetry_cli -- await-yuzu-memory-experiment path/to/experiments 5 250 1000 30000 [mod-name]
cargo run -p telemetry_cli -- analyze-yuzu-memory-experiment path/to/experiments/experiment-123/report.json
cargo run -p telemetry_cli -- await-yuzu-memory-series path/to/snapshot-dir 5 250 30000 [mod-name]
cargo run -p telemetry_cli -- compare-yuzu-memory-snapshots path/to/left.json path/to/right.json
cargo run -p telemetry_cli -- summarize-yuzu-memory-snapshots path/to/snapshot-dir
cargo run -p telemetry_cli -- compare-yuzu-memory-snapshot-sets path/to/baseline-dir path/to/target-dir
cargo run -p telemetry_cli -- show-process-modules <pid>
cargo run -p telemetry_cli -- show-process-memory-map <pid>
cargo run -p telemetry_cli -- read-process-memory <pid> <address> <length>
cargo run -p telemetry_cli -- scan-process-memory <pid> <address> <length> "4D 5A ?? 00"
cargo run -p telemetry_cli -- scan-process-regions <pid> "4D 5A"
cargo run -p telemetry_cli -- scan-process-modules <pid> "4D 5A"
cargo run -p telemetry_cli -- read-process-module <pid> <module-name> <offset> <length>
cargo run -p telemetry_cli -- scan-process-module <pid> <module-name> "4D 5A"
cargo run -p telemetry_cli -- set-observation-traces path/to/plugin-config.json true
cargo run -p telemetry_cli -- show-config path/to/plugin-config.json
cargo run -p telemetry_cli -- set-runtime-candidate-source-mode path/to/plugin-config.json manifest_generated
cargo run -p telemetry_cli -- set-active-persona path/to/plugin-config.json aggressive_falcon
cargo run -p telemetry_cli -- clear-active-persona path/to/plugin-config.json
cargo run -p telemetry_cli -- recommend-capture path/to/capture.jsonl
cargo run -p telemetry_cli -- recommend-profile path/to/profile.json
cargo run -p telemetry_cli -- fit-persona path/to/capture.jsonl aggressive_falcon path/to/persona.json
cargo run -p telemetry_cli -- simulate-policy path/to/profile.json path/to/candidates.json 120 path/to/persona.json
cargo run -p telemetry_cli -- simulate-active-policy path/to/plugin-config.json path/to/profile.json path/to/candidates.json 120
cargo run -p telemetry_cli -- simulate-active-generated-policy path/to/plugin-config.json path/to/profile.json 120
cargo run -p telemetry_cli -- simulate-active-generated-control-state path/to/plugin-config.json path/to/profile.json 120 right
cargo run -p telemetry_cli -- simulate-active-generated-control-sequence path/to/plugin-config.json path/to/profile.json 120 right
cargo run -p telemetry_cli -- list-profiles path/to/data-root
cargo run -p telemetry_cli -- clear-profile path/to/data-root player1_default
cargo run -p telemetry_cli -- list-personas path/to/data-root
cargo run -p telemetry_cli -- clear-persona path/to/data-root aggressive_falcon
cargo run -p telemetry_cli -- show-yuzu-paths
cargo run -p telemetry_cli -- init-yuzu
cargo run -p telemetry_cli -- deploy-yuzu path/to/plugin.nro
cargo run -p telemetry_cli -- capture-yuzu-discovery-next-step [mod-name]
```

`show-yuzu-discovery-status` is the workflow-level checkpoint command. It inspects the current temp experiment roots, reports which focused-byte labels and downstream label pairs already exist, and emits the next stage-correct capture command when the dataset is still missing a higher-value state like `training_idle` or `match_live`. It also includes `required_game_state` and concrete `operator_steps`, so the next capture is described in terms of what should be happening inside Ultimate, not just which CLI command to run.

`capture-yuzu-discovery-next-step` is the one-command wrapper for that recommendation. It reads the current discovery status, preserves the recommended `required_game_state` and `operator_steps` in its execution plan, executes the next missing stage automatically, and writes a durable discovery-run `report.json` under the temp `ssbu-discovery-runs` root with the before/after status plus the exact plan and result. If validation or execution fails after the run starts, the command now still writes a durable report with the captured error instead of losing the attempt entirely. For transition-style stages like live-probe capture and whole-memory transition refresh, the plan uses a longer pause window so there is enough time to move Ultimate from the baseline state into the target state before the second half is sampled, and the command prints the operator steps to stderr before capture starts.

The live-probe transition `status.json` now uses an explicit `awaiting_target_transition` phase between baseline and target capture, with `phase_instruction`, `pause_ms`, `pause_remaining_ms`, and `target_capture_due_at_unix_ms` fields so the pause window is visible both in the terminal and on disk while the command is running. The same discovery wrapper now gives whole-memory transition captures a terminal countdown too, so both recovery paths tell you exactly when to move from menu state into training state instead of going silent during the pause.

`summarize-yuzu-discovery-runs` inventories that `ssbu-discovery-runs` root and rolls the execution history up by stage, including how many runs succeeded, how many failed, and how many actually advanced the pipeline versus only re-ran the same next-step recommendation.

`show-latest-yuzu-discovery-run` prints the newest durable discovery-run report directly, which is the fastest way to inspect the last automated execution without manually browsing the temp run directories.

`capture-yuzu-memory-experiment` and `await-yuzu-memory-experiment` create a timestamped experiment folder with `baseline/`, `target/`, `status.json`, and `report.json`.

`capture-yuzu-memory-focused-experiment` uses a prior experiment `report.json` or `focused-report.json` to pick the strongest exact-address regions, then rescans only those ranges into a new timestamped experiment folder. It also writes `focused-report.json` beside the new experiment `report.json`.

`recommend-yuzu-focused-regions` prints the exact focused-region selection that would be used for the next focused capture step, which is useful for inspecting or comparing candidate anchor regions before launching another scan.

`snapshot-yuzu-focused-region-bytes` captures the raw bytes for those selected exact regions into a single JSON snapshot, and `compare-yuzu-focused-region-bytes` reports per-region byte diffs and the first changed offset/address.

`capture-yuzu-focused-region-byte-series` records repeated byte snapshots for the selected exact regions, and `summarize-yuzu-focused-region-byte-series` ranks those regions by how often and how heavily they changed between adjacent snapshots.

`compare-yuzu-focused-region-byte-series` compares two series directories and reports which exact regions became more volatile, less volatile, or only appeared in one side.

`capture-yuzu-focused-region-byte-experiment` automates the baseline/target version of that workflow, writing timestamped `baseline/`, `target/`, `status.json`, and `report.json` outputs under one experiment root.

`capture-yuzu-focused-region-byte-experiment-with-label` wraps the same focused-byte experiment capture and persists the requested label into the resulting `report.json`, so the label-group probe stage can use it immediately without a separate `set-yuzu-focused-region-byte-experiment-label` step.

`recommend-yuzu-focused-region-byte-probes` turns one focused byte experiment report into actionable probe candidates by ranking regions that became more volatile or only appeared on the target half, then attaching the top byte offsets to inspect next.

`snapshot-yuzu-focused-region-byte-probe-values` takes those candidates and reads the current live bytes at each recommended offset from the active Yuzu process, including small scalar interpretations, so promising fields can be inspected directly.

`capture-yuzu-focused-region-byte-probe-experiment` wraps that live read path into a timestamped baseline/target experiment folder with `baseline/live-probes.json`, `target/live-probes.json`, `status.json`, and `report.json`.

`snapshot-yuzu-focused-region-byte-probe-values-for-labels` does the same capture step from label-group recommendations instead of a single experiment report, which closes the menu-vs-training-vs-match workflow without needing a manual intermediate JSON step.

`capture-yuzu-focused-region-byte-probe-experiment-for-labels` is the label-group version of that workflow, so a future `menu_idle` vs `training_idle` or `training_idle` vs `match_live` live probe comparison can be captured in one command.

`recommend-yuzu-focused-region-byte-probes-for-labels` does the same at the label-group level by aggregating all experiments under the two labels, which is the intended menu-vs-training-vs-match workflow once multiple labeled captures exist.

`compare-yuzu-focused-region-byte-probe-values` compares two live probe snapshot JSON files at the per-offset level, including first changed byte/address, so live menu-vs-training or training-vs-match probe reads can be inspected directly.

`summarize-yuzu-focused-region-byte-probe-experiments` inventories a whole root of live probe experiments and ranks the regions and offsets that changed within each captured baseline/target pair.

`summarize-yuzu-focused-region-byte-probe-experiment-label-pairs` rolls those live probe experiments up by `(baseline_label, target_label)` so repeated menu-vs-training or training-vs-match runs can surface the most consistently changing offsets across the whole group.

`recommend-yuzu-focused-region-byte-probe-live-watchlist` trims that label-pair rollup into a concrete watchlist of regions and offsets to track next, ordered by how consistently and how heavily they changed across prior live probe experiments.

`snapshot-yuzu-focused-region-byte-probe-live-watchlist-values` reads the current Yuzu values for that aggregated watchlist directly, which is the shortest path from repeated live experiments to a small set of offsets worth monitoring in real time.

`capture-yuzu-focused-region-byte-probe-live-watchlist-series` repeats that narrowed watchlist read into a timestamped JSON series, which is useful when a full baseline/target live probe experiment is too heavy and you just want short-term movement on the best candidate offsets.

`summarize-yuzu-focused-region-byte-probe-live-series` analyzes one of those watchlist series directories and ranks the regions and offsets that actually changed between adjacent reads.

`analyze-yuzu-focused-region-byte-probe-live-series-scalars` takes that same watch-series directory and tries integer-like interpretations over the live bytes, ranking offsets that look like booleans, small enums, or counters instead of just saying “these bytes changed.”

`analyze-yuzu-focused-region-byte-probe-state-candidate-experiment-hypotheses` merges a scored state-candidate experiment with scalar interpretation from its captured series and emits higher-level field guesses like `flag`, `enum`, `counter`, or `transition_marker`.

`summarize-yuzu-focused-region-byte-probe-state-candidate-hypotheses` runs that same hypothesis pass across a whole experiment root, and `summarize-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs` rolls the results up by `(baseline_label, target_label)` so repeated menu-vs-training or training-vs-match captures can reinforce the same inferred field kinds.

`compare-yuzu-focused-region-byte-probe-state-candidate-hypothesis-label-pairs` compares two of those rolled-up label-pair groups directly, surfacing strengthened, weakened, changed, left-only, and right-only inferred regions plus per-offset field-kind and scalar-kind deltas.

`recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist` turns one rolled-up hypothesis label pair into a ranked live watchlist of the best inferred fields, and `snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-values` reads their current live bytes and scalar interpretations from the active Yuzu session while preserving the inferred `enum`/`counter`/`flag` metadata beside each offset.

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-series` records repeated live snapshots of that inferred-field watchlist, and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-live-series` ranks which hypothesized fields actually changed over the series, while still retaining their inferred field kinds and scalar kinds.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-live-series` compares two of those hypothesis-series directories directly, so later menu-vs-training or training-vs-match runs can be diffed at the inferred-field level instead of only at the raw byte-watch level.

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment` wraps the baseline/target version of that workflow into one timestamped experiment folder with `baseline/`, `target/`, `status.json`, and `report.json`, so the inferred-field series and their comparison are captured together.

`summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiments` inventories a root of those inferred-field experiments, and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs` rolls them up by `(baseline_label, target_label)` so repeated runs can reinforce the same hypothesis-backed fields over time.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-label-pairs` compares two of those rolled-up label pairs directly, surfacing strengthened, weakened, changed, and one-sided inferred-field regions so repeated `menu_idle -> training_idle` style experiments can be compared without hand-reading individual reports.

`recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminators` turns that comparison into a ranked shortlist of separating regions and offsets, which is the bridge between raw label-pair diffs and the next targeted live-watch step.

`snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-values` reads the current live bytes for that ranked discriminator shortlist from Yuzu, so once there are genuinely different label pairs captured, the project can jump straight from offline comparison into targeted live inspection.

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series` and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series` extend that into repeated live monitoring, so the same discriminator shortlist can be tracked across a short live window and ranked by actual transition activity.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-series` compares two of those live discriminator runs directly, which is the path from “I recorded two short live sessions” to “these specific discriminator offsets became more active in one state than the other.”

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment` wraps that series workflow into a timestamped baseline/target experiment folder with `status.json` and `report.json`, so future gameplay-state validation can run as one command instead of a manual pair of captures plus comparison.

`summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiments` inventories a whole root of those discriminator experiments, and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs` rolls them up by the full left/right label-pair key so repeated runs reinforce the same separating regions and offsets over time.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pairs` compares two of those rolled-up discriminator label-pair groups directly, which is the shortest path from repeated experiment history to concrete strengthened, weakened, or otherwise changed discriminator regions and offsets.

`recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminators` turns that rolled-up comparison into a ranked shortlist, so once there are multiple real gameplay label pairs captured the project can jump straight from inventory-scale history to the best separating regions and offsets.

`snapshot-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-values` reads the current live bytes for that rolled-up discriminator shortlist from Yuzu, which closes the loop from repeated experiment history back into targeted live inspection without requiring a manual export/reformat step.

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series` and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series` extend that into a short live watch window, so the rolled-up discriminator shortlist can be sampled repeatedly and ranked by actual live transition activity instead of a single instant snapshot.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-series` compares two of those rolled-up live-watch runs directly, so once different gameplay states are captured the project can ask whether the same shortlist really becomes more or less active across live sessions.

`capture-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment` wraps that rolled-up live-series flow into a timestamped baseline/target experiment with `status.json` and `report.json`, so the full compare path can be run as one command instead of two manual series captures plus a follow-up comparison.

`summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiments` inventories a whole root of those rolled-up experiments, and `summarize-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs` rolls them up by the full eight-label comparison key so repeated runs reinforce the same separating regions and offsets over time.

`compare-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pairs` compares two of those rolled-up eight-label groups directly, so menu-vs-training and menu-vs-match discriminator trees can be measured against each other instead of only inspected one at a time.

`recommend-yuzu-focused-region-byte-probe-state-hypothesis-watchlist-experiment-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators` turns that 16-label comparison into a ranked shortlist of separating regions and offsets, so the rolled-up branch becomes actionable instead of remaining a raw delta dump.

`recommend-yuzu-focused-region-byte-probe-state-candidates` merges the historical label-pair experiment rollup with one live watch-series directory and scores likely state bytes as `transition_anchor`, `live_counter`, or `live_only`, which is the current shortest path from raw Yuzu diffs toward actual gameplay-state fields.

`capture-yuzu-focused-region-byte-probe-state-candidate-experiment` wraps that workflow into one timestamped experiment folder with `series/`, `status.json`, and `report.json`, so later training-mode or match-state runs do not require manually chaining watchlist capture and scoring.

`summarize-yuzu-focused-region-byte-probe-state-candidate-experiments` inventories a root of those scored experiments, and `summarize-yuzu-focused-region-byte-probe-state-candidate-label-pairs` rolls them up by `(baseline_label, target_label)` so repeated runs can reinforce the same candidate regions and offsets.

`compare-yuzu-focused-region-byte-probe-state-candidate-label-pairs` directly compares two of those scored label pairs, so `menu -> training` and `menu -> match` candidate sets can be ranked against each other instead of only summarized independently.

`synthesize-yuzu-focused-region-byte-probe-state-model` takes those rolled-up `menu -> training` and `menu -> match` summaries and collapses them into one prioritized report with `shared_gameplay_regions`, `training_bias_regions`, `match_bias_regions`, and an `integration_watchlist`, which is the current shortest path from discovery output toward an actual gameplay state model.

`snapshot-yuzu-focused-region-byte-probe-state-model-watchlist-values` reads the current live bytes for that synthesized `integration_watchlist` directly from Yuzu, and `capture-yuzu-focused-region-byte-probe-state-model-watchlist-series` plus `summarize-yuzu-focused-region-byte-probe-state-model-watchlist-series` turn the same watchlist into a short-window live volatility capture, so the state-model synthesis can be exercised against live emulator memory instead of staying as an offline JSON report.

`analyze-yuzu-focused-region-byte-probe-state-model` sits on top of that synthesized report, and optionally the short live watch-series summary, and turns the result into an explicit decision report: which regions are ready to integrate now, which ones should stay on a live watchlist, and whether the next best move is a new target label such as `training_active` rather than another broad discovery sweep.

`recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminators` turns that label-pair comparison into a ranked shortlist of separating candidate regions and offsets, so the state-candidate branch can point at the most useful gameplay-state bytes instead of only reporting raw deltas.

`snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-values` takes that shortlist and reads the current live bytes from Yuzu for those exact regions and offsets, so the state-candidate branch can move from offline ranking to current emulator memory without switching workflows.

`capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series` repeatedly samples that same shortlist over a short live window, and `summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series` ranks which shortlisted offsets are actually changing in real time.

`compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-series` then compares two of those live windows directly, so `training_idle` and `match_live` discriminator captures can be contrasted without manually diffing the JSON summaries.

`capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment` wraps that workflow into one timestamped experiment folder with `baseline/`, `target/`, `status.json`, and `report.json`, so this branch now has the same one-command capture shape as the other live-comparison paths.

`summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiments` inventories a whole root of those experiment reports, and `summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs` rolls them up by the full left/right label-pair key so repeated runs can start reinforcing the same live discriminator regions. `compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pairs` compares two of those rolled-up groups directly, `recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminators` turns that comparison into a ranked shortlist of the strongest separating regions and offsets, `snapshot-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-values` reads the current live bytes for that shortlist from Yuzu, and `capture-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series` plus `summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series` turn that shortlist into a repeatable short-window live capture workflow. `compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-series` then compares two of those live windows directly.

`summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiments` inventories that second-stage experiment root, `summarize-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs` rolls it up by the full left/right 8-label comparison key, `compare-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pairs` compares two of those rolled-up groups directly, and `recommend-yuzu-focused-region-byte-probe-state-candidate-label-pair-discriminator-experiment-label-pair-discriminator-experiment-label-pair-discriminators` produces the ranked shortlist for that deeper comparison layer.

`compare-yuzu-focused-region-byte-experiments` compares two whole experiment reports by merged region volatility across both halves, which is the useful view for menu-vs-training or training-vs-match analysis.

`set-yuzu-focused-region-byte-experiment-label` and `summarize-yuzu-focused-region-byte-experiments` make it practical to tag and inventory those experiment reports under one root directory.

`summarize-yuzu-focused-region-byte-experiment-labels` and `compare-yuzu-focused-region-byte-experiment-labels` roll those tagged reports up by label so menu-vs-training or training-vs-match analysis can be done at the group level instead of one report at a time.

`analyze-yuzu-focused-region-byte-series` drills into a single focused byte series and ranks the most frequently changing byte offsets inside each region, which is the first useful step toward isolating actual state fields.

Recommended workflow:

- open `C:\github\ssbu-adaptive-ai` as the active VS Code folder
- continue future work from this repo root instead of the installed mod folder
- treat the existing `Better Ai Beta` mod as reference material, not as the place to build the new system
