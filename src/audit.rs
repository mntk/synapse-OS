//! Hash-chained append-only audit log.
//!
//! Every control-plane event is appended with `prev_hash` bound to the hash of
//! the preceding entry (the genesis entry uses `"genesis"`). Recomputing the
//! chain detects any retroactive modification or deletion of history — the
//! "audit provenance" promise is mathematical, not aspirational.

use sha2::{Digest, Sha256};

pub const GENESIS: &str = "genesis";

pub fn compute_hash(
    prev_hash: &str,
    actor: &str,
    action: &str,
    subject: &str,
    detail: &str,
    created_at: &str,
) -> String {
    let mut h = Sha256::new();
    for part in [prev_hash, actor, action, subject, detail, created_at] {
        h.update(part.as_bytes());
        h.update([0x00]); // frame separator: prevents field-boundary ambiguity
    }
    hex::encode(h.finalize())
}

/// Verify an ordered chain of log rows. Returns Err at the first broken link.
pub fn verify_chain(
    rows: &[(String, String, String, String, String, String)],
) -> Result<(), usize> {
    let mut prev = GENESIS.to_string();
    for (idx, (actor, action, subject, detail, created_at, hash)) in rows.iter().enumerate() {
        let expected = compute_hash(&prev, actor, action, subject, detail, created_at);
        if expected != *hash {
            return Err(idx);
        }
        prev = hex::encode(hex::decode(hash).map_err(|_| idx)?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_verify_and_tamper_detect() {
        let h1 = compute_hash(GENESIS, "owner", "grant.created", "agent:a", "", "t1");
        let h2 = compute_hash(&h1, "agent:a", "task.created", "task:1", "scope:x", "t2");
        let rows = vec![
            (
                "owner".into(),
                "grant.created".into(),
                "agent:a".into(),
                "".into(),
                "t1".into(),
                h1.clone(),
            ),
            (
                "agent:a".into(),
                "task.created".into(),
                "task:1".into(),
                "scope:x".into(),
                "t2".into(),
                h2,
            ),
        ];
        assert!(verify_chain(&rows).is_ok());

        // tamper with an actor: the chain must break
        let mut bad = rows.clone();
        bad[0].0 = "mallory".into();
        assert_eq!(verify_chain(&bad), Err(0));
    }
}
