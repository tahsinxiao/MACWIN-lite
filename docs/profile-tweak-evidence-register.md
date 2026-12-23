# Tweak Evidence Register — Phase 4.0

All benefits UNMEASURED hypotheses until the validation session
(Acer Aspire E1-572, Intel HD 4400; exact RAM/storage/Windows build
unknown until measured). Confidence: Low for every entry below.

| id | Profile | Mechanism (documented Windows setting) | Expected benefit | Risks/side effects | Rollback | Validation |
|---|---|---|---|---|---|---|
| std.visual-effects | Standard | Settings > Accessibility > Visual effects / performance options | Less iGPU/CPU work | Plainer UI | Restore prior setting | Before/after measure.ps1 + responsiveness notes |
| std.startup-review | Standard | Settings > Apps > Startup (user-chosen only) | Faster sign-in, less RAM | User may disable needed app | Re-enable in same UI | Boot-to-desktop timing |
| std.background-apps | Standard | Settings > Apps > background permissions | Less idle CPU/disk | Delayed notifications | Restore permission | Idle measurement |
| ultra.indexing-scope | Ultra Lite | Indexing Options scope reduction | Less HDD activity | Slower search outside scope | Restore locations | Disk activity + search test |
| ultra.transparency-off | Ultra Lite | Settings > Personalization > Transparency off | Less compositor work on HD 4400 | Visual only | Toggle back | Idle GPU/CPU observation |
| ultra.power-plan | Ultra Lite | Documented power plan choice | Responsiveness vs battery tradeoff | Battery life | Restore plan | Battery drain + responsiveness |

Compatibility: Windows 11 documented settings; verify per build.
Security/recovery impact: none of the above touches Defender, Update,
UAC, drivers or WinRE. Anything beyond this register needs its own
evidence entry before inclusion.
