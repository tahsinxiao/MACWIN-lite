# Acer execution checklist — first Ultra Lite ISO (Phase 5.1)

Prerequisites: Windows ADK Deployment Tools (oscdimg on PATH — check
`oscdimg /?`), C:\MACWIN with install-base.wim + install.wim +
iso-source\ (boot\etfsboot.com, efi\microsoft\boot\efisys.bin, sources\),
free disk >= 4x install.wim size, elevated PowerShell for -Apply,
repo cloned/updated on the Acer.

1. SelfTest: `.\scripts\image\Build-MacwinImage.ps1 -SelfTest`
   Expect: SelfTest OK. Stop on any throw.
2. Dry-run: `.\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN -MakeIso`
   Review planned removals/tweaks against apps.txt; nothing is modified.
3. Apply (no ISO yet):
   `.\scripts\image\Build-MacwinImage.ps1 -WorkDir C:\MACWIN -Apply`
   Check logs\: build log, apps-before/after CSVs, removal summary,
   verify-remount line. Backup install.wim.bak-<stamp> exists.
4. ISO: re-run with `-Apply -MakeIso` only after step 3 reviewed.
   Note: this re-applies the manifest (idempotent: already-removed apps
   are skipped) and stages with backup before oscdimg.
5. Boot-test ISO in a VM first (UEFI), then Acer. Verify Defender,
   Firewall, Update, UAC, networking, drivers, Store, WinRE.
6. Report: send logs + CSVs + photos of failures; originals unedited.

Rollback at any point: restore install.wim from its .bak-<stamp> copy,
or from install-base.wim. Never edit install-base.wim.
