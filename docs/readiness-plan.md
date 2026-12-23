# Readiness Plan — Phases 3 to 5 (planning only)

Status key: Implemented / CI-verified / Windows-runtime-verified /
Unverified. As of Phase 2.5: desktop implemented + CI-verified (incl.
startup smoke); GUI/hardware behavior unverified; no measurements taken.

## Phase 3 — App ecosystem
Lightweight Rust utilities only where Windows' own is heavy or missing on
low-spec hardware (candidates: file manager, text editor, image viewer).
Each app: own crate, shared macwin-core, no new deps without justification.
Risk: duplicating Windows functionality without clear benefit — gate each
app on a measured or clearly documented gap.

## Phase 3.5 — Desktop integration
Shared settings UI + config file (format/location decision required),
consistent styling, dock/launcher integration for Phase 3 apps, icons
(measured cost first). Depends on Phase 3 app boundaries.

## Phase 4 — Windows profiles
Standard + optional Ultra Lite as reversible, documented, auditable
configuration manifests (every change listed, individually reversible,
no silent service disabling, Defender/Update/UAC/recovery preserved).
Depends on config system from 3.5 and VM rollback testing.

## Phase 5 — Packaging and deployment
Legitimate Windows image servicing only (official media + answer files /
provisioning; no modified ISO redistribution without rights), installer,
recovery and rollback story. Depends on Phase 4 manifests and licensing
decision (project LICENSE still pending — required before first release).

## Order and risks
3 → 3.5 → 4 → 5. Biggest risks: unverified GUI/hardware behavior
(mitigate: checklist testing before Phase 3 scope grows), licensing,
candidate components remaining UNDECIDED until VM evidence exists.

Phase 4.0 design complete (docs/profile-architecture.md,
windows-component-classification.md, profile-tweak-evidence-register.md,
profile-validation-and-rollback.md). Implementation waits for physical
Windows validation on the Acer Aspire E1-572 and licensing decision.
