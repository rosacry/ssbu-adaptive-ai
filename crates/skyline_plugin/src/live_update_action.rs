use core::ffi::c_void;

use adaptive_core::{
    identity::{OpponentIdentity, PlayerSlot},
    telemetry::{
        CombatantId, DigitalButton, FacingDirection, InputSample, Situation, StageRegion,
        StickPosition,
    },
};
use time::OffsetDateTime;

use crate::{
    RawFighterState, RawFrameTick,
    coordinator::{CoordinatorEvent, MatchPhase},
    skyline_stub::SkylineRawFrameHookEngineCallbacks,
};

// Mirrored from skyline-smash's generated `lua_const.rs` so the live update_action
// path can classify damage states without calling `app::ai::check_stat_damage`,
// which freezes under Yuzu in this hook context.
const FIGHTER_STATUS_KIND_CAPTURE_DAMAGE: i32 = 0x43;
const FIGHTER_STATUS_KIND_JUMP_SQUAT: i32 = 0xA;
const FIGHTER_STATUS_KIND_JUMP: i32 = 0xB;
const FIGHTER_STATUS_KIND_JUMP_AERIAL: i32 = 0xC;
const FIGHTER_STATUS_KIND_FALL: i32 = 0xE;
const FIGHTER_STATUS_KIND_FALL_AERIAL: i32 = 0xF;
const FIGHTER_STATUS_KIND_FALL_SPECIAL: i32 = 0x10;
const FIGHTER_STATUS_KIND_LANDING: i32 = 0x16;
const FIGHTER_STATUS_KIND_LANDING_LIGHT: i32 = 0x17;
const FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR: i32 = 0x18;
const FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL: i32 = 0x19;
const FIGHTER_STATUS_KIND_LANDING_DAMAGE_LIGHT: i32 = 0x1A;
const FIGHTER_STATUS_KIND_ESCAPE_AIR: i32 = 0x22;
const FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE: i32 = 0x23;
const FIGHTER_STATUS_KIND_ATTACK_AIR: i32 = 0x36;
const FIGHTER_STATUS_KIND_DAMAGE: i32 = 0x47;
const FIGHTER_STATUS_KIND_DAMAGE_AIR: i32 = 0x48;
const FIGHTER_STATUS_KIND_DAMAGE_FLY: i32 = 0x49;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL: i32 = 0x4A;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR: i32 = 0x4B;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR: i32 = 0x4C;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U: i32 = 0x4D;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D: i32 = 0x4E;
const FIGHTER_STATUS_KIND_DAMAGE_FALL: i32 = 0x4F;
const FIGHTER_STATUS_KIND_DOWN_DAMAGE: i32 = 0x5A;
const FIGHTER_STATUS_KIND_DAMAGE_SONG_START: i32 = 0x62;
const FIGHTER_STATUS_KIND_DAMAGE_SONG: i32 = 0x63;
const FIGHTER_STATUS_KIND_DAMAGE_SONG_FALL: i32 = 0x64;
const FIGHTER_STATUS_KIND_DAMAGE_SONG_END: i32 = 0x65;
const FIGHTER_STATUS_KIND_SLIP_DAMAGE: i32 = 0x87;
const FIGHTER_STATUS_KIND_TREAD_DAMAGE: i32 = 0xB9;
const FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV: i32 = 0xBA;
const FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR: i32 = 0xBB;
const FIGHTER_STATUS_KIND_CAPTURE_DAMAGE_YOSHI: i32 = 0xF7;
const FIGHTER_STATUS_KIND_SAVING_DAMAGE: i32 = 0x148;
const FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY: i32 = 0x149;
const FIGHTER_STATUS_KIND_SAVING_DAMAGE_AIR: i32 = 0x14C;
const FIGHTER_STATUS_KIND_SPECIAL_HI: i32 = 0x1DE;
const FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START: i32 = 0x1A3;
const FIGHTER_STATUS_KIND_DAMAGE_SLEEP: i32 = 0x1A4;
const FIGHTER_STATUS_KIND_DAMAGE_SLEEP_FALL: i32 = 0x1A5;
const FIGHTER_STATUS_KIND_DAMAGE_SLEEP_END: i32 = 0x1A6;
const FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_JUMP_BOARD: i32 = 0x1BD;
const FIGHTER_STATUS_KIND_WAIT: i32 = 0x00;
const FIGHTER_STATUS_KIND_WALK: i32 = 0x01;
const FIGHTER_STATUS_KIND_DASH: i32 = 0x05;
const FIGHTER_STATUS_KIND_RUN: i32 = 0x06;
const FIGHTER_STATUS_KIND_TURN: i32 = 0x08;
const FIGHTER_STATUS_KIND_SQUAT: i32 = 0x13;
const FIGHTER_STATUS_KIND_SQUAT_WAIT: i32 = 0x14;
const FIGHTER_STATUS_KIND_GUARD_ON: i32 = 0x1C;
const FIGHTER_STATUS_KIND_GUARD: i32 = 0x1D;
const FIGHTER_STATUS_KIND_GUARD_OFF: i32 = 0x1E;
const FIGHTER_STATUS_KIND_ESCAPE_F: i32 = 0x1F;
const FIGHTER_STATUS_KIND_ESCAPE_B: i32 = 0x20;
const FIGHTER_STATUS_KIND_ESCAPE: i32 = 0x21;
const FIGHTER_STATUS_KIND_ATTACK: i32 = 0x24;
const FIGHTER_STATUS_KIND_ATTACK_DASH: i32 = 0x26;
const FIGHTER_STATUS_KIND_ATTACK_S3: i32 = 0x27;
const FIGHTER_STATUS_KIND_ATTACK_HI3: i32 = 0x28;
const FIGHTER_STATUS_KIND_ATTACK_LW3: i32 = 0x29;
const FIGHTER_STATUS_KIND_ATTACK_S4_START: i32 = 0x2C;
const FIGHTER_STATUS_KIND_ATTACK_S4: i32 = 0x2D;
const FIGHTER_STATUS_KIND_ATTACK_HI4_START: i32 = 0x2E;
const FIGHTER_STATUS_KIND_ATTACK_HI4: i32 = 0x2F;
const FIGHTER_STATUS_KIND_ATTACK_LW4_START: i32 = 0x30;
const FIGHTER_STATUS_KIND_ATTACK_LW4: i32 = 0x31;
const FIGHTER_STATUS_KIND_ATTACK_AIR_N: i32 = 0x37;
const FIGHTER_STATUS_KIND_ATTACK_AIR_F: i32 = 0x38;
const FIGHTER_STATUS_KIND_ATTACK_AIR_B: i32 = 0x39;
const FIGHTER_STATUS_KIND_ATTACK_AIR_HI: i32 = 0x3A;
const FIGHTER_STATUS_KIND_ATTACK_AIR_LW: i32 = 0x3B;
const FIGHTER_STATUS_KIND_CATCH: i32 = 0x3C;
const FIGHTER_STATUS_KIND_SPECIAL_N: i32 = 0x1DB;
const FIGHTER_STATUS_KIND_SPECIAL_S: i32 = 0x1DC;
const FIGHTER_STATUS_KIND_SPECIAL_LW: i32 = 0x1DF;
const FIGHTER_STATUS_KIND_PASS: i32 = 0x74;
const FIGHTER_STATUS_KIND_CLIFF_CATCH: i32 = 0x78;
const FIGHTER_STATUS_KIND_CLIFF_WAIT: i32 = 0x79;
const FIGHTER_STATUS_KIND_CLIFF_CLIMB: i32 = 0x7A;
const FIGHTER_STATUS_KIND_CLIFF_JUMP1: i32 = 0x7B;
const FIGHTER_STATUS_KIND_CLIFF_JUMP2: i32 = 0x7C;
const FIGHTER_STATUS_KIND_CLIFF_ATTACK: i32 = 0x7D;
const FIGHTER_STATUS_KIND_CLIFF_ESCAPE: i32 = 0x7E;
const FIGHTER_STATUS_KIND_DEAD: i32 = 0x02;
const FIGHTER_STATUS_KIND_REBIRTH: i32 = 0x03;
const FIGHTER_STATUS_KIND_ENTRY: i32 = 0x04;

