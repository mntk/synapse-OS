# Synapse OS — Master Specification

**Version:** 0.3 · Product and engineering foundation  
**Date:** 2026-12-17  
**Status:** Public design baseline; proposed requirements, not implemented production functionality  
**Product principle:** Your intelligence. Your infrastructure. Your data. Your decisions.

## 1. Executive definition

Synapse OS is a self-hostable, local-first-capable, model-agnostic personal intelligence environment. It is not a replacement for Windows or Linux, not a chatbot with a new skin, and not only a software coding agent. It is a control plane for the owner's work, memory, knowledge, applications, AI models, agents and automations.

The initial target is a single-owner installation spanning programming, academic research, music/audio engineering, design/media, business opportunities, learning and personal planning, with desktop and mobile clients and an optional private Linux server. Synapse should remain useful offline, use local models where practical, and delegate approved workloads to cloud infrastructure when the owner wants work to continue independently of their computer.

The core product promise is **control with continuity**: capture an intention once, organize context, choose a human or agent workflow, execute within explicit constraints, inspect evidence and preserve useful outcomes. An agent should have persistent task state, not persistent unrestricted power.

### 1.1 Decisions and scope boundaries

| Decision | Status |
|---|---|
| Synapse OS identity | Confirmed |
| Broad personal intelligence workspace, not a coding-only product | Confirmed |
| Rust-first orchestration/control plane; shared API and multiple clients | Selected architecture |
| Desktop GUI, web/mobile, CLI/TUI, IDE and background connector | Target |
| Self-hosted/local or private-cloud deployments, BYOK initial billing | Target |
| Local SQLite first; PostgreSQL for remote authoritative state later | Selected staged approach |
| Human approval for consequential external effects; bounded iterative execution | Required |
| UI concept is a demonstrator, not the live engine | Prototype stage |
| Module names, exact screen arrangement, license and commercial strategy | Proposed; owner may revise |

This baseline expands the original blueprint into a multi-domain intelligence environment with a Rust-first architecture. Entities and API routes are proposed contracts, not approved migrations or implemented endpoints.

### 1.2 Current project state

- An experimental browser-local UI concept demonstrates specialized workspaces, manual tasks, simulated agent runs, project-scoped notes/source registry, simulated monitor signals, converting signals into tasks, agent/model selection and simulated approvals.
- The prototype persists records in browser local storage. It does not execute models, monitor real sources, access the filesystem, synchronize across devices, or perform background work. It has no production Rust engine or real provider billing.
- This public repository contains the design baseline, documentation, and editable architecture graphics. It does not contain the private prototype or an executable runtime.

## 2. System model: the owner's intelligence environment

Every record belongs to an authorized context. A **workspace** is a purpose-specific area; a **project** is a concrete pursuit within that area; a **task** is a commitment; an **agent run** is a separately controlled execution. A **knowledge item** is retained information with provenance. A **monitor** is a bounded recurring observation rule; a **signal** is a reviewable result, not an automatic instruction. An **automation** defines a deliberate trigger-action workflow.

```mermaid
flowchart LR
  A[Capture: command, chat, folder, IDE, inbox] --> B[Workspace and project]
  B --> C[Personal task]
  B --> D[Agent task]
  B --> E[Knowledge and source]
  E --> F[Monitor]
  F --> G[Signal inbox]
  G --> C
  G --> D
  D --> H[Policy, snapshot, model gateway]
  H --> I[Bounded executor]
  I --> J[Verification and human review]
  J --> K[Authorized delivery]
  K --> E
  C --> E
```

All paths share identity, permissions, memory, evidence, budget and audit infrastructure. Cross-workspace retrieval or action requires an explicit grant; domain labels are not themselves a security boundary.

## 3. Product modules and functional scope

Module names below are proposed navigation/domain terminology, not independent deployable products or required crates. Build the shared core first; register bounded capabilities rather than creating seven incompatible engines.

