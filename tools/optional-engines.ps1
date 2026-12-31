# Run from the distribution directory with PowerShell 7. No Python or administrator rights required.
param([string]$Destination=$PSScriptRoot,[ValidateSet('Both','Pocket','Languages')][string]$Engine='Both',[string]$Cache='')
$ErrorActionPreference='Stop'
if(!(Test-Path -LiteralPath (Join-Path $Destination 'NeupaneTTS.exe'))){throw 'Choose the directory containing NeupaneTTS.exe with -Destination.'}
$root=Join-Path $Destination 'engines'
$work=Join-Path ([IO.Path]::GetTempPath()) ('Runner-'+[Guid]::NewGuid())
New-Item -ItemType Directory -Force $work,$root|Out-Null
function Install-RunnerEngine([string]$Name,[string]$Url,[string]$Hash,[string]$Subdir){
 $zip=Join-Path $work "$Name.zip"
 if($Cache){$zip=Join-Path $Cache "$Name.zip"}else{
  curl.exe -q -fsSL --proto '=https' --retry 2 --max-time 600 -o $zip $Url
  if($LASTEXITCODE){throw "Could not download $Name"}
 }
 if((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash -ne $Hash){throw "Unexpected $Name archive"}
 $stage=Join-Path $work $Name
 New-Item -ItemType Directory $stage|Out-Null
 tar.exe -xf $zip -C $stage
 if($LASTEXITCODE){throw 'Extraction failed'}
 $destinationPath=Join-Path $root $Name
 New-Item -ItemType Directory -Force $destinationPath|Out-Null
 Copy-Item -Path (Join-Path (Join-Path $stage $Subdir) '*') -Destination $destinationPath -Recurse -Force
 Write-Output "Verified and installed $Name"
}
try{
 if($Engine -ne 'Languages'){
  Install-RunnerEngine pocket 'https://github.com/0xShug0/audio.cpp/releases/download/v0.9.10-preview/audio-v0.9.10-preview-bin-windows-x64-cpu-portable.zip' '31a4b8efeeaedd77214d04f3b8e41374ff15028bcae4367d7847befac25b8bf4' '.'
 }
 if($Engine -ne 'Pocket'){
  Install-RunnerEngine ipa 'https://files.pythonhosted.org/packages/9d/ed/a3d872fbad4f3a3f3db0e8c31768ab14e77cd77306de16b8b20b1e1df7ea/espeakng_loader-0.2.4-py3-none-win_amd64.whl' '41f1e08ac9deda2efd1ea9de0b81dab9f5ae3c4b24284f76533d0a7b1dd7abd7' 'espeakng_loader'
 }
}finally{
 if([IO.Path]::GetFullPath($work).StartsWith([IO.Path]::GetFullPath([IO.Path]::GetTempPath())) -and (Split-Path $work -Leaf) -match '^Runner-[a-f0-9-]{36}$'){Remove-Item -LiteralPath $work -Recurse -Force}
}
