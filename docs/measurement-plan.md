# Resource Measurement Plan

Status: methodology only. **No MACWIN measurements exist yet** — every figure
below is a target or a method, not a result. Results are recorded in
`docs/compatibility.md` with hardware, Windows build and raw numbers.

## What we measure (per component, idle and under light use)

- Working set and private bytes (Task Manager "Details" / `Get-Process`)
- CPU time over a fixed idle window (background activity)
- Startup time: process start → first window visible
- Disk activity at idle (should be zero for the shell)

## Method

1. VM or physical target-class machine (older i3/i5, 4 GB and 8 GB
   profiles, HDD and SATA SSD, Intel iGPU). Record exact hardware + Windows
   build.
2. Clean boot, sign in, wait 5 minutes for Windows background work to settle.
3. Baseline: record Explorer working set/private bytes/CPU for reference.
4. Launch the MACWIN component; sample every 10 s for 5 min idle with
   `scripts/measure.ps1`; repeat 3 times; report median + range, never a
   single best run.
5. Light-use pass: open/close launcher, switch windows, 2 minutes.
6. Compare against budget targets (below) and against baseline. Publish raw
   CSV alongside any summary.

## Budget targets (design goals, NOT measured results)

| Component | Idle private bytes target | Idle CPU target |
|---|---|---|
| Shell process | ≤ 40 MB | ~0% (message-driven) |
| File manager (open) | ≤ 80 MB | ~0% idle, no background indexing by default |
| Settings (open) | ≤ 60 MB | ~0% idle |

If a component misses its budget on target hardware, that is recorded as a
finding, not hidden — budgets change only by documented decision.
