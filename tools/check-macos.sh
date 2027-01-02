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
for mode in editor downloads cpu creator production; do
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
