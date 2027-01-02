# Neupane TTS for macOS

This preview targets **Apple silicon on macOS 14 or later**. Both Kokoro and Pocket TTS run locally on the CPU. Intel Macs and GPU inference are outside this preview.

## Install

1. Get the DMG and matching SHA-256 file from the same [release](https://github.com/dont-commit/neupane-tts/releases). From their download folder, run `shasum -a 256 -c NeupaneTTS-macOS-arm64.sha256` in Terminal. Stop if verification fails.
2. Open the DMG, drag **Neupane TTS** into **Applications**, then eject the disk image. Open the app from Applications.
3. Choose **Download Kokoro** for multiple voices, or **Download Pocket TTS** for English narration with Alba. You can switch in **Engine**. Downloads are verified before installation. Once the voices are installed, you can work offline.

The preview uses an ad hoc signature. It has no Developer ID signature or Apple notarization, so macOS may block a downloaded copy. If that happens, you can build the app locally from reviewed source using the steps below.

## Use the editor

Paste a script, select a voice and press **Command+Return**. **Listen during generation** starts playback as clips become ready. Use the timeline's play/pause button to pause listening while synthesis continues.

The Control shortcuts shown in the editor still work. Command also works for Save (S), Find (F), Split (B), Insert (I), Undo (Z) and Redo (Shift+Z). Use Option for Alt shortcuts. If macOS reserves Control+Space for switching input sources, use the playback button.

The default profile is `~/Library/Application Support/NeupaneTTS`. It holds downloaded engines, drafts, history and preferences outside the app. Replacing the app preserves that folder. Save a project archive with your takes before moving to another machine.

For [automation](RUNNER.md#automation), run the executable inside the app. For example, after installing Kokoro, try

```sh
"/Applications/Neupane TTS.app/Contents/MacOS/NeupaneTTS" render \
  --model fp32 --text "The train crosses the bridge." --output "$HOME/narration.wav"
```

## Build and verify

On an Apple silicon Mac with Xcode Command Line Tools, Python 3 and stable Rust installed, run these commands from the repository root.

```sh
bash tools/build-macos.sh
bash tools/check-macos.sh
```

The build creates a disk image and checksum in `dist/mac`. The check needs a graphical login and an internet connection for the initial model downloads. It mounts the image read-only, verifies its signature, checks for a first-run window and runs the packaged app against a temporary profile in `target`. It exercises both voice engines, multilingual pronunciation and audio export. Temporary profiles and models remain under `target/check.*` for inspection.

The [macOS workflow](.github/workflows/macos.yml) runs the same steps. Manual checks still include listening through speakers and headphones, switching devices, testing VoiceOver and checking the downloaded app on a second Mac.
