# Neupane TTS roadmap and feature tracker

**Current milestone** — The [source repository](https://github.com/dont-commit/neupane-tts) is public. The [Windows x64 release candidate](https://github.com/dont-commit/neupane-tts/releases/tag/v1.5.0-rc.2) is available for testing. [Audit](AUDIT.md) and [verification results](TESTING.md) are available. Keep device, signing and public release checks separate from the software build.

## Mac preview

- [x] Port the native editor, first-run engine downloads, CPU runtime, export helpers and data folders to Apple silicon. See the [Mac guide](MACOS.md).
- [x] Package a DMG with an Applications shortcut, ad hoc signature, license notices and SHA-256 file.
- [x] [Verified the mounted app](https://github.com/dont-commit/neupane-tts/actions/runs/53332988279) on Apple silicon, including the first-run window, downloads, both engines, all 54 Kokoro voices, captions and audio exports. [Download the Mac preview](https://github.com/dont-commit/neupane-tts/releases/tag/mac-preview-1).
- [ ] Test playback on speakers and headphones, audio device changes, VoiceOver, display scaling and app upgrades on another Mac.
- [ ] Evaluate Developer ID signing and notarization before a stable Mac release. Intel Macs remain untested.

## Public repository preparation

- [x] Publish an independent, reviewed source tree. Exclude local history, build output, machine details, diagnostics and private data.
- [x] Credit pguso/kokoro and document creator workflows and licensing.
- [x] Verify a clean Windows MSVC build, library tests and desktop checks on hosted Windows runners. See [the workflow](https://github.com/dont-commit/neupane-tts/actions/runs/52906574683).
- [x] Check repository visibility, privacy, documentation links and public checkout.

## V1.5 · Setup and release audit

- [x] Install Kokoro or Pocket TTS from first launch, including the Pocket CPU helper and Alba.
- [x] Verify, cancel and retry downloads. Reuse local models without modifying external Pocket files.
- [x] Review editing, rendering, playback and error handling. Check light, dark and compact layouts.
- [x] Rewrite GitHub setup instructions and review what ships in each archive.
- [x] Exercise clean installs, speech, exports, the CLI, local API and Windows packaging.

## V1.4 · Neupane TTS

- [x] Default to a timeline with per-voice lanes, real waveform peaks, adjustable zoom, snapping, playback mute and a caption track.
- [x] Keep the full script editor under View, alongside the existing voice, project, caption, mastering and batch tools.
- [x] Add a first-launch engine choice for new projects, and keep the ability to switch on individual clips.
- [x] Follow the Windows theme by default. Retain manual light and dark settings.
- [x] Introduce the water icon, square play button and inline Pause after help.

## V1.3 additions

- [x] K01 Detect and synthesize with a local audio.cpp Pocket TTS English Q8_0 model and Alba embedding.
- [x] K02 Explain technical settings inline using question-mark buttons.
- [x] K03 Verify the combined build, export samples and package the source and native Windows binaries.

**Engine coverage** — Tested Pocket TTS with Alba, three Kokoro model variants, nine language settings, weighted voice presets and automation.

[User guide](RUNNER.md) · [Test results](TESTING.md) · [Build instructions](BUILD.md) · [Native app source](src/bin/runner)

## Recommended next phase

**Local V1.3 verification** — All nine installed desktop checks and 40 library tests passed. Verified all four speech models, optional helper installation, endpoint responses, estimate limits, portable data, native layouts and all 18 audio export combinations. Built the unsigned setup, portable and source archives in `dist/V1.3`. Public distribution is pending.

**Next, complete physical-device and accessibility testing before recommending the Windows binaries for general use.** Use R01–R12 for public release readiness. The creator workflow below is the regression checklist for future builds.

| Order | Milestone | Work | Acceptance test |
| --- | --- | --- | --- |
| 1 | V1 release | R01–R06 | A fresh Windows user installs, generates, exports and reopens a project offline after initial setup. A clean build passes CI. |
| 2 | V1 release | R07–R12 | A reviewer can reproduce the build, check the download, hear a sample and report an issue. Publish only with maintainer approval. |
| 3 | V1.1 | E01–E04 | Undo a block deletion, recover an interrupted draft and see which blocks need rendering. |
| 4 | V1.1 | T01–T04 | Audition two readings, lock the preferred take, edit another line and verify locked audio is unchanged after reopening. |
| 5 | V1.1 | V01–V04 | Find a voice, compare it with another and reuse the saved blend in a different project. |
| 6 | V1.1 | C01–C05 | Export a complete track, numbered clips and matching captions to one folder. Verify timing in a video editor. |
| 7 | V1.1 | Q01–Q05 | Render a 30-minute script, cancel, resume and retry a failed file without losing finished work. |
| 8 | V1.2 | S01–S07 | Import and edit multiple scripts, preview the reading and verify source captions and breaks. |
| 9 | V1.2 | A01–A08 | Compare a raw and mastered take, verify levels and export the required sample rates and channels. |
| 10 | V1.2 | P01–P08 | Restore a portable project, render multiple voices and verify native navigation, scaling and diagnostics. |

**Next verification priority** — Restore a portable project on a second computer, then validate Narrator, monitor changes and notification delivery.

**Status rules** — Checked items are present in the local candidate. Unchecked items are open. **Partial** means a narrower implementation exists. **Experimental** means the feature works on the test device but needs broader testing. A checked implementation does not imply public release. Keep IDs stable, update the checkbox in the same change as the feature and add verification evidence to [TESTING.md](TESTING.md). Phase assignments are recommendations.

## 1.5.0 RC 2 · Timeline playback

- [x] Put **Listen during generation** beside **Script view** and share the saved setting with Audio.
- [x] Route Pause, Resume and Ctrl+Space to live audio, including before the first chunk and after rendering finishes. Keep job pause and cancellation separate.
- [x] Show the light Timeline with live listening enabled at the top of the README. Keep the dark screenshot linked.

## Public release checklist carried forward from V1

- [x] R01 Build and test the Windows application with MSVC. The [hosted Windows job](https://github.com/dont-commit/neupane-tts/actions/runs/52906574683/job/163793705731) passed setup, imports, downloads, CPU speech, exports, automation, packaging and installation. Windows and Ubuntu library checks passed. See the [macOS library job](https://github.com/dont-commit/neupane-tts/actions/runs/52906574683/job/163793705634) for its independent result.
- [ ] R02 **Partial** — The V1.5 portable build rendered offline with one voice and INT8. The hosted runner also exercised the installer. The isolated installer passed a clean install, in-place update, user data retention, shortcut creation, executable hash matching and automation checks. Test normal installer launch, Start menu shortcut, portable ZIP, update and removal on a clean second Windows machine. The isolated installer test skipped automatic launch.
- [ ] R03 Run a clean first download, interrupt and repair it, then launch offline. Check missing runtime, low disk space and unwritable paths. Completed a clean network install of the FP32 model, all 54 voices, Pocket English, Alba, audio.cpp and the language pack. Cancelled the FP32 transfer from first launch and closed the app mid-download from Engine. Neither left partial files. Retried and repaired an individual voice. Missing runtime and unavailable output paths returned useful errors. An existing file and a blocked destination stayed intact. Disk exhaustion remains untested.
- [x] R04 Tested long scripts, repeated project switching, forced exit, stale previews, unusual imports and batch filename collisions. Confirm original files survive. Project replacement is now guarded while a worker is active and history rejects truncated WAV files. Long assembly and preflight collision checks passed. An isolated abrupt exit preserved the draft, showed the recovery prompt on restart and retained the original script after a clean exit. Four switches left the original projects intact. Copied files use their modification time when a generated timestamp is absent.
- [ ] R05 Verify native file pickers, scaling at 100/125/150/200%, keyboard navigation, sleep and resume, audio device changes and playback with no device. Checked native layouts at minimum width and in larger preview windows with requested 125%, 150% and 200% app zoom. Physical display and audio changes remain manual.
- [ ] R06 Compare CPU and DirectML cold and warm starts, memory, real-time factor and audio quality on additional hardware. Publish measured requirements and troubleshooting steps. Record only hardware-independent validation in the public report. See TESTING.md.
- [x] R07 Review source licenses and attribution. See [licensing](LICENSING.md). Checked the notices and source files in the RC 2 package. Repeat for each release.
- [x] R08 Prepare a public repository with upstream attribution, contribution guide, issue templates, security reporting instructions and a link to this roadmap.
- [x] R09 **Automation implemented** — Automate tagged builds, artifact upload, source ZIP and checksum verification. Tag workflow added. Hosted execution is tracked under R01.
- [x] R10 Decide signing policy. Sign and verify the installer and executables if credentials are available, or disclose unsigned status and Windows warnings. RC 2 is unsigned. See RUNNER.md for verification and warning guidance.
- [x] R11 Link the GitHub Releases page, creator workflow, Windows prerequisites, screenshots, voice samples and a two-speaker example. The README includes direct installer and portable ZIP buttons, checksums and source.
- [ ] R12 **Partial** — Published RC 2 as an unsigned preview and verified all four downloads without signing in. Complete the remaining device and accessibility checks before a stable release. Community promotion requires its own review and approval. Show setup, blending, multi-speaker editing, one-line regeneration and subtitle export.

## V1.1 creator workflow (22/22 implemented)

**Work log** — Implemented schema migration, project recovery, takes, voice management, sentence rendering and persistent queue controls. See [verification results and outstanding checks](TESTING.md).

- Legacy project round-trip, duplicate ID handling, basic undo and redo, voice filtering and preset serialization passed the first creator checks.

- Verified take selection, locked audio after disk reload and cache clearing, speaker changes, sample-based sentence cues, Unicode captions, clip packages and collision refusal. The queue test retried only the failed file and skipped existing outputs.

- Forced exit during a paused render produced a recovery prompt. Resuming reused both completed blocks. Verified native voice browsing and favorites, progress, elapsed time and time remaining.

- Verified Add → Undo → Redo against the saved draft, Unicode cursor edits, lock protection, clip filename collisions, playback highlighting and consistent 5.60 s timing across Studio, Timing and the player. Batch and caption export remember an audio format independently of the player.

- A 16 MB track limit rejected oversized audio. With the standard limit, 838 cached blocks produced a 1,801.4 s WAV and SRT. Retention removed old history and kept the active project and saved takes.

- The isolated V1.1 installation passed all eight runner checks, including all 54 voices and experimental DirectML. The portable ZIP passed the editor check. All 40 library tests passed. FFprobe matched the sentence timestamps across SRT, WebVTT and JSON.

### Editing and recovery

- [x] E01 Add persistent block IDs, project schema versions and migration tests for V1 JSON and drafts.
- [x] E02 Add project-wide undo and redo for text, settings, split, merge, delete, duplicate and reorder. Keep editor shortcuts consistent.
- [x] E03 Extend autosave with versioned recovery, crash detection and a restore prompt. Preserve malformed drafts for recovery.
- [x] E04 Show per-block duration, cached, changed, queued, rendering, failed and approved states. Distinguish a preview from the last full render before export.

### Takes and selective rendering

- [x] T01 Keep multiple takes per block with the exact voice, blend, speed and dictionary used.
- [x] T02 Compare takes A/B on the same line, select a winner and restore an earlier take.
- [x] T03 Lock approved takes. Require an explicit unlock before replacement, including bulk settings changes. Preserve locked audio when clearing cache.
- [x] T04 Drag blocks to reorder them. Provide keyboard movement and insert, split and merge at the cursor. Preserve IDs and selected takes where possible.

### Voice library

- [x] V01 Add searchable voice browsing with origin, accent and gender filters. Display supported pronunciation languages separately.
- [x] V02 Add favorites, recently used voices and a common audition sentence for side-by-side comparisons.
- [x] V03 Name and save reusable voice and blend presets. Import, export and rename them independently of projects.
- [x] V04 Add named speakers and reusable dialogue assignments across blocks. Change a speaker globally while respecting locks.

### YouTube exports

- [x] C01 Add sentence-level cue generation and an editable caption preview. Measure timing against generated speech and preserve original dictionary spellings.
- [x] C02 Export WebVTT and timestamp JSON alongside SRT. Validate monotonic timings, line breaks, Unicode and pause gaps.
- [x] C03 Export the full track, captions and numbered block clips together. Support selected blocks or ranges and preview filenames.
- [x] C04 Add a target-duration calculator, suggested speaking rate and Shorts timing warnings. Show measured versus estimated duration.
- [x] C05 Highlight the playing block or sentence, start playback there, and add stop, volume, keyboard shortcuts and five-second jumps.

### Long renders and batch work

- [x] Q01 Add completed percentage, elapsed time and remaining-time estimate to existing block and file progress.
- [x] Q02 Add pause and resume at chunk boundaries. Persist queue state and recover interrupted jobs without rerendering valid work.
- [x] Q03 Add per-file status, retry failed items, skip completed outputs, reorder pending jobs and show an export summary.
- [x] Q04 Persist the last export folder and format. Add filename templates, collision previews and Open output folder.
- [x] Q05 Display cache and history disk usage. Set retention and memory limits, protect active projects and test long-form performance.

## V1.2 production features

**Work log** — 23 tickets. Native Windows and offline CPU remain the defaults.

- CPU checks passed for literal replacement and undo, locked lines, speech cleanup, spelling, dictionary precedence and ambiguous dates. The audio test verified a 400 ms pause and a two-second scene break.

- Tested drop import operations and markup-free pauses. Compared Ogg Vorbis with AAC in M4A using local encoders. See [codec evaluation](CODECS.md).

- Production tests covered all four mastering presets and 18 export combinations, structured documents, chapter text, portable archives and multi-voice files. Native review verified the repaired picker, project rows, light controls and shortcut layout.

- Tested range playback and looping, layout persistence and fallback from an off-screen position. Captured the native interface at 100%, 125%, 150% and 200% renderer scale. Windows UI Automation exposed labeled controls and text contrast checks passed. Physical monitor changes and narrated output remain separate checks.

- The installed build passed all nine checks, including CPU, DirectML and 54 voices. The portable build passed the editor and window checks. Independent decoding verified 18 audio combinations and all four presets. See [TESTING.md](TESTING.md).

### Script preparation

- [x] S01 Find and replace across blocks with match previews, case options and undo.
- [x] S02 Spell checking, adjustable text size, character count and an optional fullscreen writing mode.
- [x] S03 Drag and drop text files and supported documents. Offer append versus replace.
- [x] S04 Preview text cleanup before applying. Strip URLs, Markdown syntax, unwanted symbols and repeated whitespace without changing source captions.
- [x] S05 Expose number, currency, date and acronym pronunciation rules with before/after previews. Test ambiguous cases and dictionary precedence.
- [x] S06 Insert timed inline pauses and scene breaks independently of block-end pauses. Keep markup out of spoken words and subtitles.
- [x] S07 Improve PDF reading order, DOCX lists/tables and EPUB spine handling. Identify scans and protected files clearly.

### Playback and audio processing

- [x] A01 Add independent listening speed, loop selection, waveform zoom and range markers.
- [x] A02 Stream generated chunks into playback while later blocks render. Keep offline export deterministic.
- [x] A03 Trim excessive silence, control leading and trailing silence and add fades. Recalculate caption offsets after processing.
- [x] A04 Add measured loudness normalization, true-peak limiting and an optional compressor. Show levels before and after processing.
- [x] A05 Save tested YouTube, podcast, audiobook and Shorts processing presets. Allow bypass and comparison with raw output.
- [x] A06 Add 44.1 and 48 kHz resampling, mono/stereo output and selectable compressed bitrates. Preserve 24 kHz mono as the native option.
- [x] A07 Evaluate OGG and M4A encoding, dependency licenses, packaging cost and compatibility.
- [x] A08 Add automatic chapter markers, editable chapter names and YouTube timestamp copy.

### Projects, batch and interface

- [x] P01 Add project rename, duplicate, search, pin and recent-project sorting.
- [x] P02 Pack and restore portable projects with selected takes, source text, settings and a verified manifest. Clean-directory restore passed. See V12a for the second-computer check.
- [x] P03 Add folder import, multiple voices per input, background queue controls and optional Windows completion notifications.
- [x] P04 Add light and system themes, compact mode, resizable panes, collapsible navigation and a distraction-free editor.
- [x] P05 Remember window position, dimensions and workspace layout. Test monitor changes and high-DPI scaling.
- [x] P06 Add accessible labels, keyboard focus indicators, navigation, shortcut help and tooltips. Verify contrast and the Windows UI Automation tree. See V12b for spoken output.
- [x] P07 Polish onboarding, empty states, vector icons, Explorer icon, subtle transitions and reduced-motion behavior.
- [x] P08 Make errors actionable with inline recovery options and copyable diagnostics. Avoid including scripts in diagnostic bundles.

### V1.2 verification still needed before stable release

- [ ] V12a Transfer a .kokoro archive to a second Windows computer, restore it and listen to approved takes there. The local test used an isolated directory with independent audio files.
- [ ] V12b Verify actual speech and navigation with Narrator or NVDA. The Windows UI Automation tree and contrast checks passed locally.
- [ ] V12c Physically disconnect a secondary monitor, switch between different Windows display scales and test notification delivery with Windows Do Not Disturb on and off. Local checks used an invalid saved monitor position and application scaling.

## Later research and platform work

- [ ] F01 **Partial** — Add full multilingual phonemization, language selection and native-speaker quality checks. Loading a voice pack alone does not establish language support. V1.3 rendered all nine language settings. Experimental Japanese requires kana. Native review is pending.
- [x] F02 Add FP16 and INT8 model variants alongside FP32. Verify model signatures, checksums, voice compatibility and per-model performance. All three pinned model files passed a CPU speech probe. See TESTING.md for first and repeat render times.
- [x] F03 Add an in-app model and voice manager with custom directories, selective downloads, storage estimates, repair and removal. Verified an interrupted voice download, retry, repair, safe deletion and rejection of an unknown catalog entry in isolation.
- [x] F04 Support weighted blends of more than two voices, random blends and comparison across custom presets. Three-way interpolation and saved project round trips passed.
- [ ] F05 Add optional word-level alignment and word timestamps. Benchmark accuracy before offering karaoke captions. Added energy-guided estimates within sentence boundaries. The isolated three-boundary fixture measured 45–75 ms absolute error. Continuous-speech alignment remains unverified. No karaoke accuracy claim.
- [x] F06 **Experimental** — Broaden DirectML compatibility, show actual backend and fallback errors, and evaluate optional CUDA builds. FP32 DirectML ran locally. INT8 on a GPU request displayed the CPU fallback. CUDA needs a separately built runtime and suitable hardware.
- [x] F07 Add built-in benchmarks, CPU/RAM monitoring, real-time factor and diagnostics export.
- [x] F08 Extend the speech CLI to projects, batches and export flags. Offer an opt-in localhost API and optional OpenAI-compatible speech endpoint. Tested batch collisions, project export, WAV and MP3 responses, local authentication and browser-origin rejection.
- [x] F09 Add a self-contained portable data mode. Enabled from Engine. Verified offline INT8 with one voice and app-local data. LocalAppData remains the default.
- [x] F10 Assess Linux and macOS ports, native packaging, fonts, audio, model loading and CI separately. See [assessment](PORTABILITY.md).

## Implemented baseline

### Native editor and synthesis

- [x] B01 Native Windows Rust and egui app with a dark theme, waveform logo, script workspace, voice panel and playback strip.
- [x] B02 Local CPU inference using FP32 model.onnx, configurable threads and a warm model reused between renders.
- [x] B03 Automatic model and voice downloads, SHA-256 verification, repair and optional asset/data directory environment variables.
- [x] B04 Offline synthesis after setup, no telemetry, no browser and no local web server.
- [x] B05 All 54 named voice packs rendered short samples. English-focused pronunciation remains the supported baseline.
- [x] B06 Voice previews, selected-text previews, two-voice percentage blending and per-block voice, speed and pause.
- [x] B07 Experimental DirectML session and validated graph adaptation. Tested on one machine.
- [x] B08 Script editor, word count, estimated duration, Ctrl+Enter generation and Ctrl+S project saving.
- [x] B09 Basic TXT, Markdown, DOCX, EPUB and text-PDF import with native file dialogs.
- [x] B10 Project pronunciation dictionary with case-insensitive substitutions and original caption text.

### Blocks, projects and output

- [x] B11 Split pasted paragraphs, add, duplicate, delete, merge and move blocks. Apply voice settings to all blocks.
- [x] B12 Multi-speaker narration, single-block rerender, cached speech reuse and combined output.
- [x] B13 Background generation with block/file status and cancellation between chunks.
- [x] B14 Project JSON save/open, new projects, automatic local drafts, project snapshots and generation history with audio restore.
- [x] B15 Waveform playback, pause and click-to-seek.
- [x] B16 Peak normalization to approximately −1 dBFS. Loudness normalization remains open in A04.
- [x] B17 WAV, MP3 and FLAC export at 24 kHz mono. WAV and FLAC decoded to identical PCM in the local test.
- [x] B18 SRT export with one cue per block from actual audio lengths and pauses.
- [x] B19 Multi-document batch rendering with destination selection, numbered files, matching SRT, collision protection and error logs.
- [x] B20 Open local data directory and manually clear cached blocks.

### Distribution and development

- [x] B21 Local Windows installer, portable ZIP, source ZIP, checksums and sample audio/captions.
- [x] B22 User guide, build instructions, screenshot, test report, license and attribution files.
- [x] B23 Basic speech CLI, verification commands and a Windows CI workflow definition.
- [x] B24 Local checks for editing, imports, CPU, GPU, voices, cancellation, cache, history, export and isolated installation.

## Evidence to update after each milestone

- [Editor and playback](src/bin/runner/ui.rs) · [Projects and imports](src/bin/runner/data.rs) · [Audio and captions](src/bin/runner/audio.rs)
- [Rendering and asset setup](src/bin/runner/engine.rs) · [Verification cases](src/bin/runner/check.rs) · [Test commands](tools/check.ps1)
- [Creator workflow](src/bin/runner/workspace.rs) · [Voice library, captions and batch](src/bin/runner/pages.rs) · [Build workflow](.github/workflows/rust.yml) · [Release packaging](tools/package.ps1) · [Known test limits](TESTING.md)