| Module | Key responsibilities | Typical user outcome |
|---|---|---|
| Core | State machine, orchestration, queues, policy, cancellation, checkpoint/retry | A reliable task lifecycle |
| Workspace | Purpose-specific contexts, projects, templates and scoped settings | Music, research and other contexts remain organized |
| Tasks | Personal tasks, due dates, priorities, statuses, related runs, inbox and planning | Know what to do and delegate |
| Memory | Personal/project/task/operational memory, consent and provenance | Continuity across sessions |
| Knowledge | Notes, documents, sources, tags, relationships, retrieval, citations | Search and reuse reliable knowledge |
| Radar | Topic and source monitors, change detection, deduplication, reviewable signals | Relevant new information instead of noise |
| Research | Reading lists, evidence matrices, literature reviews, writing and citation validation | Evidence-linked research drafts |
| Audio | Session metadata, arrangement, composition, sound design, mix and mastering review, MIDI/OSC/MCP bridge | A reviewable plan or approved audio-session changes |
| Dev | Folder/Git snapshots, diagnosis, edits, test loop, diff, PR/patch | Verified proposed code change |
| Business | Public-source research, buyer/seller opportunity matching, market notes, reviewable leads | Actionable shortlist with evidence |
| Creative | Design briefs, visual assets, photography/media workflow, versioned review | Approved deliverables |
| Learning | Study paths, exercises, flashcards, knowledge gaps, review schedule | Measurable learning progress |
| Agents | Versioned profiles, templates, engine/tool/model grants, status, run history | Specialized configurable assistance |
| Models | Local/cloud registry, capabilities, route selection, provider policy, spending | Model independence and visibility |
| Automations | Scheduled/event triggers, workflows, quotas, dedupe, pause/retry | Repeatable bounded actions |
| Connect | Scoped connectors and device pairing, MCP registry, health/revoke | Approved app and folder access |
| Guardian | Policy, least privilege, sandbox checks, permission and approval enforcement | User retains control |
| Analytics | Usage, costs, quota, outcome and latency metrics | Understand value and spend |
| Vault | OS/server secret storage, reference-only credentials, rotation | Secrets never enter agent context unnecessarily |
| Ledger | Factual events, source/destination manifests, approvals, export/retention | Inspect what actually happened |

### 3.1 Initial workspaces

| Workspace | Project example | Agent profile | Planned integrations / workflows |
|---|---|---|---|
| Engineering | Synapse OS | Synapse Dev / Guardian | GitHub, IDE, terminal, tests, PR review |
| Academic & Research | Literature review | Synapse Research | Approved academic sources, bibliography, PDF library, evidence table |
| Music & Audio | Ableton Studio | Synapse Audio | Ableton Live, local bridge via MCP/OSC/MIDI, track/session metadata, audio analysis |
| Business & Opportunities | Opportunity radar | Synapse Business | Approved public sources, spreadsheets, matching and qualification |
| Creative & Media | Creative Studio | Synapse Canvas | Approved image/media tools, design assets, creative brief |
| Learning & Knowledge | Rust Learning Lab | Synapse Tutor / Knowledge | Local notes, study sessions, examples and exercises |
| Personal & Planning | Weekly plan | Synapse Planner | Calendar and selected task/notes sources |

Owner-created workspaces may choose a customized name, preferred agent, visibility, approved sources/tools and workflows. A new workspace starts private, with no external connector granted automatically.

### 3.2 Task manager vs agent engine

A personal task is editable, can be completed manually, has an owner, optional due date, priority, status, project, tags and acceptance criteria. Human planning remains useful without AI or network access. The agenda has inbox, today/overdue, upcoming, in progress, all, completed and saved filters. Calendar and board views are planned; capture and list functionality comes first.

Delegating a personal task creates an **immutable agent task specification** with its own execution lifecycle, links back to the personal task, requires preflight and must not automatically mark the personal task complete just because an agent run ends. Only the owner accepts the delivered outcome. Multiple runs may be linked to one task; history must remain inspectable.

### 3.3 Knowledge management and radar

The knowledge system is an operating database, not an unreviewable vector store.

- Retain notes, documents, links, citations, snippets, decisions, tags and relationships with ownership, source, timestamp, version, confidence/verification status and retention policy.
- Separate direct owner statements, retrieved evidence, generated summaries, inferred relations and reviewed facts. Do not present model guesses as facts.
- Personal memory: owner-approved preferences and durable context; inspect/edit/delete/export.
- Project memory: source material, decisions, accepted outputs and related tasks.
- Task memory: previous attempts, verification, blockers and artifact references.
- Operational memory: measured cost, latency, success and failure patterns; not unrestricted monitoring of the user.
- Cross-project retrieval requires authorization; private/local context must not silently enter a cloud model prompt.
- Start with ordinary database search and explicit tags; add embeddings/vector retrieval only after provenance, deletion and access tests.
- Graph visualization is optional once real relationships exist: not an invented decorative network.

**Radar workflow:** approved source registry → monitor configuration (topic, query, cadence, source permissions, budget, freshness criteria) → scheduled check → evidence hash/dedupe and change detection → signal with source/date/link/verification status → inbox → dismiss, save as note, create personal task or prepare agent run. Signal is evidence to inspect; approval remains independent. A monitor failure records an error and last successful check, not fabricated content. Paused/disabled monitors do not execute. Alert on stale sources, repeated errors or cap exhaustion. Respect provider terms/access and do not bypass site controls.

