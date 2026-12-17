# Visual blueprint

All SVGs are editable vector assets designed for GitHub documentation. Click for full-size display or import into a vector editor (including Figma). They are design illustrations, not screenshots of implemented features.

| Diagram | Scope |
| --- | --- |
| [System overview](../../assets/diagrams/system-overview.svg) | One shared intelligence platform |
| [Engineering blueprint](../../assets/diagrams/engineering-blueprint.svg) | Control, execution, state and review boundaries |
| [Agent lifecycle](../../assets/diagrams/agent-lifecycle.svg) | Bounded execution, verification, approval and stop states |
| [Knowledge architecture](../../assets/diagrams/knowledge-architecture.svg) | Sources, evidence, monitors, signals and retrieval |
| [Security architecture](../../assets/diagrams/security-architecture.svg) | Trust boundaries, gateways, restricted execution |
| [Deployment topology](../../assets/diagrams/deployment-topology.svg) | Local, private-cloud and hybrid |
| [Workspace ecosystem](../../assets/diagrams/workspace-ecosystem.svg) | Seven common domains, shared contracts |
| [Interface architecture](../../assets/diagrams/interface-architecture.svg) | Desktop, mobile, CLI/TUI and IDE |

Brand assets: [logo](../../assets/branding/logo.svg) and [hero](../../assets/branding/hero-banner.svg).

## Regenerate

From repository root, using Python 3 (standard library only):

```sh
python3 scripts/render_diagrams.py
```

Edit the generator rather than individual generated SVGs. Review the full-size output after each change. The master specification and ADRs define architecture; visuals summarize them. Mermaid diagrams in the [master specification](../MASTER-SPECIFICATION.md) and [data model](../architecture/database-model.md) are complementary editable semantic views, not generated from the same source.
