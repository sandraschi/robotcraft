# IDEAI: Intent-Driven Embodied AI in RobotCraft

**Module:** `crates/robotcraft-core/src/intent/` | **MCP Tool:** `robot_intent` | **Studio Workspace:** `IDEAI Commitments`

This guide explains the theory behind **IDEAI (Intent-Driven Embodied Artificial Intelligence)**, why it replaces brittle prompt-following and opaque reward maximization in open-world robotics, how RobotCraft implements it as a deterministic Rust commitment kernel over `robotcraft.db`, and where to read the foundational literature.

---

## 1. Why Intent-Driven Embodied AI?

Most modern robotics stacks organize an agent's behavior around one of two principles:

1. **Scalar Reward Maximization (RL / Imitation / End-to-End VLA):** Behavior is baked into policy weights that optimize a return or mimic demonstrations. The policy cannot state *why* it is executing an action chunk, cannot inspect whether its physical assumptions still hold, and cannot revise its high-level commitment when a precondition breaks.
2. **One-Shot Prompt Planning (LLM / VLM Script Generation):** A natural-language prompt (for example, *"patrol the apartment and check the balcony door"*) is compiled once into waypoints or tool calls. If a doorway is blocked, a battery drops below safe return margin, a human operator claims tele-op, or a robot bridge disconnects, a rigid script either loops blindly, improvises unsafely, or crashes without a structured rationale.

**IDEAI**, formulated as a system-level paradigm by Nanning Zheng et al. (*National Science Review*, 2026), shifts the organizing principle from *completing a static task or maximizing a reward* to **maintaining an explicit, revisable, value-constrained commitment to why the agent is acting**.

In practical reasoning philosophy, this is the modern neural-symbolic descendant of Michael Bratman's **Belief-Desire-Intention (BDI)** framework (1987) and Rao & Georgeff's BDI agent architectures (1995):
- A **desire** is merely something you might want.
- A **plan** is a disposable means-end sequence of steps.
- An **intent commitment** is a stable, inspectable binding to *why* you are acting, paired with the *world assumptions* that justify your current plan and the *value invariants* that can veto or suspend execution at any moment.

When the world changes, an IDEAI agent **revises the plan while preserving the parent purpose** (or explicitly suspends/abandons the commitment with a logged rationale).

---

## 2. The Four-Layer IDEAI Architecture & How RobotCraft Maps It

Zheng et al. organize IDEAI into four interacting layers. RobotCraft implements Layers 3 and 4 natively in Rust while cleanly interfacing with Layers 1 and 2 across the MCP fleet:

```text
+-----------------------------------------------------------------------+
|  Layer 4: VALUE ALIGNMENT  [robotcraft-core::intent::evaluator]       |
|  Hard supremacy: NoFixtureIllusion, TeleopUnclaimed,                  |
|  RequireOperatorConfirm, MaxStepBudget, E-Stop atomic suspension      |
+-----------------------------------^-----------------------------------+
                                    | constrains & vetoes
+-----------------------------------v-----------------------------------+
|  Layer 3: INTENT MODELING  [robotcraft-core::intent::{model,store}]   |
|  Explicit IntentCommitment state machine in robotcraft.db,            |
|  revision timeline, anti-thrashing cap (max_revisions)                |
+-----------------------------------^-----------------------------------+
                                    | queries & revises
+-----------------------------------v-----------------------------------+
|  Layer 2: CONCEPT & WORLD MODEL  [dojo2d + vla-mcp + MCP LLM agents]  |
|  2D Vienna Altbau floorplan/A*, URDF kinematics, vla_world_model,     |
|  external LLM/VLM semantic replanning via `robot_intent` MCP tool     |
+-----------------------------------^-----------------------------------+
                                    | grounds from
+-----------------------------------v-----------------------------------+
|  Layer 1: SEMANTIC GROUNDING  [robotcraft-hal + dojo2d]               |
|  Live peer telemetry (yahboom, loona, open-drone), fixture honesty,   |
|  doorway clearances, LIDAR rays, teleoperator-mcp claim state         |
+-----------------------------------------------------------------------+
```

