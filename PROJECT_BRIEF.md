# SSBU Adaptive AI Project Brief

## Purpose

Build a new Smash Ultimate AI project that can eventually support:

- stronger baseline gameplay than stock CPU behavior
- persistent learning across matches and across sessions
- player-style imitation
- human-level realism in perception, reaction, commitment, and execution

This repo exists because the currently installed mod is a compiled binary with no local source. Extending a compiled `.nro` blindly is the wrong path. The practical direction is to write a new Skyline plugin and supporting tooling, using the existing mod only as a behavior reference.

## Current reference mod that was analyzed

- Installed mod path:
  - `C:\Users\10ros\AppData\Roaming\yuzu\sdmc\ultimate\mods\Better Ai Beta`
- Public mod page:
  - `https://gamebanana.com/mods/593209`
- Author:
  - `Nozzly`
- Published:
  - `2025-05-08 04:11:49 +00:00`
- Latest listed update found during research:
  - `1.2.0`
  - `2025-09-08 06:06:04 +00:00`

## What was found in the installed Better Ai mod

### Local file structure

The installed folder contains:

- one compiled Skyline plugin:
  - `plugin.nro`
- one `fighter` folder containing only AI parameter overrides:
  - `attack_data_param.prc`
  - `attack_list_param.prc`

Counts found locally:

- `124` PRC files total
- `62` `attack_data_param.prc` files
- `62` `attack_list_param.prc` files
- `62` fighter directories with AI overrides

The local plugin file hash is:

- `plugin.nro` MD5:
  - `7A9CFE8B9D6CF61A2493EA316433DF12`

### GameBanana data recovered

The public page/API text describes the mod as:

- hand-adjusted PRC changes
- custom Skyline hook code
- CPUs controlling center stage differently
- CPUs valuing zoning differently
- CPUs playing more like human counterparts
- CPUs able to tech chase

The latest visible update found states:

- taunting was added
- gameplay was adjusted to be smarter in some situations

Files listed publicly during research:

- `better_ai_7e7b3.rar`
  - version `1.2.0`
  - description `Taunt Version`
  - archive MD5 `1ef17fff5a8d9010f88e3eedf8941755`
- `better_ai_75331.rar`
  - version `1.2.0`
  - description `Non Taunt Version`
  - archive MD5 `325db824a0c3a959723c4912c235f37b`
- `better_ai_beta.rar`
  - version `1.0.0`
  - description `Older Version`
  - archive MD5 `7b0f77a358030282031a651e2cf2125f`

### Reverse-engineering results from `plugin.nro`

The plugin exposes or imports symbols consistent with runtime AI decision hooks:

- `select_action`
- `update_action`
- `update_interrupt`
- `main`
- `A64HookFunction`
- `add_nro_load_hook`

Imported AI and control functions found:

- `app::ai::target_status_kind`
- `app::ai::status_kind`
- `app::ai::check_stat_air`
- `app::ai::check_over_ground`
- `app::ai::lr_to_target`
- `app::ai::distance_to_target`
- `app::ai::fighter_kind`
- `app::ai::check_stat_damage`
- `app::ai::check_target_stat_damage`
- `lib::lua_bind_get_value<int>`
- `app::ai_system::add_stick_abs`
- `app::ai_system::add_button`
- `app::sv_math::rand`

Other imported/runtime functions found:

- `skyline_tcp_send_raw`
- pthread synchronization and TLS functions
- allocator and memory functions such as `malloc`, `calloc`, `free`, `memcpy`, `memset`

Recovered local function sizes:

- `select_action`: `0xA1C`
- `update_action`: `0x4C`
- `update_interrupt`: `0x4C`
- `main`: `0x0C`

Important behavioral conclusion from disassembly:

- the plugin reads live match state
- the plugin checks fighter state, opponent state, air/ground state, distance, left/right relative position, and damage state
- the plugin then issues controller actions and uses RNG
- the code shape is consistent with reactive runtime logic, not with a persistent training system

### What was not found

No evidence was found for persistent AI memory:

- no local source code in the install
- no mod-specific sidecar save/config/profile files
- no obvious path strings or file I/O strings tied to this mod
- no clear save-path references inside the binary
- no hits for mod-specific identifiers in Yuzu save directories
- `C:\Users\10ros\AppData\Roaming\yuzu\sdmc\FsAccessLog.txt` was empty at the time of inspection

