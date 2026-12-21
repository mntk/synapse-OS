<p align="center">
  <img src="assets/branding/hero-banner.svg" alt="Synapse OS — Personal intelligence infrastructure. Your intelligence. Your infrastructure. Your data. Your decisions." width="100%">
</p>

<h1 align="center">Synapse OS</h1>
<p align="center"><strong>A personal intelligence control plane for work, knowledge and AI agents.</strong></p>
<p align="center">
  <a href="#vision">Vision</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#workspaces">Workspaces</a> ·
  <a href="#privacy-and-cost">Privacy</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#documentation">Documentation</a>
</p>

> **Project status — architecture + M1 runtime slice.** This repository publishes the product design, engineering blueprint, implementation plan, and an executable Rust slice of the control plane: deny-by-default capability grants, a deterministic bounded task state machine (human-approval gated), SQLx/SQLite-durable state, and a hash-chained audit log. Run it with `cargo test` / `cargo run` — see [M1 runtime slice](#m1-runtime-slice). Real model integrations and deployment are not implemented yet; there is no released application.

## M1 runtime slice

The first executable contract of the blueprint — deterministic task state and policy evaluated in Rust, outside any model:

```bash
cargo test                    # unit + HTTP integration tests against SQLite
SYNAPSE_ADMIN_TOKEN=dev cargo run   # serves on 127.0.0.1:8080
```

| Endpoint | Rule enforced |
| --- | --- |
| `POST /v1/grants` · `GET /v1/grants` | admin-token gated; scopes are JSON, deny-by-default |
| `POST /v1/tasks` | refused unless the actor's grant covers `required_scope` |
| `POST /v1/tasks/{id}/transition` | finite state machine in `src/capabilities.rs`; `pending → approved` requires `approve:<workspace>` — no model can approve its own work |
| `GET /v1/audit` · `GET /v1/audit/verify` | append-only, SHA-256 hash-chained log; verification recomputes the chain and reports the first broken link |

## Vision

AI work should not disappear when a chat closes, a laptop sleeps, or a model changes. Synapse OS is designed to give a single owner a persistent place to organize projects, manage human tasks, delegate bounded agent work, retain knowledge, monitor sources and review outcomes.

It is not a new operating-system kernel, an unlimited autonomous agent, or just a coding assistant. It is an intended **local-first, self-hostable, model-agnostic control plane** with one consistent policy and state model across different domains and clients.

- **Continuity:** approved remote jobs can continue independent of the desktop once the remote worker exists.
- **Control:** the owner chooses context, models, capabilities, budgets and final actions.
- **Knowledge:** source-backed notes, memory and monitoring signals connect directly to projects and tasks.
- **Transparency:** observable attempts, tools, evidence, costs and approvals — not hidden model reasoning.
- **Interoperability:** local or approved cloud models; desktop, web/mobile, terminal and IDE integrations.

## Architecture

<a href="assets/diagrams/system-overview.svg"><img src="assets/diagrams/system-overview.svg" alt="Synapse control plane overview connecting clients, bounded agents, knowledge, model gateways and domain workspaces" width="100%"></a>

The intended implementation is Rust-first, with deterministic task state and policy outside the model. Start with a modular local application, then add durable jobs, isolated execution and optional remote infrastructure.

| Layer | Planned technology / responsibility |
| --- | --- |
| Clients | Tauri + React desktop; responsive web/PWA; Clap CLI; Ratatui TUI; paired IDE/folder connector |
| Control plane | Rust, Tokio, Axum/Tower, typed REST and SSE events |
| State | SQLite + SQLx initially; PostgreSQL for remote authoritative state later |
| Execution | Bounded supervisor, durable database-backed jobs, scoped staged artifacts and isolated workers |
| Intelligence | Typed model/tool gateways, mock and local routes first; explicit provider adapters and MCP integrations later |
| Knowledge | Source registry, provenance, scope-aware lexical search, monitoring and reviewed memory; semantic retrieval later |
| Trust | Deny-by-default grants, budget reservation, redacted audit events and hash-bound human approval |

### Languages

| Scope | Languages | Role |
| --- | --- | --- |
| **Planned runtime (M1+)** | **Rust**, **SQL** (SQLite / PostgreSQL) | Control plane, bounded supervisor, CLI/TUI, durable state and migrations |
| **Planned clients (M3+)** | **TypeScript** (React + Tauri) | Desktop application, web/PWA UI and typed API client |
| **Current repository (M0–M1)** | **Rust**, **Markdown**, **SVG**, **Python** | Runtime slice in `src/`, architecture specification, ADRs, editable visual diagrams and stdlib diagram generator |

### Full engineering blueprint

[![Detailed engineering blueprint — click for the full-size SVG](assets/diagrams/engineering-blueprint.svg)](assets/diagrams/engineering-blueprint.svg)

[Architecture narrative](docs/ARCHITECTURE.md) · [All diagrams](docs/diagrams/README.md) · [Data model](docs/architecture/database-model.md)

## Workspaces

Every workspace uses the *same* shared engine. It defines its own projects, context, sources, tools, preferences and permission boundary.

| Workspace | Example workflows | Planned integration surface |
| --- | --- | --- |
| Engineering | Debug a failing project, test a change, review a patch | Git, IDE, terminal |
| Academic | Literature discovery, evidence matrices, citation review | Papers, bibliography, PDF |
| Music & audio | Session notes, arrangement analysis, production assistance | Ableton and scoped audio bridges |
| Business | Opportunity monitoring, evidence-based qualification | Approved feeds, source registry, spreadsheets |
| Creative | Asset organization, design iterations, review | Design and media tools |
| Learning | Study plans, exercises, progress and knowledge gaps | Notes and learning materials |
| Personal & planning | Agenda, goals, priorities, commitments | Tasks and approved calendar sources |

[Workspace ecosystem diagram](assets/diagrams/workspace-ecosystem.svg) · [Interface architecture](assets/diagrams/interface-architecture.svg)

## How work would flow

1. **Capture** an objective from a workspace, CLI, IDE or paired intake folder.
2. **Prepare** a scoped snapshot, acceptance criteria, model route and resource budget.
3. **Authorize** the exact preflight manifest before a task enters the queue.
4. **Execute** within a bounded loop: plan, act, verify, checkpoint, repeat only while allowed.
5. **Review** an artifact and its actual evidence. Approve an exact operation or reject it.
6. **Retain** useful outcomes as knowledge and linked task history.

A coding example: approve a copy of a failing project, ask the agent to repair a test, and review the resulting patch and verification output before applying anything to the original project.

[![Agent lifecycle showing bounded retries and approval before delivery](assets/diagrams/agent-lifecycle.svg)](assets/diagrams/agent-lifecycle.svg)

### Knowledge is a first-class system

A source registry retains provenance. A monitor checks only approved sources on a defined schedule, detects changes and creates evidence-linked signals. A user can dismiss a signal, save it as knowledge, create a manual task or prepare an agent run. Human tasks and execution status stay independent.

[Knowledge and monitoring diagram](assets/diagrams/knowledge-architecture.svg) · [Detailed product specification](docs/MASTER-SPECIFICATION.md)

## Privacy and cost

These are **design requirements**, not security guarantees of an existing runtime.

| Deployment | Intended data boundary | Who pays |
| --- | --- | --- |
| Local-only | On owner device; no external inference or automatic upload | Owner hardware and electricity |
| Private cloud | Owner-operated server, authenticated access; approved staged data | Owner pays hosting, storage and compute |
| Hybrid | Sensitive context remains local; approved context goes to private server or explicitly allowed provider | Owner pays hosting and selected provider API usage |

The initial self-hosted target has no mandatory Synapse subscription. Bring your own provider credentials where desired. A consumer AI subscription is not assumed to include third-party API usage. Hosting operators and external model providers may access data according to infrastructure configuration and provider terms; no promise of absolute privacy or zero retention is made.

External destinations, grants and cost limits must be visible before execution. Original files stay untouched until explicitly approved; no automatic merge, publishing, messaging or deployment.

[Security model](SECURITY.md) · [Trust boundaries](assets/diagrams/security-architecture.svg) · [Deployment topology](assets/diagrams/deployment-topology.svg)

## Roadmap

| Gate | Deliverable | Status |
| --- | --- | --- |
| M0 | Public product spec, visual architecture, initial decisions | Documentation baseline |
| M1 | Rust domain core + CLI, deterministic fixture and policy tests | In progress — runtime slice landed (grants, state machine, audit chain, SQLx); CLI next |
| M2 | Durable SQLite state, leases, API and events | In progress — durable SQLite state and REST API landed with M1 |
| M3 | API-backed GUI, projects, personal tasks and reviews | Planned |
| M4 | Knowledge registry, search and fixture-based monitors | Planned |
| M5 | Isolated workers, scoped gateways, local inference and cost caps | Planned |
| M6 | Private server, PostgreSQL, paired desktop connector | Planned |
| M7–M9 | Domain bridges, automations, distribution readiness | Planned |

**First implementation:** one local, deterministic, zero-paid-call task that produces a verified candidate artifact, awaits review and preserves the original fixture. Implement and test that contract before adding a real model or cloud worker.

[Acceptance gates and milestone plan](docs/ROADMAP.md) · [Codex instructions](AGENTS.md)

## Documentation

| Document | Purpose |
| --- | --- |
| [Master specification](docs/MASTER-SPECIFICATION.md) | Canonical product scope, interfaces, proposed schema, privacy and roadmap |
| [Architecture](docs/ARCHITECTURE.md) | System boundaries, contracts and execution model |
| [Data model](docs/architecture/database-model.md) | Proposed entities and relationship diagram |
| [Visual diagrams](docs/diagrams/README.md) | Editable SVGs, Mermaid sources and regeneration |
| [Design system](docs/DESIGN-SYSTEM.md) | Interface principles and visual language |
| [Security](SECURITY.md) | Threat model, controls and release gates |
| [Roadmap](docs/ROADMAP.md) | Implementation sequence and measurable acceptance criteria |
| [ADR 0001](docs/adr/0001-rust-first.md) | Rust-first and staged modular architecture decision |
| [Contributing](CONTRIBUTING.md) | Development and contribution expectations |

## Repository and contribution status

This is a public architecture and portfolio project. Feedback on the design, contracts and threat model is useful now; working features, verified test commands and setup instructions will be added when M1 exists. See [CONTRIBUTING.md](CONTRIBUTING.md).

**License:** pending maintainer selection. Public visibility does not grant an open-source license. No redistribution license is asserted until a license is explicitly adopted.

<!-- language stats: Rust runtime slice lives in src/ and tests/ -->
