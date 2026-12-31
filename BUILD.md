# Neupane TTS Windows build and test

The native binary is app/NeupaneTTS.exe. Studio.cmd also launches it. Keep assets/water.rgba in the repository. The Rust window icon and the six sizes embedded by tools/brand.ps1 share these 256×256 RGBA pixels. The PNG is provided for preview.

Use a Windows x64 machine with PowerShell 7, a recent stable Rust toolchain, Visual Studio C++ build tools and the Windows SDK. Run commands at the project root. Use the committed Cargo.lock.

## Source build

    ./tools/build-windows.ps1
    ./app/NeupaneTTS.exe

The script verifies and extracts the pinned ONNX Runtime 1.24.4 NuGet package with DirectML support. The app runs on CPU unless GPU is explicitly selected. The build uses Misaki without the optional bundled eSpeak feature. This source build path targets MSVC.

## Verification

    $env:KOKORO_ESPEAK_NG="0"
    cargo test --locked --lib --no-default-features
    ./tools/fixtures.ps1
    ./tools/check.ps1 downloads
    ./tools/check.ps1 manager
    ./tools/check.ps1 editor
    ./tools/check.ps1 documents
    ./tools/check.ps1 cpu
    ./tools/check.ps1 creator
    ./tools/check.ps1 production
    ./tools/check.ps1 long
    ./tools/check.ps1 voices
    ./tools/check.ps1 gpu

Run these commands in a dedicated shell. The check script sets process environment variables for isolated data. The downloads check fetches and verifies all three pinned packs in target/checks, about 541 MB on a clean run. Use install for just the 354 MB Kokoro base pack. Manager works in a separate temporary profile. CPU and GPU each render a two-voice script. CPU also tests the cache, dictionary, export formats, history, cancellation and batch outputs. The voice test renders a short sample for each voice. The import fixtures exercise basic text extraction, not every possible document layout. Look in target/checks for logs and sample outputs. DirectML requires compatible Windows drivers.

For manual testing, paste two paragraphs, change the second voice, preview a selection, generate and seek. Edit one paragraph and generate again. Confirm only one block was reused. Export WAV and SRT, then reopen the full take in Projects. Test the blank first-run state, the shortest supported window and a long script.

Run ./tools/verify-audio.ps1 after the production check for independent decoding and loudness verification. It needs FFmpeg and FFprobe on PATH. The application itself does not require either tool. The production check generates all 18 rate, channel and format combinations, compares streamed and cached output, tests preset levels and restores a portable archive into a separate directory.

The creator check exercises project migration, recovery, take approval, caption timing, export collisions, storage cleanup and batch retries. The long check tests the audio buffer limit and assembles 30 minutes of repeated narration from a saved take. Use only isolated test data. These checks write projects and deliberately expire cache and history files.

## Packaging

    ./tools/package.ps1
    ./tools/source-package.ps1
    ./tools/check-setup.ps1

Produces the installer, ZIP and hashes under dist/V1.5. Pass -Output to select another directory. The installer embeds the ZIP, extracts it under the current user's Programs directory and creates a Start menu shortcut. The --test flag writes the shortcut inside the install directory and skips opening the editor. Set LOCALAPPDATA to a disposable directory for installer testing.

## DirectML adapter

The stock graph fails on some Windows drivers at ConvTranspose. The experimental adapter inserts and removes a singleton spatial dimension around six operations. It only accepts the pinned FP32 model and checks both input and transformed file digests. No model weights are stored in the patch. To reproduce the adapter from that exact model at models/model.onnx, run node tools/derive-dml.cjs. Node is unnecessary for normal builds and runtime.
## V1.5 release checks

The Windows build also compiles the standalone Rust pronunciation bridge. Optional external engines are excluded from the ZIP and installer. Choose Download Pocket TTS and Download languages under Engine, or run `./tools/check.ps1 downloads` in an isolated profile to fetch all three packs. Run `./tools/check-automation.ps1 -Assets "$pwd/target/checks/Assets"` after the base installation. For `--check extension`, set KOKORO_DATA to an isolated folder and KOKORO_ASSETS to a verified asset directory with the three Kokoro models, all voices and access to the local Pocket model. The manager test requires KOKORO_ASSETS equal to a previously absent Manager-fixture child of KOKORO_DATA.

Run `./tools/package.ps1` and `./tools/source-package.ps1` from the repository root in PowerShell 7. The source helper uses files from the current Git commit. Review the commit before distribution. A v-prefixed tag runs the Windows workflow and stages the verified ZIPs, setup executable and checksum manifest as a CI artifact. Publication is separate. No signing credentials are required for local unsigned candidates.

See [contribution instructions](CONTRIBUTING.md).