There was no evidence that the installed mod:

- learns the player across game restarts
- stores opponent history
- accumulates skill over repeated sessions

## Conclusion about the current Better Ai mod

The current mod appears to be:

- a fixed stronger AI mod
- made from static PRC tuning plus runtime decision hooks

It does not appear to be:

- a persistent learner
- a per-opponent memory system
- a self-training ML system

It may feel like it is learning because it is reacting better to current spacing, state, damage, and tech situations, but the underlying skill level appears fixed.

Confidence statement from the analysis:

- high confidence that it does not persist learning across game restarts or sessions
- fairly strong confidence that it does not maintain meaningful per-opponent learning across ordinary rematches either
- if it carries any state at all, it was not evidenced as a designed persistence system

## Core decision for this new project

Do not try to patch the compiled `plugin.nro` directly.

Preferred path:

- build a new Skyline plugin
- reproduce the useful hook points
- add a proper persistence layer
- add human-realism constraints
- later add player-style modeling

Secondary path if the original source is ever obtained later:

- inspect the original source
- compare its hook structure and fighter support against the new plugin
- borrow ideas where useful
- still prefer a clean maintained codebase in this repo rather than continuing from ad hoc binary patching

## Ambition levels discussed

There are three different goals that should not be confused:

### 1. Better static AI

This is what the current Better Ai mod mostly provides:

- stronger action selection
- better situational decisions
- smarter neutral/ledge/tech behavior

### 2. Persistent adaptive AI

This is feasible and should be the first serious milestone.

Meaning:

- the AI tracks opponent habits
- it updates a model during play
- it saves learned tendencies after the match
- it loads those tendencies in later matches

This is the realistic version of "the CPU learns you."

Important implementation note:

- the first real version should be a rule-based adaptive CPU with persistent habit memory
- that is much more realistic and maintainable than trying to build a full self-training ML system inside the runtime plugin

### 3. Specific-player style imitation

This is much harder, but still plausible.

Meaning:

- create a player-style baseline from a chosen player's matches
- run that style through a human-realistic runtime policy
- combine it with live opponent adaptation

This can feel convincingly like a player.

It is not the same as "becoming exactly that human."

## Reality check on video-based learning

Question asked:

- can the AI watch videos and matches of a specific player and become exactly like that player?

Answer:

- not exactly from video alone

Video alone does not directly provide:

- exact controller inputs
- exact frame timing
- exact internal game state
- hidden intent
- reaction vs prediction separation
- full state transitions at training quality

What video can provide reasonably well:

- rough style
- aggression level
- movement tempo
- common spacing habits
- ledge habits
- defensive tendencies
- combo starter preferences

What video usually cannot provide at high confidence by itself:

- frame-perfect inputs
- precise punish windows
- reliable action labels in every ambiguous moment
- a fully reconstructable state-action dataset

Result:

- video-only can support style approximation
- video-only is not enough for an exact player clone

## Best data sources ranked

Best to worst for this project:

1. direct replay or game telemetry
2. emulator or Skyline-based in-game capture
3. computer vision from video as fallback or supplement

Reason:

- telemetry gives direct state and input truth
- video requires inference and label reconstruction

## Existing tools and references found

There does not appear to be a turnkey public tool for Ultimate that takes ordinary match video and outputs:

- frame-accurate inputs
- full frame-by-frame game state
- a ready-to-train dataset for player cloning

Closest relevant things found:

### Ultimate replays

- `https://www.ssbwiki.com/Replay`

Important point:

- Ultimate replays are generated from recorded inputs, rules, and seed rather than storing raw video
- if replay data can be accessed directly, it is much better than trying to infer everything from video

### UltimateTrainingModpack

- `https://github.com/jugeeya/UltimateTrainingModpack`

Important point:

- it exposes raw inputs and "Smash-style" inputs in training mode
- this proves direct in-game telemetry and input capture are possible in the Ultimate modding ecosystem

### SmartCV / S.M.A.R.T.

- `https://skpeter.github.io/smart-user-guide/`

Important point:

- this is a computer-vision-based match data path
- it is useful as a nearby reference
- it is not a known turnkey frame-perfect player-cloning pipeline

### Super Smash Ultimate Match Analyzer

- `https://jaeyoony.github.io/final_report.pdf`

Important point:

- this research effort used computer vision for match analysis
- it explicitly ran into dataset labeling limitations
- this supports the conclusion that no mature public video-to-full-state pipeline is readily available