fn is_damage_reaction_status_kind(status_kind: i32) -> bool {
    matches!(
        status_kind,
        FIGHTER_STATUS_KIND_CAPTURE_DAMAGE
            | FIGHTER_STATUS_KIND_DAMAGE
            | FIGHTER_STATUS_KIND_DAMAGE_AIR
            | FIGHTER_STATUS_KIND_DAMAGE_FLY
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D
            | FIGHTER_STATUS_KIND_DAMAGE_FALL
            | FIGHTER_STATUS_KIND_DOWN_DAMAGE
            | FIGHTER_STATUS_KIND_DAMAGE_SONG_START
            | FIGHTER_STATUS_KIND_DAMAGE_SONG
            | FIGHTER_STATUS_KIND_DAMAGE_SONG_FALL
            | FIGHTER_STATUS_KIND_DAMAGE_SONG_END
            | FIGHTER_STATUS_KIND_SLIP_DAMAGE
            | FIGHTER_STATUS_KIND_TREAD_DAMAGE
            | FIGHTER_STATUS_KIND_TREAD_DAMAGE_RV
            | FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR
            | FIGHTER_STATUS_KIND_CAPTURE_DAMAGE_YOSHI
            | FIGHTER_STATUS_KIND_SAVING_DAMAGE
            | FIGHTER_STATUS_KIND_SAVING_DAMAGE_FLY
            | FIGHTER_STATUS_KIND_SAVING_DAMAGE_AIR
            | FIGHTER_STATUS_KIND_DAMAGE_SLEEP_START
            | FIGHTER_STATUS_KIND_DAMAGE_SLEEP
            | FIGHTER_STATUS_KIND_DAMAGE_SLEEP_FALL
            | FIGHTER_STATUS_KIND_DAMAGE_SLEEP_END
            | FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_JUMP_BOARD
    )
}

fn is_known_airborne_status_kind(status_kind: i32) -> bool {
    matches!(
        status_kind,
        FIGHTER_STATUS_KIND_JUMP
            | FIGHTER_STATUS_KIND_JUMP_AERIAL
            | FIGHTER_STATUS_KIND_FALL
            | FIGHTER_STATUS_KIND_FALL_AERIAL
            | FIGHTER_STATUS_KIND_FALL_SPECIAL
            | FIGHTER_STATUS_KIND_ESCAPE_AIR
            | FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE
            | FIGHTER_STATUS_KIND_ATTACK_AIR
            | FIGHTER_STATUS_KIND_ATTACK_AIR_N
            | FIGHTER_STATUS_KIND_ATTACK_AIR_F
            | FIGHTER_STATUS_KIND_ATTACK_AIR_B
            | FIGHTER_STATUS_KIND_ATTACK_AIR_HI
            | FIGHTER_STATUS_KIND_ATTACK_AIR_LW
            | FIGHTER_STATUS_KIND_PASS
            | FIGHTER_STATUS_KIND_CLIFF_JUMP1
            | FIGHTER_STATUS_KIND_CLIFF_JUMP2
            | FIGHTER_STATUS_KIND_SPECIAL_HI
    )
}

fn is_known_grounded_status_kind(status_kind: i32) -> bool {
    matches!(
        status_kind,
        FIGHTER_STATUS_KIND_JUMP_SQUAT
            | FIGHTER_STATUS_KIND_LANDING
            | FIGHTER_STATUS_KIND_LANDING_LIGHT
            | FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR
            | FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL
            | FIGHTER_STATUS_KIND_LANDING_DAMAGE_LIGHT
            | FIGHTER_STATUS_KIND_GUARD_ON
            | FIGHTER_STATUS_KIND_GUARD
            | FIGHTER_STATUS_KIND_GUARD_OFF
            | FIGHTER_STATUS_KIND_ESCAPE_F
            | FIGHTER_STATUS_KIND_ESCAPE_B
            | FIGHTER_STATUS_KIND_ESCAPE
            | FIGHTER_STATUS_KIND_CLIFF_CLIMB
            | FIGHTER_STATUS_KIND_CLIFF_ATTACK
            | FIGHTER_STATUS_KIND_CLIFF_ESCAPE
    )
}

fn infer_safe_airborne_state(status_kind: i32, position_y: f32, velocity_y: f32) -> bool {
    if is_known_airborne_status_kind(status_kind) {
        true
    } else if is_known_grounded_status_kind(status_kind) {
        false
    } else if position_y < -10.0 {
        true
    } else {
        velocity_y.abs() > 0.05
    }
}

