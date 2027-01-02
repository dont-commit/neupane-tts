# Neupane TTS 1.5 verification

## macOS preview 1

The [Apple silicon run](https://github.com/dont-commit/neupane-tts/actions/runs/53332988279) built the release from [1d3ccc2](https://github.com/dont-commit/neupane-tts/commit/1d3ccc278f02fbb7213c6fd8f037039bfe574119) and tested the mounted DMG on a hosted Mac.

- Verified the disk image checksum, arm64 binaries, ad hoc app signature and a visible 1024 × 674 first-run window.
- Tested interrupted downloads, retry and repair, both model installations, all 54 Kokoro voices and the language helper. The CLI rendered non-silent Pocket and Spanish WAV files at 24 kHz.
- Passed editor, playback buffering, pause and resume during generation, batch, recovery, history, caption, loudness and export checks. The system audio utility parsed the exported MP3.
- The [Mac guide](MACOS.md) covers installation, source builds and manual checks. The automated tests did not assess sound through a device, Gatekeeper behavior after browser download, VoiceOver or Retina appearance.

## Windows x64

Windows x64 release candidate. See the [native audit](AUDIT.md) and [remaining release checks](ROADMAP.md). The UI preview uses a separate feature build. The release EXE omits its input and screenshot hooks.

| Coverage | Local result |
|---|---|
| Library | All 40 library tests passed with default features disabled. |
| First launch | A clean isolated profile downloaded and verified the Pocket English model, Alba, audio.cpp, eSpeak NG, Kokoro FP32 and 54 voices over the network. The release binary reverified the files. A separate first launch reused the existing local Pocket files and fetched only the helper. |
| Failure paths | Cancelled a live Kokoro download and closed the app during a second download. Both removed temporary files. Selective voice retry, repair, protected deletion and invalid catalog IDs passed. |
| Native windows | Checked the first-run, Engine, Script and Timeline views at 940 × 610 and larger. Verified light and dark appearance, playback position, stop, Pause after help and a mixed-engine five-clip project. Captures of a hidden preview could hit a zero-width OpenGL readback error. Captures passed with a visible, sized window. This capture hook is absent from the release build. |
| Editing and recovery | Passed editing, busy-project guard, autosave, damaged draft recovery, truncated WAV rejection, history, undo, takes, speaker changes, caption and archive checks. Document fixtures covered TXT, Markdown, DOCX, PDF and EPUB. |
| Speech | All 54 Kokoro voices, FP32, FP16, INT8, Pocket Alba, nine language settings and weighted mixing passed. GPU-requested rendering and INT8 CPU fallback passed. A GPU request alone does not prove hardware acceleration. |
| Production | Independently decoded all 18 combinations of WAV, FLAC and MP3 at three sample rates and two channel counts. WAV and FLAC matched sample for sample. Checked MP3 bitrates and four loudness presets. The long run assembled 838 cached blocks into 1,801.4 seconds. This measures cache reuse. |
| Packaging and automation | Isolated installer, shortcut, executable hash, portable INT8 rendering with one voice, missing runtime and invalid output path passed. Tested batch collisions, CLI validation, stereo WAV, VTT, word timings, loopback authentication, origin rejection, health and WAV/MP3 responses. |

An isolated forced exit left the saved script intact. Reopening showed the recovery prompt and a clean exit retained the original draft byte for byte. These checks do not cover hardware removal or power failure.

## Live listening in RC 2

The editor check uses a rodio queue without a playback device. It pauses before the first audio arrives, queues two chunks, completes generation while paused, resumes audible samples from the queue, stops and checks cancellation. The native preview showed the new Timeline control, paused and resumed listening, then returned to normal transport after Stop. The setting persisted across shutdown. The control fits at 940 × 610 and 1160 × 680.

## Hosted verification

The [Windows MSVC job](https://github.com/dont-commit/neupane-tts/actions/runs/52906574683/job/163793705731) built the native app from a clean checkout. Document import, model downloads, repair, generation, export, CLI, local API, packaging and isolated installation passed. The library passed on Windows and Ubuntu. The Ubuntu job also checked system eSpeak and the bundled pronunciation feature. The [macOS library job](https://github.com/dont-commit/neupane-tts/actions/runs/52906574683/job/163793705634) is separate from Windows packaging. Only Windows is a desktop target.

## Windows x64 preview

The [tagged MSVC build](https://github.com/dont-commit/neupane-tts/actions/runs/52917658470/job/163829969092) produced the [1.5.0 RC 2 downloads](https://github.com/dont-commit/neupane-tts/releases/tag/v1.5.0-rc.2). The binaries are unsigned.

- Checked the three packaged files against SHA256SUMS.txt. Compared every file in the source ZIP with its Git blob at the tag. Verified the portable ZIP contains the expected executables, license notices and rebuild sources.
- Tested a clean install and an update in an isolated profile, including shortcut creation, executable matching, editor checks and data retention. Rendered speech using Kokoro FP32 and Pocket TTS from the extracted ZIP.
- Downloaded the installer, portable ZIP, source ZIP and checksum file without signing in. All four SHA-256 hashes matched both the build artifacts and GitHub’s asset digests.

## Public checkout and distribution

A fresh anonymous clone reproduced the expected Git commit. All tracked files passed the source inventory check. The checked-in images show only the application and demonstration text. The example audio uses generated speech and canonical PCM WAV headers with no extra metadata. Local binaries, build logs, profiles, workspace paths and developer Git history are excluded.

- Compared all 101 files in the source ZIP against the clean checkout. All matched, and SHA-256 checks passed for the three packaged files.
- Checked the Windows ZIP for the CMUdict acknowledgement, runtime notices, four font notices, additional parser and pronunciation licenses, encoder sources and six MPL source trees. No optional voice packs, model weights or helper runtimes were included.
- Rebuilt the separate MP3 helper from the package rebuild directory and decoded its sample as 24 kHz mono MP3.
- Tested isolated installation and an in-place update. The shortcut, executable hash and user data marker survived. The portable archive rendered with just INT8 and one voice. A missing runtime, blocked destination and existing output failed without replacing the original file.
- Repeated project switching preserved both inputs. Copied project names containing a dash keep their full title. The date falls back to file metadata when a generated timestamp is absent.
- The release editor disables ambient system eSpeak for English. CI exercises the built-in path, optional bundled pronunciation and a separate system eSpeak test. The punctuation regression checks that generated phonemes do not add punctuation to the script.

For reproduction, use [the Windows build checks](BUILD.md#verification).