Practical conclusion:

- there is no known off-the-shelf program here that solves the full problem end to end
- a custom pipeline will almost certainly be required for serious player-style reconstruction
- because of that, telemetry-first development remains the correct priority

## Human-level realism goal

The user explicitly wants the AI to feel human, not simply weak.

That means:

- no impossible omniscience
- no instant reaction to everything
- no perfect frame-perfect adaptation every frame
- no robotic option coverage that only a machine would do

### Human realism principles

#### Visible-information only

The runtime policy should only act on information a human could plausibly perceive, or on carefully limited internal equivalents.

#### Reaction budget

The AI must have explicit perceptual and decision delay.

It should not:

- react at zero frames
- punish things the instant they become theoretically punishable

Community references around Ultimate input/display delay were identified here:

- `https://www.ssbwiki.com/Display_lag`
- `https://gist.github.com/blu-dev/e227d57a9e745fd8768bc3d41c8ea6b4`

Practical design implication:

- Ultimate already has built-in latency
- the AI still needs additional cognitive delay on top of that to feel human

#### Different delays for different tasks

Suggested starting model:

- obvious single-cue reactions: faster
- ambiguous multi-option situations: slower
- branch-heavy situations: slowest
- some options should be prediction-only, not reactable

#### Commitment windows

Humans do not re-plan perfectly every frame.

The AI should:

- commit to movement for short windows
- commit to defensive choices for short windows
- fail to instantly pivot to a better option after every new micro-cue

#### Execution noise

The AI should make bounded human-like errors:

- slight spacing misses
- late shield timings
- occasional failed confirms
- imperfect anti-airs
- missed whiff punishes
- occasional wrong ledge trap answer

#### Prediction over omniscience

Many human "reactions" are habit reads.

The AI should:

- use opponent history
- predict likely options
- only react instantly in cases that are truly meant to be reactable

#### Calibration from human data

Long-term realism should be tuned from real player logs:

- punish rate
- jump frequency
- shield behavior
- ledge option spread
- reaction delay distribution
- confirm success rate
- error rate by situation

## Recommended system architecture

### Layer 1: Telemetry capture

Goal:

- capture high-quality state and action data directly from game/runtime

Preferred sources:

- replay extraction if practical
- Skyline hook or emulator hook
- training-mode instrumentation where useful

Capture targets:

- fighter positions
- velocities
- percents
- action/status
- grounded/airborne state
- hitstun/shieldstun/invulnerability if accessible
- stage region / ledge state
- input history
- chosen action
- timestamp / frame index

### Layer 2: Persistent habit learner

Goal:

- make the AI learn a specific opponent over repeated matches and sessions

Track habits such as:

- jump rate in neutral
- roll in frequency
- roll out frequency
- shield after landing
- panic air dodge
- ledge getup option distribution
- getup attack usage
- directional influence tendencies if accessible
- burst range tendencies
- favorite escape routes

Persistence design:

- store a profile per player slot or per learned identity
- optionally key by opponent character
- optionally key by matchup
- apply decay so ancient habits fade

This is the realistic first implementation of persistent learning.

### Layer 3: Persona model

Goal:

- provide a player-style baseline before live adaptation starts

Possible persona traits:

- aggression
- groundedness vs aerial bias
- burst-option frequency
- ledge trapping style
- defensive patience
- offstage risk tolerance
- combo route preference
- shield usage pattern
- movement rhythm

This can be created from:

- replay/telemetry datasets from a specific player
- later, partially from video-derived labels if needed

### Layer 4: Runtime decision policy

Goal:

- merge baseline persona, live adaptation, realism limits, and game-state awareness

Inputs:

- current observable game state
- recent history
- persistent opponent profile
- persona parameters
- realism timing/noise parameters

Outputs:

- action priorities
- movement targets
- button presses
- confidence / commitment duration

### Layer 5: Evaluation and tuning

Goal:

- avoid a fake "smart" AI that is actually just cheating

Measure:

- punish conversion rate
- ledge trap success
- neutral win rate
- movement entropy
- repeatability
- reaction timing distribution
- human-likeness ratings from blind testers

## Practical implementation sequence

### Phase 1: New repo and project scaffolding

Done:

- created this repo
- documented current research and design direction

### Phase 2: Telemetry-first infrastructure

Build:

- a Skyline plugin or other capture layer
- frame-by-frame state logging
- action logging
- event segmentation