Example: academic monitor identifies candidate new papers, records metadata and citation evidence, then offers a review task. Audio monitor tracks approved release notes and production resources, producing a digest. Engineering monitor detects relevant dependency updates. Business radar proposes evidence-linked matches; no automatic outreach or financial transactions.

## 4. User experience specification

### 4.1 Navigation and interface

```text
┌ Synapse OS  | Workspace / Project   | Global search / command   | Inbox ┐
│ PERSONAL OS      │  Main workspace / dashboard                 │ Inspector │
│ Overview         │  Today's priorities                         │ Context   │
│ Inbox            │  Workspace shortcuts / recent activity      │ Evidence  │
│ Workspaces       │  Tasks / knowledge / runs / files           │ Controls  │
│ Task manager     │                                             │ Review    │
│ Calendar         │                                             │           │
│ Knowledge / Radar│                                             │           │
│ Projects / Files │                                             │           │
│ AI conversations│                                             │           │
│ AGENT ENGINE     │                                             │           │
│ Runs / Agents    │                                             │           │
│ Workflows / Models / Connect                                   │           │
│ SYSTEM: Devices / Usage / Ledger / Security / Settings                     │
└─────────────────────────────────────────────────────────────────────────────┘
```

This is information architecture, not a requirement to put every module in the sidebar at once. Group related surfaces, support workspace-specific navigation, search and favorites. Avoid redundant headings, decorative badges and fake metrics. Desktop has collapsible/resizable navigation and inspector; tablet/phone reorganize them into accessible sheets. Mobile prioritizes agenda, inbox, status, permission review, pause/cancel and conversational commands. Respect text scaling, keyboard focus, touch targets, contrast and reduced motion.

Keep the original dark navy/slate/ice branding with distinctive synapse icon and semantic workspace accents. Light theme and production SVG/icon suite are later design tasks. The existing raster logo is original branding, not a trademark clearance or final vector asset.

### 4.2 Screen acceptance criteria

| Surface | Required behavior |
|---|---|
| Overview | Real due tasks, workspace context, unread signals/reviews, agent state and actual/estimated usage. Empty/loading/offline/error states. |
| Inbox | Unified capture, messages/signals, approval requests and alerts; filter, mark read, take action, retain source linkage. |
| Workspaces | Open/create/configure workspace; see relevant projects, agent profiles, templates, personal tasks and knowledge. |
| Task manager / calendar | CRUD, priority, due date, status, scope and search/filter; separate personal and agent state; link to run without silent completion. |
| Projects / Files | Source snapshots, manifests, branch/version, exclusions, ownership/grants, imports/exports; no access outside approved roots. |
| AI conversations | Context chooser and model route; conversation history; preview any external context; convert messages into notes/tasks; no automatic action from chat. |
| Knowledge / Radar | Notes, source records, monitors, signal inbox, provenance and authorized search. Convert signal to note or task. |
| Agent runs | Queue, active/blocked/paused/failed/review/completed state, exact immutable spec, stage/attempt evidence, actions, cancellation. |
| Review / approvals | Bound artifact/diff or deliverable, verification evidence and destinations, cost/limits; reject, request changes, approve specific operation. |
| Agents | Profile versions, model/tool grants, scope, capability, limits, enable/disable, test using fixtures. |
| Workflows | Trigger/action definitions, schedules, DAG or bounded sequence, policy/scope, preview, simulation, enabled/paused status, event history. |
| Models | Approved providers, model type and route, local/private/external label, rate data provenance and date, retention links, key reference, explicit fallback. |
| Connect / Devices | Connector capabilities, scope, pairing, health, revoke, last sync, allowed destinations, no secret exposure. |
| Usage / Ledger | Estimated/reserved/settled/unknown provider cost, run evidence, activity and export; never label estimates as invoice totals. |
| Security / Settings | Privacy mode, scoped grants, approvals, retention/export/deletion, stop runs, revoke devices, model policies. |

### 4.3 One engine, multiple interfaces

- **Desktop:** Tauri shell with shared React/TypeScript UI; narrow approved IPC. Local daemon handles filesystem/IDE bridges; native integration denied by default.
- **Web/PWA:** private remote control plane for approved remote contexts; no direct access to local machine by assumption.
- **CLI:** Rust + Clap; versioned JSON output, exit codes, same policy and state model.
- **TUI:** Ratatui terminal dashboard for queues, events, review and VPS administration.
- **IDE extensions:** submit selected context/diagnostics and review evidence; not a second execution engine.
- **Connector/service:** Rust background daemon with explicit pairing, per-root scope, preview of staged snapshots, revocation and no broad surveillance.

Command palette: configurable `Ctrl+Shift+Space` (subject to OS conflicts), searches authorized actions and entities. Side effects route through the same preflight/approval system. Mobile and CLI can monitor an already-approved run but must not bypass policy.

