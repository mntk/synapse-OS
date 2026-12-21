//! REST control plane for the M1 runtime slice.
//!
//! - `POST /v1/grants`                 create/replace a subject's scopes (admin only)
//! - `GET  /v1/grants`                 list grants (admin only)
//! - `POST /v1/tasks`                  request bounded work (requires an in-grant scope)
//! - `GET  /v1/tasks/{id}`             read one task
//! - `POST /v1/tasks/{id}/transition`  advance the deterministic state machine
//! - `GET  /v1/audit?limit=`           read the provenance log
//! - `GET  /v1/audit/verify`           recompute the hash chain, report integrity
//!
//! Policy shape (see `capabilities.rs`):
//! - creating/executing a task requires its `required_scope` in the actor's grant
//! - approving/rejecting requires `approve:<workspace>` — the human checkpoint
//!   is a *grant*, not a prompt

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{Row, SqlitePool};

use crate::audit;
use crate::capabilities::{scope_allowed, Grant, TaskStatus};

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    /// Control-plane admin token (`x-admin-token`). Compared directly; the
    /// slice targets single-owner localhost use where side channels on
    /// local sockets are out of scope (see SECURITY.md).
    pub admin_token: String,
}

pub fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/v1/grants", post(create_grant).get(list_grants))
        .route("/v1/tasks", post(create_task))
        .route("/v1/tasks/{id}", get(get_task))
        .route("/v1/tasks/{id}/transition", post(transition_task))
        .route("/v1/audit", get(list_audit))
        .route("/v1/audit/verify", get(verify_audit))
        .with_state(state)
}

// ---------- errors ----------

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}

// ---------- request/response types ----------

#[derive(Debug, Deserialize)]
pub struct CreateGrantRequest {
    subject: String,
    scopes: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    actor: String,
    workspace: String,
    title: String,
    required_scope: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Debug, Deserialize)]
pub struct TransitionRequest {
    actor: String,
    to: String,
}

#[derive(Debug, Deserialize)]
pub struct AuditQuery {
    limit: Option<u32>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Task {
    id: String,
    workspace: String,
    title: String,
    required_scope: String,
    payload: String,
    status: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct AuditEntry {
    seq: i64,
    actor: String,
    action: String,
    subject: String,
    detail: String,
    hash: String,
    created_at: String,
}

// ---------- helpers ----------

fn check_admin(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    let ok = headers
        .get("x-admin-token")
        .and_then(|v| v.to_str().ok())
        .map(|t| t == state.admin_token)
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "invalid or missing admin token",
        ))
    }
}

async fn load_grant_scopes(pool: &SqlitePool, subject: &str) -> Result<Vec<String>, sqlx::Error> {
    let row = sqlx::query("SELECT scopes FROM grants WHERE subject = ?")
        .bind(subject)
        .fetch_optional(pool)
        .await?;
    match row {
        Some(r) => {
            let raw: String = r.try_get("scopes")?;
            Ok(serde_json::from_str(&raw).unwrap_or_default())
        }
        None => Ok(Vec::new()),
    }
}

/// Append one entry to the hash-chained audit log.
async fn append_audit(
    pool: &SqlitePool,
    actor: &str,
    action: &str,
    subject: &str,
    detail: &str,
) -> Result<(), sqlx::Error> {
    let prev: Option<String> = sqlx::query("SELECT hash FROM audit_log ORDER BY seq DESC LIMIT 1")
        .fetch_optional(pool)
        .await?
        .map(|r| r.get::<String, _>("hash"));
    let prev = prev.unwrap_or_else(|| audit::GENESIS.to_string());
    let created_at = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let hash = audit::compute_hash(&prev, actor, action, subject, detail, &created_at);
    sqlx::query(
        "INSERT INTO audit_log (actor, action, subject, detail, prev_hash, hash, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(actor)
    .bind(action)
    .bind(subject)
    .bind(detail)
    .bind(&prev)
    .bind(&hash)
    .bind(&created_at)
    .execute(pool)
    .await?;
    Ok(())
}

// ---------- handlers ----------

async fn health() -> &'static str {
    "ok"
}

async fn create_grant(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateGrantRequest>,
) -> Result<(StatusCode, Json<Grant>), ApiError> {
    check_admin(&state, &headers)?;
    if body.subject.trim().is_empty() {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "subject must not be empty",
        ));
    }
    let scopes_json = serde_json::to_string(&body.scopes)
        .map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, e.to_string()))?;
    sqlx::query(
        "INSERT INTO grants (subject, scopes) VALUES (?, ?)
         ON CONFLICT(subject) DO UPDATE SET scopes = excluded.scopes",
    )
    .bind(&body.subject)
    .bind(&scopes_json)
    .execute(&state.pool)
    .await?;
    append_audit(
        &state.pool,
        &format!("admin:{}", "control-plane"),
        "grant.created",
        &body.subject,
        &body.scopes.join(","),
    )
    .await?;
    let grant = Grant {
        subject: body.subject,
        scopes: body.scopes,
    };
    Ok((StatusCode::CREATED, Json(grant)))
}

