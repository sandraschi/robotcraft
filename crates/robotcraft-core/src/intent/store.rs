//! SQLite persistence for IDEAI intent commitments, revisions, and evaluations.
//!
//! Uses the shared `robotcraft.db` (`databasecraft-store`) alongside `audit_log`.

use crate::audit;
use crate::intent::model::{EvaluationReport, IntentCommitment, IntentRevision, IntentStatus};
use databasecraft_store::DatabaseStore;
use serde_json::Value;

const INTENT_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS intent_commitments (
    id TEXT PRIMARY KEY,
    parent_id TEXT,
    robot_id TEXT NOT NULL,
    purpose TEXT NOT NULL,
    status TEXT NOT NULL,
    revision_count INTEGER NOT NULL DEFAULT 0,
    spec_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS intent_commitments_status ON intent_commitments(status);
CREATE INDEX IF NOT EXISTS intent_commitments_robot ON intent_commitments(robot_id);

CREATE TABLE IF NOT EXISTS intent_revisions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    intent_id TEXT NOT NULL,
    ts TEXT NOT NULL,
    surface TEXT NOT NULL,
    from_status TEXT NOT NULL,
    to_status TEXT NOT NULL,
    trigger TEXT NOT NULL,
    rationale TEXT NOT NULL,
    diff_json TEXT
);
CREATE INDEX IF NOT EXISTS intent_revisions_intent ON intent_revisions(intent_id, id);

CREATE TABLE IF NOT EXISTS intent_evaluations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    intent_id TEXT NOT NULL,
    ts TEXT NOT NULL,
    grounding_snapshot_json TEXT NOT NULL,
    violated_assumptions_json TEXT NOT NULL,
    violated_invariants_json TEXT NOT NULL,
    recommended_action TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS intent_evaluations_intent ON intent_evaluations(intent_id, id);
";

