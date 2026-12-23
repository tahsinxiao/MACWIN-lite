# Compatibility Matrix

Only observed results are recorded here. Empty means untested — not
"probably works".

| Windows build | Hardware | Profile | Result | Date | Notes |
|---|---|---|---|---|---|
| — | — | — | Not tested yet | — | Windows runtime and hardware testing outstanding (ADR-0005) |

## Target tiers (design targets, not tested claims)

| Tier | Hardware | Design approach |
|---|---|---|
| 4 GB RAM, older i3 | Ultra-conservative profile; minimal startup; opaque UI; no continuous indexing/animation |
| 8 GB RAM, older i3/i5 | Primary development target; balanced profile, selected visual effects |
| 16 GB+ | Optional premium effects; low-overhead baseline preserved |
