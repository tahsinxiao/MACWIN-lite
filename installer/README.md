# MACWIN Installer

Packaging for the installer that applies MACWIN Lite on top of the user's
own legitimate Windows 11 installation (ADR-0001).

Requirements when built (Stage 5):

- Creates a restore point before changes, where System Protection allows.
- Applies only components in the approved release manifest.
- Records prior state and an audit log; supports full uninstall/rollback.
- Downloads nothing unreviewed; all payloads pinned and checksummed.
- Never disables Defender, Windows Update or UAC.

No installer yet — Phase 0 is foundation and evaluation only. This project
builds no Windows ISO.
