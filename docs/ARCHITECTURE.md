# Architecture

Status: proposed design. For canonical product requirements see [master specification](MASTER-SPECIFICATION.md). For staged implementation, see [roadmap](ROADMAP.md).

[![Overview](../assets/diagrams/system-overview.svg)](../assets/diagrams/system-overview.svg)

## Boundaries and contracts

Synapse separates deterministic control from probabilistic inference. The initial Rust domain library should be transport- and storage-agnostic. A CLI calls it directly in M1; Axum exposes the versioned API after durable state exists. Avoid premature distributed services. Extract boundaries into independently deployed workers only when required by isolation or remote execution.

| Boundary | Responsibility |
| --- | --- |
| Task and project domain | Immutable delegated specs, human tasks, snapshots, state transitions |
| Policy evaluator | Canonical allowed scope, external destinations, limits, approval rules |
| Job store | Transactional state/outbox, lease fencing, dedupe and retry |
| Supervisor | Validate lease and policy, launch isolated attempt, collect evidence, checkpoint and stop |
| Model/tool gateways | Typed capabilities, approved routes, secret custody, reservation and metering |
| Knowledge service | Scope-filtered retrieval, source provenance, scheduled checks, signal review |
| Artifact/approval service | Candidate hash, base version, delivery destination, expiry and authorization |
| Events and clients | Redacted factual records, event cursor and unified UI |

[![Full engineering blueprint](../assets/diagrams/engineering-blueprint.svg)](../assets/diagrams/engineering-blueprint.svg)

## Execution lifecycle and persistence

A personal task is not a runtime job. Delegation freezes a task spec and preflight digest. Job and event writes occur transactionally. A leased worker cannot complete an attempt after fencing or revoke. Each provider call is subject to pre-call authorization and budget checks; ambiguous charges must be reconciled before paid retry. Verification records acceptance evidence, not merely a model confidence score. Review approval binds the artifact hash, base version, destination, operation, expiry and policy revision.

Use SQLite initially. PostgreSQL becomes the authoritative store in a remote installation, not an uncontrolled mirror of local-only context. A paired connector stages an owner-approved manifest, never an entire drive. Scope checks precede storage, retrieval and outbound traffic.

[Agent lifecycle](../assets/diagrams/agent-lifecycle.svg) · [Proposed database model](architecture/database-model.md)

## Knowledge and monitoring

A monitor configuration is a versioned query and source set with cadence, deduplication, scope and caps. The check records evidence or an error. Signals reference that evidence and can become notes or tasks after review. Memory is separable from raw sources and generated inferences. Cross-workspace reads, external prompt context and deletion/retention require policy enforcement.

[Knowledge architecture](../assets/diagrams/knowledge-architecture.svg)

## Deployment

- **Local-only:** SQLite, artifact storage and approved local inference on the owner device.
- **Private cloud:** authenticated private network, PostgreSQL, scoped isolated worker and private storage.
- **Hybrid:** selected staged snapshots and explicitly approved remote inference; sensitive local context stays local.

No provider fallback occurs without a matching grant. Connectors are trusted brokers with revocable scoped tokens; untrusted workers never receive host credentials. No deployment instructions until a real tested runtime exists.

[Deployment diagram](../assets/diagrams/deployment-topology.svg) · [Security requirements](../SECURITY.md)
