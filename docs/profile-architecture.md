# Profile Architecture — Phase 4.0 design (no engine yet)

Reuse: macwin-core settings pattern (versioned, defaults on invalid),
measurement plan, validation guide. Missing: manifest parser, apply/
verify/rollback engine, backup store — all future, gated on validation.

## Manifest
Declarative TOML, schema-versioned like settings v1 (unknown version =
refuse, never partially apply). Each tweak: stable id (`std.startup-trim`),
profile, category, mechanism, rationale, compatibility, security impact,
rollback, validation. Dependencies/conflicts declared by id; engine
(future) must reject conflicting selections before applying anything.

## Lifecycle (designed, not implemented)
preview (show every change in plain language) → backup current values →
apply → verify each tweak took effect → record applied manifest + backup
under %APPDATA%\MACWIN\profiles\ → rollback restores backup exactly →
reset = rollback all + delete profile state. Per-user tweaks need no
admin; machine-wide tweaks require explicit elevation prompt per session,
never silent. Unsupported Windows build/OEM variance: tweak is skipped
with a stated reason, profile continues. Default profile: Standard;
Ultra Lite opt-in; per-tweak user overrides always win.
