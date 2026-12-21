//! End-to-end tests of the M1 runtime slice: the whole determinism contract —
//! deny-by-default grants, the approval gate, the state machine, and the
//! audit hash chain — exercised over real HTTP against in-memory SQLite.

use serde_json::{json, Value};
use synapse_os::{build_app, db::connect_and_migrate, AppState};

struct TestServer {
    base: String,
    client: reqwest::Client,
    pool: sqlx::SqlitePool,
}

async fn spawn() -> TestServer {
    let pool = connect_and_migrate("sqlite::memory:").await.unwrap();
    let app = build_app(AppState {
        pool: pool.clone(),
        admin_token: "test-admin".into(),
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    TestServer {
        base: format!("http://{addr}"),
        client: reqwest::Client::new(),
        pool,
    }
}

impl TestServer {
    async fn grant(&self, subject: &str, scopes: &[&str]) -> reqwest::StatusCode {
        self.client
            .post(format!("{}/v1/grants", self.base))
            .header("x-admin-token", "test-admin")
            .json(&json!({ "subject": subject, "scopes": scopes }))
            .send()
            .await
            .unwrap()
            .status()
    }

    async fn create_task(&self, actor: &str, scope: &str) -> reqwest::Response {
        self.client
            .post(format!("{}/v1/tasks", self.base))
            .json(&json!({
                "actor": actor,
                "workspace": "engineering",
                "title": "bounded job",
                "required_scope": scope,
                "payload": { "fixture": "repo-copy" }
            }))
            .send()
            .await
            .unwrap()
    }

    async fn transition(&self, actor: &str, id: &str, to: &str) -> reqwest::StatusCode {
        self.client
            .post(format!("{}/v1/tasks/{id}/transition", self.base))
            .json(&json!({ "actor": actor, "to": to }))
            .send()
            .await
            .unwrap()
            .status()
    }
}

#[tokio::test]
async fn health_responds() {
    let srv = spawn().await;
    let body = srv
        .client
        .get(format!("{}/health", srv.base))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert_eq!(body, "ok");
}

#[tokio::test]
async fn grants_are_deny_by_default_and_admin_gated() {
    let srv = spawn().await;

    // Unauthenticated administrative access is refused.
    let denied = srv
        .client
        .post(format!("{}/v1/grants", srv.base))
        .header("x-admin-token", "wrong")
        .json(&json!({ "subject": "agent:x", "scopes": ["*"] }))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), reqwest::StatusCode::UNAUTHORIZED);

    // No grant -> no task creation.
    let r = srv.create_task("agent:nobody", "engineering:read").await;
    assert_eq!(r.status(), reqwest::StatusCode::FORBIDDEN);

    // Grant a scoped capability; an out-of-scope request remains denied.
    assert_eq!(
        srv.grant("agent:w", &["engineering:*"]).await,
        reqwest::StatusCode::CREATED
    );
    let r = srv.create_task("agent:w", "ops:deploy").await;
    assert_eq!(r.status(), reqwest::StatusCode::FORBIDDEN);

    let r = srv.create_task("agent:w", "engineering:read").await;
    assert_eq!(r.status(), reqwest::StatusCode::CREATED);
}

#[tokio::test]
async fn approval_gate_and_state_machine_are_deterministic() {
    let srv = spawn().await;
    srv.grant("agent:w", &["engineering:*"]).await;
    srv.grant("owner:me", &["approve:engineering"]).await;

    let r = srv.create_task("agent:w", "engineering:read").await;
    let task: Value = r.json().await.unwrap();
    let id = task["id"].as_str().unwrap();
    assert_eq!(task["status"], "pending");

    // Execution is never reachable without the human checkpoint.
    assert_eq!(
        srv.transition("agent:w", id, "running").await,
        reqwest::StatusCode::CONFLICT
    );

    // An agent cannot approve its own work without the approve scope.
    assert_eq!(
        srv.transition("agent:w", id, "approved").await,
        reqwest::StatusCode::FORBIDDEN
    );

    // The owner approves; then the deterministic chain running -> completed.
    assert_eq!(
        srv.transition("owner:me", id, "approved").await,
        reqwest::StatusCode::OK
    );
    assert_eq!(
        srv.transition("agent:w", id, "completed").await,
        reqwest::StatusCode::CONFLICT
    );
    assert_eq!(
        srv.transition("agent:w", id, "running").await,
        reqwest::StatusCode::OK
    );
    assert_eq!(
        srv.transition("agent:w", id, "completed").await,
        reqwest::StatusCode::OK
    );

    // Terminal states are terminal: nothing moves a completed task.
    assert_eq!(
        srv.transition("agent:w", id, "running").await,
        reqwest::StatusCode::CONFLICT
    );
}

#[tokio::test]
async fn audit_chain_is_append_only_and_tamper_detecting() {
    let srv = spawn().await;
    srv.grant("agent:w", &["engineering:*"]).await;
    srv.create_task("agent:w", "engineering:read").await;

    // An honest chain verifies.
    let v: Value = srv
        .client
        .get(format!("{}/v1/audit/verify", srv.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(v["valid"], true);
    assert!(v["entries"].as_u64().unwrap() >= 2);

    // Rewriting history breaks the chain — and verify proves it.
    sqlx::query("UPDATE audit_log SET actor = 'mallory' WHERE seq = 1")
        .execute(&srv.pool)
        .await
        .unwrap();
    let v: Value = srv
        .client
        .get(format!("{}/v1/audit/verify", srv.base))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(v["valid"], false);
    assert_eq!(v["first_broken_link"], 0);
}
