# Windows Configuration Profiles

Profiles are declarative manifests describing documented, reversible Windows
configuration changes. They are **not** debloating scripts.

Rules for every profile entry (ADR-0003, ADR-0004):

- States exactly what changes, why, and the prior/default value.
- Records prior state at apply time; writes an audit log entry.
- Supports per-entry rollback.
- Never disables Defender, Windows Security, Windows Update or UAC.
- Never downloads or executes remote code.
- Tested in a VM before physical hardware.

No profile entries exist yet. The Standard profile is Stage 4 work, informed
by reference research (e.g. WinUtil's Standard preset) but implemented and
tested by this project.
