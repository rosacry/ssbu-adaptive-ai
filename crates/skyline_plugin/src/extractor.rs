use adaptive_core::{
    identity::{OpponentIdentity, PlayerSlot},
    telemetry::{
        AiDecision, CombatantId, FacingDirection, InputSample, Situation, StageRegion,
    },
};
use time::OffsetDateTime;

use crate::{
    coordinator::MatchPhase,
    observer::{MatchObservation, SemanticObservation},
    RawEventTick, RawFighterState, RawFrameTick, RawSemanticEvent,
};

#[derive(Clone, Debug, PartialEq)]
pub struct FighterStateSample {
    pub character: Option<String>,
    pub position_x: f32,
    pub position_y: f32,
    pub velocity_x: f32,
    pub velocity_y: f32,
    pub percent: f32,
    pub stock_count: u8,
    pub action: String,
    pub situation: Situation,
    pub hitstun_frames: Option<u16>,
    pub shieldstun_frames: Option<u16>,
    pub invulnerable: bool,
    pub stage_region: StageRegion,
    pub facing: FacingDirection,
    pub input: Option<InputSample>,
}

impl FighterStateSample {
    pub fn into_raw(self, fighter: CombatantId) -> RawFighterState {
        RawFighterState {
            fighter,
            character: self.character,
            position_x: self.position_x,
            position_y: self.position_y,
            velocity_x: self.velocity_x,
            velocity_y: self.velocity_y,
            percent: self.percent,
            stock_count: self.stock_count,
            action: self.action,
            situation: self.situation,
            hitstun_frames: self.hitstun_frames,
            shieldstun_frames: self.shieldstun_frames,
            invulnerable: self.invulnerable,
            stage_region: self.stage_region,
            facing: self.facing,
            input: self.input,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SemanticEventSample {
    pub frame_index: u64,
    pub observed_at: OffsetDateTime,
    pub subject: CombatantId,
    pub event: RawSemanticEvent,
}

pub trait ObservationContextView {
    fn phase(&self) -> MatchPhase;
    fn stage(&self) -> Option<&str>;
    fn ai_character(&self) -> Option<&str>;
    fn opponent_slot(&self) -> PlayerSlot;
    fn opponent_tag(&self) -> Option<&str>;
    fn opponent_character(&self) -> Option<&str>;

    fn opponent_identity(&self) -> OpponentIdentity {
        OpponentIdentity {
            slot: self.opponent_slot(),
            tag: self.opponent_tag().map(str::to_owned),
            character: self.opponent_character().map(str::to_owned),
        }
    }
}

pub trait FrameStateView: ObservationContextView {
    fn observed_at(&self) -> OffsetDateTime;
    fn frame_index(&self) -> u64;
    fn match_time_ms(&self) -> u64;
    fn adaptive_ai_state(&self) -> FighterStateSample;
    fn opponent_state(&self) -> FighterStateSample;
    fn ai_decision(&self) -> Option<AiDecision>;
}

pub trait SemanticStateView: ObservationContextView {
    fn semantic_event(&self) -> SemanticEventSample;
}

pub fn extract_match_observation<V>(view: &V) -> MatchObservation
where
    V: FrameStateView,
{
    MatchObservation {
        observed_at: view.observed_at(),
        phase: view.phase(),
        stage: view.stage().map(str::to_owned),
        ai_character: view.ai_character().map(str::to_owned),
        opponent_identity: view.opponent_identity(),
        tick: RawFrameTick {
            frame_index: view.frame_index(),
            match_time_ms: view.match_time_ms(),
            fighters: vec![
                view.adaptive_ai_state().into_raw(CombatantId::AdaptiveAi),
                view.opponent_state().into_raw(CombatantId::Opponent),
            ],
            ai_decision: view.ai_decision(),
        },
    }
}

pub fn extract_semantic_observation<V>(view: &V) -> SemanticObservation
where
    V: SemanticStateView,
{
    let event = view.semantic_event();

    SemanticObservation {
        phase: view.phase(),
        stage: view.stage().map(str::to_owned),
        ai_character: view.ai_character().map(str::to_owned),
        opponent_identity: view.opponent_identity(),
        tick: RawEventTick {
            frame_index: event.frame_index,
            observed_at: event.observed_at,
            subject: event.subject,
            event: event.event,
        },
    }
}

#[cfg(test)]
mod tests {
    use adaptive_core::{
        habits::HabitKind,
        identity::PlayerSlot,
        telemetry::{AiDecision, CombatantId},
    };
    use time::macros::datetime;

    use super::*;

    #[test]
    fn extract_match_observation_maps_view_into_bridge_payload() {
        let observation = extract_match_observation(&MockFrameView {
            observed_at: datetime!(2026-03-06 00:00:00.016 UTC),
            phase: MatchPhase::InGame,
            stage: Some("battlefield"),
            ai_character: Some("Captain Falcon"),
            opponent_slot: PlayerSlot::P2,
            opponent_tag: Some("Partner"),
            opponent_character: Some("Mario"),
            frame_index: 120,
            match_time_ms: 2000,
            ai_decision: Some(AiDecision {
                action_id: "dash_grab".to_string(),
                confidence: 0.8,
                commitment_frames: 12,
                tags: vec!["pressure".to_string()],
            }),
        });

        assert_eq!(observation.phase, MatchPhase::InGame);
        assert_eq!(observation.stage.as_deref(), Some("battlefield"));
        assert_eq!(observation.opponent_identity.tag.as_deref(), Some("Partner"));
        assert_eq!(observation.tick.frame_index, 120);
        assert_eq!(observation.tick.fighters.len(), 2);
        assert_eq!(observation.tick.fighters[0].fighter, CombatantId::AdaptiveAi);
        assert_eq!(observation.tick.fighters[1].fighter, CombatantId::Opponent);
        assert_eq!(
            observation.tick.ai_decision.as_ref().map(|decision| decision.action_id.as_str()),
            Some("dash_grab")
        );
    }

    #[test]
    fn extract_semantic_observation_maps_view_into_bridge_payload() {
        let observation = extract_semantic_observation(&MockSemanticView {
            phase: MatchPhase::InGame,
            stage: Some("battlefield"),
            ai_character: Some("Captain Falcon"),
            opponent_slot: PlayerSlot::P2,
            opponent_tag: Some("Partner"),
            opponent_character: Some("Mario"),
            event: SemanticEventSample {
                frame_index: 144,
                observed_at: datetime!(2026-03-06 00:00:02.400 UTC),
                subject: CombatantId::Opponent,
                event: RawSemanticEvent::HabitObservation {
                    habit: HabitKind::LandingShieldRate,
                    occurred: true,
                },
            },
        });

        assert_eq!(observation.phase, MatchPhase::InGame);
        assert_eq!(observation.tick.frame_index, 144);
        assert_eq!(observation.tick.subject, CombatantId::Opponent);
        assert!(matches!(
            observation.tick.event,
            RawSemanticEvent::HabitObservation {
                habit: HabitKind::LandingShieldRate,
                occurred: true
            }
        ));
    }

    struct MockFrameView {
        observed_at: OffsetDateTime,
        phase: MatchPhase,
        stage: Option<&'static str>,
        ai_character: Option<&'static str>,
        opponent_slot: PlayerSlot,
        opponent_tag: Option<&'static str>,
        opponent_character: Option<&'static str>,
        frame_index: u64,
        match_time_ms: u64,
        ai_decision: Option<AiDecision>,
    }

    impl ObservationContextView for MockFrameView {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<&str> {
            self.stage
        }

        fn ai_character(&self) -> Option<&str> {
            self.ai_character
        }

        fn opponent_slot(&self) -> PlayerSlot {
            self.opponent_slot
        }

        fn opponent_tag(&self) -> Option<&str> {
            self.opponent_tag
        }

        fn opponent_character(&self) -> Option<&str> {
            self.opponent_character
        }
    }

    impl FrameStateView for MockFrameView {
        fn observed_at(&self) -> OffsetDateTime {
            self.observed_at
        }

        fn frame_index(&self) -> u64 {
            self.frame_index
        }

        fn match_time_ms(&self) -> u64 {
            self.match_time_ms
        }

        fn adaptive_ai_state(&self) -> FighterStateSample {
            fighter("Captain Falcon", 10.0, CombatantId::AdaptiveAi)
        }

        fn opponent_state(&self) -> FighterStateSample {
            fighter("Mario", 5.0, CombatantId::Opponent)
        }

        fn ai_decision(&self) -> Option<AiDecision> {
            self.ai_decision.clone()
        }
    }

    struct MockSemanticView {
        phase: MatchPhase,
        stage: Option<&'static str>,
        ai_character: Option<&'static str>,
        opponent_slot: PlayerSlot,
        opponent_tag: Option<&'static str>,
        opponent_character: Option<&'static str>,
        event: SemanticEventSample,
    }

    impl ObservationContextView for MockSemanticView {
        fn phase(&self) -> MatchPhase {
            self.phase
        }

        fn stage(&self) -> Option<&str> {
            self.stage
        }

        fn ai_character(&self) -> Option<&str> {
            self.ai_character
        }

        fn opponent_slot(&self) -> PlayerSlot {
            self.opponent_slot
        }

        fn opponent_tag(&self) -> Option<&str> {
            self.opponent_tag
        }

        fn opponent_character(&self) -> Option<&str> {
            self.opponent_character
        }
    }

    impl SemanticStateView for MockSemanticView {
        fn semantic_event(&self) -> SemanticEventSample {
            self.event.clone()
        }
    }

    fn fighter(character: &str, position_x: f32, fighter: CombatantId) -> FighterStateSample {
        FighterStateSample {
            character: Some(character.to_string()),
            position_x,
            position_y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            percent: if fighter == CombatantId::AdaptiveAi { 0.0 } else { 15.0 },
            stock_count: 3,
            action: "idle".to_string(),
            situation: Situation::Grounded,
            hitstun_frames: None,
            shieldstun_frames: None,
            invulnerable: false,
            stage_region: StageRegion::Center,
            facing: FacingDirection::Right,
            input: None,
        }
    }
}
