# Desktop port assessment

The [macOS preview](MACOS.md) targets Apple silicon with CPU inference. A separate workflow builds and checks the packaged editor. Windows x64 remains the reference platform. The table tracks ongoing platform work and future coverage.

| Area | Linux | macOS |
| --- | --- | --- |
| Desktop | Enable egui's X11 and Wayland backends. Test both window systems, scaling and native portals. | Test the native egui window, menu shortcuts, Retina scaling and accessibility. |
| Fonts | Resolve a sans family with fontconfig, then add tested CJK and Devanagari fallbacks. | Resolve system fonts with Core Text. Check glyph coverage and reflow at minimum width. |
| Audio and dialogs | Test CPAL with ALSA, PipeWire routing, device changes and portal pickers. | Check Core Audio hot swaps, sleep and native file pickers. |
| Model runtime | Pin a CPU ONNX Runtime shared object per architecture and probe each graph. Keep GPU providers separate. | Test native arm64 and x86_64 runtime libraries independently. Start with CPU and evaluate Core ML separately. |
| Optional engines | Replace Windows DLL discovery with a subprocess adapter and pinned binaries for each architecture. | Verify native helpers, embedding lookup, paths containing spaces and bundle signatures. |
| Data | Use XDG data and cache directories, with a writable portable override. | Use Application Support and Caches. Avoid writes inside a signed app bundle. |
| Packaging | Prototype a tarball, then assess AppImage or Flatpak including codecs, licenses and runtime dependencies. | Build a signed .app with embedded helpers and libraries. Validate notarization, upgrades and removal before distributing a DMG. |
| CI | Build the actual editor on Ubuntu. Run CPU, archive, document and export tests plus an Xvfb smoke test. | Build and test the actual editor for each shipping architecture. Use real Macs for audio and accessibility. |

Keep project serialization platform neutral. Exchange a project with locked takes between all systems and verify audio hashes. Check offline generation on a clean target.

## Windows GPU decision

Keep CPU as the default. The bundled DirectML runtime is tested only with the adapted FP32 graph. A separate CUDA package would require a compatible CUDA-enabled ONNX Runtime, NVIDIA GPU and matching libraries. No CUDA hardware was available here. Do not load a CUDA provider into the DirectML distribution. Evaluate a separate opt-in build with the same probe, fallback, cold and repeat timings, memory and audio checks. The current provider label describes a session. It does not prove that every operator ran on the GPU.
