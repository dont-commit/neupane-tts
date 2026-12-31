# Neupane TTS 1.5 verification

Windows x64 release candidate. See the [native audit](AUDIT.md) and [remaining release checks](ROADMAP.md). The UI preview uses a separate feature build. The release EXE omits its input and screenshot hooks.

| Coverage | Local result |
|---|---|
| Library | All 40 library tests passed with default features disabled. |
| First launch | A clean isolated profile downloaded and verified the Pocket English model, Alba, audio.cpp, eSpeak NG, Kokoro FP32 and 54 voices over the network. The release binary reverified the files. A separate first launch reused the existing local Pocket files and fetched only the helper. |
| Failure paths | Cancelled a live Kokoro download and closed the app during a second download. Both removed temporary files. Selective voice retry, repair, protected deletion and invalid catalog IDs passed. |
| Native windows | Checked the first-run, Engine, Script and Timeline views at 940 × 610 and larger. Verified light and dark appearance, playback position, stop, Pause after help and a mixed-engine five-clip project. Two captures of a hidden preview hit a zero-width OpenGL readback error. Captures passed with a visible, sized window. This capture hook is absent from the release build. |
| Editing and recovery | Passed editing, busy-project guard, autosave, damaged draft recovery, truncated WAV rejection, history, undo, takes, speaker changes, caption and archive checks. Document fixtures covered TXT, Markdown, DOCX, PDF and EPUB. |
| Speech | All 54 Kokoro voices, FP32, FP16, INT8, Pocket Alba, nine language settings and weighted mixing passed. GPU-requested rendering and INT8 CPU fallback passed. A GPU request alone does not prove hardware acceleration. |
| Production | Independently decoded all 18 combinations of WAV, FLAC and MP3 at three sample rates and two channel counts. WAV and FLAC matched sample for sample. Checked MP3 bitrates and four loudness presets. The long run assembled 838 cached blocks into 1,801.4 seconds. This measures cache reuse. |
| Packaging and automation | Isolated installer, shortcut, executable hash, portable INT8 rendering with one voice, missing runtime and invalid output path passed. Tested batch collisions, CLI validation, stereo WAV, VTT, word timings, loopback authentication, origin rejection, health and WAV/MP3 responses. |

An isolated forced exit left the saved script intact. Reopening showed the recovery prompt and a clean exit retained the original draft byte for byte. These checks do not cover hardware removal or power failure.

For reproduction, use [the Windows build checks](BUILD.md#verification).
