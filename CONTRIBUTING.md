# Contributing to Neupane TTS

Start with [the roadmap](ROADMAP.md) and [the Windows build](BUILD.md). Keep the default editor native and offline. Discuss large changes in an issue before opening a pull request.

Use a separate data folder for tests. Run the library suite with `cargo test --locked --lib --no-default-features`, then use the checks in [TESTING.md](TESTING.md). Include test results, Windows version and a small reproduction. Include light and dark screenshots for UI changes. For voice or language work, describe the model, language, evaluation method and limitations.

Only submit scripts, voices, samples and artwork you have permission to share. Keep private logs, recordings, credentials, model weights, downloaded helpers and build output out of Git. Contributions follow the repository's [Apache 2.0 license](LICENSE). Report vulnerabilities [privately](SECURITY.md).
