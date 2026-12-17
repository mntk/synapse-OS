# Interface and visual design

The interface is an intelligence control center, not a chatbot-only canvas. Plan for desktop-first working density and a responsive mobile review experience; CLI/TUI and IDE extensions share the same state and authority.

[![Interface architecture](../assets/diagrams/interface-architecture.svg)](../assets/diagrams/interface-architecture.svg)

## Navigation

- **Overview:** today's human commitments, current run states, signals and items needing attention.
- **Workspaces / Projects:** domain-specific context, files, tasks, knowledge, activity and grants.
- **Tasks:** agenda, priority, due date, assignment, status, delegation and review links.
- **Knowledge / Radar:** sources, notes, provenance, search, monitoring rules and evidence-linked signals.
- **Agents / Runs:** objective, selected model or route, observable events, limits, artifacts and approvals.
- **System:** connectors, devices, models, usage, privacy and security preferences.

Desktop: persistent navigation, central workspace, collapsible context inspector, searchable command palette. Mobile: compact navigation, readable evidence and explicit approval confirmations; do not expose secrets or sensitive logs by default. Display only actual information: no invented progress percentage or cost. Distinguish personal and agent status, verified and generated knowledge, estimated and settled usage.

## Brand and diagram language

![Synapse mark](../assets/branding/logo.svg)

The eight connected nodes around a central hub represent one shared control plane and many purposes. Diagrams use a dark navy grid and restrained technical typography. Cyan identifies interfaces and connectivity; indigo identifies state/control; green identifies execution and knowledge; amber identifies policy, model destinations and limits; pink identifies review and trust boundaries. Color never substitutes for labels. Use simple semantic shapes and consistent connectors.

The SVGs are scalable, importable reference assets; the browser application UI is still a design target. When building the real frontend, test keyboard flow, screen-reader labels, reduced-motion settings, zoom, contrast, and actual mobile layouts.