fn is_cliff_status_kind(status_kind: i32) -> bool {
    matches!(
        status_kind,
        FIGHTER_STATUS_KIND_CLIFF_CATCH
            | FIGHTER_STATUS_KIND_CLIFF_WAIT
    )
}

/// Translate a numeric SSBU `status_kind` into a human-readable action label
/// that the `OpponentEventDetector` can pattern-match against.  Unknown status
/// kinds fall through to `"status_{status_kind}"` which is silently ignored by
/// the detector — no habits are lost, they are simply unrecognised.
fn status_kind_to_action_label(status_kind: i32) -> String {
    match status_kind {
        FIGHTER_STATUS_KIND_WAIT => "wait".into(),
        FIGHTER_STATUS_KIND_WALK => "walk".into(),
        FIGHTER_STATUS_KIND_DASH => "dash".into(),
        FIGHTER_STATUS_KIND_RUN => "run".into(),
        FIGHTER_STATUS_KIND_TURN => "turn".into(),
        FIGHTER_STATUS_KIND_SQUAT => "squat".into(),
        FIGHTER_STATUS_KIND_SQUAT_WAIT => "squat_wait".into(),
        FIGHTER_STATUS_KIND_JUMP_SQUAT => "jump_squat".into(),
        FIGHTER_STATUS_KIND_JUMP => "jump".into(),
        FIGHTER_STATUS_KIND_JUMP_AERIAL => "jump_aerial".into(),
        FIGHTER_STATUS_KIND_FALL => "fall".into(),
        FIGHTER_STATUS_KIND_FALL_AERIAL => "fall_aerial".into(),
        FIGHTER_STATUS_KIND_FALL_SPECIAL => "fall_special".into(),
        FIGHTER_STATUS_KIND_LANDING => "landing".into(),
        FIGHTER_STATUS_KIND_LANDING_LIGHT => "landing_light".into(),
        FIGHTER_STATUS_KIND_LANDING_ATTACK_AIR => "landing_attack_air".into(),
        FIGHTER_STATUS_KIND_LANDING_FALL_SPECIAL => "landing_fall_special".into(),
        FIGHTER_STATUS_KIND_LANDING_DAMAGE_LIGHT => "landing_damage_light".into(),
        FIGHTER_STATUS_KIND_GUARD_ON => "guard_on".into(),
        FIGHTER_STATUS_KIND_GUARD => "guard".into(),
        FIGHTER_STATUS_KIND_GUARD_OFF => "guard_off".into(),
        FIGHTER_STATUS_KIND_ESCAPE_F => "escape_f".into(),
        FIGHTER_STATUS_KIND_ESCAPE_B => "escape_b".into(),
        FIGHTER_STATUS_KIND_ESCAPE => "escape".into(),
        FIGHTER_STATUS_KIND_ESCAPE_AIR => "escape_air".into(),
        FIGHTER_STATUS_KIND_ESCAPE_AIR_SLIDE => "escape_air_slide".into(),
        FIGHTER_STATUS_KIND_ATTACK => "attack".into(),
        FIGHTER_STATUS_KIND_ATTACK_DASH => "attack_dash".into(),
        FIGHTER_STATUS_KIND_ATTACK_S3 => "attack_s3".into(),
        FIGHTER_STATUS_KIND_ATTACK_HI3 => "attack_hi3".into(),
        FIGHTER_STATUS_KIND_ATTACK_LW3 => "attack_lw3".into(),
        FIGHTER_STATUS_KIND_ATTACK_S4_START => "attack_s4_start".into(),
        FIGHTER_STATUS_KIND_ATTACK_S4 => "attack_s4".into(),
        FIGHTER_STATUS_KIND_ATTACK_HI4_START => "attack_hi4_start".into(),
        FIGHTER_STATUS_KIND_ATTACK_HI4 => "attack_hi4".into(),
        FIGHTER_STATUS_KIND_ATTACK_LW4_START => "attack_lw4_start".into(),
        FIGHTER_STATUS_KIND_ATTACK_LW4 => "attack_lw4".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR => "attack_air".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR_N => "attack_air_n".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR_F => "attack_air_f".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR_B => "attack_air_b".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR_HI => "attack_air_hi".into(),
        FIGHTER_STATUS_KIND_ATTACK_AIR_LW => "attack_air_lw".into(),
        FIGHTER_STATUS_KIND_CATCH => "catch".into(),
        FIGHTER_STATUS_KIND_SPECIAL_N => "special_n".into(),
        FIGHTER_STATUS_KIND_SPECIAL_S => "special_s".into(),
        FIGHTER_STATUS_KIND_SPECIAL_HI => "special_hi".into(),
        FIGHTER_STATUS_KIND_SPECIAL_LW => "special_lw".into(),
        FIGHTER_STATUS_KIND_PASS => "pass".into(),
        FIGHTER_STATUS_KIND_CLIFF_CATCH => "cliff_catch".into(),
        FIGHTER_STATUS_KIND_CLIFF_WAIT => "cliff_wait".into(),
        FIGHTER_STATUS_KIND_CLIFF_CLIMB => "cliff_climb".into(),
        FIGHTER_STATUS_KIND_CLIFF_JUMP1 => "cliff_jump1".into(),
        FIGHTER_STATUS_KIND_CLIFF_JUMP2 => "cliff_jump2".into(),
        FIGHTER_STATUS_KIND_CLIFF_ATTACK => "cliff_attack".into(),
        FIGHTER_STATUS_KIND_CLIFF_ESCAPE => "cliff_escape".into(),
        FIGHTER_STATUS_KIND_DEAD => "dead".into(),
        FIGHTER_STATUS_KIND_REBIRTH => "rebirth".into(),
        FIGHTER_STATUS_KIND_ENTRY => "entry".into(),
        FIGHTER_STATUS_KIND_DAMAGE => "damage".into(),
        FIGHTER_STATUS_KIND_DAMAGE_AIR => "damage_air".into(),
        FIGHTER_STATUS_KIND_DAMAGE_FLY => "damage_fly".into(),
        FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL => "damage_fly_roll".into(),
        FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR => "damage_fly_meteor".into(),
        FIGHTER_STATUS_KIND_DAMAGE_FALL => "damage_fall".into(),
        _ => format!("status_{status_kind}"),
    }
}

