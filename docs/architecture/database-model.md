# Conceptual data model

This is a **proposed** logical schema, not DDL, a migration or a deployed database. See the [master specification](../MASTER-SPECIFICATION.md#7-data-model-and-api-contracts) for field and API details.

```mermaid
erDiagram
  USER ||--o{ WORKSPACE : owns
  USER ||--o{ DEVICE : pairs
  WORKSPACE ||--o{ PROJECT : contains
  PROJECT ||--o{ SNAPSHOT : stages
  PROJECT ||--o{ PERSONAL_TASK : organizes
  PERSONAL_TASK ||--o{ TASK_RUN_LINK : delegates
  PROJECT ||--o{ AGENT_TASK : scopes
  AGENT_TASK ||--o{ TASK_RUN_LINK : links
  SNAPSHOT ||--o{ AGENT_TASK : provides
  AGENT_TASK ||--o{ RUN : attempts
  RUN ||--o{ TASK_EVENT : records
  RUN ||--o{ ARTIFACT : produces
  ARTIFACT ||--o{ APPROVAL : receives
  RUN ||--o{ MODEL_CALL : meters
  WORKSPACE ||--o{ BUDGET_PERIOD : limits
  PROJECT ||--o{ KNOWLEDGE_SOURCE : registers
  PROJECT ||--o{ MEMORY_ITEM : retains
  PROJECT ||--o{ MONITOR : configures
  MONITOR ||--o{ MONITOR_CHECK : checks
  MONITOR_CHECK ||--o{ SIGNAL : detects
  WORKSPACE ||--o{ WORKFLOW_DEF : configures
  WORKFLOW_DEF ||--o{ WORKFLOW_RUN : triggers
  DEVICE ||--o{ CONNECTOR_GRANT : scopes
```

All derived records require consistent owner/workspace/project scope. Task specs and provenance must be immutable where needed for evidence. IDs alone do not authorize a read. Maintain UTC times, transactional leases/outbox, dedupe, monotonic event sequences, artifact hashes and exact approval binding. Keep amount/currency integer-based (micros), reserve before paid calls, reconcile uncertain charges. Store secret references only.

M1 is an in-memory deterministic domain. M2 implements the minimal SQLite schema and tests; remote PostgreSQL migrations are a later gate. Additional entities, memberships, privacy rules, audit records, typed knowledge links and retention/deletion policies follow the master specification; the diagram intentionally shows only primary product relationships.