### Architectural Boundary (What Stays Out of RobotCraft)
RobotCraft is a **cockpit and commitment bus**, not a 100 Hz motor controller or an in-process neural inference server:
- VLA/VLM weights stay in `vla-mcp` or external LLM clients speaking MCP.
- Low-level balance, PID, and hardware transport stay in `yahboom-mcp`, `ros-mcp`, `mujoco-mcp`, `loona-mcp`, and `open-drone-mcp`.
- Physical actuation without `confirm: true` remains a hard non-goal.

---

## 3. Commitment Lifecycle State Machine

Every `IntentCommitment` stored in `robotcraft.db` (`intent_commitments`, `intent_revisions`, `intent_evaluations`) transitions through seven explicit states:

| State | Meaning | How It Is Entered |
|---|---|---|
| `proposed` | Drafted before initial evaluation | Transient creation state during `commit` |
| `committed` | Active commitment; all assumptions and Layer 4 invariants hold | `commit`, `evaluate`, or `revise` when grounding passes |
| `revising` | One or more Layer 1/2 world assumptions failed; purpose is still alive, plan needs revision | `evaluate` or `step` detects failed `DoorwayClearanceOk`, `PathReachable`, `BatteryAtLeast`, or `PeerLive` |
| `suspended` | Paused by higher authority or safety cap | Operator `suspend`, global `EmergencyStop`, `TeleopUnclaimed` violation, or `revision_count >= max_revisions` |
| `blocked_by_value` | Hard veto by a Layer 4 Value Alignment invariant | `NoFixtureIllusion` (trying to run `hardware_move` on a `studio-fixture` robot) or `MaxStepBudget` exceeded |
| `satisfied` | All planned steps completed and verified | Final `step` completes |
| `abandoned` | Explicitly dropped with recorded rationale | Operator or agent calls `abandon` |

### Built-In Safety & Value Invariants (Layer 4)
Checked **before** every commitment activation and **before** every step execution:
1. **`NoFixtureIllusion`:** Refuses `hardware_move` steps on any `studio-fixture` robot (`saschibot`, `nori_a3`, `noetix_bumi`, `unitree_go2`, `craftarm_6dof`).
2. **`TeleopUnclaimed`:** Suspends immediately when `teleoperator-mcp` reports an active operator claim.
3. **`RequireOperatorConfirm`:** Holds any `hardware_move` or `sim_step` with `confirm_required: true` unless `confirm: true` is explicitly passed.
4. **`MaxStepBudget`:** Caps total executed steps (default 32) to prevent runaway loops.
5. **Anti-Thrashing Guard (`max_revisions`):** Caps plan revisions (default 3); exceeding the cap refuses further revisions and forces `suspended` for human escalation.
6. **E-Stop Supremacy:** `Command::EmergencyStop` (`robot_estop` / `robotcraft-cli estop` / red Studio button) atomically suspends every active commitment in `robotcraft.db`, logs an `"estop"` revision for each, and returns their IDs in `suspended_intents`.

---

## 4. Hands-On Walkthrough (CLI, MCP, and Studio)

### A. Commit and Run a 2D Dojo Patrol (CLI)

```powershell
# 1. Commit an explicit purpose with Vienna Altbau doorway/path assumptions
robotcraft-cli intent commit `
  --robot saschibot `
  --purpose "Patrol Altbau hallway to balcony" `
  --assumptions-json '[{"kind":"doorway_clearance_ok","min_margin_m":0.05},{"kind":"path_reachable","start":[1.5,3.7],"goal":[8.0,3.2]}]' `
  --plan-json '[{"id":"s1","label":"Run 2D A* patrol","kind":"dojo_patrol","params":{"start_x":1.5,"start_y":3.7,"goal_x":8.0,"goal_y":3.2}}]'

# 2. List active commitments
robotcraft-cli intent list --status committed

# 3. Execute the next planned step (dojo_patrol runs deterministically in dojo2d)
robotcraft-cli intent step <intent_id>

# 4. Inspect full causal revision history
robotcraft-cli intent history <intent_id>
```

### B. Perturbation & Revision Over MCP (`robot_intent`)

An external LLM/VLM agent connected via `robotcraft-cli --mcp` drives Layer 2/3 semantic replanning through the single portmanteau tool `robot_intent`:

