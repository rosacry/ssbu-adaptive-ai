use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HabitKind {
    NeutralJumpRate,
    LandingShieldRate,
    PanicAirdodgeRate,
    RollInRate,
    RollOutRate,
    LedgeNeutralGetupRate,
    LedgeJumpRate,
    LedgeAttackRate,
}

impl HabitKind {
    pub const LEDGE_OPTIONS: [HabitKind; 3] = [
        HabitKind::LedgeNeutralGetupRate,
        HabitKind::LedgeJumpRate,
        HabitKind::LedgeAttackRate,
    ];
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LedgeOption {
    NeutralGetup,
    Jump,
    Attack,
    Roll,
    Wait,
}

impl LedgeOption {
    pub const fn tracked_habit(self) -> Option<HabitKind> {
        match self {
            LedgeOption::NeutralGetup => Some(HabitKind::LedgeNeutralGetupRate),
            LedgeOption::Jump => Some(HabitKind::LedgeJumpRate),
            LedgeOption::Attack => Some(HabitKind::LedgeAttackRate),
            LedgeOption::Roll | LedgeOption::Wait => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RollDirection {
    Inward,
    Outward,
}