## 5. Agent execution and intake

### 5.1 Folder submission concept

Example local directory arrangement (owner-selectable, never auto-created without consent):

```text
C:\SynapseOS\
  Inbox\           # explicitly submitted files or job manifest
  Projects\        # owner-approved project roots or snapshot references
  Staging\         # immutable staged copies and manifest
  Results\         # delivered artifacts only after approval
  Reports\         # verification and run summaries
  Archive\         # retention-managed history
  Config\          # non-secret configuration; secrets in OS vault
```

A job can reference a private Git commit, local snapshot, approved document set, task objective or logs. Local daemon action: detect intake → present candidate manifest → canonical path/size/hash validation → exclude secrets, unapproved symlinks, credentials, environment files and unrelated paths → show approved destinations → stage immutable copy → submit only under owner grant. Watcher never mirrors a whole disk or automatically uploads newly detected files.

Example deliberately non-executable job manifest:

```yaml
schema: synapse.task/v1
workspace: engineering
project: demo-project
objective: Fix failing authentication integration tests
acceptance:
  - Approved test suite completes successfully
  - Produce a reviewable diff and test report
execution_mode: local_only
provider_route: mock
scope:
  approved_paths: [src/auth/, tests/auth/]
  network: deny
  allowed_commands: [fixture_test]
limits:
  max_attempts: 4
  max_model_calls: 8
  deadline_seconds: 900
  max_cost_usd_micros: 0
delivery: review_only
```

The manifest is untrusted input. Service validates it against current policy; it cannot grant itself access.

### 5.2 Bounded iterative loop

```mermaid
stateDiagram-v2
  [*] --> Draft
  Draft --> Preflight
  Preflight --> Queued: owner authorizes digest
  Preflight --> Blocked: invalid scope or limits
  Queued --> Running: valid lease
  Running --> Verifying: attempt artifact
  Verifying --> Running: evidence + remaining limits
  Verifying --> AwaitingReview: acceptance evidence
  Verifying --> Blocked: exhausted or no progress
  Running --> Paused: owner/policy
  Verifying --> Failed: unrecoverable error
  Running --> Cancelled: cancellation
  Paused --> Queued: revalidate / resume
  AwaitingReview --> Completed: exact delivery authorized
  AwaitingReview --> Paused: reject / revise
  Completed --> [*]
```

State machine detail: draft/preflight/queued/running/verifying/awaiting_review/completed with waiting_approval, paused, blocked, failed, cancelled. Each transition is server-validated. Cancellation/lease expiry prevents new external calls and delivery. A paused or blocked task may require fresh preflight if scope or policy changed. Retry only after recording evidence and checking remaining shared time, calls, cost, attempts, tool permissions and progress. Human review is separate from tests; test pass evidence is not proof of perfect correctness.

Task specification binds immutable snapshot hash, base revision, allowed paths and tools, model destinations, acceptance criteria, budget and time/call/attempt limits, policy version, and delivery type. Worker writes into isolated staging, not original. Deterministic evaluator checks acceptance conditions; agent produces candidate change; optional independent reviewer uses same parent budget and narrower scoped permissions. Never allow recursively spawning unbounded child agents.

Approvals bind artifact hash, base/version, destination, operation, owner, expiry and policy revision. A changed artifact requires reapproval. Original source application, GitHub PR, external message, file deletion and other consequential effects require explicit approved operations. No silent merges/deployments, external outreach or permission expansion.

### 5.3 Domain-specific execution examples

**Development:** choose code snapshot, run permitted baseline, fix in sandbox, test, compare, review patch.  
**Academic:** register sources, extract evidence and citations, flag uncertainty, assemble draft, validate citations, owner reviews before publication.  
**Audio:** open approved local session metadata through bridge; plan arrangement/mix/MIDI work; create a backup or staged session; preview edits, then apply only selected authorized changes. No autonomous real-time control with unrestricted instrument/output access.  
**Business:** monitor approved sources, qualify opportunities, deduplicate, create evidence-linked shortlist; owner decides contact or action.  
**Learning:** create exercises/readings, check answers, update knowledge gaps with owner consent.  
**Creative:** version assets, review draft, approval before replacing originals or publishing.  
**Personal:** prioritize/categorize tasks, prepare calendar proposals, no silent external messaging or event changes.

## 6. Technical architecture

