use time::OffsetDateTime;

use crate::{
    habits::{HabitKind, LedgeOption, RollDirection},
    telemetry::{
        CombatantId, FighterSnapshot, FrameSnapshot, HabitSample, LedgeOptionSample,
        RollDirectionSample, TelemetryEvent, TelemetryEventKind,
    },
};

#[derive(Clone, Debug, Default)]
pub struct OpponentEventDetector {
    previous_frame: Option<FrameSnapshot>,
}

impl OpponentEventDetector {
    pub fn ingest_frame(
        &mut self,
        frame: &FrameSnapshot,
        observed_at: OffsetDateTime,
    ) -> Vec<TelemetryEvent> {
        let events = self
            .previous_frame
            .as_ref()
            .map(|previous| detect_events(previous, frame, observed_at))
            .unwrap_or_default();

        self.previous_frame = Some(frame.clone());
        events
    }
}

fn detect_events(
    previous: &FrameSnapshot,
    current: &FrameSnapshot,
    observed_at: OffsetDateTime,
) -> Vec<TelemetryEvent> {
    let mut events = Vec::new();
    let Some(previous_opponent) = fighter(previous, CombatantId::Opponent) else {
        return events;
    };
    let Some(current_opponent) = fighter(current, CombatantId::Opponent) else {
        return events;
    };

    if detect_neutral_jump(previous_opponent, current_opponent) {
        events.push(new_event(
            current.frame_index,
            observed_at,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::NeutralJumpRate,
                occurred: true,
            }),
        ));
    }

    if detect_landing_shield(previous_opponent, current_opponent) {
        events.push(new_event(
            current.frame_index,
            observed_at,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::LandingShieldRate,
                occurred: true,
            }),
        ));
    }

    if detect_panic_airdodge(previous_opponent, current_opponent) {
        events.push(new_event(
            current.frame_index,
            observed_at,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::PanicAirdodgeRate,
                occurred: true,
            }),
        ));
    }

    if let Some(option) = detect_ledge_option(previous_opponent, current_opponent) {
        events.push(new_event(
            current.frame_index,
            observed_at,
            TelemetryEventKind::LedgeOption(LedgeOptionSample { option }),
        ));
    }

    if let Some(direction) = detect_roll_direction(previous, current) {
        events.push(new_event(
            current.frame_index,
            observed_at,
            TelemetryEventKind::RollDirection(RollDirectionSample { direction }),
        ));
    }

    events
}

fn fighter(frame: &FrameSnapshot, target: CombatantId) -> Option<&FighterSnapshot> {
    frame.fighters.iter().find(|fighter| fighter.fighter == target)
}

fn detect_neutral_jump(previous: &FighterSnapshot, current: &FighterSnapshot) -> bool {
    previous.situation == crate::telemetry::Situation::Grounded
        && current.situation == crate::telemetry::Situation::Airborne
        && action_started(&previous.action, &current.action, is_jump_action)
}

fn detect_landing_shield(previous: &FighterSnapshot, current: &FighterSnapshot) -> bool {
    previous.situation == crate::telemetry::Situation::Airborne
        && current.situation == crate::telemetry::Situation::Grounded
        && action_matches(&current.action, is_shield_action)
}

fn detect_panic_airdodge(previous: &FighterSnapshot, current: &FighterSnapshot) -> bool {
    action_started(&previous.action, &current.action, is_air_dodge_action)
        && previous.situation == crate::telemetry::Situation::Airborne
        && (previous.hitstun_frames.unwrap_or_default() > 0
            || previous.situation == crate::telemetry::Situation::Hitstun)
}

fn detect_ledge_option(previous: &FighterSnapshot, current: &FighterSnapshot) -> Option<LedgeOption> {
    if previous.situation != crate::telemetry::Situation::HangingLedge
        || current.situation == crate::telemetry::Situation::HangingLedge
    {
        return None;
    }

    let action = normalized_action(&current.action);

    if action.contains("attack") && (action.contains("ledge") || action.contains("cliff")) {
        Some(LedgeOption::Attack)
    } else if action.contains("jump") && (action.contains("ledge") || action.contains("cliff")) {
        Some(LedgeOption::Jump)
    } else if (action.contains("getup") || action.contains("climb"))
        && (action.contains("ledge") || action.contains("cliff"))
    {
        Some(LedgeOption::NeutralGetup)
    } else if (action.contains("roll") || action.contains("escape"))
        && (action.contains("ledge") || action.contains("cliff"))
    {
        Some(LedgeOption::Roll)
    } else {
        None
    }
}

fn detect_roll_direction(previous: &FrameSnapshot, current: &FrameSnapshot) -> Option<RollDirection> {
    let previous_opponent = fighter(previous, CombatantId::Opponent)?;
    let current_opponent = fighter(current, CombatantId::Opponent)?;

    if !action_started(&previous_opponent.action, &current_opponent.action, is_roll_action) {
        return None;
    }

    let previous_ai = fighter(previous, CombatantId::AdaptiveAi)?;
    let current_ai = fighter(current, CombatantId::AdaptiveAi)?;
    let previous_distance = (previous_opponent.position.x - previous_ai.position.x).abs();
    let current_distance = (current_opponent.position.x - current_ai.position.x).abs();

    if current_distance <= previous_distance {
        Some(RollDirection::Inward)
    } else {
        Some(RollDirection::Outward)
    }
}

