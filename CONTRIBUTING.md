# Contributing

Synapse OS is at the public design baseline. Review the [master specification](docs/MASTER-SPECIFICATION.md), [roadmap](docs/ROADMAP.md), [security model](SECURITY.md) and [agent instructions](AGENTS.md) first.

Architecture feedback is welcome. Identify the problem, proposed contract change, alternative and tradeoffs; use synthetic examples. Major design changes should have a reviewed ADR. Do not claim a capability is implemented unless there is working code and verification evidence.

Before changing diagrams, edit their deterministic source `scripts/render_diagrams.py`, run `python3 scripts/render_diagrams.py`, and review the resulting SVGs. Never include API keys, personal files, production credentials or private deployment information.

The license is pending maintainer selection. Until it is adopted, do not assume public visibility grants permission to redistribute, sublicense or incorporate code. Implementation and licensing decisions remain subject to maintainer review.
