use serde::{Deserialize, Serialize};

use crate::{
    adaptation::{ActionBias, ActionBiasKind, AdaptationPlan, AdaptationPlanner},
    persona::{PersonaProfile, PersonaTraitKind},
    profile::OpponentProfile,
    realism::{
        CueComplexity, DecisionIntent, RealismConfig, RealismEngine, SchedulingOutcome,
    },
    state_signals::{StateSignalManifest, StateSignalRegion},
};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct DecisionCandidate {
    pub action_id: String,
    pub base_priority: f32,
    pub cue_complexity: CueComplexity,
    pub desired_commitment_frames: u16,
    pub spacing_precision: f32,
    pub bias_affinities: Vec<ActionBiasKind>,
    pub persona_affinities: Vec<PersonaAffinity>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PersonaAffinity {
    pub trait_kind: PersonaTraitKind,
    pub alignment: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CandidateEvaluation {
    pub action_id: String,
    pub adjusted_priority: f32,
    pub matched_biases: Vec<ActionBias>,
    pub persona_bonus: f32,
    pub state_signal_bonus: f32,
    pub state_signal_penalty: f32,
    pub state_signal_manifest_strength: f32,
    pub state_signal_profile: Option<StateSignalProfile>,
    pub state_signal_gate: StateSignalGate,
    pub state_signal_gate_reason: Option<String>,
    pub state_signal_archetypes: Vec<String>,
    pub state_signal_archetype_match: bool,
    pub state_signal_contributions: Vec<StateSignalContribution>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StateSignalProfile {
    ReactiveCounterplay,
    MixedGameplay,
    WatchLivePressure,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StateSignalGate {
    Pass,
    SoftPenalty,
    Rejected,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalContribution {
    pub role: String,
    pub decision: String,
    pub base_address_hex: String,
    pub classifications: Vec<String>,
    pub model_score: f32,
    pub live_signal_score: f32,
    pub top_offset_count: usize,
    pub changed_transition_count: usize,
    pub differing_byte_count: usize,
    pub contribution: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PolicyDecision {
    pub adaptation_plan: AdaptationPlan,
    pub chosen_action_id: Option<String>,
    pub evaluation: Option<CandidateEvaluation>,
    pub state_signal_guidance: Option<StateSignalGuidanceSummary>,
    pub scheduling: SchedulingOutcome,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ShapedCandidatePool {
    pub input_candidate_count: usize,
    pub output_candidate_count: usize,
    pub candidates: Vec<DecisionCandidate>,
    pub guidance: Option<StateSignalGuidanceSummary>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalGuidanceSummary {
    pub profile: StateSignalProfile,
    pub manifest_strength: f32,
    pub behavior_guidance: StateSignalBehaviorGuidance,
    pub candidate_pool: Option<StateSignalCandidatePoolSummary>,
    pub selected_action_id: Option<String>,
    pub selected_gate: Option<StateSignalGate>,
    pub selected_roles: Vec<String>,
    pub rejected_candidates: Vec<StateSignalRejectedCandidate>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalRejectedCandidate {
    pub action_id: String,
    pub gate: StateSignalGate,
    pub reason: Option<String>,
    pub cue_complexity: CueComplexity,
    pub desired_commitment_frames: u16,
    pub spacing_precision: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalBehaviorGuidance {
    pub profile: StateSignalProfile,
    pub manifest_strength: f32,
    pub preferred_cue_complexities: Vec<CueComplexity>,
    pub discouraged_cue_complexities: Vec<CueComplexity>,
    pub preferred_commitment_frame_max: u16,
    pub preferred_spacing_precision_min: f32,
    pub preferred_action_archetypes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalCandidatePoolSummary {
    pub source: String,
    pub mode: String,
    pub included_candidates: Vec<String>,
    pub pruned_candidates: Vec<StateSignalPrunedCandidate>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StateSignalPrunedCandidate {
    pub action_id: String,
    pub reason: String,
    pub archetypes: Vec<String>,
    pub cue_complexity: CueComplexity,
    pub desired_commitment_frames: u16,
    pub spacing_precision: f32,
}

pub struct RuntimePolicy {
    adaptation_planner: AdaptationPlanner,
    realism_engine: RealismEngine,
}

struct PreparedPolicySelection {
    adaptation_plan: AdaptationPlan,
    evaluations: Vec<CandidateEvaluation>,
    guidance: Option<StateSignalGuidanceSummary>,
    allowed_action_ids: Vec<String>,
}

#[derive(Clone, Debug, Default)]
struct StateSignalEvaluationSummary {
    bonus: f32,
    penalty: f32,
    manifest_strength: f32,
    profile: Option<StateSignalProfile>,
    gate: StateSignalGate,
    gate_reason: Option<String>,
    archetypes: Vec<String>,
    archetype_match: bool,
    contributions: Vec<StateSignalContribution>,
}

#[derive(Clone, Debug)]
struct StateSignalContributionSeed {
    role: String,
    decision: String,
    base_address_hex: String,
    classifications: Vec<String>,
    model_score: f32,
    live_signal_score: f32,
    top_offset_count: usize,
    changed_transition_count: usize,
    differing_byte_count: usize,
    weight: f32,
}

impl Default for StateSignalGate {
    fn default() -> Self {
        Self::Pass
    }
}

impl StateSignalGuidanceSummary {
    fn with_selection(
        mut self,
        action_id: String,
        evaluation: &CandidateEvaluation,
    ) -> Self {
        self.selected_action_id = Some(action_id);
        self.selected_gate = Some(evaluation.state_signal_gate.clone());
        self.selected_roles = unique_contribution_roles(&evaluation.state_signal_contributions);
        self
    }
}

impl RuntimePolicy {
    pub fn new(realism_config: RealismConfig, seed: u64) -> Self {
        Self {
            adaptation_planner: AdaptationPlanner::default(),
            realism_engine: RealismEngine::new(realism_config, seed),
        }
    }

    pub fn realism_engine(&self) -> &RealismEngine {
        &self.realism_engine
    }

    pub fn derive_state_signal_behavior_guidance(
        manifest: Option<&StateSignalManifest>,
    ) -> Option<StateSignalBehaviorGuidance> {
        manifest.and_then(derive_state_signal_behavior_guidance)
    }

    pub fn shape_candidates(
        &self,
        candidates: &[DecisionCandidate],
        profile: &OpponentProfile,
        persona: Option<&PersonaProfile>,
        state_signal_manifest: Option<&StateSignalManifest>,
        matchup_key: Option<&str>,
    ) -> ShapedCandidatePool {
        let input_candidate_count = candidates.len();
        let prepared =
            self.prepare_policy_selection(
                candidates,
                profile,
                persona,
                state_signal_manifest,
                matchup_key,
                "provided_candidates",
            );
        let shaped_candidates = candidates
            .iter()
            .filter(|candidate| {
                prepared
                    .allowed_action_ids
                    .iter()
                    .any(|action_id| action_id == &candidate.action_id)
            })
            .cloned()
            .collect::<Vec<_>>();

        ShapedCandidatePool {
            input_candidate_count,
            output_candidate_count: shaped_candidates.len(),
            candidates: shaped_candidates,
            guidance: prepared.guidance,
        }
    }

    pub fn build_manifest_guided_candidate_pool(
        &self,
        profile: &OpponentProfile,
        persona: Option<&PersonaProfile>,
        state_signal_manifest: Option<&StateSignalManifest>,
        matchup_key: Option<&str>,
    ) -> ShapedCandidatePool {
        let behavior_guidance =
            Self::derive_state_signal_behavior_guidance(state_signal_manifest);
        let candidates = manifest_guided_default_candidate_catalog(behavior_guidance.as_ref());
        let input_candidate_count = candidates.len();
        let prepared = self.prepare_policy_selection(
            &candidates,
            profile,
            persona,
            state_signal_manifest,
            matchup_key,
            "manifest_generated_catalog",
        );
        let shaped_candidates = candidates
            .iter()
            .filter(|candidate| {
                prepared
                    .allowed_action_ids
                    .iter()
                    .any(|action_id| action_id == &candidate.action_id)
            })
            .cloned()
            .collect::<Vec<_>>();

        ShapedCandidatePool {
            input_candidate_count,
            output_candidate_count: shaped_candidates.len(),
            candidates: shaped_candidates,
            guidance: prepared.guidance,
        }
    }

    pub fn select_manifest_guided_action(
        &mut self,
        frame_index: u64,
        profile: &OpponentProfile,
        persona: Option<&PersonaProfile>,
        state_signal_manifest: Option<&StateSignalManifest>,
        matchup_key: Option<&str>,
    ) -> PolicyDecision {
        let behavior_guidance =
            Self::derive_state_signal_behavior_guidance(state_signal_manifest);
        let candidates = manifest_guided_default_candidate_catalog(behavior_guidance.as_ref());
        let PreparedPolicySelection {
            adaptation_plan: plan,
            mut evaluations,
            guidance: guidance_template,
            allowed_action_ids,
        } = self.prepare_policy_selection(
            &candidates,
            profile,
            persona,
            state_signal_manifest,
            matchup_key,
            "manifest_generated_catalog",
        );

        evaluations.sort_by(|left, right| {
            right
                .adjusted_priority
                .partial_cmp(&left.adjusted_priority)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if evaluations.is_empty() {
            return PolicyDecision {
                adaptation_plan: plan,
                chosen_action_id: None,
                evaluation: None,
                state_signal_guidance: None,
                scheduling: SchedulingOutcome::DroppedLowConfidence {
                    required_confidence: 0.0,
                },
            };
        }

        for evaluation in evaluations {
            if !allowed_action_ids
                .iter()
                .any(|action_id| action_id == &evaluation.action_id)
            {
                continue;
            }
            let candidate = candidates
                .iter()
                .find(|candidate| candidate.action_id == evaluation.action_id)
                .expect("candidate from generated manifest-guided catalog should exist");
            let confidence = evaluation.adjusted_priority.clamp(0.0, 1.0);
            let intent = DecisionIntent {
                action_id: candidate.action_id.clone(),
                confidence,
                cue_complexity: candidate.cue_complexity,
                desired_commitment_frames: candidate.desired_commitment_frames,
                spacing_precision: candidate.spacing_precision,
            };
            let scheduling = self.realism_engine.schedule(frame_index, &intent);

            match scheduling {
                SchedulingOutcome::Scheduled(_) => {
                    return PolicyDecision {
                        adaptation_plan: plan,
                        chosen_action_id: Some(evaluation.action_id.clone()),
                        evaluation: Some(evaluation.clone()),
                        state_signal_guidance: guidance_template
                            .clone()
                            .map(|guidance| guidance.with_selection(evaluation.action_id.clone(), &evaluation)),
                        scheduling,
                    };
                }
                SchedulingOutcome::DroppedLowConfidence { .. } => continue,
                SchedulingOutcome::DeferredByCommitment { .. } => {
                    return PolicyDecision {
                        adaptation_plan: plan,
                        chosen_action_id: Some(evaluation.action_id.clone()),
                        evaluation: Some(evaluation.clone()),
                        state_signal_guidance: guidance_template
                            .clone()
                            .map(|guidance| guidance.with_selection(evaluation.action_id.clone(), &evaluation)),
                        scheduling,
                    };
                }
            }
        }

        PolicyDecision {
            adaptation_plan: plan,
            chosen_action_id: None,
            evaluation: None,
            state_signal_guidance: guidance_template,
            scheduling: SchedulingOutcome::DroppedLowConfidence {
                required_confidence: 0.0,
            },
        }
    }

    pub fn select_action(
        &mut self,
        frame_index: u64,
        candidates: &[DecisionCandidate],
        profile: &OpponentProfile,
        persona: Option<&PersonaProfile>,
        state_signal_manifest: Option<&StateSignalManifest>,
        matchup_key: Option<&str>,
    ) -> PolicyDecision {
        let PreparedPolicySelection {
            adaptation_plan: plan,
            mut evaluations,
            guidance: guidance_template,
            allowed_action_ids,
        } = self.prepare_policy_selection(
            candidates,
            profile,
            persona,
            state_signal_manifest,
            matchup_key,
            "provided_candidates",
        );

        evaluations.sort_by(|left, right| {
            right
                .adjusted_priority
                .partial_cmp(&left.adjusted_priority)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        if evaluations.is_empty() {
            return PolicyDecision {
                adaptation_plan: plan,
                chosen_action_id: None,
                evaluation: None,
                state_signal_guidance: None,
                scheduling: SchedulingOutcome::DroppedLowConfidence {
                    required_confidence: 0.0,
                },
            };
        }

        for evaluation in evaluations {
            if !allowed_action_ids
                .iter()
                .any(|action_id| action_id == &evaluation.action_id)
            {
                continue;
            }
            let candidate = candidates
                .iter()
                .find(|candidate| candidate.action_id == evaluation.action_id)
                .expect("evaluated candidate should exist");
            let confidence = evaluation.adjusted_priority.clamp(0.0, 1.0);
            let intent = DecisionIntent {
                action_id: candidate.action_id.clone(),
                confidence,
                cue_complexity: candidate.cue_complexity,
                desired_commitment_frames: candidate.desired_commitment_frames,
                spacing_precision: candidate.spacing_precision,
            };
            let scheduling = self.realism_engine.schedule(frame_index, &intent);

            match scheduling {
                SchedulingOutcome::DroppedLowConfidence { .. } => continue,
                SchedulingOutcome::DeferredByCommitment { committed_until_frame } => {
                    let state_signal_guidance = guidance_template
                        .clone()
                        .map(|guidance| guidance.with_selection(candidate.action_id.clone(), &evaluation));
                    return PolicyDecision {
                        adaptation_plan: plan,
                        chosen_action_id: Some(candidate.action_id.clone()),
                        evaluation: Some(evaluation),
                        state_signal_guidance,
                        scheduling: SchedulingOutcome::DeferredByCommitment {
                            committed_until_frame,
                        },
                    };
                }
                SchedulingOutcome::Scheduled(decision) => {
                    let state_signal_guidance = guidance_template
                        .clone()
                        .map(|guidance| guidance.with_selection(candidate.action_id.clone(), &evaluation));
                    return PolicyDecision {
                        adaptation_plan: plan,
                        chosen_action_id: Some(candidate.action_id.clone()),
                        evaluation: Some(evaluation),
                        state_signal_guidance,
                        scheduling: SchedulingOutcome::Scheduled(decision),
                    };
                }
            }
        }

        PolicyDecision {
            adaptation_plan: plan,
            chosen_action_id: None,
            evaluation: None,
            state_signal_guidance: guidance_template,
            scheduling: SchedulingOutcome::DroppedLowConfidence {
                required_confidence: self
                    .realism_engine
                    .config()
                    .prediction_confidence_threshold,
            },
        }
    }

    fn prepare_policy_selection(
        &self,
        candidates: &[DecisionCandidate],
        profile: &OpponentProfile,
        persona: Option<&PersonaProfile>,
        state_signal_manifest: Option<&StateSignalManifest>,
        matchup_key: Option<&str>,
        candidate_pool_source: &str,
    ) -> PreparedPolicySelection {
        let adaptation_plan = self.adaptation_planner.plan(profile, matchup_key);
        let evaluations = candidates
            .iter()
            .map(|candidate| evaluate_candidate(candidate, &adaptation_plan, persona, state_signal_manifest))
            .collect::<Vec<_>>();
        let candidate_pool =
            build_state_signal_candidate_pool(candidates, state_signal_manifest, candidate_pool_source);
        let guidance =
            build_state_signal_guidance_summary(candidates, &evaluations, candidate_pool.clone());
        let pruning_enabled = candidate_pool
            .as_ref()
            .is_some_and(|pool| !pool.pruned_candidates.is_empty() && pool.included_candidates.len() < candidates.len());

        let allowed_action_ids = candidates
            .iter()
            .filter(|candidate| {
                let in_pool = !pruning_enabled
                    || candidate_pool.as_ref().is_some_and(|pool| {
                        pool.included_candidates
                            .iter()
                            .any(|action_id| action_id == &candidate.action_id)
                    });
                let passes_gate = evaluations
                    .iter()
                    .find(|evaluation| evaluation.action_id == candidate.action_id)
                    .is_some_and(|evaluation| evaluation.state_signal_gate != StateSignalGate::Rejected);
                in_pool && passes_gate
            })
            .map(|candidate| candidate.action_id.clone())
            .collect::<Vec<_>>();

        PreparedPolicySelection {
            adaptation_plan,
            evaluations,
            guidance,
            allowed_action_ids,
        }
    }
}

fn evaluate_candidate(
    candidate: &DecisionCandidate,
    plan: &AdaptationPlan,
    persona: Option<&PersonaProfile>,
    state_signal_manifest: Option<&StateSignalManifest>,
) -> CandidateEvaluation {
    let matched_biases = plan
        .biases
        .iter()
        .filter(|bias| candidate.bias_affinities.contains(&bias.kind))
        .cloned()
        .collect::<Vec<_>>();
    let bonus = matched_biases.iter().map(|bias| bias.weight).sum::<f32>();
    let persona_bonus = persona
        .map(|persona| {
            let confidence = persona.confidence.clamp(0.0, 1.0);
            candidate
                .persona_affinities
                .iter()
                .map(|affinity| {
                    let centered = (persona.trait_value(affinity.trait_kind) - 0.5) * 2.0;
                    centered * affinity.alignment * confidence * 0.35
                })
                .sum::<f32>()
        })
        .unwrap_or(0.0);
    let state_signal = state_signal_manifest
        .map(|manifest| evaluate_state_signal_support(candidate, manifest))
        .unwrap_or_default();

    CandidateEvaluation {
        action_id: candidate.action_id.clone(),
        adjusted_priority: (candidate.base_priority + bonus + persona_bonus + state_signal.bonus
            - state_signal.penalty)
            .clamp(0.0, 1.5),
        matched_biases,
        persona_bonus,
        state_signal_bonus: state_signal.bonus,
        state_signal_penalty: state_signal.penalty,
        state_signal_manifest_strength: state_signal.manifest_strength,
        state_signal_profile: state_signal.profile,
        state_signal_gate: state_signal.gate,
        state_signal_gate_reason: state_signal.gate_reason,
        state_signal_archetypes: state_signal.archetypes,
        state_signal_archetype_match: state_signal.archetype_match,
        state_signal_contributions: state_signal.contributions,
    }
}

const MAX_STATE_SIGNAL_BONUS: f32 = 0.22;
const MAX_STATE_SIGNAL_PENALTY: f32 = 0.14;
const MIN_STATE_SIGNAL_CANDIDATE_POOL_STRENGTH: f32 = 0.50;

fn manifest_guided_default_candidate_catalog(
    behavior_guidance: Option<&StateSignalBehaviorGuidance>,
) -> Vec<DecisionCandidate> {
    let catalog = default_runtime_candidate_catalog();
    let Some(guidance) = behavior_guidance else {
        return catalog;
    };

    if guidance.profile != StateSignalProfile::ReactiveCounterplay
        || guidance.manifest_strength < MIN_STATE_SIGNAL_CANDIDATE_POOL_STRENGTH
    {
        return catalog;
    }

    let preferred_candidates = catalog
        .iter()
        .filter(|candidate| {
            let archetypes = infer_candidate_action_archetypes(&candidate.action_id);
            !archetypes.is_empty()
                && archetypes.iter().any(|archetype| {
                    guidance
                        .preferred_action_archetypes
                        .iter()
                        .any(|preferred| preferred == archetype)
                })
        })
        .cloned()
        .collect::<Vec<_>>();

    if preferred_candidates.is_empty() {
        catalog
    } else {
        preferred_candidates
    }
}

fn default_runtime_candidate_catalog() -> Vec<DecisionCandidate> {
    vec![
        DecisionCandidate {
            action_id: "frame_trap_jab".to_string(),
            base_priority: 0.72,
            cue_complexity: CueComplexity::SingleCue,
            desired_commitment_frames: 10,
            spacing_precision: 0.95,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "anti_air_uptilt".to_string(),
            base_priority: 0.68,
            cue_complexity: CueComplexity::SingleCue,
            desired_commitment_frames: 9,
            spacing_precision: 0.91,
            bias_affinities: vec![ActionBiasKind::AntiAirCoverage],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "whiff_punish_dash_grab".to_string(),
            base_priority: 0.66,
            cue_complexity: CueComplexity::Ambiguous,
            desired_commitment_frames: 12,
            spacing_precision: 0.88,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "pressure_reset_dash_back".to_string(),
            base_priority: 0.60,
            cue_complexity: CueComplexity::Ambiguous,
            desired_commitment_frames: 8,
            spacing_precision: 0.87,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "burst_poke_fair".to_string(),
            base_priority: 0.58,
            cue_complexity: CueComplexity::SingleCue,
            desired_commitment_frames: 11,
            spacing_precision: 0.86,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "hold_stage".to_string(),
            base_priority: 0.64,
            cue_complexity: CueComplexity::BranchHeavy,
            desired_commitment_frames: 14,
            spacing_precision: 0.80,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
        DecisionCandidate {
            action_id: "prediction_read".to_string(),
            base_priority: 0.74,
            cue_complexity: CueComplexity::PredictionOnly,
            desired_commitment_frames: 18,
            spacing_precision: 0.78,
            bias_affinities: vec![],
            persona_affinities: vec![],
        },
    ]
}

fn evaluate_state_signal_support(
    candidate: &DecisionCandidate,
    manifest: &StateSignalManifest,
) -> StateSignalEvaluationSummary {
    let strength = state_signal_strength(manifest);
    if strength <= f32::EPSILON {
        return StateSignalEvaluationSummary::default();
    }

    let profile = infer_state_signal_profile(manifest);
    let behavior_guidance = profile
        .clone()
        .map(|profile| derive_state_signal_behavior_guidance_from_parts(profile, strength));
    let (gate, gate_reason) = profile
        .as_ref()
        .map(|profile| state_signal_gate(candidate, profile))
        .unwrap_or((StateSignalGate::Pass, None));
    let archetypes = infer_candidate_action_archetypes(&candidate.action_id);
    let archetype_match = behavior_guidance.as_ref().is_some_and(|guidance| {
        archetypes.iter().any(|archetype| {
            guidance
                .preferred_action_archetypes
                .iter()
                .any(|preferred| preferred == archetype)
        })
    });
    let affinity = state_signal_affinity(candidate);
    let archetype_bonus = if archetype_match {
        (strength * 0.04).clamp(0.0, 0.04)
    } else {
        0.0
    };
    let bonus =
        (strength * affinity * MAX_STATE_SIGNAL_BONUS + archetype_bonus).clamp(0.0, MAX_STATE_SIGNAL_BONUS);
    let archetype_penalty = if !archetypes.is_empty() && !archetype_match {
        behavior_guidance
            .as_ref()
            .map(|guidance| {
                if guidance.profile == StateSignalProfile::ReactiveCounterplay {
                    (strength * 0.025).clamp(0.0, 0.025)
                } else {
                    (strength * 0.015).clamp(0.0, 0.015)
                }
            })
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let penalty = profile
        .as_ref()
        .map(|profile| state_signal_penalty(candidate, profile, &gate, strength))
        .unwrap_or(0.0)
        + archetype_penalty;
    if bonus <= f32::EPSILON && penalty <= f32::EPSILON {
        return StateSignalEvaluationSummary {
            bonus: 0.0,
            penalty: 0.0,
            manifest_strength: strength,
            profile,
            gate,
            gate_reason: gate_reason.map(str::to_string),
            archetypes,
            archetype_match,
            contributions: Vec::new(),
        };
    }

    let contribution_seeds = ranked_state_signal_contribution_seeds(manifest, 3);
    let total_weight = contribution_seeds.iter().map(|seed| seed.weight).sum::<f32>();
    let contributions = if total_weight <= f32::EPSILON {
        Vec::new()
    } else {
        contribution_seeds
            .into_iter()
            .map(|seed| StateSignalContribution {
                role: seed.role,
                decision: seed.decision,
                base_address_hex: seed.base_address_hex,
                classifications: seed.classifications,
                model_score: seed.model_score,
                live_signal_score: seed.live_signal_score,
                top_offset_count: seed.top_offset_count,
                changed_transition_count: seed.changed_transition_count,
                differing_byte_count: seed.differing_byte_count,
                contribution: (bonus * (seed.weight / total_weight)).clamp(0.0, bonus),
            })
            .collect()
    };

    StateSignalEvaluationSummary {
        bonus,
        penalty,
        manifest_strength: strength,
        profile,
        gate,
        gate_reason: gate_reason.map(str::to_string),
        archetypes,
        archetype_match,
        contributions,
    }
}

fn infer_candidate_action_archetypes(action_id: &str) -> Vec<String> {
    let known_archetypes = [
        ("frame_trap", "frame_trap"),
        ("whiff_punish", "whiff_punish"),
        ("anti_air_check", "anti_air_check"),
        ("anti_air", "anti_air_check"),
        ("pressure_reset", "pressure_reset"),
        ("pressure_check", "pressure_check"),
        ("hold_stage", "stage_hold"),
        ("stage_hold", "stage_hold"),
        ("burst_poke", "burst_poke"),
    ];

    known_archetypes
        .into_iter()
        .filter_map(|(needle, archetype)| action_id.contains(needle).then(|| archetype.to_string()))
        .collect()
}

fn state_signal_affinity(candidate: &DecisionCandidate) -> f32 {
    let cue_fit = match candidate.cue_complexity {
        CueComplexity::SingleCue => 1.0,
        CueComplexity::Ambiguous => 0.78,
        CueComplexity::BranchHeavy => 0.5,
        CueComplexity::PredictionOnly => 0.22,
    };
    let precision_fit = candidate.spacing_precision.clamp(0.0, 1.0);
    let commitment_fit = state_signal_commitment_fit(candidate.desired_commitment_frames);
    (cue_fit * 0.45 + precision_fit * 0.35 + commitment_fit * 0.20).clamp(0.0, 1.0)
}

fn state_signal_strength(manifest: &StateSignalManifest) -> f32 {
    if manifest.integration_ready_regions.is_empty() && manifest.live_watch_regions.is_empty() {
        return 0.0;
    }

    let integration_region_score =
        (manifest.integration_ready_regions.len().min(6) as f32 / 6.0).clamp(0.0, 1.0);
    let integration_offset_score = (manifest
        .integration_ready_regions
        .iter()
        .map(|region| region.top_offsets.len())
        .sum::<usize>()
        .min(24) as f32
        / 24.0)
        .clamp(0.0, 1.0);
    let live_watch_region_score =
        (manifest.live_watch_regions.len().min(4) as f32 / 4.0).clamp(0.0, 1.0);
    let model_score =
        average_region_model_score(&manifest.integration_ready_regions, &manifest.live_watch_regions);
    let live_signal_score =
        average_live_signal_score(&manifest.integration_ready_regions, &manifest.live_watch_regions);

    (integration_region_score * 0.35
        + integration_offset_score * 0.20
        + live_watch_region_score * 0.10
        + model_score * 0.20
        + live_signal_score * 0.15)
        .clamp(0.0, 1.0)
}

fn average_region_model_score(
    integration_ready_regions: &[StateSignalRegion],
    live_watch_regions: &[StateSignalRegion],
) -> f32 {
    let mut total = 0.0f32;
    let mut count = 0usize;

    for region in integration_ready_regions.iter().chain(live_watch_regions.iter()) {
        total += region.model_score as f32;
        count += 1;
    }

    if count == 0 {
        0.0
    } else {
        (total / count as f32).clamp(0.0, 1.0)
    }
}

fn average_live_signal_score(
    integration_ready_regions: &[StateSignalRegion],
    live_watch_regions: &[StateSignalRegion],
) -> f32 {
    let regions = integration_ready_regions
        .iter()
        .chain(live_watch_regions.iter())
        .collect::<Vec<_>>();
    if regions.is_empty() {
        return 0.0;
    }

    let changed_transition_score = (regions
        .iter()
        .filter_map(|region| region.live_changed_transition_count)
        .sum::<usize>()
        .min(32) as f32
        / 32.0)
        .clamp(0.0, 1.0);
    let differing_byte_score = (regions
        .iter()
        .filter_map(|region| region.live_total_differing_byte_count)
        .sum::<usize>()
        .min(128) as f32
        / 128.0)
        .clamp(0.0, 1.0);

    (changed_transition_score * 0.6 + differing_byte_score * 0.4).clamp(0.0, 1.0)
}

fn ranked_state_signal_contribution_seeds(
    manifest: &StateSignalManifest,
    max_regions: usize,
) -> Vec<StateSignalContributionSeed> {
    let mut seeds = manifest
        .integration_ready_regions
        .iter()
        .chain(manifest.live_watch_regions.iter())
        .map(state_signal_contribution_seed)
        .filter(|seed| seed.weight > f32::EPSILON)
        .collect::<Vec<_>>();

    seeds.sort_by(|left, right| {
        right
            .weight
            .partial_cmp(&left.weight)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    seeds.truncate(max_regions);
    seeds
}

fn state_signal_contribution_seed(region: &StateSignalRegion) -> StateSignalContributionSeed {
    let live_signal_score = state_signal_region_live_signal_score(region);
    let top_offset_count = region.top_offsets.len();
    let top_offset_score = (top_offset_count.min(4) as f32 / 4.0).clamp(0.0, 1.0);
    let decision_weight = match region.decision.as_str() {
        "integrate_now" => 1.0,
        "watch_live" => 0.55,
        _ => 0.35,
    };
    let role_weight = match region.role.as_str() {
        "shared_gameplay" => 1.0,
        "match_bias" => 0.95,
        "training_bias" => 0.85,
        "watch_live" => 0.65,
        _ => 0.75,
    };
    let weight = (decision_weight
        * role_weight
        * ((region.model_score as f32 * 0.45)
            + (live_signal_score * 0.40)
            + (top_offset_score * 0.15)))
        .clamp(0.0, 1.0);

    StateSignalContributionSeed {
        role: region.role.clone(),
        decision: region.decision.clone(),
        base_address_hex: region.base_address_hex.clone(),
        classifications: region.classifications.clone(),
        model_score: region.model_score as f32,
        live_signal_score,
        top_offset_count,
        changed_transition_count: region.live_changed_transition_count.unwrap_or(0),
        differing_byte_count: region.live_total_differing_byte_count.unwrap_or(0),
        weight,
    }
}

fn state_signal_region_live_signal_score(region: &StateSignalRegion) -> f32 {
    let changed_transition_score = (region.live_changed_transition_count.unwrap_or(0).min(8) as f32
        / 8.0)
        .clamp(0.0, 1.0);
    let differing_byte_score = (region
        .live_total_differing_byte_count
        .unwrap_or(0)
        .min(32) as f32
        / 32.0)
        .clamp(0.0, 1.0);

    (changed_transition_score * 0.6 + differing_byte_score * 0.4).clamp(0.0, 1.0)
}

fn infer_state_signal_profile(manifest: &StateSignalManifest) -> Option<StateSignalProfile> {
    let integration_ready_count = manifest.integration_ready_regions.len();
    let shared_gameplay_count = manifest
        .integration_ready_regions
        .iter()
        .filter(|region| region.role == "shared_gameplay")
        .count();
    let match_bias_count = manifest
        .integration_ready_regions
        .iter()
        .filter(|region| region.role == "match_bias")
        .count();
    let watch_live_count = manifest.live_watch_regions.len();

    if integration_ready_count == 0 && watch_live_count == 0 {
        return None;
    }

    if match_bias_count >= 2 {
        Some(StateSignalProfile::ReactiveCounterplay)
    } else if shared_gameplay_count >= 2 {
        Some(StateSignalProfile::MixedGameplay)
    } else if watch_live_count > 0 {
        Some(StateSignalProfile::WatchLivePressure)
    } else {
        Some(StateSignalProfile::MixedGameplay)
    }
}

fn state_signal_penalty(
    candidate: &DecisionCandidate,
    profile: &StateSignalProfile,
    gate: &StateSignalGate,
    strength: f32,
) -> f32 {
    if *gate == StateSignalGate::Rejected {
        return MAX_STATE_SIGNAL_PENALTY;
    }
    if *gate == StateSignalGate::Pass {
        return 0.0;
    }

    let predictive_pressure = match candidate.cue_complexity {
        CueComplexity::SingleCue => 0.0,
        CueComplexity::Ambiguous => 0.15,
        CueComplexity::BranchHeavy => 0.55,
        CueComplexity::PredictionOnly => 0.95,
    };
    let commitment_pressure = ((candidate.desired_commitment_frames as f32 - 14.0) / 18.0)
        .clamp(0.0, 1.0);
    let precision_relief = candidate.spacing_precision.clamp(0.0, 1.0);

    let profile_multiplier = match profile {
        StateSignalProfile::ReactiveCounterplay => 1.0,
        StateSignalProfile::MixedGameplay => 0.45,
        StateSignalProfile::WatchLivePressure => 0.65,
    };
    let pressure = ((predictive_pressure * 0.7 + commitment_pressure * 0.3)
        * (1.0 - precision_relief * 0.25)
        * profile_multiplier)
        .clamp(0.0, 1.0);

    (pressure * strength * MAX_STATE_SIGNAL_PENALTY).clamp(0.0, MAX_STATE_SIGNAL_PENALTY)
}

fn state_signal_gate(
    candidate: &DecisionCandidate,
    profile: &StateSignalProfile,
) -> (StateSignalGate, Option<&'static str>) {
    match profile {
        StateSignalProfile::ReactiveCounterplay => {
            if candidate.cue_complexity == CueComplexity::PredictionOnly {
                return (
                    StateSignalGate::Rejected,
                    Some("prediction_only_under_reactive_counterplay"),
                );
            }
            if candidate.cue_complexity == CueComplexity::BranchHeavy
                && (candidate.desired_commitment_frames > 20
                    || candidate.spacing_precision < 0.55)
            {
                return (
                    StateSignalGate::Rejected,
                    Some("branch_heavy_under_reactive_counterplay"),
                );
            }
            if candidate.cue_complexity == CueComplexity::BranchHeavy
                || candidate.desired_commitment_frames > 18
            {
                return (
                    StateSignalGate::SoftPenalty,
                    Some("slow_commitment_under_reactive_counterplay"),
                );
            }
        }
        StateSignalProfile::WatchLivePressure => {
            if candidate.cue_complexity == CueComplexity::PredictionOnly
                && candidate.desired_commitment_frames > 20
            {
                return (
                    StateSignalGate::Rejected,
                    Some("prediction_only_under_watch_live_pressure"),
                );
            }
            if candidate.cue_complexity == CueComplexity::BranchHeavy
                || candidate.desired_commitment_frames > 20
            {
                return (
                    StateSignalGate::SoftPenalty,
                    Some("slow_commitment_under_watch_live_pressure"),
                );
            }
        }
        StateSignalProfile::MixedGameplay => {
            if candidate.cue_complexity == CueComplexity::PredictionOnly
                && candidate.desired_commitment_frames > 28
            {
                return (
                    StateSignalGate::SoftPenalty,
                    Some("overcommitted_prediction_under_mixed_gameplay"),
                );
            }
        }
    }

    (StateSignalGate::Pass, None)
}

fn build_state_signal_guidance_summary(
    candidates: &[DecisionCandidate],
    evaluations: &[CandidateEvaluation],
    candidate_pool: Option<StateSignalCandidatePoolSummary>,
) -> Option<StateSignalGuidanceSummary> {
    let manifest_strength = evaluations
        .iter()
        .map(|evaluation| evaluation.state_signal_manifest_strength)
        .fold(0.0f32, f32::max);
    let profile = evaluations
        .iter()
        .find_map(|evaluation| evaluation.state_signal_profile.clone())?;
    let rejected_candidates = candidates
        .iter()
        .filter_map(|candidate| {
            let evaluation = evaluations
                .iter()
                .find(|evaluation| evaluation.action_id == candidate.action_id)?;
            if evaluation.state_signal_gate == StateSignalGate::Rejected {
                Some(StateSignalRejectedCandidate {
                    action_id: candidate.action_id.clone(),
                    gate: evaluation.state_signal_gate.clone(),
                    reason: evaluation.state_signal_gate_reason.clone(),
                    cue_complexity: candidate.cue_complexity,
                    desired_commitment_frames: candidate.desired_commitment_frames,
                    spacing_precision: candidate.spacing_precision,
                })
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    Some(StateSignalGuidanceSummary {
        profile: profile.clone(),
        manifest_strength,
        behavior_guidance: derive_state_signal_behavior_guidance_from_parts(
            profile.clone(),
            manifest_strength,
        ),
        candidate_pool,
        selected_action_id: None,
        selected_gate: None,
        selected_roles: Vec::new(),
        rejected_candidates,
    })
}

fn build_state_signal_candidate_pool(
    candidates: &[DecisionCandidate],
    state_signal_manifest: Option<&StateSignalManifest>,
    source: &str,
) -> Option<StateSignalCandidatePoolSummary> {
    let manifest = state_signal_manifest?;
    let profile = infer_state_signal_profile(manifest)?;
    let manifest_strength = state_signal_strength(manifest);
    let behavior_guidance =
        derive_state_signal_behavior_guidance_from_parts(profile.clone(), manifest_strength);

    if profile != StateSignalProfile::ReactiveCounterplay
        || manifest_strength < MIN_STATE_SIGNAL_CANDIDATE_POOL_STRENGTH
    {
        return Some(StateSignalCandidatePoolSummary {
            source: source.to_string(),
            mode: "all_candidates".to_string(),
            included_candidates: candidates.iter().map(|candidate| candidate.action_id.clone()).collect(),
            pruned_candidates: Vec::new(),
        });
    }

    let mut included_candidates = Vec::new();
    let mut pruned_candidates = Vec::new();

    for candidate in candidates {
        let archetypes = infer_candidate_action_archetypes(&candidate.action_id);
        let matches_preferred_archetype = archetypes.iter().any(|archetype| {
            behavior_guidance
                .preferred_action_archetypes
                .iter()
                .any(|preferred| preferred == archetype)
        });
        let has_known_archetype = !archetypes.is_empty();

        if has_known_archetype && !matches_preferred_archetype {
            pruned_candidates.push(StateSignalPrunedCandidate {
                action_id: candidate.action_id.clone(),
                reason: "non_preferred_archetype_under_reactive_counterplay".to_string(),
                archetypes,
                cue_complexity: candidate.cue_complexity,
                desired_commitment_frames: candidate.desired_commitment_frames,
                spacing_precision: candidate.spacing_precision,
            });
            continue;
        }

        included_candidates.push(candidate.action_id.clone());
    }

    if included_candidates.is_empty() {
        return Some(StateSignalCandidatePoolSummary {
            source: source.to_string(),
            mode: "all_candidates".to_string(),
            included_candidates: candidates.iter().map(|candidate| candidate.action_id.clone()).collect(),
            pruned_candidates: Vec::new(),
        });
    }

    Some(StateSignalCandidatePoolSummary {
        source: source.to_string(),
        mode: "preferred_archetype_pool".to_string(),
        included_candidates,
        pruned_candidates,
    })
}

fn unique_contribution_roles(contributions: &[StateSignalContribution]) -> Vec<String> {
    let mut roles = Vec::new();
    for contribution in contributions {
        if !roles.iter().any(|role| role == &contribution.role) {
            roles.push(contribution.role.clone());
        }
    }
    roles
}

pub fn derive_state_signal_behavior_guidance(
    manifest: &StateSignalManifest,
) -> Option<StateSignalBehaviorGuidance> {
    let manifest_strength = state_signal_strength(manifest);
    let profile = infer_state_signal_profile(manifest)?;
    Some(derive_state_signal_behavior_guidance_from_parts(
        profile,
        manifest_strength,
    ))
}

fn derive_state_signal_behavior_guidance_from_parts(
    profile: StateSignalProfile,
    manifest_strength: f32,
) -> StateSignalBehaviorGuidance {
    match profile {
        StateSignalProfile::ReactiveCounterplay => StateSignalBehaviorGuidance {
            profile,
            manifest_strength,
            preferred_cue_complexities: vec![CueComplexity::SingleCue, CueComplexity::Ambiguous],
            discouraged_cue_complexities: vec![
                CueComplexity::BranchHeavy,
                CueComplexity::PredictionOnly,
            ],
            preferred_commitment_frame_max: 18,
            preferred_spacing_precision_min: 0.65,
            preferred_action_archetypes: vec![
                "frame_trap".to_string(),
                "whiff_punish".to_string(),
                "anti_air_check".to_string(),
                "pressure_reset".to_string(),
            ],
        },
        StateSignalProfile::MixedGameplay => StateSignalBehaviorGuidance {
            profile,
            manifest_strength,
            preferred_cue_complexities: vec![
                CueComplexity::SingleCue,
                CueComplexity::Ambiguous,
                CueComplexity::BranchHeavy,
            ],
            discouraged_cue_complexities: vec![CueComplexity::PredictionOnly],
            preferred_commitment_frame_max: 22,
            preferred_spacing_precision_min: 0.5,
            preferred_action_archetypes: vec![
                "pressure_check".to_string(),
                "stage_hold".to_string(),
                "burst_poke".to_string(),
            ],
        },
        StateSignalProfile::WatchLivePressure => StateSignalBehaviorGuidance {
            profile,
            manifest_strength,
            preferred_cue_complexities: vec![
                CueComplexity::SingleCue,
                CueComplexity::Ambiguous,
                CueComplexity::BranchHeavy,
            ],
            discouraged_cue_complexities: vec![CueComplexity::PredictionOnly],
            preferred_commitment_frame_max: 20,
            preferred_spacing_precision_min: 0.6,
            preferred_action_archetypes: vec![
                "pressure_check".to_string(),
                "burst_poke".to_string(),
                "shield_check".to_string(),
            ],
        },
    }
}

fn state_signal_commitment_fit(desired_commitment_frames: u16) -> f32 {
    let desired_commitment_frames = desired_commitment_frames as f32;
    if desired_commitment_frames <= 10.0 {
        return 1.0;
    }

    (1.0 - ((desired_commitment_frames - 10.0) / 24.0)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;
    use crate::{
        habits::HabitKind,
        persona::{PersonaProfile, PersonaTraitKind},
        profile::{DecayConfig, OpponentProfile},
        realism::ScheduledDecision,
        state_signals::{StateSignalManifest, StateSignalOffset, StateSignalRegion},
    };

    fn sample_state_signal_manifest() -> StateSignalManifest {
        StateSignalManifest {
            manifest_version: 1,
            manifest_name: "match_vs_training_runtime_v1".to_string(),
            generated_at: datetime!(2026-03-07 00:00 UTC),
            source_decision_report_path: Some("decision.json".into()),
            baseline_label: "menu_idle_smoke".to_string(),
            training_label: "training_idle".to_string(),
            match_label: "match_live".to_string(),
            next_action: "begin_runtime_integration".to_string(),
            next_action_rationale: "ready".to_string(),
            integration_ready_regions: vec![
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x1000,
                    base_address_hex: "0x1000".to_string(),
                    end_address: 0x2000,
                    end_address_hex: "0x2000".to_string(),
                    signatures: vec!["sig_a".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.95,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(8),
                    live_total_differing_byte_count: Some(18),
                    top_offsets: vec![
                        StateSignalOffset {
                            offset: 0x20,
                            offset_hex: "0x20".to_string(),
                            address: 0x1020,
                            address_hex: "0x1020".to_string(),
                            classifications: vec!["live_counter".to_string()],
                            model_score: 0.95,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(8),
                            live_total_differing_byte_count: Some(18),
                        },
                        StateSignalOffset {
                            offset: 0x24,
                            offset_hex: "0x24".to_string(),
                            address: 0x1024,
                            address_hex: "0x1024".to_string(),
                            classifications: vec!["transition_anchor".to_string()],
                            model_score: 0.88,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(6),
                            live_total_differing_byte_count: Some(12),
                        },
                    ],
                },
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x3000,
                    base_address_hex: "0x3000".to_string(),
                    end_address: 0x4200,
                    end_address_hex: "0x4200".to_string(),
                    signatures: vec!["sig_b".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.87,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(5),
                    live_total_differing_byte_count: Some(14),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x10,
                        offset_hex: "0x10".to_string(),
                        address: 0x3010,
                        address_hex: "0x3010".to_string(),
                        classifications: vec!["live_counter".to_string()],
                        model_score: 0.87,
                        decision: "integrate_now".to_string(),
                        live_changed_transition_count: Some(5),
                        live_total_differing_byte_count: Some(14),
                    }],
                },
                StateSignalRegion {
                    role: "match_bias".to_string(),
                    base_address: 0x7000,
                    base_address_hex: "0x7000".to_string(),
                    end_address: 0x8200,
                    end_address_hex: "0x8200".to_string(),
                    signatures: vec!["sig_c".to_string()],
                    selection_reason: "stable".to_string(),
                    classifications: vec!["live_counter".to_string()],
                    model_score: 0.9,
                    decision: "integrate_now".to_string(),
                    reason: "strong live counter".to_string(),
                    live_changed_transition_count: Some(7),
                    live_total_differing_byte_count: Some(16),
                    top_offsets: vec![
                        StateSignalOffset {
                            offset: 0x14,
                            offset_hex: "0x14".to_string(),
                            address: 0x7014,
                            address_hex: "0x7014".to_string(),
                            classifications: vec!["live_counter".to_string()],
                            model_score: 0.9,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(7),
                            live_total_differing_byte_count: Some(16),
                        },
                        StateSignalOffset {
                            offset: 0x30,
                            offset_hex: "0x30".to_string(),
                            address: 0x7030,
                            address_hex: "0x7030".to_string(),
                            classifications: vec!["live_counter".to_string()],
                            model_score: 0.84,
                            decision: "integrate_now".to_string(),
                            live_changed_transition_count: Some(4),
                            live_total_differing_byte_count: Some(10),
                        },
                    ],
                },
            ],
            live_watch_regions: vec![
                StateSignalRegion {
                    role: "watch_live".to_string(),
                    base_address: 0x5000,
                    base_address_hex: "0x5000".to_string(),
                    end_address: 0x5800,
                    end_address_hex: "0x5800".to_string(),
                    signatures: vec!["sig_watch".to_string()],
                    selection_reason: "watch".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.74,
                    decision: "watch_live".to_string(),
                    reason: "keep watching".to_string(),
                    live_changed_transition_count: Some(3),
                    live_total_differing_byte_count: Some(9),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x08,
                        offset_hex: "0x08".to_string(),
                        address: 0x5008,
                        address_hex: "0x5008".to_string(),
                        classifications: vec!["watch_live".to_string()],
                        model_score: 0.74,
                        decision: "watch_live".to_string(),
                        live_changed_transition_count: Some(3),
                        live_total_differing_byte_count: Some(9),
                    }],
                },
                StateSignalRegion {
                    role: "watch_live".to_string(),
                    base_address: 0x9000,
                    base_address_hex: "0x9000".to_string(),
                    end_address: 0x9800,
                    end_address_hex: "0x9800".to_string(),
                    signatures: vec!["sig_watch_b".to_string()],
                    selection_reason: "watch".to_string(),
                    classifications: vec!["watch_live".to_string()],
                    model_score: 0.71,
                    decision: "watch_live".to_string(),
                    reason: "keep watching".to_string(),
                    live_changed_transition_count: Some(2),
                    live_total_differing_byte_count: Some(7),
                    top_offsets: vec![StateSignalOffset {
                        offset: 0x0C,
                        offset_hex: "0x0C".to_string(),
                        address: 0x900C,
                        address_hex: "0x900C".to_string(),
                        classifications: vec!["watch_live".to_string()],
                        model_score: 0.71,
                        decision: "watch_live".to_string(),
                        live_changed_transition_count: Some(2),
                        live_total_differing_byte_count: Some(7),
                    }],
                },
            ],
        }
    }

    #[test]
    fn policy_prefers_adaptation_aligned_candidate() {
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

        let mut policy = RuntimePolicy::new(RealismConfig::default(), 17);
        let decision = policy.select_action(
            100,
            &[
                DecisionCandidate {
                    action_id: "dash_back".to_string(),
                    base_priority: 0.72,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 12,
                    spacing_precision: 0.7,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "short_hop_nair".to_string(),
                    base_priority: 0.62,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 12,
                    spacing_precision: 0.8,
                    bias_affinities: vec![ActionBiasKind::AntiAirCoverage],
                    persona_affinities: vec![],
                },
            ],
            &profile,
            None,
            None,
            None,
        );

        assert_eq!(decision.chosen_action_id.as_deref(), Some("short_hop_nair"));
        assert!(matches!(decision.scheduling, SchedulingOutcome::Scheduled(_)));
    }

    #[test]
    fn policy_skips_prediction_only_candidate_that_fails_realism_threshold() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let mut policy = RuntimePolicy::new(RealismConfig::default(), 23);

        let decision = policy.select_action(
            50,
            &[
                DecisionCandidate {
                    action_id: "hard_read_roll".to_string(),
                    base_priority: 0.4,
                    cue_complexity: CueComplexity::PredictionOnly,
                    desired_commitment_frames: 16,
                    spacing_precision: 0.5,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "hold_stage".to_string(),
                    base_priority: 0.7,
                    cue_complexity: CueComplexity::Ambiguous,
                    desired_commitment_frames: 14,
                    spacing_precision: 0.9,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ],
            &profile,
            None,
            None,
            None,
        );

        assert_eq!(decision.chosen_action_id.as_deref(), Some("hold_stage"));
        assert!(matches!(decision.scheduling, SchedulingOutcome::Scheduled(_)));
    }

    #[test]
    fn policy_respects_existing_commitment_window() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let mut policy = RuntimePolicy::new(RealismConfig::default(), 29);
        let first = policy.select_action(
            80,
            &[DecisionCandidate {
                action_id: "dash_forward".to_string(),
                base_priority: 0.8,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 20,
                spacing_precision: 0.7,
                bias_affinities: vec![],
                persona_affinities: vec![],
            }],
            &profile,
            None,
            None,
            None,
        );

        let SchedulingOutcome::Scheduled(ScheduledDecision {
            committed_until_frame,
            ..
        }) = first.scheduling
        else {
            panic!("expected scheduled initial decision");
        };

        let deferred = policy.select_action(
            committed_until_frame.saturating_sub(1),
            &[DecisionCandidate {
                action_id: "jump".to_string(),
                base_priority: 0.95,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 8,
                spacing_precision: 0.8,
                bias_affinities: vec![],
                persona_affinities: vec![],
            }],
            &profile,
            None,
            None,
            None,
        );

        assert!(matches!(
            deferred.scheduling,
            SchedulingOutcome::DeferredByCommitment { .. }
        ));
    }

    #[test]
    fn policy_can_prefer_persona_aligned_candidate_without_live_habit_bias() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let persona = PersonaProfile {
            persona_version: 1,
            persona_name: "rushdown".to_string(),
            updated_at: datetime!(2026-03-06 00:00 UTC),
            source_match_id: "match-001".to_string(),
            source_opponent_key: "player1_default".to_string(),
            aggression: 0.9,
            groundedness: 0.4,
            burstiness: 0.85,
            defensive_patience: 0.2,
            offstage_risk: 0.6,
            ledge_trap_focus: 0.3,
            movement_tempo: 0.8,
            confidence: 0.9,
        };
        let mut policy = RuntimePolicy::new(RealismConfig::default(), 37);

        let decision = policy.select_action(
            140,
            &[
                DecisionCandidate {
                    action_id: "hold_shield".to_string(),
                    base_priority: 0.62,
                    cue_complexity: CueComplexity::Ambiguous,
                    desired_commitment_frames: 16,
                    spacing_precision: 0.9,
                    bias_affinities: vec![],
                    persona_affinities: vec![PersonaAffinity {
                        trait_kind: PersonaTraitKind::DefensivePatience,
                        alignment: 1.0,
                    }],
                },
                DecisionCandidate {
                    action_id: "dash_grab".to_string(),
                    base_priority: 0.58,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 12,
                    spacing_precision: 0.6,
                    bias_affinities: vec![],
                    persona_affinities: vec![
                        PersonaAffinity {
                            trait_kind: PersonaTraitKind::Aggression,
                            alignment: 1.0,
                        },
                        PersonaAffinity {
                            trait_kind: PersonaTraitKind::Burstiness,
                            alignment: 1.0,
                        },
                    ],
                },
            ],
            &profile,
            Some(&persona),
            None,
            None,
        );

        assert_eq!(decision.chosen_action_id.as_deref(), Some("dash_grab"));
    }

    #[test]
    fn policy_can_use_state_signal_manifest_to_prefer_reactive_candidate() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let manifest = sample_state_signal_manifest();

        let without_manifest = RuntimePolicy::new(RealismConfig::default(), 41).select_action(
            160,
            &[
                DecisionCandidate {
                    action_id: "frame_trap_jab".to_string(),
                    base_priority: 0.61,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 10,
                    spacing_precision: 0.95,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "dash_back_read".to_string(),
                    base_priority: 0.66,
                    cue_complexity: CueComplexity::BranchHeavy,
                    desired_commitment_frames: 22,
                    spacing_precision: 0.45,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ],
            &profile,
            None,
            None,
            None,
        );

        let with_manifest = RuntimePolicy::new(RealismConfig::default(), 41).select_action(
            160,
            &[
                DecisionCandidate {
                    action_id: "frame_trap_jab".to_string(),
                    base_priority: 0.61,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 10,
                    spacing_precision: 0.95,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "dash_back_read".to_string(),
                    base_priority: 0.66,
                    cue_complexity: CueComplexity::BranchHeavy,
                    desired_commitment_frames: 22,
                    spacing_precision: 0.45,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ],
            &profile,
            None,
            Some(&manifest),
            None,
        );

        assert_eq!(without_manifest.chosen_action_id.as_deref(), Some("dash_back_read"));
        assert_eq!(with_manifest.chosen_action_id.as_deref(), Some("frame_trap_jab"));
        let evaluation = with_manifest
            .evaluation
            .as_ref()
            .expect("expected evaluation");
        assert!(evaluation.state_signal_bonus > 0.0);
        assert_eq!(
            evaluation.state_signal_profile,
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert!(evaluation.state_signal_manifest_strength > 0.0);
        assert!(!evaluation.state_signal_contributions.is_empty());
        assert_eq!(
            evaluation.state_signal_contributions[0].role,
            "match_bias".to_string()
        );
        assert!(evaluation.state_signal_contributions[0].contribution > 0.0);
        assert_eq!(
            with_manifest
                .state_signal_guidance
                .as_ref()
                .map(|guidance| guidance.profile.clone()),
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert_eq!(
            with_manifest
                .state_signal_guidance
                .as_ref()
                .map(|guidance| guidance.behavior_guidance.profile.clone()),
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert_eq!(
            with_manifest
                .state_signal_guidance
                .as_ref()
                .map(|guidance| guidance.behavior_guidance.preferred_commitment_frame_max),
            Some(18)
        );
        assert_eq!(
            with_manifest
                .state_signal_guidance
                .as_ref()
                .and_then(|guidance| guidance.selected_action_id.as_deref()),
            Some("frame_trap_jab")
        );
    }

    #[test]
    fn reactive_counterplay_profile_penalizes_predictive_candidates() {
        let manifest = sample_state_signal_manifest();
        let plan = AdaptationPlan {
            opponent_key: "player1_default".to_string(),
            matchup_key: None,
            biases: Vec::new(),
        };

        let reactive = evaluate_candidate(
            &DecisionCandidate {
                action_id: "frame_trap_jab".to_string(),
                base_priority: 0.61,
                cue_complexity: CueComplexity::SingleCue,
                desired_commitment_frames: 10,
                spacing_precision: 0.95,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
            &plan,
            None,
            Some(&manifest),
        );
        let predictive = evaluate_candidate(
            &DecisionCandidate {
                action_id: "dash_back_read".to_string(),
                base_priority: 0.66,
                cue_complexity: CueComplexity::PredictionOnly,
                desired_commitment_frames: 26,
                spacing_precision: 0.35,
                bias_affinities: vec![],
                persona_affinities: vec![],
            },
            &plan,
            None,
            Some(&manifest),
        );

        assert_eq!(
            reactive.state_signal_profile,
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert_eq!(reactive.state_signal_gate, StateSignalGate::Pass);
        assert_eq!(predictive.state_signal_gate, StateSignalGate::Rejected);
        assert!(reactive.state_signal_penalty < predictive.state_signal_penalty);
        assert_eq!(predictive.state_signal_penalty, MAX_STATE_SIGNAL_PENALTY);
        assert!(reactive.adjusted_priority > predictive.adjusted_priority);
    }

    #[test]
    fn reactive_counterplay_profile_skips_rejected_candidate_during_selection() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let manifest = sample_state_signal_manifest();
        let mut policy = RuntimePolicy::new(RealismConfig::default(), 43);

        let decision = policy.select_action(
            220,
            &[
                DecisionCandidate {
                    action_id: "prediction_read".to_string(),
                    base_priority: 0.85,
                    cue_complexity: CueComplexity::PredictionOnly,
                    desired_commitment_frames: 28,
                    spacing_precision: 0.3,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "frame_trap_jab".to_string(),
                    base_priority: 0.61,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 10,
                    spacing_precision: 0.95,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ],
            &profile,
            None,
            Some(&manifest),
            None,
        );

        assert_eq!(decision.chosen_action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(
            decision
                .evaluation
                .as_ref()
                .and_then(|evaluation| evaluation.state_signal_profile.clone()),
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert_eq!(
            decision
                .evaluation
                .as_ref()
                .map(|evaluation| evaluation.state_signal_gate.clone()),
            Some(StateSignalGate::Pass)
        );
        assert_eq!(
            decision
                .state_signal_guidance
                .as_ref()
                .map(|guidance| guidance.rejected_candidates.len()),
            Some(1)
        );
        assert_eq!(
            decision
                .state_signal_guidance
                .as_ref()
                .and_then(|guidance| guidance.rejected_candidates.first())
                .map(|candidate| candidate.action_id.as_str()),
            Some("prediction_read")
        );
    }

    #[test]
    fn reactive_counterplay_profile_prunes_non_preferred_archetypes_from_candidate_pool() {
        let manifest = sample_state_signal_manifest();
        let candidate_pool = build_state_signal_candidate_pool(
            &[
                DecisionCandidate {
                    action_id: "hold_stage".to_string(),
                    base_priority: 0.9,
                    cue_complexity: CueComplexity::Ambiguous,
                    desired_commitment_frames: 14,
                    spacing_precision: 0.8,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
                DecisionCandidate {
                    action_id: "frame_trap_jab".to_string(),
                    base_priority: 0.61,
                    cue_complexity: CueComplexity::SingleCue,
                    desired_commitment_frames: 10,
                    spacing_precision: 0.95,
                    bias_affinities: vec![],
                    persona_affinities: vec![],
                },
            ],
            Some(&manifest),
            "provided_candidates",
        )
        .expect("expected candidate pool guidance");

        assert_eq!(candidate_pool.source, "provided_candidates");
        assert_eq!(candidate_pool.mode, "preferred_archetype_pool");
        assert_eq!(candidate_pool.included_candidates, vec!["frame_trap_jab".to_string()]);
        assert_eq!(candidate_pool.pruned_candidates.len(), 1);
        assert_eq!(candidate_pool.pruned_candidates[0].action_id, "hold_stage");
        assert_eq!(
            candidate_pool.pruned_candidates[0].reason,
            "non_preferred_archetype_under_reactive_counterplay"
        );
    }

    #[test]
    fn manifest_guided_candidate_pool_uses_preferred_archetype_catalog() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let manifest = sample_state_signal_manifest();
        let policy = RuntimePolicy::new(RealismConfig::default(), 53);

        let shaped = policy.build_manifest_guided_candidate_pool(&profile, None, Some(&manifest), None);

        assert_eq!(shaped.input_candidate_count, 4);
        assert_eq!(shaped.output_candidate_count, 4);
        assert!(shaped
            .candidates
            .iter()
            .all(|candidate| candidate.action_id != "hold_stage"));
        assert!(shaped
            .candidates
            .iter()
            .all(|candidate| candidate.action_id != "prediction_read"));
        assert!(shaped
            .candidates
            .iter()
            .any(|candidate| candidate.action_id == "frame_trap_jab"));
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("manifest_generated_catalog")
        );
        assert_eq!(
            shaped
                .guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.mode.as_str()),
            Some("preferred_archetype_pool")
        );
    }

    #[test]
    fn manifest_guided_selection_chooses_reactive_counterplay_candidate() {
        let profile = OpponentProfile::new("player1_default", datetime!(2026-03-06 00:00 UTC));
        let manifest = sample_state_signal_manifest();
        let mut policy = RuntimePolicy::new(RealismConfig::default(), 59);

        let decision = policy.select_manifest_guided_action(260, &profile, None, Some(&manifest), None);

        assert_eq!(decision.chosen_action_id.as_deref(), Some("frame_trap_jab"));
        assert_eq!(
            decision
                .state_signal_guidance
                .as_ref()
                .map(|guidance| guidance.profile.clone()),
            Some(StateSignalProfile::ReactiveCounterplay)
        );
        assert_eq!(
            decision
                .state_signal_guidance
                .as_ref()
                .and_then(|guidance| guidance.candidate_pool.as_ref())
                .map(|pool| pool.source.as_str()),
            Some("manifest_generated_catalog")
        );
        assert_eq!(
            decision
                .state_signal_guidance
                .as_ref()
                .and_then(|guidance| guidance.selected_action_id.as_deref()),
            Some("frame_trap_jab")
        );
    }
}
