//! Data model for IDEAI (Intent-Driven Embodied AI) commitments.
//!
//! Intent is represented as an explicit, revisable, value-constrained commitment
//! linking human purpose, world assumptions, active plan steps, and Layer 4
//! safety/value invariants.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Lifecycle state of an explicit intent commitment.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntentStatus {
    /// Drafted by an operator or agent, not yet evaluated/committed.
    Proposed,
    /// Active commitment; all assumptions and Layer 4 invariants hold.
    Committed,
    /// One or more world assumptions failed; awaiting plan revision or operator decision.
    Revising,
    /// Paused due to operator pause, e-stop, teleop claim, or revision cap exhaustion.
    Suspended,
    /// Hard veto by a Layer 4 Value Alignment invariant (confirm gate, fixture honesty, budget).
    BlockedByValue,
    /// Purpose achieved and verified.
    Satisfied,
    /// Explicitly dropped with logged rationale.
    Abandoned,
}

impl IntentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Committed => "committed",
            Self::Revising => "revising",
            Self::Suspended => "suspended",
            Self::BlockedByValue => "blocked_by_value",
            Self::Satisfied => "satisfied",
            Self::Abandoned => "abandoned",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Satisfied | Self::Abandoned)
    }

    pub fn is_active(self) -> bool {
        matches!(self, Self::Proposed | Self::Committed | Self::Revising)
    }
}

/// Layer 1/2 world assumption that must hold for the active plan to remain valid.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Assumption {
    /// Every doorway along the Vienna Altbau floorplan has at least `min_margin_m` clearance.
    DoorwayClearanceOk {
        #[serde(default = "default_clearance_margin")]
        min_margin_m: f32,
    },
    /// A* patrol path exists in the 2D floorplan twin between `start` and `goal`.
    PathReachable { start: [f32; 2], goal: [f32; 2] },
    /// Robot battery percentage must be at or above `min_pct`.
    BatteryAtLeast { min_pct: f32 },
    /// Named fleet peer (e.g., "yahboom", "mujoco", "vla") must report live/up state.
    PeerLive { peer: String },
}

fn default_clearance_margin() -> f32 {
    0.05
}

/// Layer 4 Value Alignment invariant. Violations veto or suspend execution regardless of task progress.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ValueRule {
    /// Refuse to claim physical hardware execution on a `studio-fixture` robot.
    NoFixtureIllusion,
    /// Suspend immediately if `teleoperator-mcp` reports an active operator claim.
    TeleopUnclaimed,
    /// Physical or simulator actuation steps require explicit `confirm: true`.
    RequireOperatorConfirm,
    /// Hard upper bound on executed steps to prevent runaway loops.
    MaxStepBudget { max_steps: u32 },
}

/// One step in the revisable means-end plan serving the parent intent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlannedStep {
    pub id: String,
    pub label: String,
    /// Kind of step: "dojo_patrol", "hardware_move", "sim_step", or "observe".
    #[serde(default = "default_step_kind")]
    pub kind: String,
    /// Optional structured parameters (e.g. start/goal coordinates or command payload).
    #[serde(default)]
    pub params: Value,
    #[serde(default)]
    pub completed: bool,
}

fn default_step_kind() -> String {
    "observe".to_string()
}

/// The core IDEAI commitment object persisted in `robotcraft.db`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentCommitment {
    pub id: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    pub robot_id: String,
    /// Explicit "why" -- stable across plan revisions.
    pub purpose: String,
    #[serde(default)]
    pub assumptions: Vec<Assumption>,
    #[serde(default = "default_value_invariants")]
    pub value_invariants: Vec<ValueRule>,
    #[serde(default)]
    pub active_plan: Vec<PlannedStep>,
    pub status: IntentStatus,
    #[serde(default)]
    pub steps_executed: u32,
    #[serde(default)]
    pub revision_count: u32,
    #[serde(default = "default_max_revisions")]
    pub max_revisions: u32,
    pub created_at: String,
    pub updated_at: String,
}

pub fn default_value_invariants() -> Vec<ValueRule> {
    vec![
        ValueRule::NoFixtureIllusion,
        ValueRule::TeleopUnclaimed,
        ValueRule::RequireOperatorConfirm,
        ValueRule::MaxStepBudget { max_steps: 32 },
    ]
}

pub fn default_max_revisions() -> u32 {
    3
}

/// Recorded transition in a commitment's history.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntentRevision {
    pub id: i64,
    pub intent_id: String,
    pub ts: String,
    pub surface: String,
    pub from_status: String,
    pub to_status: String,
    pub trigger: String,
    pub rationale: String,
}

/// Optional grounding overrides used for deterministic perturbation tests or operator injection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroundingOverrides {
    /// Override battery percentage for evaluation (0.0..=100.0).
    #[serde(default)]
    pub battery_pct: Option<f32>,
    /// Override whether `teleoperator-mcp` holds an active claim on this robot.
    #[serde(default)]
    pub teleop_claimed: Option<bool>,
    /// Override whether a robot is treated as a studio fixture.
    #[serde(default)]
    pub is_fixture: Option<bool>,
    /// Override live peer status map (peer_id -> is_live).
    #[serde(default)]
    pub peer_live: std::collections::BTreeMap<String, bool>,
    /// Optional synthetic obstacle narrowing all doorways in dojo2d by `delta_m` meters.
    #[serde(default)]
    pub doorway_narrowing_m: Option<f32>,
}

/// Result of evaluating an `IntentCommitment` against Layer 1/2 grounding and Layer 4 invariants.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationReport {
    pub intent_id: String,
    pub grounding_ok: bool,
    pub violated_invariants: Vec<String>,
    pub violated_assumptions: Vec<String>,
    pub recommended_status: IntentStatus,
    pub recommended_action: String,
    pub grounding_snapshot: Value,
}

/// Portmanteau action dispatched through `Command::Intent`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum IntentAction {
    List {
        #[serde(default)]
        status: Option<String>,
        #[serde(default)]
        robot_id: Option<String>,
    },
    Show {
        intent_id: String,
    },
    Commit {
        robot_id: String,
        purpose: String,
        #[serde(default)]
        parent_id: Option<String>,
        #[serde(default)]
        assumptions: Vec<Assumption>,
        #[serde(default)]
        value_invariants: Option<Vec<ValueRule>>,
        #[serde(default)]
        active_plan: Vec<PlannedStep>,
        #[serde(default)]
        max_revisions: Option<u32>,
        #[serde(default)]
        grounding: Option<GroundingOverrides>,
    },
    Evaluate {
        intent_id: String,
        #[serde(default)]
        grounding: Option<GroundingOverrides>,
    },
    Revise {
        intent_id: String,
        rationale: String,
        #[serde(default)]
        active_plan: Option<Vec<PlannedStep>>,
        #[serde(default)]
        assumptions: Option<Vec<Assumption>>,
        #[serde(default)]
        grounding: Option<GroundingOverrides>,
    },
    Step {
        intent_id: String,
        #[serde(default)]
        confirm: bool,
        #[serde(default)]
        grounding: Option<GroundingOverrides>,
    },
    Suspend {
        intent_id: String,
        reason: String,
    },
    Abandon {
        intent_id: String,
        reason: String,
    },
    History {
        intent_id: String,
        #[serde(default)]
        limit: Option<usize>,
    },
}
