# ADR-0001: Distribution model — installer on legitimate Windows, no ISO

Status: Accepted (2026-12-23)

## Context

MACWIN Lite is described as a customized Windows 11 distribution. Microsoft
Windows is proprietary; redistributing a modified Windows ISO or Microsoft
binaries is not permitted.

## Decision

MACWIN Lite ships as an installer plus documented, reversible configuration
applied on top of the user's own legitimate Windows 11 installation.
Optionally, an unattended-setup answer file may assist a clean install from
the user's own media. This project builds no ISO and redistributes no
Microsoft software.

## Consequences

- Users supply legitimate Windows media and licensing.
- The build pipeline produces our desktop, apps, manifests and installer —
  not an OS image.
- Compatibility claims are limited to Windows builds we have actually tested.