pub fn ensure_schema(store: &DatabaseStore) -> Result<(), String> {
    store
        .execute(INTENT_SCHEMA)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

fn lit(text: &str) -> String {
    format!("'{}'", text.replace('\0', "").replace('\'', "''"))
}

fn opt_lit(text: Option<&str>) -> String {
    match text {
        Some(val) => lit(val),
        None => "NULL".to_string(),
    }
}

pub fn save_commitment(store: &DatabaseStore, commitment: &IntentCommitment) -> Result<(), String> {
    ensure_schema(store)?;
    let spec_json = serde_json::to_string(commitment).map_err(|err| err.to_string())?;
    let sql = format!(
        "INSERT OR REPLACE INTO intent_commitments \
         (id, parent_id, robot_id, purpose, status, revision_count, spec_json, created_at, updated_at) \
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {});",
        lit(&commitment.id),
        opt_lit(commitment.parent_id.as_deref()),
        lit(&commitment.robot_id),
        lit(&commitment.purpose),
        lit(commitment.status.as_str()),
        commitment.revision_count,
        lit(&spec_json),
        lit(&commitment.created_at),
        lit(&commitment.updated_at),
    );
    store
        .execute(&sql)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

pub fn get_commitment(
    store: &DatabaseStore,
    intent_id: &str,
) -> Result<Option<IntentCommitment>, String> {
    ensure_schema(store)?;
    let sql = format!(
        "SELECT spec_json FROM intent_commitments WHERE id = {} LIMIT 1;",
        lit(intent_id)
    );
    let result = store.query(&sql).map_err(|err| err.to_string())?;
    let Some(first_row) = result.rows.first() else {
        return Ok(None);
    };
    let Some(spec_str) = first_row.first().and_then(Value::as_str) else {
        return Err("corrupt intent spec_json column".to_string());
    };
    let commitment: IntentCommitment =
        serde_json::from_str(spec_str).map_err(|err| err.to_string())?;
    Ok(Some(commitment))
}

pub fn list_commitments(
    store: &DatabaseStore,
    status_filter: Option<&str>,
    robot_filter: Option<&str>,
) -> Result<Vec<IntentCommitment>, String> {
    ensure_schema(store)?;
    let mut clauses = Vec::new();
    if let Some(status) = status_filter {
        if !status.trim().is_empty() {
            clauses.push(format!("status = {}", lit(status.trim())));
        }
    }
    if let Some(robot) = robot_filter {
        if !robot.trim().is_empty() {
            clauses.push(format!("robot_id = {}", lit(robot.trim())));
        }
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", clauses.join(" AND "))
    };
    let sql = format!(
        "SELECT spec_json FROM intent_commitments{where_sql} ORDER BY updated_at DESC, id DESC LIMIT 200;"
    );
    let result = store.query(&sql).map_err(|err| err.to_string())?;
    let mut out = Vec::with_capacity(result.rows.len());
    for row in &result.rows {
        if let Some(spec_str) = row.first().and_then(Value::as_str) {
            if let Ok(item) = serde_json::from_str::<IntentCommitment>(spec_str) {
                out.push(item);
            }
        }
    }
    Ok(out)
}

pub fn record_revision(
    store: &DatabaseStore,
    intent_id: &str,
    from_status: IntentStatus,
    to_status: IntentStatus,
    trigger: &str,
    rationale: &str,
    diff: Option<&Value>,
) -> Result<(), String> {
    ensure_schema(store)?;
    let diff_str = diff.and_then(|v| serde_json::to_string(v).ok());
    let sql = format!(
        "INSERT INTO intent_revisions \
         (intent_id, ts, surface, from_status, to_status, trigger, rationale, diff_json) \
         VALUES ({}, {}, {}, {}, {}, {}, {}, {});",
        lit(intent_id),
        lit(&chrono::Utc::now().to_rfc3339()),
        lit(audit::surface()),
        lit(from_status.as_str()),
        lit(to_status.as_str()),
        lit(trigger),
        lit(rationale),
        opt_lit(diff_str.as_deref()),
    );
    store
        .execute(&sql)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

pub fn list_revisions(
    store: &DatabaseStore,
    intent_id: &str,
    limit: usize,
) -> Result<Vec<IntentRevision>, String> {
    ensure_schema(store)?;
    let limit = limit.clamp(1, 200);
    let sql = format!(
        "SELECT id, intent_id, ts, surface, from_status, to_status, trigger, rationale \
         FROM intent_revisions WHERE intent_id = {} ORDER BY id DESC LIMIT {limit};",
        lit(intent_id)
    );
    let result = store.query(&sql).map_err(|err| err.to_string())?;
    let mut out = Vec::with_capacity(result.rows.len());
    for row in &result.rows {
        let id = row.first().and_then(Value::as_i64).unwrap_or(0);
        let intent_id = row
            .get(1)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let ts = row
            .get(2)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let surface = row
            .get(3)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let from_status = row
            .get(4)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let to_status = row
            .get(5)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let trigger = row
            .get(6)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let rationale = row
            .get(7)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        out.push(IntentRevision {
            id,
            intent_id,
            ts,
            surface,
            from_status,
            to_status,
            trigger,
            rationale,
        });
    }
    Ok(out)
}

pub fn record_evaluation(store: &DatabaseStore, report: &EvaluationReport) -> Result<(), String> {
    ensure_schema(store)?;
    let snap = serde_json::to_string(&report.grounding_snapshot).unwrap_or_default();
    let assumptions = serde_json::to_string(&report.violated_assumptions).unwrap_or_default();
    let invariants = serde_json::to_string(&report.violated_invariants).unwrap_or_default();
    let sql = format!(
        "INSERT INTO intent_evaluations \
         (intent_id, ts, grounding_snapshot_json, violated_assumptions_json, violated_invariants_json, recommended_action) \
         VALUES ({}, {}, {}, {}, {}, {});",
        lit(&report.intent_id),
        lit(&chrono::Utc::now().to_rfc3339()),
        lit(&snap),
        lit(&assumptions),
        lit(&invariants),
        lit(&report.recommended_action),
    );
    store
        .execute(&sql)
        .map(|_| ())
        .map_err(|err| err.to_string())
}

/// E-stop supremacy: suspend every non-terminal active commitment atomically.
/// Returns the IDs of all commitments that were suspended.
pub fn suspend_all_active(store: &DatabaseStore, reason: &str) -> Result<Vec<String>, String> {
    ensure_schema(store)?;
    let all = list_commitments(store, None, None)?;
    let mut suspended = Vec::new();
    let now = chrono::Utc::now().to_rfc3339();
    for mut item in all {
        if item.status.is_active() {
            let prev = item.status;
            item.status = IntentStatus::Suspended;
            item.updated_at = now.clone();
            save_commitment(store, &item)?;
            record_revision(
                store,
                &item.id,
                prev,
                IntentStatus::Suspended,
                "estop",
                reason,
                None,
            )?;
            suspended.push(item.id);
        }
    }
    Ok(suspended)
}
