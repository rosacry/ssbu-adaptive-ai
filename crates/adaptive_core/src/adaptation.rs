use serde::{Deserialize, Serialize};

use crate::{
    habits::HabitKind,
    profile::{HabitStatistic, OpponentProfile},
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionBiasKind {
    AntiAirCoverage,
    TomahawkGrab,
    AirdodgeTrap,
    RollInCatch,
    RollOutChase,
    LedgeNeutralGetupCoverage,
    LedgeJumpCoverage,
    LedgeAttackBait,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActionBias {
    pub kind: ActionBiasKind,
    pub weight: f32,
    pub confidence: f32,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AdaptationPlan {
    pub opponent_key: String,
    pub matchup_key: Option<String>,
    pub biases: Vec<ActionBias>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdaptationThresholds {
    pub min_confidence: f32,
    pub primary_habit_threshold: f32,
    pub secondary_habit_threshold: f32,
}

impl Default for AdaptationThresholds {
    fn default() -> Self {
        Self {
            min_confidence: 0.2,
            primary_habit_threshold: 0.55,
            secondary_habit_threshold: 0.4,
        }
    }
}

#[derive(Default)]
pub struct AdaptationPlanner {
    thresholds: AdaptationThresholds,
}

impl AdaptationPlanner {
    pub fn new(thresholds: AdaptationThresholds) -> Self {
        Self { thresholds }
    }

    pub fn plan(
        &self,
        profile: &OpponentProfile,
        matchup_key: Option<&str>,
    ) -> AdaptationPlan {
        let mut biases = Vec::new();

        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::NeutralJumpRate,
            ActionBiasKind::AntiAirCoverage,
            self.thresholds.primary_habit_threshold,
            "Opponent jumps in neutral often; raise anti-air coverage and vertical threat checks.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::LandingShieldRate,
            ActionBiasKind::TomahawkGrab,
            self.thresholds.primary_habit_threshold,
            "Opponent shields after landing; bias toward tomahawk grab and delayed landing traps.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::PanicAirdodgeRate,
            ActionBiasKind::AirdodgeTrap,
            self.thresholds.secondary_habit_threshold,
            "Opponent panic air dodges under pressure; delay juggles and trap air-dodge landings.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::RollInRate,
            ActionBiasKind::RollInCatch,
            self.thresholds.secondary_habit_threshold,
            "Opponent rolls inward frequently; hold stage and cover inward escape routes.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::RollOutRate,
            ActionBiasKind::RollOutChase,
            self.thresholds.secondary_habit_threshold,
            "Opponent rolls outward frequently; maintain chase spacing to punish retreating rolls.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::LedgeNeutralGetupRate,
            ActionBiasKind::LedgeNeutralGetupCoverage,
            self.thresholds.secondary_habit_threshold,
            "Opponent favors neutral getup at ledge; anchor traps that cover stand-up timing.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::LedgeJumpRate,
            ActionBiasKind::LedgeJumpCoverage,
            self.thresholds.secondary_habit_threshold,
            "Opponent jumps from ledge often; bias toward anti-air ledge traps.",
        );
        self.push_bias(
            &mut biases,
            profile,
            matchup_key,
            HabitKind::LedgeAttackRate,
            ActionBiasKind::LedgeAttackBait,
            self.thresholds.secondary_habit_threshold,
            "Opponent uses ledge attack often; stand at bait range and whiff punish.",
        );

        biases.sort_by(|left, right| {
            right
                .weight
                .partial_cmp(&left.weight)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        AdaptationPlan {
            opponent_key: profile.opponent_key.clone(),
            matchup_key: matchup_key.map(str::to_owned),
            biases,
        }
    }

    fn push_bias(
        &self,
        biases: &mut Vec<ActionBias>,
        profile: &OpponentProfile,
        matchup_key: Option<&str>,
        habit: HabitKind,
        kind: ActionBiasKind,
        value_threshold: f32,
        reason: &str,
    ) {
        let Some(stat) = effective_trait(profile, matchup_key, habit) else {
            return;
        };

        if stat.confidence < self.thresholds.min_confidence || stat.value < value_threshold {
            return;
        }

        let normalized_value = ((stat.value - value_threshold) / (1.0 - value_threshold)).clamp(0.0, 1.0);
        let weight = normalized_value * stat.confidence;

        if weight <= 0.0 {
            return;
        }

        biases.push(ActionBias {
            kind,
            weight,
            confidence: stat.confidence,
            reason: reason.to_string(),
        });
    }
}

fn effective_trait(
    profile: &OpponentProfile,
    matchup_key: Option<&str>,
    habit: HabitKind,
) -> Option<HabitStatistic> {
    let global = profile.global_trait(habit).cloned();
    let matchup = matchup_key.and_then(|key| profile.matchup_trait(key, habit).cloned());

    match (global, matchup) {
        (None, None) => None,
        (Some(global), None) => Some(global),
        (None, Some(matchup)) => Some(matchup),
        (Some(global), Some(matchup)) => {
            let total_confidence = global.confidence + matchup.confidence;
            if total_confidence <= f32::EPSILON {
                return Some(matchup);
            }

            let global_weight = global.confidence / total_confidence;
            let matchup_weight = matchup.confidence / total_confidence;

            Some(HabitStatistic {
                occurrences: global.occurrences * global_weight + matchup.occurrences * matchup_weight,
                opportunities: global.opportunities * global_weight
                    + matchup.opportunities * matchup_weight,
                value: global.value * global_weight + matchup.value * matchup_weight,
                confidence: global.confidence.max(matchup.confidence),
                last_observed_at: global.last_observed_at.max(matchup.last_observed_at),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::profile::{DecayConfig, OpponentProfile};

    #[test]
    fn planner_turns_habits_into_sorted_biases() {
        let mut profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let config = DecayConfig::default();

        for _ in 0..8 {
            profile.observe_global(
                HabitKind::NeutralJumpRate,
                true,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..2 {
            profile.observe_global(
                HabitKind::NeutralJumpRate,
                false,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..6 {
            profile.observe_global(
                HabitKind::LandingShieldRate,
                true,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..4 {
            profile.observe_global(
                HabitKind::LandingShieldRate,
                false,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }

        let plan = AdaptationPlanner::default().plan(&profile, None);

        assert_eq!(plan.opponent_key, "player1_default");
        assert_eq!(plan.biases.first().map(|bias| bias.kind), Some(ActionBiasKind::AntiAirCoverage));
        assert!(plan.biases.iter().any(|bias| bias.kind == ActionBiasKind::TomahawkGrab));
    }

    #[test]
    fn planner_prefers_matchup_specific_trait_strength_when_available() {
        let mut profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let config = DecayConfig::default();
        let matchup_key = "captain_falcon_vs_mario";

        for _ in 0..8 {
            profile.observe_global(
                HabitKind::LedgeJumpRate,
                false,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..2 {
            profile.observe_global(
                HabitKind::LedgeJumpRate,
                true,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..8 {
            profile.observe_matchup(
                matchup_key,
                "Captain Falcon",
                "Mario",
                HabitKind::LedgeJumpRate,
                true,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }
        for _ in 0..2 {
            profile.observe_matchup(
                matchup_key,
                "Captain Falcon",
                "Mario",
                HabitKind::LedgeJumpRate,
                false,
                datetime!(2026-03-06 00:00 UTC),
                config,
            );
        }

        let plan = AdaptationPlanner::default().plan(&profile, Some(matchup_key));

        assert!(plan
            .biases
            .iter()
            .any(|bias| bias.kind == ActionBiasKind::LedgeJumpCoverage));
    }
}
