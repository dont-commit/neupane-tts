# PowerShell 7. Use a Visual Studio developer shell with Rust stable x86_64-pc-windows-msvc.
$ErrorActionPreference='Stop'
Set-Location (Join-Path $PSScriptRoot '..')
New-Item -ItemType Directory -Force app,target/deps | Out-Null
$package='microsoft.ml.onnxruntime.directml'
$version='1.24.4'
$archive='target/deps/ort.zip'
if(!(Test-Path $archive)){
 curl.exe -q -fsSL --retry 3 "https://api.nuget.org/v3-flatcontainer/$package/$version/$package.$version.nupkg" -o $archive
}
if((Get-FileHash $archive).Hash -ne '57E9F11B73437BEF7A309496135D4C1F96B1A8E9DDBA60013FA27BFC1D788681'){throw 'Unexpected ONNX runtime package'}
tar.exe -xf $archive -C target/deps runtimes/win-x64/native LICENSE ThirdPartyNotices.txt
if($LASTEXITCODE){throw 'Could not extract ONNX Runtime'}
Copy-Item target/deps/runtimes/win-x64/native/*.dll app
cargo build --locked --release --no-default-features --bin runner --bin runner-mp3
if($LASTEXITCODE){throw 'Build failed'}
rustc --edition 2024 -O tools/ipa.rs -o app/runner-ipa.exe
if($LASTEXITCODE){throw 'Pronunciation helper build failed'}
Copy-Item target/release/runner.exe app/NeupaneTTS.exe
Copy-Item target/release/runner-mp3.exe app
& "$PSScriptRoot/brand.ps1" app/NeupaneTTS.exe
