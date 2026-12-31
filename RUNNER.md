# Neupane TTS 1.5 for Windows

A native Rust narration editor for Windows x64. It runs Kokoro v1.0 FP32 on the CPU by default. Your text, speech and projects stay on your computer.

## Install

Run NeupaneTTS-Setup.exe to install under your local Programs folder and add a Start menu shortcut. For a portable installation, extract the entire Windows ZIP and launch NeupaneTTS.exe. Keep all EXEs, DLLs and the licenses directory together. These builds are unsigned. Windows may warn about an unknown publisher. Verify the archive against SHA256SUMS.txt before running it.

On first launch choose Kokoro or Pocket TTS. This sets the default for new projects and preserves existing recordings. Change it under Engine → Change starting engine. Windows controls the theme by default. Use View to override it with Light or Dark. If an engine is missing, click Download Kokoro or Download Pocket TTS on first launch or in Engine. Cancel and retry to keep completed files. Neupane TTS uses Windows curl.exe to download about 354 MB from Hugging Face and checks the model and voice files against pinned SHA-256 hashes. After setup, speech generation works offline. The app needs an OpenGL-capable display driver and the Microsoft Visual C++ x64 runtime. Playback uses your Windows audio device.

## Choose a model

Use the model menu under **Clip settings** or **Script view → Voice**. Each block keeps its engine, language, speed and mix. Select **Apply to all blocks** to reuse the settings. Approved takes stay locked. Click the round **?** buttons for definitions.

