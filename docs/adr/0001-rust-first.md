# ADR 0001 — Rust-first, deterministic, staged architecture

**Status:** accepted design baseline; implementation pending.

## Context

Synapse needs portable clients, durable task execution, local control and optional private cloud workers. Model inference is probabilistic; permissions, state, costs and approvals must not be.

## Decision

Use Rust for the core, CLI, asynchronous service, native connector and trusted supervisor. Start with core and CLI, then SQLite and API. Use typed ports to isolate persistence, model providers, tools, artifacts and events; one modular runtime before distributed services. Use React/TypeScript for a shared web UI and Tauri desktop shell when the API is ready. Consider PostgreSQL for remote state and scoped adapters for local/cloud inference. Keep model providers replaceable.

## Alternatives

Python-first would accelerate experimentation, but would move the primary long-running control plane away from the desired Rust ecosystem. A distributed multi-agent framework could offer rapid integration, but introduces unnecessary complexity and external authority before the task contract is testable. A Rust-only GUI would avoid JavaScript, but a shared web UI is advantageous for desktop and mobile; reassess after accessibility and interaction tests.

## Consequences

Rust increases early implementation and learning effort. Define small contracts, fixtures and tests rather than generating all crates upfront. Frontend and domain-specific providers may use other languages through controlled interfaces. No technology choice overrides security controls or validates production readiness.