```mermaid
flowchart TD
  A[Desktop / Web / Mobile / CLI / TUI / IDE] --> B[Authenticated versioned API]
  D[Paired folder / app connector] --> B
  B --> C[Rust core: policies, task state, workflows]
  C --> DB[(SQLite local / PostgreSQL remote)]
  C --> E[Artifact store]
  C --> Q[Durable queue / outbox]
  Q --> W[Trusted Rust supervisor]
  W --> X[Isolated task sandbox]
  W --> G[Model gateway]
  G --> L[Local / private inference]
  G --> P[Explicit approved external provider]
  W --> K[Scoped tool gateway / MCP]
  C --> S[Knowledge, radar and memory services]
  S --> DB
  C --> LED[Ledger and usage]
  LED --> B
```

Six conceptual layers: clients/connectors; authenticated control plane; policy/state/workflow core; persistence/knowledge/queue; isolated execution and model/tool gateways; evidence, approvals and observability. This is a staged architecture, not a demand for separate microservices.

| Layer | Initial decision |
|---|---|
| Domain/core | Rust, Serde types, dependency-light invariants |
| Async/control | Tokio, Axum/Tower, JSON REST, SSE events |
| Local persistence | SQLite + SQLx; transactional migrations and restart tests |
| Cloud persistence | PostgreSQL + SQLx; use explicit owner/workspace/project constraints; row policies where appropriate; optional pgvector later |
| Queue | DB-backed leases/outbox initially; Redis or workflow platform only when justified by evidence |
| Runtime | Trusted supervisor plus restricted sandbox; disposable workspaces, resource caps, no privileged Docker socket/token in sandbox |
| Model layer | HTTP adapters via Reqwest, mock deterministic engine, Ollama/local adapters, cloud gateways; optional OpenHands, LiteLLM broker behind interfaces |
| Integration | Capability-scoped MCP/OSC/MIDI/API/local daemon, allowlisted commands and destination policy |
| UI | Tauri + React/TypeScript; accessible responsive web, CLI (Clap), TUI (Ratatui) |
| Hosting | Local first, then owner-controlled Linux VPS with private networking and application authentication |
| Observability | Tracing structured redacted event data, no raw sensitive prompts by default |

For the first Rust repository, start with a small Cargo workspace:

```text
synapse-os/
  README.md
  AGENTS.md
  SYNAPSE-OS-MASTER-SPECIFICATION.md
  docs/
    decisions/
    reference/
  crates/
    synapse-core/
    synapse-cli/
    synapse-server/          # after core stabilizes
  apps/
    web/                     # shared React UI targeting API
    desktop/src-tauri/      # later
  db/
    migrations/             # tested and versioned only
    drafts/                 # old unexecuted schema
  fixtures/
  tests/
  assets/branding/
```

Eventually extract storage, worker, integrations, daemon, TUI and gateway crates when tested contracts justify it. Do not create empty crates solely to match module names. Use versioned API contracts and generated or validated shared front-end types. Prefer deterministic core ports: TaskRepository, JobQueue, ModelGateway, ToolGateway, ArtifactStore, EventSink, PolicyEvaluator, KnowledgeRepository. Adapters implement I/O. Avoid tight coupling to one model SDK or provider.

## 7. Data model and API contracts

### 7.1 Conceptual database schema

The conceptual schema is a planning model. Refine migrations and authorization through the Rust domain model; these tables are not implemented.

| Entity/table | Important properties and relations |
|---|---|
| users, workspaces, memberships | Owner UUID, workspace category/visibility/policy, membership role; initial single owner |
| devices | Owner, token hash/reference, pairing, scopes, last seen/revoked |
| projects | Workspace foreign key, privacy, source descriptor, policy version |
| snapshots | Project, immutable manifest/hash, base revision, artifact ref, creation time |
| provider_connections | Owner, route, capability, policy, secret ref and status only (no raw keys) |
| tasks | Agent task spec, snapshot, parent optional, state, limits, created/updated, policy digest |
| runs | Task FK, attempt index, lease/fencing token, status, start/end, verification result |
| task_events | Run/task FK, sequence, type, factual metadata, UTC timestamp, redacted evidence |
| artifacts | Owner/workspace/project/task, content hash, storage ref, type, size/version |
| approvals | Exact operation, artifact hash/base, actor, state, expiry, policy digest |
| model_calls | Run, provider/model, request id, approved context manifest, usage, reserve/settle/error |
| budget_periods | Scope, cap in integer currency micros, reserved/settled/unknown, period |
| audit_events | Actor/action/object/scope/outcome/timestamp/redacted details |
| memory_items | Workspace/project scope, type, content ref, provenance, reviewed state, retention |
| outbox | Transactionally created events/jobs, lease, retry/dedupe, not primary source of state |
| **personal_tasks** (addition) | Project, title/body, priority, due date/timezone, human status, tags |
| **task_run_links** (addition) | Personal task to one/many agent tasks, relation/review status |
| **knowledge_sources** (addition) | Project, type, canonical source reference, permissions, freshness and provenance |
| **knowledge_links** (addition) | Authorized typed relation between evidence/memory/project/task entities |
| **monitors, monitor_checks** (addition) | Approved sources/topics/cadence, last/next check, dedupe, errors, budget |
| **signals** (addition) | Monitor/check, evidence reference, content hash, freshness, read/review state |
| **workflow_defs, workflow_runs** (addition) | Versioned trigger/steps, granted scope, caps, owner, run state |
| **connector_grants** (addition) | Device or integration, capability, canonical scope, destination, expiry/revoke |