- **Kokoro** defaults to FP32. In **Engine**, download FP16 or INT8 separately and select individual voices. Verify checks a file and repairs a mismatch. Remove only accepts original catalog files. The base pack contains FP32 and all 54 voices. A custom folder should contain `models` and `voices`. Changing the folder leaves existing files in place.
- **Pocket TTS** uses the English Q8_0 model with Alba. The one-click setup downloads up to 177 MB including the audio.cpp helper and both model files. To use existing files, place `pocket-tts-english-q8_0.gguf` beside `embeddings/alba.safetensors` in a folder and select it with **Engine → Locate model**. Neupane TTS also checks the Kokoro asset folder and the standard Voice AI Rust model folder under LocalAppData. Model files remain untouched. Pocket runs a separate CPU process per sentence or chunk. Changing speed also shifts pitch. Text is passed in the local helper process arguments.
- **Optional helpers** install from Engine. Choose Download languages for eSpeak NG or Download Pocket TTS for the complete English pack. Repair reinstalls a helper from its verified archive. As a manual helper-only fallback, from the extracted or installed app folder, run `pwsh -File ./optional-engines.ps1` once. Add `-Engine Pocket` or `-Engine Languages` to choose one. This installs pinned [audio.cpp](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.10-preview) and [eSpeak NG](https://pypi.org/project/espeakng-loader/0.2.4/) components locally after SHA-256 verification. Restart Neupane TTS. The script does not download a Pocket model or voice. See [Kyutai Pocket TTS](https://github.com/kyutai-labs/pocket-tts) for the original project. This integration requires the audio.cpp GGUF conversion.
- **Language** selects a matching voice. Beyond US English, pronunciation uses experimental eSpeak NG phonemes with Kokoro’s limited sound inventory. Japanese requires kana. Check names, numbers, Mandarin tones and accent by ear. Use the dictionary for corrections. English text cleanup rules may change non-English numbers.
- **Voice mixer** combines two to eight Kokoro voices. Drag weights or type values. Randomize picks installed voices. Save the current mix under **Voices** and use Listen to compare presets on the same phrase.
- **Captions** can export estimated word timings as SRT, WebVTT or JSON. These are proportional estimates adjusted toward nearby low-energy audio, bounded by sentence timings. Check cuts manually. Space-separated words are required. Edited captions may no longer match the audio.
- **Benchmark** runs a fixed English line twice with the selected voice. RTF below 1 means synthesis is faster than playback. The second run keeps the Kokoro model loaded. Pocket launches its helper each time. Resource readings cover the whole machine. DirectML is experimental and FP32-only. See Engine for the last synthesis provider or CPU fallback reason. Diagnostics includes the last benchmark.
- **Portable data** writes a `Portable.mode` marker beside the EXE. After restart a writable `Data` directory holds settings, history and downloaded assets. Existing data stays in place. Transfer projects with their audio via project archives. Copy optional model files into `Data/Assets` for offline travel. Explicit environment overrides and custom directories take precedence. Delete the marker to return to regular mode.

## Automation

From PowerShell 7, use `Start-Process -Wait -PassThru` for the Windows GUI executable. Exit 0 indicates success. Failures write `cli-error.log` to the data folder. Use a fresh output path.

```powershell
Start-Process .\NeupaneTTS.exe -Wait -ArgumentList 'render --text "A new story." --model pocket --output story.wav --words'
Start-Process .\NeupaneTTS.exe -Wait -ArgumentList 'render --project project.json --rate 48000 --stereo --captions vtt --output video.wav'
Start-Process .\NeupaneTTS.exe -Wait -ArgumentList 'batch --folder scripts --output exports --format flac --captions srt'
Start-Process .\NeupaneTTS.exe -Wait -ArgumentList 'benchmark --model fp16 --threads 4'
```

Use `--input` for TXT, Markdown, PDF, EPUB or DOCX. Batch reads one directory. Other flags include `--voice af_heart`, `--language es`, `--speed 1.1`, `--model fp32|fp16|int8|pocket`, `--kbps 128`, `--gpu` and `--force`. Locked takes cannot be forced.

### Local API

Only the explicit serve command opens a socket. The single-request example exits after responding. Omit `--once` to run until you stop the returned process. Bind is fixed to 127.0.0.1. A bearer key is required when KOKORO_API_KEY is set. Without a key any local client can submit text. Do not expose this service on a network.

```powershell
$env:KOKORO_API_KEY = [guid]::NewGuid().ToString()
$server = Start-Process .\NeupaneTTS.exe -PassThru -ArgumentList 'serve --port 8765 --once'
Invoke-RestMethod http://127.0.0.1:8765/v1/audio/speech -Method Post -Headers @{Authorization="Bearer $env:KOKORO_API_KEY"} -ContentType application/json -Body '{"model":"pocket","voice":"alba","input":"Good morning.","response_format":"wav"}' -OutFile alba.wav
```

The OpenAI-style speech subset supports input, model, voice, speed, language and response_format. Use local voice IDs. WAV, MP3, FLAC and raw 24 kHz signed 16-bit mono PCM are available. POST /speech defaults to WAV and POST /v1/audio/speech to MP3. GET /health checks the listener only. Use HTTP/1.1 with a content length, up to 4096 plain text characters. Browser origins, markup and chunked bodies are rejected. Requests run serially and may populate the local render cache.

## Make a narration

1. Name the project and type in **Script**. Paste paragraphs separated by blank lines into a new empty clip, or choose **File → Import script**. Import saves the previous nonempty project.
2. Click a timeline clip to edit it. The colored lanes group voices. Choose the engine and voice under **Clip settings**. **Pause after** inserts silence before the next spoken clip. The last clip has no trailing gap. Use **Voice mixer** for language, weights and settings for all clips.
3. Preview the selection or first sentence. Render clip records a new take. **Generate all** renders the full project and reuses matching takes. Estimates become measured waveforms and sentence captions after the full render. Regenerate the full track after any changes.
4. Click the ruler to seek. Shift-click sets the loop start and Ctrl-click sets the end. Toggle snapping to jump to clip boundaries. Zoom with the slider or magnifiers and use Fit to reset. Scroll through additional voices. Click the speaker beside a voice to mute it during playback. Exports still contain all voices. The eye toggles caption visibility. Select Captions to edit or export subtitles.
5. Use the square Play button or Ctrl+Space, the five-second skip controls, Stop and the listening volume slider. After a preview, use Full track to return to the assembled narration.
6. Choose WAV, FLAC, MP3, SRT, VTT or JSON beside Export to save the current recording or its captions. The native format is 24 kHz mono. Change the delivery format in Audio. Normalize peaks adjusts each block to about −1 dBFS so editing a different block leaves its level unchanged.

## Edit and compare

Drag a clip onto another to reorder the narration, or switch to **View → Script view** to edit the full script and drag its dotted handles. More includes duplicate, split paragraphs, merge and delete. The editor keeps up to 64 undo steps per open project.

| Shortcut | Action |
| --- | --- |
| Ctrl + Z / Ctrl + Y | Undo / redo |
| Ctrl + B | Split inside the text |
| Ctrl + I | Insert an empty block at the cursor or after the current block |
| Ctrl + M | Merge with the following unlocked block |
| Alt + Up / Down | Move the selected block |
| Ctrl + Enter | Generate the full narration |
| Ctrl + Space | Play / pause |
| Alt + Left / Right | Jump five seconds |
| Ctrl + S | Save project JSON |

In Takes, listen to different readings and choose Use take to restore one. Hover over a reading for its script and dictionary. Approve and lock protects the recording from edits, cache clearing and global speaker changes. Unlock in Takes before replacing it. A take recorded with different dictionary rules locks when selected to preserve its pronunciation.

In Voices, filter by origin and gender, compare readings using one audition line and save favorites. Origin labels include American and British accents. English is the supported pronunciation frontend. Other voice origins do not imply full language support. Save a preset for reuse across projects. To rename it, type an unused name in the preset field and click Rename. Preset JSON can be imported or exported separately. Use Project speakers for recurring characters. Update from block changes all unlocked lines assigned to that speaker.

Dictionary takes one replacement per line, such as SQL = sequel. Prefix a line with # to disable it. Subtitles retain the original wording.

## Deliver a video

Timing estimates length using word counts, speed, pauses and existing speech. Enter a target in seconds to see a suggested speed for unlocked blocks. The Shorts warning compares the current length with your target of up to 180 seconds. Check the measured duration after rendering.

Captions uses sample positions from sentence renders. Edit the wording without changing the timestamps. Select a block or range, choose a folder and audio format, then review filenames before exporting. The package includes a combined track, numbered clips, SRT, WebVTT and timing JSON in milliseconds. Ranges start at zero. Existing names block the export. WAV and FLAC avoid MP3 encoder padding.

Batch accepts UTF-8 TXT and Markdown, standard DOCX, reflowable EPUB and text PDFs. Check complex documents after import. Scans need OCR. Start batch uses the selected block's settings. Use {number} and {title} in filenames. Move pending files up or down. Existing audio and SRT pairs are skipped. Move incomplete pairs before retrying. Resume and Retry failed use saved settings and the original destination. Batch and Captions share their last audio format independently of the player.

## Prepare a script in 1.2

- Drop one or more TXT, Markdown, DOCX, EPUB or PDF files onto the editor. Append keeps the open project. Replace first saves a nonempty script in Projects. Scanned PDFs need OCR. Check tables and multi-column documents before generating.
- Choose Tools beneath the script. Ctrl + F finds text across blocks. Review matching lines, optionally match case and replace unlocked matches. Ctrl + Z undoes the change. The offline spelling check lists words missing from the English pronunciation dictionary. Click one to review it.
- Reading & cleanup previews the original text and the reading in the same panel. Apply rules to the selected block or all unlocked blocks. Cleanup removes links, Markdown formatting, extra whitespace and symbols from the reading. The script and caption wording are retained. Enable numbers, currency, year-first dates or spelled capitals independently. Ambiguous dates such as 03/04/2026 are left to the normal speech frontend. Explicit dictionary readings take precedence over automatic expansion.
- Insert [pause 0.5] or [scene] from Tools at the cursor. Change the number for a pause of up to 30 seconds. Scene breaks default to two seconds. Markers stay out of speech and captions.
- Press F11 to write fullscreen and Esc to leave. Click the app name or press F1 for themes, compact mode, reduced motion, script size and keyboard help. Drag the gap beside the inspector to resize it. Alt + 1 through Alt + 8 switch views. Window and workspace settings are local to this computer.

## Finish audio

Audio has separate controls for listening and delivery. Speed changes playback only. Zoom centers the waveform around the playhead. Seek to a position and choose Set in or Set out, or Shift-click and Ctrl-click the waveform. Play range auditions the selection. Loop repeats it. Enable **Listen during generation** beside **Script view** on the Timeline or in the Audio listening controls. Both use the same saved setting. With Generate all, each section plays as it becomes available. Enabling listening midway starts with the next section.

Use the square **Pause** button or **Ctrl+Space** to pause playback. Resume from the same spot even if generation finished while you were paused. **Pause job** pauses generation between chunks. **Stop** clears queued audio and leaves generation running. **Cancel** ends the job. The live audio plays before final processing, so the exported track may sound different.

Choose a mastering preset or enable Process track and set the target loudness and true-peak ceiling. Trim edges removes quiet material at the beginning and end of the whole track. Lead, tail and fade are in milliseconds. The optional compressor controls dynamics. Generate again and compare raw and processed audio. Raw comparison uses the assembled track before mastering, including the Studio peak setting. Peak protection can keep the final loudness below target. Meters describe the 24 kHz track before output conversion. The raw comparison remains available for the current render. Reopening history loads the finished audio.

Export quality controls WAV, FLAC and MP3 delivery at 24, 44.1 or 48 kHz. Stereo duplicates the mono track. The MP3 bitrate selector is limited to 160 kbps at 24 kHz. Lossless outputs preserve timing most accurately. In Audio → Chapters, edit the names created from spoken blocks and copy the timestamps for your video description. Check short chapter spacing before publishing.

## Manage work

Projects can search, sort, pin, rename and duplicate saved scripts. Pack project writes a .kokoro archive with the script, settings, captions, selected takes and a manifest. Restore archive verifies the contents and stores the selected audio locally. Other takes, the model, workspace and voice library stay on the original machine. Back up a project before opening it in older software.

In Batch, add any voices you want before choosing Files or Folder. Each selected voice gets a separate output pair per input file. Folder reads the top level. Leave the voice list empty for the selected block's settings. You can keep editing in Studio while jobs run. Pause or cancel from the player. Optional completion alerts use the Windows notification area and may be suppressed by Windows settings.

Choose Help beside an error to open Engine, retry narration on CPU or copy diagnostics. The diagnostic text only includes app and platform details, model availability, device detection and engine settings.

## Recovery and storage

Pause and cancel take effect between inference chunks. After an unexpected exit, choose your autosave or a previous draft. Resume an interrupted render to reuse completed speech chunks. Batch progress is stored separately. Elapsed time excludes pauses and time remaining is approximate.

Engine shows local storage usage, cache and history limits, and a decoded audio buffer limit. The buffer limit excludes the model, player and encoders. A history limit of zero keeps all history. Cache cleanup leaves takes intact. The Recovery folder keeps up to 12 prior valid drafts and separate copies of damaged drafts. Keep backups of important projects.

Project JSON includes settings, script, captions and references to saved takes. To move an approved project, copy its Takes folder as well. The default data directory is %LOCALAPPDATA%\NeupaneTTS. KOKORO_DATA overrides this location. KOKORO_ASSETS selects a directory containing models/model.onnx and voices/*.bin. Engine can verify and repair assets.

CPU thread changes apply to the next inference. Experimental DirectML creates a separate model of about 326 MB under the data folder. Performance depends on the GPU and driver.

Use Engine → Open data folder to locate your work. A fresh profile uses %LOCALAPPDATA%\NeupaneTTS. Existing Kokoro Runner profiles continue using %LOCALAPPDATA%\KokoroRunner. Close the app before updating. To uninstall, remove the Start menu shortcut and the Neupane TTS folder under %LOCALAPPDATA%\Programs. Keep the data folder to retain your work.
