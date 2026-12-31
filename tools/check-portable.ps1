param([string]$Binary='app/NeupaneTTS.exe')
$ErrorActionPreference='Stop'
$root="$pwd\target\portable13release-$([DateTime]::UtcNow.Ticks)"
$env:KOKORO_DATA="$pwd\target\portable-test13"
$env:KOKORO_ASSETS="$pwd\target\checks\Assets"
New-Item -Force -Type Directory $root,$env:KOKORO_DATA|Out-Null
tar.exe -xf dist/V1.5/NeupaneTTS-Windows-x64.zip -C $root
if($LASTEXITCODE){throw 'extract failed'}
$exe="$root\NeupaneTTS.exe"
if((Get-FileHash $exe).Hash -ne (Get-FileHash $Binary).Hash){throw 'binary mismatch'}
$p=Start-Process $exe -WindowStyle Hidden -PassThru -ArgumentList '--check','editor';$p.WaitForExit()
if($p.ExitCode){throw "portable editor $($p.ExitCode)"}
Get-Content "$env:KOKORO_DATA/editor.log"
Add-Type -AssemblyName System.Drawing
$icon=[System.Drawing.Icon]::ExtractAssociatedIcon($exe);if(!$icon){throw 'icon missing'}
"Explorer icon $($icon.Width) pixels"

$env:KOKORO_DATA=$null;$env:KOKORO_ASSETS=$null
New-Item -ItemType Directory -Force "$root/Data/Assets/models","$root/Data/Assets/voices"|Out-Null
Set-Content "$root/Portable.mode" 'portable'
Copy-Item models/model_quantized.onnx "$root/Data/Assets/models"
Copy-Item voices/af_heart.bin "$root/Data/Assets/voices"
$wav=Join-Path $root "offline-$([DateTime]::UtcNow.Ticks).wav"
$p=Start-Process $exe -WindowStyle Hidden -PassThru -ArgumentList "render --model int8 --text Hello --output ""$wav""";$p.WaitForExit()
if($p.ExitCode -or !(Test-Path "$root/Data/Cache") -or !(Test-Path $wav)){Get-Content "$root/Data/cli-error.log" -ErrorAction Ignore;throw 'portable storage'}
'PASS portable offline synthesis with only INT8 and one voice'
$missing="$root/missing-runtime"
New-Item -Type Directory -Force $missing|Out-Null
Copy-Item $exe $missing
$env:KOKORO_DATA="$missing/qa"
$env:KOKORO_ASSETS="$pwd"
$p=Start-Process "$missing/NeupaneTTS.exe" -WindowStyle Hidden -PassThru -ArgumentList "render --text Hello --output ""$missing/missing.wav""";$p.WaitForExit()
if(!$p.ExitCode -or (Get-Content "$missing/qa/cli-error.log") -notmatch 'Missing onnxruntime'){throw 'runtime failure check'}
'PASS actionable error for missing runtime'
$p=Start-Process $exe -WindowStyle Hidden -PassThru -ArgumentList "render --text Hello --output ""$missing/no-parent/out.wav""";$p.WaitForExit()
if(!$p.ExitCode -or (Test-Path "$missing/no-parent/out.wav")){throw 'bad path not detected'}
'PASS unavailable output path'
