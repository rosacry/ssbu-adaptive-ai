use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CueComplexity {
    SingleCue,
    Ambiguous,
    BranchHeavy,
    PredictionOnly,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct ReactionWindow {
    pub min_frames: u16,
    pub max_frames: u16,
}

impl ReactionWindow {
    pub const fn new(min_frames: u16, max_frames: u16) -> Self {
        Self {
            min_frames,
            max_frames,
        }
    }

    pub fn resolve(self, confidence: f32) -> u16 {
        if self.min_frames >= self.max_frames {
            return self.min_frames;
        }

        let confidence = confidence.clamp(0.0, 1.0);
        let span = (self.max_frames - self.min_frames) as f32;
        let scaled = self.max_frames as f32 - span * confidence;

        scaled.round() as u16
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct RealismConfig {
    pub single_cue_window: ReactionWindow,
    pub ambiguous_window: ReactionWindow,
    pub branch_heavy_window: ReactionWindow,
    pub prediction_only_window: ReactionWindow,
    pub prediction_confidence_threshold: f32,
    pub min_commitment_frames: u16,
    pub max_commitment_frames: u16,
    pub timing_jitter_frames: i8,
    pub max_spacing_error: f32,
}

impl Default for RealismConfig {
    fn default() -> Self {
        Self {
            single_cue_window: ReactionWindow::new(8, 16),
            ambiguous_window: ReactionWindow::new(14, 24),
            branch_heavy_window: ReactionWindow::new(18, 32),
            prediction_only_window: ReactionWindow::new(24, 40),
            prediction_confidence_threshold: 0.72,
            min_commitment_frames: 8,
            max_commitment_frames: 28,
            timing_jitter_frames: 2,
            max_spacing_error: 3.5,
        }
    }
}

impl RealismConfig {
    pub fn window_for(&self, complexity: CueComplexity) -> ReactionWindow {
        match complexity {
            CueComplexity::SingleCue => self.single_cue_window,
            CueComplexity::Ambiguous => self.ambiguous_window,
            CueComplexity::BranchHeavy => self.branch_heavy_window,
            CueComplexity::PredictionOnly => self.prediction_only_window,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionIntent {
    pub action_id: String,
    pub confidence: f32,
    pub cue_complexity: CueComplexity,
    pub desired_commitment_frames: u16,
    pub spacing_precision: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ExecutionNoise {
    pub reaction_delay_frames: u16,
    pub timing_offset_frames: i8,
    pub spacing_offset: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScheduledDecision {
    pub action_id: String,
    pub available_at_frame: u64,
    pub committed_until_frame: u64,
    pub confidence: f32,
    pub noise: ExecutionNoise,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub enum SchedulingOutcome {
    Scheduled(ScheduledDecision),
    DeferredByCommitment { committed_until_frame: u64 },
    DroppedLowConfidence { required_confidence: f32 },
}

pub struct RealismEngine {
    config: RealismConfig,
    seed: u64,
    committed_until_frame: u64,
}

impl RealismEngine {
    pub fn new(config: RealismConfig, seed: u64) -> Self {
        Self {
            config,
            seed,
            committed_until_frame: 0,
        }
    }

    pub fn config(&self) -> &RealismConfig {
        &self.config
    }

    pub fn committed_until_frame(&self) -> u64 {
        self.committed_until_frame
    }

    pub fn schedule(
        &mut self,
        frame_index: u64,
        intent: &DecisionIntent,
    ) -> SchedulingOutcome {
        if frame_index < self.committed_until_frame {
            return SchedulingOutcome::DeferredByCommitment {
                committed_until_frame: self.committed_until_frame,
            };
        }

        if intent.cue_complexity == CueComplexity::PredictionOnly
            && intent.confidence < self.config.prediction_confidence_threshold
        {
            return SchedulingOutcome::DroppedLowConfidence {
                required_confidence: self.config.prediction_confidence_threshold,
            };
        }

        let reaction_delay_frames = self
            .config
            .window_for(intent.cue_complexity)
            .resolve(intent.confidence);
        let timing_offset_frames = self.resolve_timing_offset(frame_index, intent);
        let spacing_offset = self.resolve_spacing_offset(frame_index, intent);
        let commitment_frames = self.resolve_commitment_frames(frame_index, intent);
        let available_at_frame = frame_index + u64::from(reaction_delay_frames);
        let committed_until_frame = available_at_frame + u64::from(commitment_frames);

        self.committed_until_frame = committed_until_frame;

        SchedulingOutcome::Scheduled(ScheduledDecision {
            action_id: intent.action_id.clone(),
            available_at_frame,
            committed_until_frame,
            confidence: intent.confidence.clamp(0.0, 1.0),
            noise: ExecutionNoise {
                reaction_delay_frames,
                timing_offset_frames,
                spacing_offset,
            },
        })
    }

    fn resolve_timing_offset(&self, frame_index: u64, intent: &DecisionIntent) -> i8 {
        let jitter = self.config.timing_jitter_frames;
        if jitter <= 0 {
            return 0;
        }

        let roll = self.noise(frame_index, &intent.action_id, 0);
        let max = i16::from(jitter);
        let span = max * 2 + 1;
        let centered = (roll % span as u32) as i16 - max;

        centered as i8
    }

    fn resolve_spacing_offset(&self, frame_index: u64, intent: &DecisionIntent) -> f32 {
        let precision = intent.spacing_precision.clamp(0.0, 1.0);
        let max_error = self.config.max_spacing_error * (1.0 - precision);
        if max_error <= f32::EPSILON {
            return 0.0;
        }

        let roll = self.noise(frame_index, &intent.action_id, 1) as f32 / u32::MAX as f32;
        let centered = roll * 2.0 - 1.0;

        centered * max_error
    }

    fn resolve_commitment_frames(&self, frame_index: u64, intent: &DecisionIntent) -> u16 {
        let clamped = intent.desired_commitment_frames.clamp(
            self.config.min_commitment_frames,
            self.config.max_commitment_frames,
        );
        let jitter_room = (self.config.max_commitment_frames - self.config.min_commitment_frames) / 4;
        if jitter_room == 0 {
            return clamped;
        }

        let roll = self.noise(frame_index, &intent.action_id, 2);
        let adjustment = (roll % u32::from(jitter_room + 1)) as u16;

        clamped.saturating_add(adjustment).min(self.config.max_commitment_frames)
    }

    fn noise(&self, frame_index: u64, action_id: &str, salt: u64) -> u32 {
        let mut state = self.seed
            ^ frame_index.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);

        for byte in action_id.as_bytes() {
            state ^= u64::from(*byte).wrapping_mul(0x94D0_49BB_1331_11EB);
            state = state.rotate_left(13);
            state = state.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        }

        let mixed = splitmix64(state);
        (mixed >> 32) as u32
    }
}

fn splitmix64(mut state: u64) -> u64 {
    state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_confidence_single_cue_is_faster_than_low_confidence_ambiguous() {
        let mut engine = RealismEngine::new(RealismConfig::default(), 7);
        let fast = engine.schedule(
            100,
            &DecisionIntent {
                action_id: "anti_air".to_string(),
                confidence: 0.95,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 10,
                spacing_precision: 0.9,
            },
        );
        engine.committed_until_frame = 0;
        let slow = engine.schedule(
            100,
            &DecisionIntent {
                action_id: "whiff_punish".to_string(),
                confidence: 0.35,
                cue_complexity: CueComplexity::Ambiguous,
                desired_commitment_frames: 10,
                spacing_precision: 0.9,
            },
        );

        let SchedulingOutcome::Scheduled(fast) = fast else {
            panic!("expected scheduled fast decision");
        };
        let SchedulingOutcome::Scheduled(slow) = slow else {
            panic!("expected scheduled slow decision");
        };

        assert!(fast.available_at_frame < slow.available_at_frame);
    }

    #[test]
    fn commitment_defers_new_decisions_until_window_ends() {
        let mut engine = RealismEngine::new(RealismConfig::default(), 11);
        let first = engine.schedule(
            200,
            &DecisionIntent {
                action_id: "dash_back".to_string(),
                confidence: 0.8,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 16,
                spacing_precision: 0.8,
            },
        );

        let SchedulingOutcome::Scheduled(first) = first else {
            panic!("expected first decision to schedule");
        };

        let deferred = engine.schedule(
            first.available_at_frame + 1,
            &DecisionIntent {
                action_id: "jump".to_string(),
                confidence: 0.9,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 8,
                spacing_precision: 0.7,
            },
        );

        assert_eq!(
            deferred,
            SchedulingOutcome::DeferredByCommitment {
                committed_until_frame: first.committed_until_frame
            }
        );
    }

    #[test]
    fn prediction_only_decisions_require_confidence_threshold() {
        let mut engine = RealismEngine::new(RealismConfig::default(), 3);

        let dropped = engine.schedule(
            50,
            &DecisionIntent {
                action_id: "hard_read_roll".to_string(),
                confidence: 0.4,
                cue_complexity: CueComplexity::PredictionOnly,
                desired_commitment_frames: 18,
                spacing_precision: 0.6,
            },
        );

        assert_eq!(
            dropped,
            SchedulingOutcome::DroppedLowConfidence {
                required_confidence: RealismConfig::default().prediction_confidence_threshold
            }
        );
    }

    #[test]
    fn scheduling_noise_is_deterministic_for_same_seed_and_intent() {
        let config = RealismConfig::default();
        let intent = DecisionIntent {
            action_id: "ledge_trap".to_string(),
            confidence: 0.77,
            cue_complexity: CueComplexity::BranchHeavy,
            desired_commitment_frames: 14,
            spacing_precision: 0.65,
        };
        let mut first = RealismEngine::new(config.clone(), 99);
        let mut second = RealismEngine::new(config, 99);

        let first = first.schedule(120, &intent);
        let second = second.schedule(120, &intent);

        assert_eq!(first, second);
    }
}