Reason:

- this solves the dataset problem better than video-first work

### Phase 3: Persistent opponent memory

Build:

- habit counters
- decayed weights
- save/load system
- profile management
- reset/clear tools

Deliverable:

- a CPU that truly improves against the same player across matches and sessions

### Phase 4: Human realism constraints

Build:

- reaction delay model
- commitment windows
- execution noise
- information restrictions

Deliverable:

- a CPU that feels more like a strong person and less like a script

### Phase 5: Player-style persona system

Build:

- offline dataset format
- persona fitting pipeline
- runtime persona parameters

Deliverable:

- a CPU that starts from a specific player's style before adapting live

### Phase 6: Video-assisted tooling, if still needed

Build only after telemetry-first work:

- CV labelers
- pose/state approximators
- weak labels from match footage

Reason:

- video should supplement direct data, not replace it if better data exists

## Persistence format recommendation

Start simple.

Suggested first save format:

- JSON or TOML for readability during development

Example concept:

```json
{
  "profile_version": 1,
  "opponent_key": "player1_default",
  "updated_at": "2026-03-06T00:00:00Z",
  "global_traits": {
    "neutral_jump_rate": 0.41,
    "landing_shield_rate": 0.34,
    "panic_airdodge_rate": 0.19,
    "roll_in_rate": 0.27,
    "roll_out_rate": 0.18
  },
  "matchup_overrides": {
    "captain_vs_mario": {
      "ledge_neutral_getup_rate": 0.44,
      "ledge_jump_rate": 0.20,
      "ledge_attack_rate": 0.08
    }
  },
  "confidence": {
    "global": 0.63,
    "captain_vs_mario": 0.42
  }
}
```

Later:

- switch to a compact binary format if needed

## Risks and constraints

### No source for the current Better Ai plugin

Implication:

- treat it as a black-box reference
- do not build the new system around binary patching it

### Save/write access must be designed carefully

Need:

- safe file location
- corruption resistance
- versioned profile format
- reset path

### Overfitting risk

A persistent learner can become brittle if it:

- memorizes too little data
- reacts too aggressively to small sample sizes
- never decays old habits

### Human realism can be lost easily

A strong adaptive AI can stop feeling human if:

- it reacts too quickly
- it chooses perfect counters too often
- it never commits to bad lines
- it uses hidden information directly

## Immediate next-step recommendation

Start with:

- telemetry capture
- persistent opponent-profile format
- a simple online habit learner
- realism constraints from day one

Do not start with:

- video-only imitation
- full ML training
- direct patching of the compiled Better Ai binary

## Session continuity instructions

For future work, the clean working root should be:

- `C:\github\ssbu-adaptive-ai`

Best continuation setup:

- open this repo as the active VS Code folder
- start future sessions from this repo root if possible

Strictly speaking, a new chat rooted here is not required if commands can target this path directly, but it is the cleaner setup because:

- the default working directory will be correct
- future repository edits will not accidentally land inside the live mod install
- repo-local context will be easier to maintain

If a future session starts here, this file should be the first thing loaded:

- `C:\github\ssbu-adaptive-ai\PROJECT_BRIEF.md`

## Source links used during research

- Better Ai mod page:
  - `https://gamebanana.com/mods/593209`
- GameBanana item text:
  - `https://api.gamebanana.com/Core/Item/Data?itemtype=Mod&itemid=593209&fields=text&return_keys=1`
- GameBanana update data:
  - `https://api.gamebanana.com/Core/Item/Data?itemtype=Mod&itemid=593209&fields=Updates().aLatestUpdates()&return_keys=1`
- GameBanana file metadata:
  - `https://api.gamebanana.com/Core/Item/Data?itemtype=Mod&itemid=593209&fields=Files().aFiles()&return_keys=1`
- SmashWiki replay overview:
  - `https://www.ssbwiki.com/Replay`
- UltimateTrainingModpack:
  - `https://github.com/jugeeya/UltimateTrainingModpack`
- Smart user guide:
  - `https://skpeter.github.io/smart-user-guide/`
- Match analyzer report:
  - `https://jaeyoony.github.io/final_report.pdf`
- SmashWiki display lag:
  - `https://www.ssbwiki.com/Display_lag`
- Latency explanation gist:
  - `https://gist.github.com/blu-dev/e227d57a9e745fd8768bc3d41c8ea6b4`