Requirements: UTC timestamps (render user time zone); foreign keys and scope consistency; immutable event sequence; transactions around state transitions/leases/budget; unique dedupe keys; artifact content hashing; soft-delete vs retention/purge semantics; no secret values in general records. SQLite and PostgreSQL have separate migrations matching common domain semantics, not verbatim reuse of PostgreSQL SQL on SQLite. Deletion propagates to derived index content and records retention decisions; backups have documented lifecycle.

### 7.2 Proposed API groups (not yet implemented)

```text
/v1/workspaces, /v1/projects, /v1/snapshots
/v1/personal-tasks, /v1/personal-tasks/{id}/delegate
/v1/tasks/preflight, /v1/tasks, /v1/tasks/{id}
/v1/tasks/{id}/events, /pause, /resume, /cancel
/v1/artifacts, /v1/approvals
/v1/knowledge/items, /sources, /search, /monitors, /signals
/v1/agents, /v1/providers, /v1/model-routes
/v1/workflows, /v1/workflow-runs
/v1/devices/pairings, /v1/device-grants, /v1/connectors
/v1/usage, /v1/audit, /v1/export, /v1/deletion-requests
```

Every route authorizes the referenced object and returns typed errors. Preflight contains canonical scope/destination manifest and digest. Owner authorizes that digest before enqueue; scoped device tokens are revocable. Idempotency keys protect submission and delivery; SSE event cursor supports reconnect. No unrestricted remote-shell API. Version semantics and OpenAPI produced from implementation; this list is a conceptual contract.

## 8. Security, transparency and privacy

### 8.1 Data flow modes

| Mode | Data/compute boundary | User responsibility |
|---|---|---|
| Local-only | On approved owner device; no external model or automatic upload/telemetry | Hardware, local storage/backups |
| Private cloud | Owner-operated VPS plus self-hosted/private inference | VPS, storage, inference compute, securing access |
| Hybrid (recommended eventual setup) | Local-sensitive context retained; only approved snapshot/selected context travels to private server or explicitly approved external model | VPS and approved provider API fees |
| Managed service (future) | Operator-hosted infrastructure with explicit terms, access model, retention, tenant isolation | Optional service pricing, only after independent review |

The initial owner has full authorized workspace control. Devices and agents have only explicit grants. Other users and developers have no account-level project access by default; hosting operators may have infrastructure-level access, and external AI services receive whatever approved context is transmitted. Do not market absolute privacy or zero retention without verified deployment and provider terms. Provider retention/training and model availability must be checked before activation. Local-only is enforced before network calls, not a cosmetic preference.

### 8.2 Required controls

- Deny-by-default access to filesystem, network, tools and provider destinations.
- Scoped revocable device credentials, TLS, private network access plus app authentication; no open VPS management ports by default.
- OS/server secret vault, least-privilege tokens, redaction; never commit secrets, share keys with untrusted executors or include secret values in prompts.
- Canonical path resolution, allowed roots, symlink escape protection, upload size limits, manifest review; sandbox not treated as absolute containment.
- Treat files, webpages, model output and MCP tool descriptions as untrusted data. Prompt injection cannot alter grants, routes, approval or spending.
- Sandbox resource cap, process cleanup, egress deny by default, no host control socket, trusted tool supervisor and safe command adapters.
- Global pause/cancel and revoke; no new work after revoked lease/policy; reconcile in-flight calls rather than claiming impossible instant cancellation.
- Per-project payload classification and explicit allowed external destinations. All fallbacks opt-in and policy-compatible.
- Protect data at rest and in transit appropriately; backup/restore drills, retention, deletion, separate local/cloud paths; production security review before wider distribution.
- No silent automatic software installation, publication, messaging, purchase, calendar mutations, remote control or permanent deletion.

### 8.3 Activity ledger

Record what actually happened: actor/device, task, scope digest, files read/written or manifest, tool/command and exit result where permitted, model/provider/destination, context categories/manifest rather than raw prompt by default, timestamps, attempts, limits, reserved and settled cost, artifact hashes, acceptance evidence and approval/rejection. Record failures and uncertainty. Provide filtering and export with redaction/retention.