async fn list_grants(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Grant>>, ApiError> {
    check_admin(&state, &headers)?;
    let rows = sqlx::query("SELECT subject, scopes FROM grants ORDER BY subject")
        .fetch_all(&state.pool)
        .await?;
    let grants = rows
        .into_iter()
        .map(|r| Grant {
            subject: r.get::<String, _>("subject"),
            scopes: serde_json::from_str(&r.get::<String, _>("scopes")).unwrap_or_default(),
        })
        .collect();
    Ok(Json(grants))
}

async fn create_task(
    State(state): State<AppState>,
    Json(body): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    let scopes = load_grant_scopes(&state.pool, &body.actor).await?;
    if !scope_allowed(&scopes, &body.required_scope) {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            format!(
                "grant for '{}' does not cover required scope '{}'",
                body.actor, body.required_scope
            ),
        ));
    }
    let id = uuid::Uuid::new_v4().to_string();
    let payload_json = body.payload.to_string();
    sqlx::query(
        "INSERT INTO tasks (id, workspace, title, required_scope, payload, status)
         VALUES (?, ?, ?, ?, ?, 'pending')",
    )
    .bind(&id)
    .bind(&body.workspace)
    .bind(&body.title)
    .bind(&body.required_scope)
    .bind(&payload_json)
    .execute(&state.pool)
    .await?;
    append_audit(
        &state.pool,
        &body.actor,
        "task.created",
        &id,
        &body.required_scope,
    )
    .await?;
    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
    Ok((StatusCode::CREATED, Json(task)))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Task>, ApiError> {
    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "task not found"))?;
    Ok(Json(task))
}

async fn transition_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<TransitionRequest>,
) -> Result<Json<Task>, ApiError> {
    let to = TaskStatus::parse(&body.to).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            format!("unknown status '{}'", body.to),
        )
    })?;
    let task = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "task not found"))?;
    let from = TaskStatus::parse(&task.status).ok_or_else(|| {
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "corrupt task status in store",
        )
    })?;
    if !TaskStatus::can_transition(from, to) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            format!(
                "transition {} -> {} is not permitted by the state machine",
                from.as_str(),
                to.as_str()
            ),
        ));
    }
    // Human-approval checkpoint: entering (or leaving via rejection) the
    // `approved` state requires an explicit `approve:<workspace>` grant;
    // execution transitions require the task's own scope.
    let needed = if matches!(to, TaskStatus::Approved | TaskStatus::Rejected) {
        format!("approve:{}", task.workspace)
    } else {
        task.required_scope.clone()
    };
    let scopes = load_grant_scopes(&state.pool, &body.actor).await?;
    if !scope_allowed(&scopes, &needed) {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            format!(
                "grant for '{}' does not cover scope '{}'",
                body.actor, needed
            ),
        ));
    }
    sqlx::query(
        "UPDATE tasks SET status = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?",
    )
    .bind(to.as_str())
    .bind(&id)
    .execute(&state.pool)
    .await?;
    append_audit(
        &state.pool,
        &body.actor,
        &format!("task.transition:{}->{}", from.as_str(), to.as_str()),
        &id,
        "",
    )
    .await?;
    let updated = sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
    Ok(Json(updated))
}

async fn list_audit(
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Vec<AuditEntry>>, ApiError> {
    let limit = q.limit.unwrap_or(50).min(500);
    let rows = sqlx::query(
        "SELECT seq, actor, action, subject, detail, hash, created_at
         FROM audit_log ORDER BY seq DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(&state.pool)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| AuditEntry {
                seq: r.get::<i64, _>("seq"),
                actor: r.get::<String, _>("actor"),
                action: r.get::<String, _>("action"),
                subject: r.get::<String, _>("subject"),
                detail: r.get::<String, _>("detail"),
                hash: r.get::<String, _>("hash"),
                created_at: r.get::<String, _>("created_at"),
            })
            .collect(),
    ))
}

async fn verify_audit(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let rows = sqlx::query(
        "SELECT actor, action, subject, detail, created_at, hash FROM audit_log ORDER BY seq ASC",
    )
    .fetch_all(&state.pool)
    .await?;
    let chain: Vec<(String, String, String, String, String, String)> = rows
        .into_iter()
        .map(|r| {
            (
                r.get::<String, _>("actor"),
                r.get::<String, _>("action"),
                r.get::<String, _>("subject"),
                r.get::<String, _>("detail"),
                r.get::<String, _>("created_at"),
                r.get::<String, _>("hash"),
            )
        })
        .collect();
    let entries = chain.len();
    match audit::verify_chain(&chain) {
        Ok(()) => Ok(Json(json!({ "valid": true, "entries": entries }))),
        Err(idx) => Ok(Json(json!({
            "valid": false,
            "entries": entries,
            "first_broken_link": idx
        }))),
    }
}
