# Self-hosted Acer runner setup (one-time, on the Acer)

1. GitHub repo > Settings > Actions > Runners > New self-hosted runner >
   Windows x64. Follow GitHub's official commands there (registration
   token shown only in that UI — never commit or share it).
2. Add label `macwin-builder` (runner also gets self-hosted/Windows/X64).
3. Prerequisites: C:\MACWIN layout per docs/acer-execution-checklist.md,
   ADK Deployment Tools (oscdimg on PATH), >=4x WIM free disk, runner
   started from an elevated PowerShell so DISM servicing can run.
4. First copy docs/workflows/build-iso.yml to .github/workflows/build-iso.yml
   via GitHub web UI (Muse's GitHub App cannot write workflows).
5. Verify: Settings > Actions > Runners shows Idle/green.
6. From phone: Actions > build-iso > Run workflow > VALIDATE first.
   BUILD only when ready: mode=BUILD, confirmation=CONFIRM_BUILD,
   branch=main. ISO stays at C:\MACWIN\MACWIN-UltraLite-v0.1.iso;
   artifacts contain logs/CSVs/ISO size+SHA-256 only.
7. Safety: keep runner offline except during builds; it executes repo
   code with admin rights. BUILD is workflow_dispatch + main + exact
   confirmation only; no PR path reaches it.
8. Remove afterward: stop runner (Ctrl+C / uninstall service), then
   Settings > Actions > Runners > Remove.
