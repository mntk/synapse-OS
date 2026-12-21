//! Deny-by-default capability grants.
//!
//! A grant binds a subject (agent identity) to a set of scopes, e.g.
//! `engineering:read`. Required scopes are exact or covered by a `*` suffix
//! wildcard (`engineering:*` covers `engineering:read`; `*` covers everything
//! — never granted automatically). Nothing is allowed without a matching grant.

use serde::{Deserialize, Serialize};

/// A stored capability grant: one subject, many scopes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Grant {
    pub subject: String,
    pub scopes: Vec<String>,
}

/// Returns true if `required` is covered by any scope in `granted`.
///
/// Rules (deliberately tiny — policy must stay auditable):
/// - `*` matches any required scope
/// - `<prefix>:*` matches `<prefix>:<anything>`
/// - otherwise exact string equality
pub fn scope_allowed(granted: &[String], required: &str) -> bool {
    granted.iter().any(|g| {
        if g == "*" {
            return true;
        }
        if let Some(prefix) = g.strip_suffix('*') {
            return required.starts_with(prefix) && !prefix.is_empty();
        }
        g == required
    })
}

/// Deterministic task lifecycle. No model output can influence transitions;
/// execution (`running`) is only reachable through the human-approval gate
/// (`pending -> approved`), matching ROADMAP step "Authorize".
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Approved,
    Running,
    Completed,
    Failed,
    Cancelled,
    Rejected,
}

impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::Pending => "pending",
            TaskStatus::Approved => "approved",
            TaskStatus::Running => "running",
            TaskStatus::Completed => "completed",
            TaskStatus::Failed => "failed",
            TaskStatus::Cancelled => "cancelled",
            TaskStatus::Rejected => "rejected",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(TaskStatus::Pending),
            "approved" => Some(TaskStatus::Approved),
            "running" => Some(TaskStatus::Running),
            "completed" => Some(TaskStatus::Completed),
            "failed" => Some(TaskStatus::Failed),
            "cancelled" => Some(TaskStatus::Cancelled),
            "rejected" => Some(TaskStatus::Rejected),
            _ => None,
        }
    }

    /// The complete allowed-transition table. Terminal states (`completed`,
    /// `failed`, `cancelled`, `rejected`) have no outgoing edges.
    pub fn can_transition(from: TaskStatus, to: TaskStatus) -> bool {
        use TaskStatus::*;
        matches!(
            (from, to),
            (Pending, Approved)
                | (Pending, Rejected)
                | (Pending, Cancelled)
                | (Approved, Running)
                | (Approved, Rejected)
                | (Running, Completed)
                | (Running, Failed)
                | (Running, Cancelled)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_rules() {
        let g = vec!["engineering:*".to_string()];
        assert!(scope_allowed(&g, "engineering:read"));
        assert!(scope_allowed(&g, "engineering:write"));
        assert!(!scope_allowed(&g, "ops:deploy"));
        assert!(scope_allowed(&["*".to_string()], "anything"));
        assert!(scope_allowed(&["a:b".to_string()], "a:b"));
        assert!(!scope_allowed(&["a:b".to_string()], "a:c"));
        assert!(scope_allowed(&[], "a:b") == false);
    }

    #[test]
    fn approvals_gate_execution() {
        use TaskStatus::{Approved, Cancelled, Completed, Failed, Pending, Running};
        let can = TaskStatus::can_transition;
        // cannot go straight from pending to running, ever
        assert!(!can(Pending, Running));
        // the human checkpoint is mandatory
        assert!(can(Pending, Approved));
        assert!(can(Approved, Running));
        assert!(can(Running, Completed));
        // terminal states are terminal
        assert!(!can(Completed, Running));
        assert!(!can(Failed, Pending));
        assert!(!can(Cancelled, Running));
    }
}
