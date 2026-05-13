# SSBU Adaptive AI

Skyline plugin for Super Smash Bros. Ultimate that learns your habits and adapts per-opponent. Runs on Yuzu (aarch64).

Three goals:
- Persistent opponent learning — habit profiles with decay, saved across sessions
- Human-realistic behavior — reaction windows, commitment windows, execution noise
- Player-style imitation — persona fitting from telemetry data

## Current Status

Build 20, awaiting match test. 546 tests pass on host (252 skyline_plugin + 294 adaptive_core).

Root cause of the freeze was identified after 11+ builds of bisection: two NRO instances both calling `A64HookFunction` on the same target address simultaneously, corrupting the trampoline. Build 20 fixes this with multi-phase hash-derived jitter — the NRO with the shorter delay installs first; the other sees the modified instruction during its stability re-read and skips. Needs 3 matches across restarts to confirm.

The design doc is in [PROJECT_BRIEF.md](PROJECT_BRIEF.md).

## Workspace

| Crate | What it does |
|-------|-------------|
| `adaptive_core` | Habit detection, decay-weighted opponent profiles, human-realism engine, persona system, decision policy |
| `skyline_plugin` | AArch64 Skyline plugin — hooks `update_action`/`select_action`/`update_interrupt`, frame ingestion, input control |
| `telemetry_cli` | Host-side CLI — Yuzu process memory scanning, baseline/target experiments, state-model synthesis, plugin deployment |

## Build & Test

```bash
# Native host (Windows) — runs all logic tests
cargo test --workspace

# Cross-compile NRO for Switch (requires cargo-skyline)
cd crates/skyline_plugin
cargo skyline build --release

# Deploy to Yuzu
cargo run -p telemetry_cli -- deploy-yuzu target/aarch64-skyline-switch/release/libskyline_plugin.nro
```

## Telemetry CLI

Memory scanning and state discovery:

```bash
cargo run -p telemetry_cli -- show-yuzu-discovery-status
cargo run -p telemetry_cli -- capture-yuzu-discovery-next-step
cargo run -p telemetry_cli -- summarize-yuzu-discovery-runs path/to/ssbu-discovery-runs
```

Profile and simulation:

```bash
cargo run -p telemetry_cli -- summarize path/to/capture.jsonl
cargo run -p telemetry_cli -- rebuild-profile path/to/capture.jsonl path/to/profile.json
cargo run -p telemetry_cli -- simulate-active-generated-policy path/to/plugin-config.json path/to/profile.json 120
cargo run -p telemetry_cli -- fit-persona path/to/capture.jsonl aggressive_falcon path/to/persona.json
cargo run -p telemetry_cli -- recommend-profile path/to/profile.json
```

See `cargo run -p telemetry_cli -- --help` for the full command list.

## License

MIT
