# Neupane TTS

**A creator-focused voiceover editor for Windows.** Write a YouTube script, audition a few voices and cut the narration on a timeline. If one sentence changes, regenerate that clip and keep the takes you already approved.

Neupane TTS runs locally on CPU in a native Rust interface. Once a voice engine is installed, you can keep working offline without an account.

**A big thank-you to [pguso/kokoro](https://github.com/pguso/kokoro)**, the original Rust project that made this editor possible. Neupane TTS builds on its speech engine and adds a production workflow for video creators, podcasters and audiobook narrators.

![Neupane TTS in dark mode with narration clips, a waveform and captions](assets/timeline-dark.png)

[First launch](assets/first-launch.png) · [Light theme](assets/timeline-light.png) · [Example project](assets/examples/narration.json) · [Kokoro audio](assets/examples/heart.wav) · [Pocket audio](assets/examples/alba.wav)

## Get started

**Source preview** · [Build on Windows](#build-on-windows) or check [GitHub Releases](https://github.com/dont-commit/neupane-tts/releases) for published packages. The instructions below cover both source builds and packaged versions.

1. Open `app/NeupaneTTS.exe` after building. For a packaged version, run `NeupaneTTS-Setup.exe` or extract the entire Windows x64 ZIP and open `NeupaneTTS.exe`. Keep the DLLs and helpers together. These builds are unsigned. Check the package against `SHA256SUMS.txt` before running it.
2. Click **Download Kokoro** or **Download Pocket TTS**. The app fetches and verifies the files and opens your editor. If an engine is already available, choose **Use**. You can also open the editor offline.
3. Paste your script, choose a voice under **Clip settings**, then select **Generate all** or press **Ctrl+Enter**. Play the result and export your audio.

| First download | Includes | Best for |
| --- | --- | --- |
| Kokoro · 354 MB | FP32 model and 54 voices | Multiple speakers, accents and custom blends |
| Pocket TTS · up to 177 MB | English Q8_0 model, Alba and audio.cpp CPU helper | Single-speaker English narration |

**Engine** lets you change the starting engine, repair files, locate existing models or download a second engine. Optional Kokoro FP16 and INT8 models and the 9 MB language helper are available separately. Downloads use Windows curl over HTTPS with pinned SHA-256 checks. Cancel a download and retry to reuse completed files. A partial file starts over.

[Listen to Heart at FP16](assets/examples/heart-fp16.wav) or [INT8](assets/examples/heart-int8.wav) to compare the smaller Kokoro models.

## From script to finished voiceover

- **Start with a script.** Import TXT, Markdown, DOCX, EPUB or a text-based PDF. Split paragraphs into clips and fix recurring names with pronunciation rules.
- **Cast each speaker.** Assign a different voice to a host and a guest, blend up to eight Kokoro voices, save a preset and set the pace and pauses per clip.
- **Keep the good takes.** Audition variations, lock approved lines and regenerate edits. The timeline shows waveform peaks, voice lanes and captions. Switch to Script view for longer edits.
- **Deliver to your editor.** Apply loudness presets for YouTube, Shorts, podcasts or audiobooks. Export WAV, FLAC or MP3, individual clips, chapters and SRT, WebVTT or JSON captions. Review estimated word timings before publishing.
- **Work in batches.** Process folders in a batch or use the [CLI and optional localhost API](RUNNER.md#automation). Windows controls light and dark mode by default.

## Build on Windows

Use Windows x64, PowerShell 7, stable Rust MSVC, Visual Studio C++ Build Tools with a Windows SDK, and a compatible OpenGL driver. The app needs the Visual C++ x64 runtime. From a Developer PowerShell with Git installed, run

```powershell
git clone https://github.com/dont-commit/neupane-tts.git
cd neupane-tts
./tools/build-windows.ps1
./app/NeupaneTTS.exe
```

See [build and packaging](BUILD.md), [verification](TESTING.md), [UI audit](AUDIT.md), [roadmap](ROADMAP.md) and [contributing](CONTRIBUTING.md).

## Local data and limitations

Speech runs offline after setup. Downloads contact Hugging Face, GitHub or PyPI file hosting. The app stores drafts, settings, downloaded models, cache and recordings under `%LOCALAPPDATA%\NeupaneTTS`. Existing KokoroRunner profiles continue in their original folder. Portable mode uses `Data` beside the executable after restart. Keep backups of projects and takes.

Pocket runs a separate local helper and passes text through its command line. Other local processes with permission to inspect it may see the text. Pocket speed changes also affect pitch. Non-English pronunciation and DirectML acceleration are experimental. For folder layouts, repair and offline setup, see the [user guide](RUNNER.md).

## Credits and licensing

Based on [pguso/kokoro](https://github.com/pguso/kokoro). See the [license review](LICENSING.md), [Apache 2.0 license](LICENSE) and [third-party notices](NOTICE). Models and optional runtimes download separately. Review the terms for [Kokoro ONNX](https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX), [Kyutai Pocket TTS](https://github.com/kyutai-labs/pocket-tts), the [GGUF conversion and Alba](https://huggingface.co/audio-cpp/audio.cpp-gguf), [audio.cpp](https://github.com/0xShug0/audio.cpp) and [eSpeak NG](https://github.com/espeak-ng/espeak-ng) before redistribution.