#[cfg(target_arch = "aarch64")]
enum LiveFrameTickDiagnosticMode {
    Lightweight,
    AiKinematicsOnly,
    AiKinematicsPlusStatus,
    AiKinematicsPlusStatusAndDamage,
    AiKinematicsPlusStatusAndAirState,
    AiOnly,
    Full,
}

#[cfg(target_arch = "aarch64")]
// Build #27: upgraded from Lightweight to Full now that Build #26 proved the
// off-thread observation channel is stable. Fighter data is needed for the
// adaptive pipeline (habit detection, profile learning, policy decisions).
const LIVE_UPDATE_ACTION_DIAGNOSTIC_FRAME_TICK_MODE: LiveFrameTickDiagnosticMode =
    LiveFrameTickDiagnosticMode::Full;
#[cfg(not(target_arch = "aarch64"))]
const LIVE_UPDATE_ACTION_DIAGNOSTIC_FRAME_TICK_MODE: LiveFrameTickDiagnosticMode =
    LiveFrameTickDiagnosticMode::Full;
#[cfg(target_arch = "aarch64")]
// Build #27: enabled full callback surface. The off-thread channel means the
// bridge Mutex is never held from the hot-path thread, so reading identity
// and input is safe.
const LIVE_UPDATE_ACTION_DIAGNOSTIC_MINIMAL_CALLBACK_SURFACE: bool = false;
#[cfg(not(target_arch = "aarch64"))]
const LIVE_UPDATE_ACTION_DIAGNOSTIC_MINIMAL_CALLBACK_SURFACE: bool = false;

#[cfg(target_arch = "aarch64")]
use std::{
    collections::{BTreeSet, HashMap},
    sync::{LazyLock, Mutex},
};

#[cfg(target_arch = "aarch64")]
#[derive(Clone, Debug)]
struct LiveInputCacheEntry {
    frame_index: u64,
    input: InputSample,
    override_prepared: bool,
    in_game: bool,
}

#[cfg(target_arch = "aarch64")]
static LIVE_UPDATE_ACTION_INPUT_CACHE: LazyLock<Mutex<HashMap<usize, LiveInputCacheEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[cfg(target_arch = "aarch64")]
pub fn live_update_action_raw_engine_callbacks() -> SkylineRawFrameHookEngineCallbacks {
    live_raw_engine_callbacks(match LIVE_UPDATE_ACTION_DIAGNOSTIC_FRAME_TICK_MODE {
        LiveFrameTickDiagnosticMode::Lightweight => live_frame_tick_lightweight,
        LiveFrameTickDiagnosticMode::AiKinematicsOnly => live_frame_tick_ai_kinematics_only,
        LiveFrameTickDiagnosticMode::AiKinematicsPlusStatus => {
            live_frame_tick_ai_kinematics_plus_status
        }
        LiveFrameTickDiagnosticMode::AiKinematicsPlusStatusAndDamage => {
            live_frame_tick_ai_kinematics_plus_status_and_damage
        }
        LiveFrameTickDiagnosticMode::AiKinematicsPlusStatusAndAirState => {
            live_frame_tick_ai_kinematics_plus_status_and_air_state
        }
        LiveFrameTickDiagnosticMode::AiOnly => live_frame_tick_ai_only,
        LiveFrameTickDiagnosticMode::Full => live_frame_tick,
    })
}

#[cfg(target_arch = "aarch64")]
pub fn live_select_action_raw_engine_callbacks() -> SkylineRawFrameHookEngineCallbacks {
    live_raw_engine_callbacks(live_frame_tick)
}

