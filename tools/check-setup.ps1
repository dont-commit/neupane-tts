# Test setup and update only in a new disposable Windows profile.
param([string]$Output='dist/V1.5')
$ErrorActionPreference='Stop'
$oldLocal=$env:LOCALAPPDATA
$oldData=$env:KOKORO_DATA
$oldAssets=$env:KOKORO_ASSETS
$root=Join-Path $pwd "target/install-$([Guid]::NewGuid())"
New-Item -ItemType Directory -Path $root|Out-Null
try{
 $env:LOCALAPPDATA=$root
 $env:KOKORO_DATA=Join-Path $root 'NeupaneTTS'
 $env:KOKORO_ASSETS=Join-Path $env:KOKORO_DATA 'Assets'
 $dir=Join-Path $root 'Programs/Neupane TTS'
 $binary=Join-Path $dir 'NeupaneTTS.exe'
 New-Item -Type Directory $env:KOKORO_DATA|Out-Null
 $sentinel=Join-Path $env:KOKORO_DATA 'keep.txt'
 Set-Content $sentinel 'keep'
 foreach($pass in 'install','update'){
  $p=Start-Process "$Output/NeupaneTTS-Setup.exe" -ArgumentList '--test' -PassThru -WindowStyle Hidden
  if(!$p.WaitForExit(180000) -or $p.ExitCode){Get-Content "$root/setup.err" -ErrorAction Ignore;throw "Failed $pass"}
  if(!(Test-Path "$dir/Neupane TTS.lnk") -or (Get-FileHash $binary).Hash -ne (Get-FileHash app/NeupaneTTS.exe).Hash){throw 'Shortcut or binary mismatch'}
  if((Get-Content $sentinel) -ne 'keep'){throw 'Data changed'}
  "PASS $pass"
 }
 $p=Start-Process $binary -ArgumentList '--check','editor' -PassThru -WindowStyle Hidden
 if(!$p.WaitForExit(90000) -or $p.ExitCode){throw 'Installed editor failed'}
 'PASS installed editor and data retention'
}finally{
 $env:LOCALAPPDATA=$oldLocal
 $env:KOKORO_DATA=$oldData
 $env:KOKORO_ASSETS=$oldAssets
}