Do not expose or claim access to hidden model reasoning. Show observable actions, concise decision summaries where produced and verification evidence. Log privacy is itself a policy concern; local-only logs must stay local.

### 8.4 Who pays?

Self-hosted version initially has no mandatory Synapse subscription: owner pays hosting/storage directly, and for approved cloud inference pays the chosen API provider using BYOK or another explicitly configured provider account. Local models use hardware resources/electricity rather than API tokens. A ChatGPT or other consumer subscription is not assumed to include third-party API usage. Managed subscriptions, team plans and marketplace economics are future business decisions only.

Cost controls: integer micros rather than floats, reservations before external calls with conservative price bounds, reconcile actual model usage, shared parent/task/project/period quotas, provider-side budgets where possible, no silent paid fallback. Show actual/estimated/reserved/settled/unknown separately. Unknown ambiguous charge blocks automatic paid retry until reconciliation. Internal caps cannot guarantee provider invoice totals. Store rate source and review date; do not hardcode unverified current provider pricing. No automatic purchases or subscription changes.

## 9. Development plan — gated implementation

The breadth of the product is the target architecture. The first implementation is deliberately narrow; this prevents an untestable agent ecosystem.

| Gate | Deliverables | Acceptance / stop criteria |
|---|---|---|
| M0 — Contract foundation | Master spec, docs/ADR, repository governance, brand, canonical decisions | Owner confirms intended scope; no keys; GitHub path verified |
| M1 — Rust core and CLI | Real `synapse-core` + `synapse-cli`, immutable task spec, statuses, policy and limits, deterministic mock, fixture test result | End-to-end local run, enforced max attempt/call/cost/time policy, correct cancellation/blocked states, exact review; no paid calls |
| M2 — Storage and API | SQLite migrations, durable task/run/events, job lease/outbox, Axum API, authenticated single owner, SSE | Restart/replay, concurrent cap/lease checks, invalid IDs denied, no duplicate delivery; test DB only |
| M3 — Real UI and personal tasks | API-backed dashboard, workspaces/projects, personal task manager, run inspector, approval queue, mobile responsive | User creates personal task, delegates fixture, observes factual event stream, reviews and accepts/rejects; no mock metrics labeled real |
| M4 — Knowledge hub | Notes/source registry, search, monitoring config, test fixture signals, provenance + review, signal-to-task link | Search respects scope, monitor dedupe, pause works, source/timestamp visible, no stale/fabricated signals |
| M5 — Sandbox and providers | Trusted worker, scoped tool/model gateway, local model smoke test, cost reservation, privacy rules | No unapproved access/egress; explicit consent for paid live calls; failure/reconciliation/cancel tests |
| M6 — Private cloud | PostgreSQL adapter, private VPS deployment, scoped Windows folder connector, pairing, backup/revoke | Approved snapshot task continues when laptop is offline; original preserved; backup restore and revoke verified before broader exposure |
| M7 — Desktop/IDE and domain modules | Tauri, Ratatui, scoped IDE integration, first academic and Synapse Audio bridges, future business/media/learning plugins | Least-privilege connector consent, test bridge with fixtures, reviewable domain artifacts; no privileged unrestricted tool control |
| M8 — Automation and ecosystem | Durable schedules, source connectors, workflow builder, search/notifications, richer memory/analytics | Quotas, dedupe, retry, pause/revoke, evidence and review; no unbounded background operation |
| M9 — Optional product distribution | License, package signing, supported platform testing, managed/tenant/privacy/billing review | Independent security review and actual tenant isolation if introduced; no public signups until ready |

Order is a recommended default; safe M3/M4 UI work may proceed with deterministic adapters in parallel after contracts stabilize. Do not confuse published mock interface with API-backed production features.

### 9.1 First Codex work item (M1)

**Goal:** Implement a real local Rust vertical slice, using an isolated fixture and deterministic mock. Do not connect any real model or host service.

1. Inspect repository and applicable AGENTS.md, reconcile existing docs with this specification. Avoid overwriting existing user changes.
2. Establish Rust Cargo workspace with core/CLI; pin decisions reproducibly, add README setup and test commands after verifying locally.
3. Define typed TaskSpec, Policy, SnapshotRef, Limits, TaskState, Event, ArtifactRef, Approval, MoneyMicros, RunLease and provider-call records.
4. Implement pure state transitions and deterministic mock attempt: baseline failure fixture, candidate artifact, deterministic verifier, await review. No arbitrary shell or live API.
5. CLI: `synapse doctor`, `synapse run --fixture`, `synapse tasks list`, `synapse task status <ID>` for durable-backed milestone once storage exists; if not implemented, document limitation rather than fake it.
6. Unit tests: illegal transition, denied path/provider, scope digest change, max limits, cancellation before next side effect, unchanged original, changed approval hash.
7. Report exact commands run, exit results, actual limitations; commit only requested files. Update progress and ADR for any significant deviation. Stop at milestone boundary.