#[cfg(target_arch = "aarch64")]
fn live_raw_engine_callbacks(
    frame_tick: fn(*const c_void) -> RawFrameTick,
) -> SkylineRawFrameHookEngineCallbacks {
    SkylineRawFrameHookEngineCallbacks {
        observed_at: live_observed_at,
        phase: live_phase,
        stage: live_stage,
        ai_character: live_ai_character,
        opponent_identity: live_opponent_identity,
        frame_tick,
        snapshot_input: live_snapshot_input,
        set_left_stick: live_set_left_stick,
        set_c_stick: live_set_c_stick,
        set_held_buttons: live_set_held_buttons,
        set_pressed_buttons: live_set_pressed_buttons,
        emit_event: live_emit_event,
    }
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct LuaState(u64);

#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct L2CAgent {
    vtable: *const *const c_void,
    lua_state: *mut LuaState,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct L2CAgentBase {
    agent: L2CAgent,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct L2CFighterAIBase {
    agent_base: L2CAgentBase,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
struct L2CFighterAIModeBase {
    ai_base: L2CFighterAIBase,
}

#[cfg(target_arch = "aarch64")]
#[repr(C)]
#[derive(Clone, Copy)]
struct Vector2f {
    x: f32,
    y: f32,
}

#[cfg(target_arch = "aarch64")]
#[repr(transparent)]
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct ControlPadButton(i32);

#[cfg(target_arch = "aarch64")]
impl ControlPadButton {
    const ATTACK: Self = Self(0x1);
    const SPECIAL: Self = Self(0x2);
    const JUMP: Self = Self(0x4);
    const GUARD: Self = Self(0x8);
    const CATCH: Self = Self(0x10);
    const SMASH: Self = Self(0x20);
    const APPEAL_HI: Self = Self(0x400);
    const APPEAL_LW: Self = Self(0x1000);
    const APPEAL_SR: Self = Self(0x4000);
}

#[cfg(target_arch = "aarch64")]
mod ffi {
    use super::{ControlPadButton, LuaState, L2CFighterAIModeBase, Vector2f};

    pub mod ai {
        use super::LuaState;

        unsafe extern "C" {
            #[link_name = "_ZN3app2ai15is_valid_targetEP9lua_State"]
            pub fn is_valid_target(state: *mut LuaState) -> bool;

            #[link_name = "_ZN3app2ai12fighter_kindEP9lua_State"]
            pub fn fighter_kind(state: *mut LuaState) -> u32;

            #[link_name = "_ZN3app2ai19target_fighter_kindEP9lua_State"]
            pub fn target_fighter_kind(state: *mut LuaState) -> u32;

            #[link_name = "_ZN3app2ai5pos_xEP9lua_State"]
            pub fn pos_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai5pos_yEP9lua_State"]
            pub fn pos_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai7speed_xEP9lua_State"]
            pub fn speed_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai7speed_yEP9lua_State"]
            pub fn speed_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai6damageEP9lua_State"]
            pub fn damage(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai2lrEP9lua_State"]
            pub fn lr(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai11status_kindEP9lua_State"]
            pub fn status_kind(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai12update_countEP9lua_State"]
            pub fn update_count(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai12target_pos_xEP9lua_State"]
            pub fn target_pos_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai12target_pos_yEP9lua_State"]
            pub fn target_pos_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai14target_speed_xEP9lua_State"]
            pub fn target_speed_x(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai14target_speed_yEP9lua_State"]
            pub fn target_speed_y(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai13target_damageEP9lua_State"]
            pub fn target_damage(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai9target_lrEP9lua_State"]
            pub fn target_lr(state: *mut LuaState) -> f32;

            #[link_name = "_ZN3app2ai18target_status_kindEP9lua_State"]
            pub fn target_status_kind(state: *mut LuaState) -> i32;

            #[link_name = "_ZN3app2ai21check_target_stat_airEP9lua_State"]
            pub fn check_target_stat_air(state: *mut LuaState) -> bool;

            #[link_name = "_ZN3app2ai26disable_command_ground_allEP9lua_State"]
            pub fn disable_command_ground_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai23disable_command_air_allEP9lua_State"]
            pub fn disable_command_air_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai33disable_command_attack_button_allEP9lua_State"]
            pub fn disable_command_attack_button_all(state: *mut LuaState);

            #[link_name = "_ZN3app2ai34disable_command_special_button_allEP9lua_State"]
            pub fn disable_command_special_button_all(state: *mut LuaState);
        }
    }

    pub mod ai_system {
        use super::{ControlPadButton, LuaState, Vector2f};

        unsafe extern "C" {
            #[link_name = "_ZN3app9ai_system10add_buttonEP9lua_StateNS_20ControlPadButtonKindE"]
            pub fn add_button(state: *mut LuaState, button: ControlPadButton);

            #[link_name = "_ZN3app9ai_system13add_stick_absEP9lua_StateRKN3phx8Vector2fE"]
            pub fn add_stick_abs(state: *mut LuaState, offset: *const Vector2f);

            #[link_name = "_ZN3app9ai_system28is_input_available_for_entryEP9lua_State"]
            pub fn is_input_available_for_entry(state: *mut LuaState) -> bool;

            #[link_name = "_ZN3app9ai_system11reset_stickEP9lua_State"]
            pub fn reset_stick(state: *mut LuaState);

            #[link_name = "_ZN3app9ai_system18set_action_id_noneEP9lua_State"]
            pub fn set_action_id_none(state: *mut LuaState);
        }
    }

    pub mod mode_base {
        use super::L2CFighterAIModeBase;

        unsafe extern "C" {
            #[link_name = "_ZN7lua2cpp20L2CFighterAIModeBase23change_mode_action_noneEv"]
            pub fn change_mode_action_none(this: *mut L2CFighterAIModeBase);
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn neutral_input() -> InputSample {
    InputSample {
        left_stick: StickPosition { x: 0.0, y: 0.0 },
        c_stick: None,
        held_buttons: Vec::new(),
        pressed_buttons: Vec::new(),
    }
}

#[cfg(target_arch = "aarch64")]
fn context_as_mode_base(context: *const c_void) -> Option<*mut L2CFighterAIModeBase> {
    (!context.is_null()).then_some(context.cast_mut().cast())
}

#[cfg(target_arch = "aarch64")]
fn lua_state_from_context(context: *const c_void) -> Option<*mut LuaState> {
    let this = context_as_mode_base(context)?;
    let state = unsafe { (*this).ai_base.agent_base.agent.lua_state };
    (!state.is_null()).then_some(state)
}

#[cfg(target_arch = "aarch64")]
fn frame_index_for_state(state: *mut LuaState) -> u64 {
    unsafe { ffi::ai::update_count(state).max(0) as u64 }
}

#[cfg(target_arch = "aarch64")]
fn live_input_cache_entry<F, R>(state: *mut LuaState, action: F) -> R
where
    F: FnOnce(&mut LiveInputCacheEntry) -> R,
{
    let frame_index = frame_index_for_state(state);
    let state_key = state as usize;
    let mut cache = LIVE_UPDATE_ACTION_INPUT_CACHE
        .lock()
        .expect("live update_action input cache lock poisoned");
    let entry = cache.entry(state_key).or_insert_with(|| LiveInputCacheEntry {
        frame_index,
        input: neutral_input(),
        override_prepared: false,
        in_game: false,
    });

    if entry.frame_index != frame_index {
        entry.frame_index = frame_index;
        entry.input = neutral_input();
        entry.override_prepared = false;
        if frame_index == 0 {
            entry.in_game = false;
        }
    }

    action(entry)
}

#[cfg(target_arch = "aarch64")]
fn snapshot_cached_input(state: *mut LuaState) -> InputSample {
    live_input_cache_entry(state, |entry| entry.input.clone())
}

#[cfg(target_arch = "aarch64")]
fn facing_from_lr(lr: f32) -> FacingDirection {
    if lr >= 0.0 {
        FacingDirection::Right
    } else {
        FacingDirection::Left
    }
}

#[cfg(target_arch = "aarch64")]
fn stage_region_for_position(position_x: f32, position_y: f32) -> StageRegion {
    if position_y < -10.0 {
        StageRegion::Offstage
    } else if position_y > 30.0 {
        StageRegion::Platform
    } else if position_x.abs() > 110.0 {
        StageRegion::Corner
    } else {
        StageRegion::Center
    }
}

#[cfg(target_arch = "aarch64")]
fn ai_situation(state: *mut LuaState, status_kind: i32, position_y: f32) -> Situation {
    let velocity_y = unsafe { ffi::ai::speed_y(state) };
    let airborne = infer_safe_airborne_state(status_kind, position_y, velocity_y);

    if is_damage_reaction_status_kind(status_kind) {
        Situation::Hitstun
    } else if is_cliff_status_kind(status_kind) {
        Situation::HangingLedge
    } else if position_y < -10.0 {
        Situation::Offstage
    } else if airborne {
        Situation::Airborne
    } else {
        Situation::Grounded
    }
}

#[cfg(target_arch = "aarch64")]
fn target_situation(state: *mut LuaState, status_kind: i32, position_y: f32) -> Situation {
    let airborne = unsafe { ffi::ai::check_target_stat_air(state) };

    if is_damage_reaction_status_kind(status_kind) {
        Situation::Hitstun
    } else if is_cliff_status_kind(status_kind) {
        Situation::HangingLedge
    } else if position_y < -10.0 {
        Situation::Offstage
    } else if airborne {
        Situation::Airborne
    } else {
        Situation::Grounded
    }
}

#[cfg(target_arch = "aarch64")]
fn fighter_kind_label(kind: u32) -> String {
    format!("kind_{kind:02x}")
}

#[cfg(target_arch = "aarch64")]
fn live_observed_at(context: *const c_void) -> OffsetDateTime {
    let _ = context;
    OffsetDateTime::now_utc()
}

#[cfg(target_arch = "aarch64")]
fn live_phase(context: *const c_void) -> MatchPhase {
    let Some(state) = lua_state_from_context(context) else {
        return MatchPhase::Loading;
    };

    if frame_index_for_state(state) > 0 {
        MatchPhase::InGame
    } else {
        MatchPhase::Loading
    }
}

#[cfg(target_arch = "aarch64")]
fn live_stage(context: *const c_void) -> Option<String> {
    let _ = context;
    None
}

#[cfg(target_arch = "aarch64")]
fn live_ai_character(context: *const c_void) -> Option<String> {
    if LIVE_UPDATE_ACTION_DIAGNOSTIC_MINIMAL_CALLBACK_SURFACE {
        let _ = context;
        return None;
    }

    let state = lua_state_from_context(context)?;
    Some(fighter_kind_label(unsafe { ffi::ai::fighter_kind(state) }))
}

#[cfg(target_arch = "aarch64")]
fn live_opponent_identity(context: *const c_void) -> OpponentIdentity {
    if LIVE_UPDATE_ACTION_DIAGNOSTIC_MINIMAL_CALLBACK_SURFACE {
        let _ = context;
        return OpponentIdentity {
            slot: PlayerSlot::P1,
            tag: None,
            character: None,
        };
    }

    let character = lua_state_from_context(context).and_then(|state| {
        if unsafe { ffi::ai::is_valid_target(state) } {
            Some(fighter_kind_label(unsafe { ffi::ai::target_fighter_kind(state) }))
        } else {
            None
        }
    });

    OpponentIdentity {
        slot: PlayerSlot::P1,
        tag: None,
        character,
    }
}

#[cfg(target_arch = "aarch64")]
fn build_ai_fighter_state(state: *mut LuaState, input: InputSample) -> RawFighterState {
    // Preserve the staged read order that survived under Yuzu during live
    // update_action probing; collapsing the same reads into a different sequence
    // reintroduced the freeze.
    build_ai_fighter_state_kinematics_plus_status_and_air_state(state, input)
}

#[cfg(target_arch = "aarch64")]
fn build_ai_fighter_state_kinematics_only(state: *mut LuaState, input: InputSample) -> RawFighterState {
    let position_x = unsafe { ffi::ai::pos_x(state) };
    let position_y = unsafe { ffi::ai::pos_y(state) };

    RawFighterState {
        fighter: CombatantId::AdaptiveAi,
        character: Some(fighter_kind_label(unsafe { ffi::ai::fighter_kind(state) })),
        position_x,
        position_y,
        velocity_x: unsafe { ffi::ai::speed_x(state) },
        velocity_y: unsafe { ffi::ai::speed_y(state) },
        percent: unsafe { ffi::ai::damage(state) },
        stock_count: 3,
        action: "status_unknown".to_string(),
        situation: Situation::Grounded,
        hitstun_frames: None,
        shieldstun_frames: None,
        invulnerable: false,
        stage_region: StageRegion::Center,
        facing: facing_from_lr(unsafe { ffi::ai::lr(state) }),
        input: Some(input),
    }
}

#[cfg(target_arch = "aarch64")]
fn build_ai_fighter_state_kinematics_plus_status(
    state: *mut LuaState,
    input: InputSample,
) -> RawFighterState {
    let mut fighter = build_ai_fighter_state_kinematics_only(state, input);
    fighter.action = status_kind_to_action_label(unsafe { ffi::ai::status_kind(state) });
    fighter
}

#[cfg(target_arch = "aarch64")]
fn build_ai_fighter_state_kinematics_plus_status_and_damage(
    state: *mut LuaState,
    input: InputSample,
) -> RawFighterState {
    let mut fighter = build_ai_fighter_state_kinematics_only(state, input);
    let status_kind = unsafe { ffi::ai::status_kind(state) };
    let damaged = is_damage_reaction_status_kind(status_kind);
    fighter.action = status_kind_to_action_label(status_kind);
    fighter.hitstun_frames = damaged.then_some(1);
    fighter.situation = if damaged {
        Situation::Hitstun
    } else {
        Situation::Grounded
    };
    fighter
}

#[cfg(target_arch = "aarch64")]
fn build_ai_fighter_state_kinematics_plus_status_and_air_state(
    state: *mut LuaState,
    input: InputSample,
) -> RawFighterState {
    let mut fighter = build_ai_fighter_state_kinematics_only(state, input);
    let status_kind = unsafe { ffi::ai::status_kind(state) };
    let damaged = is_damage_reaction_status_kind(status_kind);
    let airborne = infer_safe_airborne_state(status_kind, fighter.position_y, fighter.velocity_y);

    fighter.action = status_kind_to_action_label(status_kind);
    fighter.hitstun_frames = damaged.then_some(1);
    fighter.situation = if damaged {
        Situation::Hitstun
    } else if is_cliff_status_kind(status_kind) {
        Situation::HangingLedge
    } else if fighter.position_y < -10.0 {
        Situation::Offstage
    } else if airborne {
        Situation::Airborne
    } else {
        Situation::Grounded
    };
    fighter.stage_region = stage_region_for_position(fighter.position_x, fighter.position_y);
    fighter
}

#[cfg(target_arch = "aarch64")]
fn build_target_fighter_state(state: *mut LuaState) -> RawFighterState {
    let valid_target = unsafe { ffi::ai::is_valid_target(state) };
    let target_status_kind = valid_target.then(|| unsafe { ffi::ai::target_status_kind(state) });
    let target_in_damage_state = target_status_kind.is_some_and(is_damage_reaction_status_kind);
    let position_x = if valid_target {
        unsafe { ffi::ai::target_pos_x(state) }
    } else {
        0.0
    };
    let position_y = if valid_target {
        unsafe { ffi::ai::target_pos_y(state) }
    } else {
        0.0
    };

    RawFighterState {
        fighter: CombatantId::Opponent,
        character: valid_target
            .then(|| fighter_kind_label(unsafe { ffi::ai::target_fighter_kind(state) })),
        position_x,
        position_y,
        velocity_x: if valid_target {
            unsafe { ffi::ai::target_speed_x(state) }
        } else {
            0.0
        },
        velocity_y: if valid_target {
            unsafe { ffi::ai::target_speed_y(state) }
        } else {
            0.0
        },
        percent: if valid_target {
            unsafe { ffi::ai::target_damage(state) }
        } else {
            0.0
        },
        stock_count: 3,
        action: if let Some(status_kind) = target_status_kind {
            status_kind_to_action_label(status_kind)
        } else {
            "status_unknown".to_string()
        },
        situation: if let Some(status_kind) = target_status_kind {
            target_situation(state, status_kind, position_y)
        } else {
            Situation::Grounded
        },
        hitstun_frames: target_in_damage_state.then_some(1),
        shieldstun_frames: None,
        invulnerable: false,
        stage_region: stage_region_for_position(position_x, position_y),
        facing: facing_from_lr(if valid_target {
            unsafe { ffi::ai::target_lr(state) }
        } else {
            -1.0
        }),
        input: None,
    }
}

#[cfg(target_arch = "aarch64")]
fn default_frame_tick() -> RawFrameTick {
    RawFrameTick {
        frame_index: 0,
        match_time_ms: 0,
        fighters: vec![
            RawFighterState {
                fighter: CombatantId::AdaptiveAi,
                character: None,
                position_x: 0.0,
                position_y: 0.0,
                velocity_x: 0.0,
                velocity_y: 0.0,
                percent: 0.0,
                stock_count: 3,
                action: "status_unknown".to_string(),
                situation: Situation::Grounded,
                hitstun_frames: None,
                shieldstun_frames: None,
                invulnerable: false,
                stage_region: StageRegion::Center,
                facing: FacingDirection::Right,
                input: Some(neutral_input()),
            },
            RawFighterState {
                fighter: CombatantId::Opponent,
                character: None,
                position_x: 0.0,
                position_y: 0.0,
                velocity_x: 0.0,
                velocity_y: 0.0,
                percent: 0.0,
                stock_count: 3,
                action: "status_unknown".to_string(),
                situation: Situation::Grounded,
                hitstun_frames: None,
                shieldstun_frames: None,
                invulnerable: false,
                stage_region: StageRegion::Center,
                facing: FacingDirection::Left,
                input: None,
            },
        ],
        ai_decision: None,
    }
}

#[cfg(target_arch = "aarch64")]
fn minimal_frame_tick(frame_index: u64) -> RawFrameTick {
    RawFrameTick {
        frame_index,
        match_time_ms: frame_index.saturating_mul(16),
        fighters: Vec::new(),
        ai_decision: None,
    }
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_lightweight(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return minimal_frame_tick(0);
    };

    let frame_index = frame_index_for_state(state);
    minimal_frame_tick(frame_index)
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_ai_kinematics_only(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);
    let mut tick = default_frame_tick();
    tick.frame_index = frame_index;
    tick.match_time_ms = frame_index.saturating_mul(16);
    if let Some(ai) = tick.fighters.first_mut() {
        *ai = build_ai_fighter_state_kinematics_only(state, input);
    }
    tick
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_ai_kinematics_plus_status(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);
    let mut tick = default_frame_tick();
    tick.frame_index = frame_index;
    tick.match_time_ms = frame_index.saturating_mul(16);
    if let Some(ai) = tick.fighters.first_mut() {
        *ai = build_ai_fighter_state_kinematics_plus_status(state, input);
    }
    tick
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_ai_kinematics_plus_status_and_damage(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);
    let mut tick = default_frame_tick();
    tick.frame_index = frame_index;
    tick.match_time_ms = frame_index.saturating_mul(16);
    if let Some(ai) = tick.fighters.first_mut() {
        *ai = build_ai_fighter_state_kinematics_plus_status_and_damage(state, input);
    }
    tick
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_ai_kinematics_plus_status_and_air_state(
    context: *const c_void,
) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);
    let mut tick = default_frame_tick();
    tick.frame_index = frame_index;
    tick.match_time_ms = frame_index.saturating_mul(16);
    if let Some(ai) = tick.fighters.first_mut() {
        *ai = build_ai_fighter_state_kinematics_plus_status_and_air_state(state, input);
    }
    tick
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick_ai_only(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);
    let mut tick = default_frame_tick();
    tick.frame_index = frame_index;
    tick.match_time_ms = frame_index.saturating_mul(16);
    if let Some(ai) = tick.fighters.first_mut() {
        *ai = build_ai_fighter_state(state, input);
    }
    tick
}

#[cfg(target_arch = "aarch64")]
fn live_frame_tick(context: *const c_void) -> RawFrameTick {
    let Some(state) = lua_state_from_context(context) else {
        return default_frame_tick();
    };

    let frame_index = frame_index_for_state(state);
    let input = snapshot_cached_input(state);

    RawFrameTick {
        frame_index,
        match_time_ms: frame_index.saturating_mul(16),
        fighters: vec![
            build_ai_fighter_state(state, input),
            build_target_fighter_state(state),
        ],
        ai_decision: None,
    }
}

#[cfg(target_arch = "aarch64")]
fn live_snapshot_input(context: *const c_void) -> InputSample {
    if LIVE_UPDATE_ACTION_DIAGNOSTIC_MINIMAL_CALLBACK_SURFACE {
        let _ = context;
        return neutral_input();
    }

    let Some(state) = lua_state_from_context(context) else {
        return neutral_input();
    };

    snapshot_cached_input(state)
}

#[cfg(target_arch = "aarch64")]
fn clamp_stick(stick: StickPosition) -> StickPosition {
    StickPosition {
        x: stick.x.clamp(-1.0, 1.0),
        y: stick.y.clamp(-1.0, 1.0),
    }
}

#[cfg(target_arch = "aarch64")]
fn prepare_runtime_override(context: *mut c_void, state: *mut LuaState) {
    let should_prepare = live_input_cache_entry(state, |entry| {
        if entry.override_prepared {
            false
        } else {
            entry.override_prepared = true;
            true
        }
    });

    if !should_prepare {
        return;
    }

    if let Some(this) = context_as_mode_base(context.cast_const()) {
        unsafe { ffi::mode_base::change_mode_action_none(this) };
    }

    unsafe {
        ffi::ai_system::set_action_id_none(state);
        ffi::ai::disable_command_ground_all(state);
        ffi::ai::disable_command_air_all(state);
        ffi::ai::disable_command_attack_button_all(state);
        ffi::ai::disable_command_special_button_all(state);
    }
}

#[cfg(target_arch = "aarch64")]
fn live_set_left_stick(context: *mut c_void, stick: StickPosition) {
    let Some(state) = lua_state_from_context(context.cast_const()) else {
        return;
    };

    let stick = clamp_stick(stick);
    prepare_runtime_override(context, state);
    live_input_cache_entry(state, |entry| entry.input.left_stick = stick);

    if !unsafe { ffi::ai_system::is_input_available_for_entry(state) } {
        return;
    }

    unsafe { ffi::ai_system::reset_stick(state) };
    if stick.x.abs() <= f32::EPSILON && stick.y.abs() <= f32::EPSILON {
        return;
    }

    let vector = Vector2f {
        x: stick.x,
        y: stick.y,
    };
    unsafe { ffi::ai_system::add_stick_abs(state, &vector) };
}

#[cfg(target_arch = "aarch64")]
fn live_set_c_stick(context: *mut c_void, stick: Option<StickPosition>) {
    let Some(state) = lua_state_from_context(context.cast_const()) else {
        return;
    };

    let stick = stick.map(clamp_stick);
    prepare_runtime_override(context, state);
    live_input_cache_entry(state, |entry| entry.input.c_stick = stick);
}

#[cfg(target_arch = "aarch64")]
fn control_pad_button(button: DigitalButton) -> ControlPadButton {
    match button {
        DigitalButton::Attack => ControlPadButton::ATTACK,
        DigitalButton::Special => ControlPadButton::SPECIAL,
        DigitalButton::Jump => ControlPadButton::JUMP,
        DigitalButton::Shield => ControlPadButton::GUARD,
        DigitalButton::Grab => ControlPadButton::CATCH,
        DigitalButton::Smash => ControlPadButton::SMASH,
        DigitalButton::TauntUp => ControlPadButton::APPEAL_HI,
        DigitalButton::TauntSide => ControlPadButton::APPEAL_SR,
        DigitalButton::TauntDown => ControlPadButton::APPEAL_LW,
    }
}

#[cfg(target_arch = "aarch64")]
fn apply_buttons(context: *mut c_void, update_buttons: impl FnOnce(&mut InputSample)) {
    let Some(state) = lua_state_from_context(context.cast_const()) else {
        return;
    };

    prepare_runtime_override(context, state);
    let buttons = live_input_cache_entry(state, |entry| {
        update_buttons(&mut entry.input);

        let mut unique = BTreeSet::new();
        unique.extend(entry.input.held_buttons.iter().copied());
        unique.extend(entry.input.pressed_buttons.iter().copied());
        unique.into_iter().collect::<Vec<_>>()
    });

    if !unsafe { ffi::ai_system::is_input_available_for_entry(state) } {
        return;
    }

    for button in buttons {
        unsafe { ffi::ai_system::add_button(state, control_pad_button(button)) };
    }
}

#[cfg(target_arch = "aarch64")]
fn live_set_held_buttons(context: *mut c_void, buttons: &[DigitalButton]) {
    apply_buttons(context, |input| input.held_buttons = buttons.to_vec());
}

#[cfg(target_arch = "aarch64")]
fn live_set_pressed_buttons(context: *mut c_void, buttons: &[DigitalButton]) {
    apply_buttons(context, |input| input.pressed_buttons = buttons.to_vec());
}

#[cfg(target_arch = "aarch64")]
fn live_emit_event(context: *mut c_void, event: CoordinatorEvent) {
    let _ = context;
    let _ = event;
}

#[cfg(test)]
mod tests {
    use super::{
        FIGHTER_STATUS_KIND_ATTACK_AIR, FIGHTER_STATUS_KIND_CAPTURE_DAMAGE,
        FIGHTER_STATUS_KIND_DAMAGE, FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        FIGHTER_STATUS_KIND_DAMAGE_SLEEP, FIGHTER_STATUS_KIND_DOWN_DAMAGE,
        FIGHTER_STATUS_KIND_JUMP, FIGHTER_STATUS_KIND_LANDING,
        FIGHTER_STATUS_KIND_SAVING_DAMAGE_AIR, FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR,
        infer_safe_airborne_state, is_damage_reaction_status_kind,
    };

    #[test]
    fn damage_reaction_status_kind_accepts_known_damage_states() {
        for status_kind in [
            FIGHTER_STATUS_KIND_CAPTURE_DAMAGE,
            FIGHTER_STATUS_KIND_DAMAGE,
            FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
            FIGHTER_STATUS_KIND_DOWN_DAMAGE,
            FIGHTER_STATUS_KIND_SAVING_DAMAGE_AIR,
            FIGHTER_STATUS_KIND_DAMAGE_SLEEP,
            FIGHTER_STATUS_KIND_TREAD_DAMAGE_AIR,
        ] {
            assert!(is_damage_reaction_status_kind(status_kind));
        }
    }

    #[test]
    fn damage_reaction_status_kind_rejects_non_damage_states() {
        for status_kind in [0x50, 0x57, 0x75, 0xC8, 0x1A8] {
            assert!(!is_damage_reaction_status_kind(status_kind));
        }
    }

    #[test]
    fn safe_airborne_state_marks_known_aerial_statuses_airborne() {
        for status_kind in [FIGHTER_STATUS_KIND_JUMP, FIGHTER_STATUS_KIND_ATTACK_AIR] {
            assert!(infer_safe_airborne_state(status_kind, 0.0, 0.0));
        }
    }

    #[test]
    fn safe_airborne_state_marks_landing_statuses_grounded() {
        assert!(!infer_safe_airborne_state(FIGHTER_STATUS_KIND_LANDING, 20.0, 0.0));
    }

    #[test]
    fn safe_airborne_state_uses_velocity_for_unknown_states() {
        assert!(infer_safe_airborne_state(0x1234, 1.0, 0.2));
        assert!(!infer_safe_airborne_state(0x1234, 1.0, 0.0));
    }
}
