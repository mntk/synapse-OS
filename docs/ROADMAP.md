# Roadmap and acceptance gates

The target architecture is broad; implementation is deliberately narrow per milestone. Status is a design baseline, not a feature-completion claim. Gates depend on tested evidence.

| Gate | Scope | Acceptance criteria |
| --- | --- | --- |
| M0 — design | README, visual blueprint, master spec, governance, ADR | Consistent scope, status and trust model; maintainer review |
| M1 — core + CLI | Rust domain/state, mock adapter, isolated fixture, candidate artifact | Reject illegal transitions and denied scopes; enforce bounded attempts; zero paid calls; preserve original fixture; require exact approval |
| M2 — durable state | SQLite/SQLx, leases/fencing, outbox, authenticated Axum and SSE | Restart recovery, race-safe uniqueness, stale worker denial, event replay, object-level access tests |
| M3 — interface | API-backed projects, human tasks, run inspector, review queue | Capture, delegate, inspect, accept/reject; accurate empty/error/loading and mobile states |
| M4 — knowledge | Sources, evidence, lexical retrieval, fixture monitors and signals | Provenance, scope filtering, dedupe, pause, signal-to-task and deletion tests |
| M5 — execution | Isolated worker, tool/model gateway, local inference and quotas | Denied egress/root escapes, cancellation, cost reservation and ambiguous-charge handling; no paid route without consent |
| M6 — remote | Private VPS deployment, PostgreSQL, paired connector | Task continues after desktop disconnect; staged-only access; restore and revoke tests |
| M7 — domain bridges | Desktop/IDE and academic or audio vertical | Synthetic fixture and explicit capabilities; reviewable artifacts |
| M8 — automation | Durable schedules, workflow editor and notifications | Pause/revoke, quotas, dedupe and no uncontrolled recurrence |
| M9 — distribution | License, package signing, supported platforms, deployment review | Independent security review and actual isolation; no public hosting until readiness |

## M1 implementation brief

1. Establish a real Cargo workspace with core and CLI, suitable dependency pins and reproducible commands.
2. Model immutable task spec, scope digest, state transitions, limits, events, artifact reference, approval and integer-micros budget.
3. Install no production provider. Use deterministic mock and an actively verified baseline/candidate fixture.
4. Exercise legal and illegal transitions, denied scopes, cancel, cap exhaustion and changed artifact hash rejection.
5. Document exact verified setup/tests and unresolved limitations. Stop at the M1 gate.

See [AGENTS.md](../AGENTS.md) for the Codex working contract and [master specification](MASTER-SPECIFICATION.md) for the full acceptance matrix.
