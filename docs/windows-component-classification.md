# Windows Component Classification — Phase 4.0

KEEP: Defender/Windows Security, Windows Update/servicing, UAC/account
security, WinRE/recovery, drivers/device management, networking, audio,
display, input. Reason: security, servicing or basic function; removal
is REJECT in all profiles.
KEEP_DEFAULT: Search/indexing, storage/memory/power management defaults,
Explorer shell. Reason: behavior is load-bearing; change only with
measured evidence (then PROFILE_CANDIDATE).
OPTIONAL (safe opt-in, documented Windows settings): visual effects/
animations, transparency, startup apps user controls, background app
permissions, gaming/consumer features toggles, telemetry level within
Windows' own supported options.
PROFILE_CANDIDATE (evidence + compatibility testing required): indexing
scope, delivery optimization, prefetch/sysmain behavior on HDD vs SSD,
power plans on old laptops.
REJECT: disabling Defender/Update/UAC, removing WinRE, blanket service
disabling, component-store stripping, registry "cleaners", remote scripts.
No blanket service disabling or component removal in either profile.
