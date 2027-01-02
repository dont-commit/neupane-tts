#!/bin/bash
# Build an ad-hoc signed Apple silicon preview. No Developer ID credentials needed.
set -euo pipefail
cd "$(dirname "$0")/.."
test "$(uname -sm)" = 'Darwin arm64'
export MACOSX_DEPLOYMENT_TARGET=14.0
export CARGO_PROFILE_RELEASE_STRIP=symbols
cargo build --locked --release --no-default-features --bin runner --bin runner-mp3
mkdir -p target dist/mac
tmp=$(mktemp -d "$PWD/target/mac.XXXXXXXX")
stage="$tmp/image"
app="$stage/Neupane TTS.app"
bundle="$app/Contents"
bin="$bundle/MacOS"
res="$bundle/Resources"
lic="$res/licenses"
mkdir -p "$bin" "$bundle/Frameworks" "$lic" "$tmp/icon.iconset"
fetch() {
  curl -q -fsSL --proto '=https' --retry 3 --max-time 300 "$1" -o "$2"
  echo "$3  $2" | shasum -a 256 -c -
}
fetch https://github.com/microsoft/onnxruntime/releases/download/v1.24.4/onnxruntime-osx-arm64-1.24.4.tgz "$tmp/ort.tgz" 93787795f47e1eee369182e43ed51b9e5da0878ab0346aecf4258979b8bba989
tar -xzf "$tmp/ort.tgz" -C "$tmp"
ort="$tmp/onnxruntime-osx-arm64-1.24.4"
cp -L "$ort/lib/libonnxruntime.dylib" "$bundle/Frameworks/libonnxruntime.dylib"
cp "$ort/LICENSE" "$lic/ONNXRuntime.txt"
cp "$ort/ThirdPartyNotices.txt" "$lic/ONNXRuntime-ThirdParty.txt"
icons=https://raw.githubusercontent.com/google/material-design-icons/10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7
fetch "$icons/font/MaterialIcons-Regular.ttf" "$res/MaterialIcons-Regular.ttf" ef149f08bdd2ff09a4e2c8573476b7b0f3fbb15b623954ade59899e7175bedda
fetch "$icons/LICENSE" "$lic/Material-Icons.txt" 58d1e17ffe5109a7ae296caafcadfdbe6a7d176f0bc4ab01e12a689b0499d8bd
cp LICENSE NOTICE LICENSING.md RUNNER.md MACOS.md "$res/"
cp licenses/*.txt "$lic/"
python3 tools/mac-notices.py "$lic"
cp target/release/runner "$bin/NeupaneTTS"
cp target/release/runner-mp3 "$bin/"
rustc --edition 2024 -O -C strip=symbols tools/ipa.rs -o "$bin/runner-ipa"
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/water.png --out "$tmp/icon.iconset/icon_${size}x${size}.png" >/dev/null
  sips -z "$((size*2))" "$((size*2))" assets/water.png --out "$tmp/icon.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$tmp/icon.iconset" -o "$res/Water.icns"
cat > "$bundle/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>NeupaneTTS</string>
<key>CFBundleName</key><string>Neupane TTS</string>
<key>CFBundleIdentifier</key><string>io.github.dont-commit.neupane-tts</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.5.0</string>
<key>CFBundleVersion</key><string>1502</string>
<key>CFBundleIconFile</key><string>Water</string>
<key>NSHighResolutionCapable</key><true/>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
</dict></plist>
PLIST
plutil -lint "$bundle/Info.plist"
for f in "$bin/"* "$bundle/Frameworks/libonnxruntime.dylib"; do
  lipo "$f" -verify_arch arm64
  otool -L "$f"
  codesign --force --sign - "$f"
done
codesign --force --sign - "$app"
codesign --verify --deep --strict --verbose=2 "$app"
ln -s /Applications "$stage/Applications"
image=NeupaneTTS-macOS-arm64.dmg
hdiutil create -ov -volname 'Neupane TTS' -srcfolder "$stage" -format UDZO "dist/mac/$image"
(cd dist/mac && shasum -a 256 "$image" > NeupaneTTS-macOS-arm64.sha256)
