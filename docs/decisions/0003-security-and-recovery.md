# ADR-0003: Windows security and recovery are non-negotiable

Status: Accepted (2026-12-23)

## Decision

The following are preserved in every MACWIN Lite profile, including any
future Ultra Lite profile:

- Microsoft Defender and Windows Security
- Windows Update
- UAC
- Drivers, networking, audio
- Windows recovery environment and restore points
- Win32 application compatibility

Prohibited by default: disabling security features, blind service removal,
irreversible component purging, executing unreviewed remote scripts, and
replacing Explorer before a tested recovery path exists.

Every configuration change must record the prior state, write an audit log
entry, and support per-component rollback. Customized setups are tested in a
VM before physical installation, with a known-good backup/rollback route.
