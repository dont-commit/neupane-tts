# Licensing and redistribution

The editor is an independent adaptation of [pguso/kokoro at b42bd5c](https://github.com/pguso/kokoro/tree/b42bd5cf915163607cb51984cabf273dcf09755e). The upstream Apache 2.0 license is preserved. The modified Rust files identify the adaptation. Keep [LICENSE](LICENSE), [NOTICE](NOTICE) and the relevant third-party terms with copies.

## Source and packaged components

| Component | Terms and packaging |
| --- | --- |
| Editor and Rust library | [Apache 2.0](LICENSE). Changes include the Windows and macOS UI, project and audio tools, model management, dynamic loading and voice blending. |
| CMU Pronouncing Dictionary | [Carnegie Mellon notice and conditions](licenses/CMUdict.txt) apply to the included dictionary. This acknowledgement does not imply endorsement. |
| ONNX Runtime | [Microsoft MIT license](https://github.com/microsoft/onnxruntime/blob/main/LICENSE). The Windows package includes the license and third-party notices from the pinned NuGet package. The macOS app includes the license and third-party notices from the [arm64 archive](https://github.com/microsoft/onnxruntime/releases/tag/v1.24.4). |
| Material Icons | The macOS package includes Google's [Material Icons font](https://github.com/google/material-design-icons/tree/10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7/font) and Apache 2.0 license. |
| MP3 helper | A standalone process uses [shine-rs 0.1.6](https://crates.io/crates/shine-rs/0.1.6), GNU Library GPL v2. Its source, the encoder source, license and build files accompany both desktop packages. The editor passes PCM over standard input. Recipients can rebuild and replace the helper. |
| Other Rust dependencies | Versions are pinned in Cargo.lock. Packaging inventories the resolved target crates and copies available notices and license files. The inventory can include build and test dependencies. Each desktop package includes source for MPL-covered Symphonia crates, license texts for the bundled egui fonts and [additional notices](licenses). |

Misaki-rs declares MIT and adapts [hexgrad/Misaki](https://github.com/hexgrad/misaki). The crate embeds a lexicon and tagger data. Review the upstream data terms if replacing or redistributing the lexicon independently. The public build excludes the unused legacy eSpeak dictionary, pinyin data and C backend.

To rebuild the MP3 helper, use this checkout and run `cargo build --locked --release --no-default-features --bin runner-mp3`. Close the editor, replace `runner-mp3.exe` in the application directory and reopen it. On macOS, replace the helper in the build staging directory before signing, or rebuild the app with `tools/build-macos.sh`. Keep the same input and argument format. The project imposes no restrictions on modification or reverse engineering for debugging those changes.

## Optional downloads

No model weights, speaker embeddings, audio.cpp binaries or eSpeak NG binaries are part of this repository or the desktop packages. Downloads are user initiated. Their terms remain separate from the editor license.

- **Kokoro** uses the [ONNX Community conversion of hexgrad/Kokoro-82M](https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX), marked Apache 2.0. See NOTICE for the exact revision.
- **Pocket TTS** by [Kyutai](https://github.com/kyutai-labs/pocket-tts) uses the [English Q8_0 conversion](https://huggingface.co/audio-cpp/audio.cpp-gguf/tree/0dc9c9307387635eb7731ae879671026c6994824/PocketTTS-GGUF/english). The [original weights](https://huggingface.co/kyutai/pocket-tts) and conversion are listed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Credit Kyutai and the converter and identify quantization when sharing converted weights. The Alba embedding is fetched separately from the same repository. Confirm voice and embedding permissions before redistributing them.
- **audio.cpp** is a separate CPU process from [ShugoAI](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.10-preview). The Windows archive includes an Apache 2.0 notice. On macOS the arm64 build is invoked with the CPU backend. Check the terms of the bundled runtime libraries separately.
- **eSpeak NG** is [GPL-licensed](https://github.com/espeak-ng/espeak-ng). The optional pronunciation bridge runs separately and loads the user-downloaded library from [espeakng-loader](https://pypi.org/project/espeakng-loader/0.2.4/). Do not add the library or its data to the desktop package without reviewing the applicable source and distribution obligations.

The editor license does not grant rights to third-party scripts, identities, voice recordings or model files. Check the applicable permissions for your intended use. This inventory is a technical review, not legal advice.
