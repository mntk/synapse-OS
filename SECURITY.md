# Security design and reporting

**Design stage:** the repository has no running execution engine and does not claim audited security. Security requirements apply to implementation milestones.

## Trust model

The owner approves explicit scopes and external destinations. Devices have revocable capabilities. The trusted control plane enforces policies independently of AI model output. Untrusted files, webpages, model responses and integration descriptions never modify grants or approvals. Local-only is a hard routing restriction.

[![Security boundaries](assets/diagrams/security-architecture.svg)](assets/diagrams/security-architecture.svg)

- Canonical allowed roots, reviewed manifests, symlink escape checks; immutable staged snapshots, not whole-drive sync.
- Isolated non-privileged workers with resource bounds, egress denial, no host socket or owner credentials. Sandboxing is not a guarantee of absolute containment.
- Provider credentials in vaults, outside worker prompt context and general application records; redact sensitive events.
- Explicit model routes and destinations, pre-call budget reservations, actual/estimated/unknown cost separation, no automatic paid fallback.
- Approved external delivery binds exact artifact hash, base revision, operation, destination, expiry and policy revision; changed artifacts need new approval.
- Durable cancellation/revoke and lease fencing; reconcile in-flight work instead of promising instant cancellation.
- Scope-filtered retrieval, provenance, retention, export/deletion and backup/restore. Provider handling and hosting operator access must be understood before activation.
- No silent automatic merge, external message, installation, purchase, calendar mutation or permanent deletion.

## Verification before deployment

Require tests for object-level authorization, symlink and path traversal, tool injection, network controls, caps, concurrent reservation/lease behavior, approval binding, revoked devices, restore and operational stop controls. Obtain an independent security review before a multi-user hosted release.

## Reporting

Do not publish secrets, private data or exploit details in public issues. Use GitHub's private vulnerability reporting if the repository has enabled it; otherwise request a private reporting channel from the maintainer without disclosing sensitive details. Do not submit real credentials or sensitive files as fixtures.
