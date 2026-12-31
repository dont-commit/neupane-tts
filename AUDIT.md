# Neupane TTS 1.5 Windows audit

| # | Dimension | Score | Key finding |
|---|---|---|---|
| 1 | Accessibility | 3/4 | Help buttons now identify their topic. Screen reader output still needs a listening test. |
| 2 | Performance | 3/4 | Downloads and hashing run on the worker. Some file status checks still happen during layout. |
| 3 | Appearance and theming | 3/4 | Light and dark setup, editor and manager checked. Windows high contrast remains unverified. |
| 4 | Platform conformance | 3/4 | Native Windows application with keyboard commands, menus, dialogs, progress and cancel. Custom egui controls need more assistive technology testing. |
| 5 | Adaptivity | 3/4 | Core actions fit at 940 × 610 and 1160 × 680. Physical mixed-DPI checks remain open. |
| **Total** | | **15/20** | **Good** |

## Platform verdict

Pass for local Windows use. The native Rust app maintains a desktop editing workflow, including keyboard shortcuts, persistent layouts, local files and a resizable timeline. Setup no longer depends on running a helper script. This is a local review of the release candidate, not accessibility certification.

## Summary

Six findings addressed in this pass. No P0 blockers observed. Two P1 issues, three P2 issues and one P3 issue were fixed. The main risks were incomplete setup and restoring a recording after a failed project switch. The [test report](TESTING.md) separates automated results from open hardware and release checks.

## Findings and resolutions

| ID | Severity | Category and evidence | Impact and change | Verification |
|---|---|---|---|---|
| 01 | P1 | Platform conformance · first launch, timeline.rs:111 and packs.rs:238 | Pocket setup required an external script and local files. Either engine can now install its dependencies before the default is saved. Local Pocket assets are read in place. | Clean download of all three packs. Existing model plus helper-only install opened Alba and saved the default. |
| 02 | P1 | Data integrity · ui.rs:320 and audio.rs:159 | A rejected project switch could still load unrelated audio. History accepted truncated WAV data. History and recovery now check switch success and validate the WAV header and frame count. | Busy-project and damaged-history regression checks passed. |
| 03 | P2 | Adaptivity · plus.rs:250 | A generic pack button below the fold reflected availability of either engine. Each pack now has its own status and a visible action at minimum width. | Fresh and configured profiles, both themes, minimum and normal widths. |
| 04 | P2 | Performance · packs.rs:51 and ui.rs:1989 | Whole-model hashing allocated hundreds of MB. Closing during transfer could leave partial files. Checks stream in bounded chunks, and closing requests cancellation before exit. | Live cancel, window close during transfer, retry, damaged file repair and modified-file removal refusal. |
| 05 | P2 | Accessibility · plus.rs:1 and plus.rs:51 | Identical question marks hid the help topic. Missing models were indistinguishable from installed options. Named controls and availability labels now give context. | Inspected help metadata and opened Pause after at compact size. |
| 06 | P3 | Appearance · timeline.rs script editor | Instruction text looked like a saved script. Placeholder text now uses the secondary theme color. | Reviewed empty and populated timeline states. |

## Patterns and strengths

Availability, repair and default selection need separate state. Keep the shared download checks, explicit model sizes and a way to open offline. Preserve the distinct lane labels, accessible text contrast and waveform alignment across light and dark modes.

## Recommended actions

1. **P2** Run `$impeccable audit` with Narrator or NVDA, high contrast and a second monitor when those environments are available. Verify focus order and spoken output during installation.
2. **P3** Run `$impeccable polish` after physical display and keyboard testing if those checks reveal visual issues.