Illustrative acceptance scenario: submit a fixture with mock route and zero-dollar budget, run maximum four stages, generate content-hashed artifact and verification, record review state; deny unauthorized external model request; approve exact hash in local fixture; original fixture remains unchanged. Re-run deterministic tests. No production service, no API key, no unsanctioned access.

### 9.2 Test matrix and release gates

| Area | Verification |
|---|---|
| State correctness | All legal/illegal transitions, cancellation, timeout, no progress, immutable spec |
| Persistence | Restart, outbox dedupe, lease expiry/fencing, stale worker cannot complete |
| Security | Canonical paths/symlinks, no unapproved egress, access by object IDs, revoked device/token, injection cannot grant tools |
| Model cost | Concurrent reservation race, zero-cost local mode, unknown/ambiguous provider response, cap/fallback |
| Approval | Exact hash/version/destination/expiry, no delivery without valid approval |
| Knowledge | Provenance, permission-aware search, dedupe, stale/error signals, deletion of derived index |
| UX | Keyboard and screen reader basics, mobile/responsive layout, real status/empty/error states, no fake progress or usage |
| Cloud | Restore from backup, laptop-off continuation, safe worker stop, revocation, network restrictions |
| Domain extensions | Audio fixture and session backup, research citations, tool grants, no external action without approval |

No tests passed until actually run. Track reproducibility, outcome success, verification evidence, cost, latency, attempt count, interventions and failure class; avoid unmeasured reliability claims.

## 10. Repository governance and Codex instructions

This master specification is maintained in the public repository under `docs/MASTER-SPECIFICATION.md`. Preserve the README, contributor instructions, design/security/roadmap docs and ADRs. Keep personal deployment data, private artifacts and credentials out of the public repository. Refer to this as canonical for product scope; derive narrower technical decisions in ADRs. If a security requirement conflicts, choose the safer interpretation and ask owner before relaxation.

Every Codex session should:
- Read the master specification and narrower relevant docs plus AGENTS.md.
- Check current branch/diff, available tools and completed milestone; make changes only in the requested scope.
- Identify deterministic acceptance tests first; implement smallest cohesive vertical slice.
- Preserve user work and reviewable Git commits. Never claim access, provider billing or deployment without evidence.
- Keep secrets out of repo, test data and logs; no real API spend or remote/cloud changes without owner permission.
- Update progress with changes, verification, open questions and next action.
- Do not use prototype demo data as real customer records. Do not create a giant agent swarm, vendor lock-in or speculative empty crates.

**Suggested Codex kickoff prompt**

> Read docs/MASTER-SPECIFICATION.md, AGENTS.md, architecture/security docs and current repository state. Treat the master spec as product scope; implement only milestone M1 (local Rust core and CLI, deterministic mock fixture). Protect existing user files. Plan with acceptance criteria, then build and test. No external API, no real provider billing, no deployment, no autonomous additional agents, no unrestricted filesystem access. Provide test results, reviewed diff, decisions and exact next milestone. Stop at M1 gate.

## 11. Open decisions for the owner

- Select and approve the repository license before granting open-source redistribution rights; public visibility alone is not a license.
- Preferred first real local model and model routing policy after hardware testing; no promise that a given model fits or performs well until measured.
- VPS provider, region, compute requirements, operational budget and private connectivity when M6 begins.
- Retention policies and which local folders, sources, credentials, devices and external destinations are authorized.
- First domain integration after core and knowledge gates (recommend Synapse Audio or Academic Research as a deliberate second vertical alongside engineering).
- Final product identity assets, light/dark theme, workflow editor and advanced graph visualization after usage testing.
- Commercialization is optional and separate from the self-hosted single-owner product.

## 12. Definition of success

The owner can create a meaningful project in any authorized domain; capture a personal task or request; select a local or approved cloud route; start an independent bounded run; close the desktop without losing an approved remote task; inspect results on a phone; see cost and external destinations; accept or reject an exact deliverable; retrieve useful knowledge later; pause or revoke everything relevant. Knowledge and tasks form a visible loop, not an uncontrolled autonomous network.

The product is successful when it gives the owner more agency, continuity and transparency across many kinds of work. It is not successful merely because it has more agents, larger models or more screens.

---

**Document control:** Version 0.3 is the public product and engineering design baseline. It deliberately adds explicit personal-task and knowledge-monitor entities, broad workspace functionality and a domain-aware roadmap while retaining the security-first Rust architecture. Further changes should be versioned and reviewed as decisions, not silently inferred as approved requirements.
