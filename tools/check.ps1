param([string]$Mode='cpu',[string]$Exe="$PSScriptRoot\..\app\NeupaneTTS.exe")
$ErrorActionPreference='Stop'
$env:KOKORO_DATA="$PSScriptRoot\..\target\checks"
New-Item -ItemType Directory -Force $env:KOKORO_DATA | Out-Null
if($Mode -eq 'downloads'){
 $env:LOCALAPPDATA=$env:KOKORO_DATA
 $env:KOKORO_ASSETS="$env:KOKORO_DATA\Assets"
}elseif($Mode -eq 'manager'){
 $env:KOKORO_DATA=Join-Path $env:KOKORO_DATA ("manager-"+[Guid]::NewGuid())
 New-Item -Type Directory $env:KOKORO_DATA | Out-Null
 $env:KOKORO_ASSETS="$env:KOKORO_DATA\Manager-fixture"
}elseif($Mode -eq 'install' -or (Test-Path "$env:KOKORO_DATA\Assets\models\model.onnx")){$env:KOKORO_ASSETS="$env:KOKORO_DATA\Assets"}
$p=Start-Process $Exe -WindowStyle Hidden -ArgumentList '--check',$Mode -PassThru -RedirectStandardError "$env:KOKORO_DATA\$Mode.stderr"
$p.WaitForExit()
if($p.ExitCode -ne 0){ Get-Content "$env:KOKORO_DATA\$Mode.err","$env:KOKORO_DATA\panic.log","$env:KOKORO_DATA\$Mode.stderr" -ErrorAction SilentlyContinue | Select-Object -Last 8;throw "Check $Mode failed $($p.ExitCode)"}
Get-Content "$env:KOKORO_DATA\$Mode.log" -Tail 8