fn action_started(
    previous_action: &str,
    current_action: &str,
    predicate: fn(&str) -> bool,
) -> bool {
    !action_matches(previous_action, predicate) && action_matches(current_action, predicate)
}

fn action_matches(action: &str, predicate: fn(&str) -> bool) -> bool {
    predicate(&normalized_action(action))
}

fn normalized_action(action: &str) -> String {
    action.to_ascii_lowercase()
}

fn is_jump_action(action: &str) -> bool {
    action.contains("jump")
}

fn is_shield_action(action: &str) -> bool {
    action.contains("guard") || action.contains("shield")
}

fn is_air_dodge_action(action: &str) -> bool {
    (action.contains("air") && action.contains("dodge")) || action.contains("escape_air")
}

fn is_roll_action(action: &str) -> bool {
    action.contains("roll") || action.contains("escape_f") || action.contains("escape_b")
}

fn new_event(frame_index: u64, observed_at: OffsetDateTime, kind: TelemetryEventKind) -> TelemetryEvent {
    TelemetryEvent {
        frame_index,
        observed_at,
        subject: CombatantId::Opponent,
        kind,
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::telemetry::{FacingDirection, FighterSnapshot, FrameSnapshot, Situation, StageRegion, Vec2};

    #[test]
    fn detects_neutral_jump_and_roll_direction() {
        let previous = frame(
            10,
            fighter_state(
                CombatantId::AdaptiveAi,
                10.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
        );
        let current = frame(
            11,
            fighter_state(
                CombatantId::AdaptiveAi,
                10.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                5.0,
                Situation::Airborne,
                "jump_f",
                None,
            ),
        );

        let events = detect_events(&previous, &current, datetime!(2026-03-06 00:00:00.016 UTC));

        assert!(events.iter().any(|event| matches!(
            event.kind,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::NeutralJumpRate,
                occurred: true,
            })
        )));
    }

    #[test]
    fn detects_landing_shield_panic_airdodge_and_ledge_option() {
        let airdodge_previous = frame(
            20,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                3.0,
                Situation::Airborne,
                "fall",
                Some(5),
            ),
        );
        let airdodge_current = frame(
            21,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                3.0,
                Situation::Airborne,
                "escape_air",
                None,
            ),
        );
        let ledge_previous = frame(
            30,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                -15.0,
                Situation::HangingLedge,
                "cliff_wait",
                None,
            ),
        );
        let ledge_current = frame(
            31,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                -12.0,
                Situation::Grounded,
                "ledge_jump",
                None,
            ),
        );
        let landing_previous = frame(
            40,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                5.0,
                Situation::Airborne,
                "fall",
                None,
            ),
        );
        let landing_current = frame(
            41,
            fighter_state(
                CombatantId::AdaptiveAi,
                0.0,
                Situation::Grounded,
                "idle",
                None,
            ),
            fighter_state(
                CombatantId::Opponent,
                5.0,
                Situation::Grounded,
                "guard_on",
                None,
            ),
        );

        let airdodge_events =
            detect_events(&airdodge_previous, &airdodge_current, datetime!(2026-03-06 00:00:00.016 UTC));
        let ledge_events =
            detect_events(&ledge_previous, &ledge_current, datetime!(2026-03-06 00:00:00.032 UTC));
        let landing_events =
            detect_events(&landing_previous, &landing_current, datetime!(2026-03-06 00:00:00.048 UTC));

        assert!(airdodge_events.iter().any(|event| matches!(
            event.kind,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::PanicAirdodgeRate,
                occurred: true,
            })
        )));
        assert!(ledge_events.iter().any(|event| matches!(
            event.kind,
            TelemetryEventKind::LedgeOption(LedgeOptionSample {
                option: LedgeOption::Jump,
            })
        )));
        assert!(landing_events.iter().any(|event| matches!(
            event.kind,
            TelemetryEventKind::HabitSample(HabitSample {
                habit: HabitKind::LandingShieldRate,
                occurred: true,
            })
        )));
    }

    fn frame(frame_index: u64, ai: FighterSnapshot, opponent: FighterSnapshot) -> FrameSnapshot {
        FrameSnapshot {
            frame_index,
            match_time_ms: frame_index * 16,
            fighters: vec![ai, opponent],
            ai_decision: None,
        }
    }

    fn fighter_state(
        fighter: CombatantId,
        x: f32,
        situation: Situation,
        action: &str,
        hitstun_frames: Option<u16>,
    ) -> FighterSnapshot {
        FighterSnapshot {
            fighter,
            character: None,
            position: Vec2 { x, y: 0.0 },
            velocity: Vec2 { x: 0.0, y: 0.0 },
            percent: 0.0,
            stock_count: 3,
            action: action.to_string(),
            situation,
            hitstun_frames,
            shieldstun_frames: None,
            invulnerable: false,
            stage_region: StageRegion::Center,
            facing: FacingDirection::Right,
            input: None,
        }
    }
}
