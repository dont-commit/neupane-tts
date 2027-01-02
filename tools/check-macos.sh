#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
(cd dist/mac && shasum -a 256 -c NeupaneTTS-macOS-arm64.sha256)
tmp=$(mktemp -d "$PWD/target/check.XXXXXXXX")
mnt="$tmp/volume"
mkdir -p "$mnt"
hdiutil attach dist/mac/NeupaneTTS-macOS-arm64.dmg -readonly -mountpoint "$mnt" -nobrowse
trap 'hdiutil detach "$mnt"' EXIT
app="$mnt/Neupane TTS.app"
codesign --verify --deep --strict "$app"
bin="$app/Contents/MacOS/NeupaneTTS"
export KOKORO_DATA="$tmp/Test Profile"
export KOKORO_ASSETS="$KOKORO_DATA/Assets"
mkdir -p "$KOKORO_DATA"
trap 'cat "$KOKORO_DATA"/*.err "$KOKORO_DATA"/*.log "$KOKORO_DATA"/progress.txt 2>/dev/null || true' ERR
# Verify the packaged first-run window without recording the desktop.
cat > "$tmp/window.swift" <<'SWIFT'
import CoreGraphics
import Foundation
let app = Process()
app.executableURL = URL(fileURLWithPath: CommandLine.arguments[1])
try app.run()
defer { if app.isRunning { app.terminate() } }
var found = false
for _ in 0..<80 {
    Thread.sleep(forTimeInterval: 0.25)
    guard app.isRunning else { break }
    let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]] ?? []
    for w in windows {
        guard w["kCGWindowOwnerPID"] as? Int32 == app.processIdentifier,
              w["kCGWindowLayer"] as? Int == 0,
              let bounds = w["kCGWindowBounds"] as? [String: Double],
              let width = bounds["Width"], width >= 700,
              let height = bounds["Height"], height >= 400 else { continue }
        print("PASS native window", width, height)
        found = true
    }
    if found {
        Thread.sleep(forTimeInterval: 1)
        found = app.isRunning
        break
    }
}
if !found { if app.isRunning { app.terminate() }; exit(1) }
SWIFT
KOKORO_DATA="$tmp/first-run" swift "$tmp/window.swift" "$bin" || {
  cat "$tmp/first-run/panic.log" 2>/dev/null || true
  exit 1
}
KOKORO_ASSETS="$KOKORO_DATA/Manager-fixture" "$bin" --check manager
cat "$KOKORO_DATA/manager.log"
for mode in editor downloads cpu creator production voices; do
  "$bin" --check "$mode"
  cat "$KOKORO_DATA/$mode.log"
done
cd "$tmp"
"$bin" render --model pocket --text "The first train crosses the bridge." --output "$tmp/pocket.wav"
"$bin" render --model fp32 --voice ef_dora --language es --text "Hola mundo." --output "$tmp/spanish.wav"
"$bin" render --model fp32 --text "The first train crosses the bridge." --output "$tmp/clip.mp3"
afinfo clip.mp3
python3 - <<'PY'
import wave, array
for name in ('pocket.wav', 'spanish.wav'):
    with wave.open(name) as f:
        samples = array.array('h', f.readframes(f.getnframes()))
        assert len(samples) > 4000 and max(samples) > 100 and min(samples) < -100
        print('PASS', name, f.getframerate(), len(samples))
PY