```json
{
  "name": "robot_intent",
  "arguments": {
    "action": "revise",
    "intent_id": "int-20261215225000-0001",
    "rationale": "Hallway doorway narrowed by obstacle; rerouting patrol via studio corridor",
    "active_plan": [
      {
        "id": "s1-alt",
        "label": "Reroute around obstacle",
        "kind": "dojo_patrol",
        "params": { "start_x": 1.5, "start_y": 3.7, "goal_x": 6.5, "goal_y": 2.0 }
      }
    ]
  }
}
```

### C. Desktop Studio (`IDEAI Commitments` Workspace)

Open **View -> IDEAI Commitments** (or click **IDEAI Intents** in the top workspace bar) to:
- Draft and commit a new purpose with automatic 2D Dojo grounding assumptions.
- View color + text status badges (`COMMITTED`, `REVISING`, `SUSPENDED`, `BLOCKED (VALUE)`, `SATISFIED`).
- Trigger **Evaluate**, **Execute Next Step** (with explicit **Confirm** checkbox), **Revise** (with mandatory rationale), **Suspend**, and **Abandon**.
- Audit the live **Revision Timeline** showing timestamp, state transition, trigger, surface (`studio`/`cli`/`mcp`), and rationale.

---

## 5. Bibliography & Further Reading

### Primary IDEAI Paper
1. **Zheng, N., et al. (2026).** *Intent-driven embodied artificial intelligence.* National Science Review, Vol. 13, Issue 21, `nwag476`. DOI: `10.1093/nsr/nwag476`.
   - Introduces the four-layer IDEAI framework (semantic grounding, concept generation and learning, intent modeling, value alignment) and defines intent as an explicit, revisable, value-constrained commitment.

### Philosophical & Classical BDI Foundations
2. **Bratman, M. E. (1987).** *Intention, Plans, and Practical Reason.* Harvard University Press (reprinted CSLI Publications, 1999).
   - Foundational philosophical theory of intentions as stable yet revisable commitments that constrain and coordinate practical reasoning.
3. **Cohen, P. R., & Levesque, H. J. (1990).** *Intention is choice with commitment.* Artificial Intelligence, 42(2-3), 213-261. DOI: `10.1016/0004-3702(90)90055-5`.
   - Formal modal logic of persistent goals and commitment revision conditions (drop when achieved, impossible, or motivation no longer holds).
4. **Rao, A. S., & Georgeff, M. P. (1995).** *BDI Agents: From Theory to Practice.* Proceedings of the First International Conference on Multi-Agent Systems (ICMAS-95), pp. 312-319.
   - Canonical software architecture translating Bratman's BDI model into executable agent control loops.

### Modern Intent-Driven Embodied AI Benchmarks & Models (FOSS)
5. **EmbodiedIntentBench (2025/2026).** *Benchmarking Intent-Driven Runtime Adaptation for Mobile Robotic Missions.* Open-source artifact: `https://github.com/rajatbh21/EmbodiedIntentBench-artifact`.
   - Models robotic mission goals as structured intent contracts (constraints, temporal evidence, urgency, resource budgets) for runtime adaptation.
6. **IntentVLA (EMNLP).** *Short-Horizon Intent Modeling for Aliased Robot Manipulation.* Open-source implementation: `https://github.com/ZGC-EmbodyAI/IntentVLA`.
   - History-conditioned VLA architecture maintaining explicit short-horizon intent representations to resolve observation aliasing and replanning conflicts (`AliasBench`).
7. **REAL (ECCV).** *Exploratory, Communicative, and Deployable Vision-Driven Embodied Agents.* Open-source framework: `https://github.com/Sage-PhysicalAI/REAL`.
   - Open-world mobile manipulation and interactive intent alignment.

### BDI & Symbolic Planning in Robotics (FOSS)
8. **ROS2-BDI.** *A BDI Multi-Agent Framework for ROS 2.* `https://github.com/devis12/ROS2-BDI`.
   - Integrates BDI commitment semantics with ROS 2 and PlanSys2 PDDL planning.
9. **ROS2-BDI-ONLINE (RTI-BDI).** *Continual Temporal Planning and Projected-State Commitment Tracking for ROS 2.* `https://github.com/RTI-BDI/ROS2-BDI-ONLINE`.
10. **PlanSys2.** *ROS 2 Planning System.* `https://github.com/PlanSys2/ros2_planning_system`.
    - Modular PDDL planning and execution framework for ROS 2 robots.
